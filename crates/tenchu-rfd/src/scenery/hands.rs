//! Stage 5. Three hands share the delay between reaches and the grip on the player.
use super::*;
use crate::{bodies::Contacts, math::wrap};
use std::f32::consts::{FRAC_PI_3, PI};

const MODEL: u32 = 160;
const HAND_SIZE: u32 = MODEL + SIZE + 20;
const HANDS: [u32; 3] = [32, 32 + HAND_SIZE, 32 + 2 * HAND_SIZE];
const MANAGER: u32 = 32 + 3 * HAND_SIZE;

const IDLE: u32 = 0;
const LOAD: u32 = 1;
const REACH: u32 = 2;
const JOIN: u32 = 3;
const WITHDRAW: u32 = 4;
const RELEASE: u32 = 5;

const CAUGHT: u16 = 1;
const ACTIVE: u16 = 4;
const REGISTERED: u16 = 8;
const LOADED: u16 = 16;
const ENDED: u16 = 32;
const COOLING: u16 = 1;
const HOLDING: u16 = 2;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Manager {
    phase: u16,
    flags: u16,
    delay: f32,
    cooldown: f32,
    grip: u32,
    victim: u32,
    reserved: u16,
    next_angle: u16,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Hand {
    phase: u16,
    flags: u16,
    reserved: u16,
    index: u16,
    trap: u32,
    reach: f32,
    unused: f32,
}
// All three hands share one hold. Remember the actual contact, which may
// be a different player from the one the hand reached for.
pub(crate) fn catch(ram: &mut Memory<'_>, body: u32, actor: u32) -> Result<bool> {
    if !crate::arena::is_player(ram.read(actor + 915)?) {
        return Ok(false);
    }
    let hand = ram.read::<Hand>(body + MODEL + SIZE)?;
    let mut manager = ram.read::<Manager>(hand.trap + MANAGER)?;
    if manager.victim != 0 {
        return Ok(false);
    }
    manager.victim = actor;
    ram.write(hand.trap + MANAGER, bytes_of(&manager))?;
    Ok(true)
}

struct Trap<'a, 'm, S> {
    props: Props<'a, 'm, S>,
    callbacks: [u32; 4],
    commands: u32,
    count: u32,
    manager: Manager,
    task: u32,
    step: f32,
}

fn triggered(zones: &[[f32; 4]; 2], player: Vec4, state: u32) -> bool {
    state & 0x1098e80 == 0
        && zones.iter().any(|&[x, _, z, r]| {
            let dx = x - player.x;
            let dz = z - player.z;
            r * r > dx * dx + dz * dz
        })
}
pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [scene, frame, task, action]: [u32; 4],
) -> Result<u32> {
    let s: Scene = ram.read(scene)?;
    let callbacks: [u32; 4] = ram.read(frame)?;
    if action == 0 {
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                priority: 9150,
                group: 2,
                label: *b"HAND",
                size: MANAGER + 24,
                callback: callbacks[0],
                alternate: 0,
            },
        )?;
        if id != 0 {
            for (index, offset) in HANDS.into_iter().enumerate() {
                let b = id + offset;
                ram.write(b, bytes_of(&LOAD))?;
                let hand = Hand {
                    index: index as u16,
                    trap: id,
                    ..Hand::zeroed()
                };
                ram.write(b + MODEL + SIZE, bytes_of(&hand))?;
            }
        }
        return Ok(id);
    }
    let manager = ram.read(task + MANAGER)?;
    let mut state = Trap {
        props: Props { host, ram, s },
        callbacks,
        task,
        manager,
        commands: frame + 16,
        count: 0,
        step: if s.pal != 0 { 1.2 } else { 1. },
    };
    let hands = HANDS.map(|offset| task + offset);
    match action {
        2 => {
            for b in hands {
                state.draw(b)?;
            }
            return Ok(0);
        }
        4 => {
            for b in hands {
                state.props.host.request(
                    state.props.ram,
                    op::DropAppearance,
                    [b + MODEL, s.cloth, 0, 0],
                )?;
            }
            Tasks::destroy(state.props.ram, task)?;
            return Ok(0);
        }
        _ if s.end != 0 || s.player == 0 => {
            state.props.ram.write(task, bytes_of(&[callbacks[3], 0]))?;
            for b in hands {
                let mut hand = state.read(b)?;
                state.unregister(b, &mut hand)?;
                state.write(b, hand)?;
            }
            state.manager.phase = 1;
        }
        3 => {
            if state.visible() || state.props.host.story_room() && state.entrant()?.is_some() {
                state.props.ram.write(task, bytes_of(&callbacks[0]))?;
            }
        }
        _ => state.update(hands)?,
    }
    state
        .props
        .ram
        .write(task + MANAGER, bytes_of(&state.manager))?;
    Ok(state.count)
}
impl<S: ReadAt> Trap<'_, '_, S> {
    fn read(&self, b: u32) -> Result<Hand> {
        self.props.ram.read(b + MODEL + SIZE)
    }
    fn write(&mut self, b: u32, h: Hand) -> Result<()> {
        self.props.ram.write(b + MODEL + SIZE, bytes_of(&h))
    }
    fn visible(&self) -> bool {
        let host = &self.props.host;
        let zone = Vec4::from_array(host.files.regions.scenery.hand_zones[0]);
        self.props
            .s
            .view
            .visible(zone.truncate(), &host.terrain, &host.files.regions)
    }
    fn emit(&mut self, op: u32, b: u32, cue: u32) -> Result<()> {
        if self.count >= 12 {
            return Err("Too many RFD hand trap commands".into());
        }
        self.props
            .ram
            .write(self.commands + 12 * self.count, bytes_of(&[op, b, cue]))?;
        self.count += 1;
        Ok(())
    }
    fn unregister(&mut self, b: u32, h: &mut Hand) -> Result<()> {
        if h.flags & REGISTERED != 0 {
            self.emit(2, b, 0)?;
            h.flags &= !REGISTERED;
        }
        Ok(())
    }
    fn draw(&mut self, b: u32) -> Result<()> {
        let flags = self.props.ram.read::<u32>(b + MODEL + 76)?;
        self.props.submit(
            b + MODEL,
            if flags & 0x20000 != 0 { 0x3002 } else { 2 },
            true,
        )
    }
    fn entrant(&self) -> Result<Option<u32>> {
        let props = &self.props;
        let zones = &props.host.files.regions.scenery.hand_zones;
        for actor in props.host.story_players(props.ram, props.s.player)? {
            if triggered(zones, props.vec(actor + 600)?, props.ram.read(actor + 800)?) {
                return Ok(Some(actor));
            }
        }
        Ok(None)
    }
    fn update(&mut self, hands: [u32; 3]) -> Result<()> {
        let mut player = self.props.s.player;
        let mut arms = [
            self.read(hands[0])?,
            self.read(hands[1])?,
            self.read(hands[2])?,
        ];
        if self.manager.phase == 0 {
            if arms.iter().all(|h| h.flags & LOADED != 0) {
                self.props
                    .ram
                    .write(self.task + 4, bytes_of(&self.callbacks[1]))?;
                self.manager.phase = 10;
            }
        } else if self.manager.phase == 10 {
            let entrant = self.entrant()?;
            if !self.visible()
                && arms.iter().all(|h| h.flags & ACTIVE == 0)
                && !(self.props.host.story_room() && entrant.is_some())
            {
                self.props
                    .ram
                    .write(self.task, bytes_of(&self.callbacks[2]))?;
                return Ok(());
            }
            let m = &mut self.manager;
            let holding = m.flags & HOLDING != 0;
            if holding && m.victim != 0 {
                player = m.victim;
            } else if let Some(actor) = entrant {
                player = actor;
            }
            if m.flags & COOLING != 0 {
                if m.cooldown < 0. {
                    m.flags &= !COOLING;
                } else {
                    m.cooldown -= self.step;
                }
            } else if holding || entrant.is_some() {
                if m.delay <= 0. {
                    if let Some(i) = arms.iter().position(|h| h.flags & ACTIVE == 0) {
                        let mode = if holding { JOIN } else { REACH };
                        self.props.ram.write(hands[i], bytes_of(&mode))?;
                        m.delay = if holding {
                            8.
                        } else {
                            self.props.host.rng.unit() * 10. + 24.
                        };
                        arms[i].phase = 0;
                        arms[i].flags |= ACTIVE;
                    }
                } else {
                    m.delay -= self.step;
                }
            }
        }
        for (b, mut arm) in hands.into_iter().zip(arms) {
            self.hand(b, &mut arm, player)?;
            self.write(b, arm)?;
        }
        Ok(())
    }
    fn motion(&mut self, b: u32, clip: u32) -> Result<()> {
        self.props.host.request(
            self.props.ram,
            op::InitMotion,
            [b + MODEL, self.props.s.motion, 63, clip],
        )?;
        Ok(())
    }
    fn load(&mut self, b: u32, h: &mut Hand) -> Result<()> {
        let model = b + MODEL;
        if h.phase == 0 {
            if self.props.host.request(
                self.props.ram,
                op::BeginAppearance,
                [model, 63, self.props.s.figure, 0],
            )? != 0
            {
                self.props.ram.write(model + 380, &[3; 2])?;
                self.props.phase(model + 358, 30)?;
                h.phase = 1;
            }
        } else if h.phase == 1 {
            self.motion(b, 2)?;
            self.props.ram.write(model + POSITION, &[0; 32])?;
            h.flags |= LOADED;
            Contacts::init_body(self.props.ram, b, 60., -200., 13004)?;
            self.props.ram.write(b + 134, &[1, 0, 0, 2])?;
            self.props.ram.write(b + 154, &[1])?;
            self.props.ram.write(b + 148, bytes_of(&0x8f0020u32))?;
            self.props.ram.write(b + 76, &[0; 4])?;
        }
        Ok(())
    }
    fn emerge(&mut self, b: u32, h: &mut Hand, player: Vec4, join: bool) -> Result<()> {
        let mut p = player;
        p.y = self.props.host.terrain.height(p.truncate(), false).0 + 160.;
        let angle = if join {
            let m = &mut self.manager;
            let offset = [FRAC_PI_3, -FRAC_PI_3, 0.][usize::from(m.next_angle)];
            m.next_angle += 1;
            self.props.ram.read::<f32>(m.grip + MODEL + ROTATION_Y)? + offset
        } else {
            self.props.host.rng.unit() * 2. * PI
        };
        let heading = wrap(angle);
        p.x -= heading.sin() * 60.;
        p.z -= heading.cos() * 60.;
        self.props.put(b + MODEL + POSITION, p)?;
        self.props.put(b + 32, p)?;
        let yaw = wrap((p.x - player.x).atan2(p.z - player.z));
        self.props
            .ram
            .write(b + MODEL + ROTATION_Y, bytes_of(&yaw))?;
        h.flags &= !ENDED;
        self.motion(b, 2)?;
        if !join && h.index == 0 {
            self.emit(3, b, 0xc92)?;
        }
        self.emit(3, b, 0xd85)?;
        h.phase = 1;
        Ok(())
    }
    fn hand(&mut self, b: u32, h: &mut Hand, player: u32) -> Result<()> {
        let mode = self.props.ram.read::<u32>(b)?;
        match (mode, h.phase) {
            (IDLE, _) => return Ok(()),
            (LOAD, _) => return self.load(b, h),
            (JOIN | REACH, 0) => self.emerge(b, h, self.props.vec(player + 600)?, mode == JOIN)?,
            (JOIN | REACH, 1) if h.flags & ENDED != 0 => {
                h.flags &= !ENDED;
                if mode == JOIN {
                    self.motion(b, 3)?;
                    self.emit(3, b, 67)?;
                } else {
                    self.motion(b, 5)?;
                    h.reach = 30.;
                    if h.flags & REGISTERED == 0 {
                        self.emit(1, b, 0)?;
                        h.flags |= REGISTERED;
                        let serial = self.props.host.actors.serial();
                        self.props.ram.write(b + 152, bytes_of(&serial))?;
                    }
                }
                h.phase = 2;
            }
            (JOIN, 2) if self.manager.flags & COOLING != 0 => {
                self.props.ram.write(b, bytes_of(&RELEASE))?;
                h.phase = 0;
            }
            (REACH, 2) if h.flags & CAUGHT != 0 => {
                self.motion(b, 3)?;
                self.unregister(b, h)?;
                self.manager.flags |= HOLDING;
                self.manager.grip = b;
                self.manager.next_angle = 0;
                h.flags &= !CAUGHT;
                self.emit(3, b, 67)?;
                h.phase = 3;
            }
            (REACH, 2) => {
                if h.reach <= 0. || self.manager.flags & HOLDING != 0 {
                    self.props.ram.write(b, bytes_of(&WITHDRAW))?;
                    self.unregister(b, h)?;
                    h.phase = 0;
                }
                h.reach -= self.step;
            }
            (REACH, 3)
                if self.props.ram.read::<u32>(player + 808)? != 89
                    || self.manager.victim != 0
                        && self.props.ram.read::<f32>(player + 72)? < 1. =>
            {
                self.manager.victim = 0;
                self.manager.flags = (self.manager.flags & !HOLDING) | COOLING;
                self.manager.cooldown = 120.;
                self.props.ram.write(b, bytes_of(&RELEASE))?;
                self.emit(3, b, 67)?;
                h.phase = 0;
            }
            (WITHDRAW | RELEASE, 0) => {
                if mode == RELEASE {
                    self.loop_flag(b, true)?;
                    self.motion(b, 6)?;
                } else {
                    self.motion(b, 4)?;
                    h.reach = 10.;
                }
                h.flags &= !ENDED;
                h.phase = 1;
            }
            (WITHDRAW | RELEASE, 1) if h.flags & ENDED != 0 => {
                if mode == RELEASE {
                    h.flags &= !ENDED;
                    self.loop_flag(b, false)?;
                }
                h.flags &= !ACTIVE;
                self.props.ram.write(b, bytes_of(&IDLE))?;
                h.phase = 0;
                return Ok(());
            }
            _ => {}
        }
        if h.flags & ACTIVE != 0 {
            if self.props.host.request(
                self.props.ram,
                op::AdvanceModel,
                [b + MODEL, self.props.s.motion, 0, 0],
            )? & 1
                != 0
            {
                h.flags |= ENDED;
            }
            self.draw(b)?;
        }
        Ok(())
    }
    fn loop_flag(&mut self, b: u32, set: bool) -> Result<()> {
        let addr = b + MODEL + 80;
        let flags = self.props.ram.read::<u32>(addr)?;
        self.props
            .ram
            .write(addr, bytes_of(&((flags & !1) | u32::from(set))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hand_zones_ignore_vertical_separation_but_exclude_the_rim_and_busy_player() {
        let zones = [[0., 0., 0., 5.], [18., 0., 0., 2.]];
        let p = Vec4::new(3., -300., 4., 1.);
        assert!(!triggered(&zones, p, 0));
        assert!(triggered(&zones, p - Vec4::X, 0));
        assert!(!triggered(&zones, p - Vec4::X, 0x80));
        assert!(triggered(&zones, Vec4::new(17., 300., 0., 1.), 1));
    }
}

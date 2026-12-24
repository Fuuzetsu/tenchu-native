//! The hot spring, collision strips, fixed posts and falling castle ceiling.
use super::*;
use crate::{actors, bodies::Contacts, revolving};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    callbacks: [u32; 7],
    status: u32,
    before: u32,
    after: u32,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Spring {
    heal: f32,
    damage: f32,
    elapsed: i16,
    cooldown: i16,
    pad: [u16; 2],
}
impl Spring {
    fn new(pal: bool) -> Self {
        Self {
            heal: 1. / if pal { 25. } else { 30. },
            damage: 1. / if pal { 10. } else { 12. },
            ..Self::zeroed()
        }
    }
    fn step(&mut self, active: bool, hz: i16, health: f32, max: f32) -> Option<(f32, bool)> {
        if !active {
            self.elapsed = 0;
            if self.cooldown > 0 {
                self.cooldown -= 1;
            }
            return None;
        }
        if self.cooldown > 0 {
            self.elapsed = 20000;
        }
        self.elapsed = self.elapsed.wrapping_add(1);
        if self.elapsed < hz * 60 {
            Some(((health + self.heal).min(max), true))
        } else {
            self.cooldown = hz * 5;
            Some(((health - self.damage).max(1.), false))
        }
    }
}

fn strip(p: Vec3, rows: &[[f32; 12]], along_z: bool) -> Option<([f32; 3], [f32; 2])> {
    for &[
        x0,
        x1,
        y0,
        y1,
        z0,
        z1,
        start,
        end,
        top,
        bottom,
        fixed,
        radius,
    ] in rows
    {
        if p.x > x0 && p.x < x1 && p.y > y0 && p.y < y1 && p.z > z0 && p.z < z1 {
            let at = if along_z {
                [fixed, bottom, p.z.clamp(start, end)]
            } else {
                [p.x.clamp(start, end), bottom, fixed]
            };
            return Some((at, [radius, top - bottom]));
        }
    }
    None
}

const START: u16 = 0;
const RUMBLE: u16 = 1;
const PAUSE: u16 = 2;
const DESCEND: u16 = 3;
const CHECK: u16 = 4;
const FINAL: u16 = 5;
const EXIT: u16 = 6;
const FINISH: u16 = 7;
const FADE: u16 = 8;
const MODEL: u32 = 48;

const CAMERA: u32 = 1;
const CRUSH: u32 = 2;
const WARNING: u32 = 4;
const LIGHT: u32 = 8;
const MEDIUM: u32 = 16;
const HEAVY: u32 = 32;
const SLIDE: u32 = 64;
const STOP: u32 = 128;
const LANDED: u32 = 256;
const END_CAMERA: u32 = 512;
const DRAW: u32 = 1024;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Ceiling {
    phase: u16,
    step: u16,
    reserved: u16,
    camera_finished: u8,
    pad: u8,
    timer: u16,
    unused: u16,
    speed: f32,
}
impl Ceiling {
    fn advance(
        &mut self,
        y: &mut f32,
        flags: &mut u32,
        easy: bool,
        defeated: bool,
        faded: bool,
    ) -> u32 {
        let mut commands = DRAW;
        if self.phase == START {
            self.timer = 0;
            self.phase = RUMBLE;
            commands |= WARNING;
        }
        if self.phase == CHECK {
            self.step = 0;
            if *flags & 0x20000000 == 0 {
                self.phase = EXIT;
                return commands;
            }
            self.camera_finished = 0;
            self.phase = FINAL;
            commands |= CAMERA | CRUSH;
        }
        match self.phase {
            RUMBLE => {
                if self.timer.is_multiple_of(8) {
                    commands |= LIGHT;
                }
                let last = self.timer;
                self.timer = self.timer.wrapping_add(1);
                if last > 120 {
                    self.step = 0;
                    self.timer = 90;
                    self.phase = PAUSE;
                }
            }
            PAUSE => {
                self.timer = self.timer.wrapping_add(1);
                if self.timer > 90 {
                    self.timer = 0;
                    self.speed = 0.;
                    self.phase = DESCEND;
                    commands |= MEDIUM | SLIDE;
                    if self.step == 12 {
                        *flags |= 0x40000000;
                        self.phase = CHECK;
                        self.step = 0;
                    }
                }
            }
            DESCEND => {
                self.speed += 0.15;
                *y += self.speed;
                if *y > ((i32::from(self.step) + 1) * 116 - 5450) as f32 {
                    self.step += 1;
                    self.phase = PAUSE;
                    commands |= HEAVY | STOP;
                }
            }
            FINAL => {
                if self.step == 0 {
                    self.speed += 0.15;
                    *y += self.speed;
                    if *y > -3750. {
                        *y = -3750.;
                        self.step = 1;
                        commands |= HEAVY | LANDED;
                    }
                }
                if easy {
                    if defeated {
                        self.phase = FADE;
                    }
                } else if self.camera_finished != 0 {
                    commands |= END_CAMERA;
                    self.phase = FINISH;
                }
            }
            EXIT => {
                if self.step > 60 {
                    self.phase = FINISH;
                }
                self.step = self.step.wrapping_add(1);
            }
            FADE => {
                if faded {
                    self.phase = FINISH;
                }
            }
            _ => return 0,
        }
        commands
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [scene, frame, t, action]: [u32; 4],
) -> Result<u32> {
    let s: Scene = ram.read(scene)?;
    let f: Frame = ram.read(frame)?;
    let [spring, wall, fixed, release, ceiling, animate, retire] = f.callbacks;
    let mut p = Props { host, ram, s };
    match action {
        0 => {
            // Index by the persistent PLAY id, including the gap for NPCs.
            let slots = if p.host.story_room() {
                crate::arena::SLOTS
            } else {
                1
            };
            let size = size_of::<Spring>() as u32;
            let id = p.hazard_task(*b"SPRI", 32 + slots as u32 * size, spring, 0)?;
            for slot in 0..slots {
                p.ram.write(
                    id + 32 + slot as u32 * size,
                    bytes_of(&Spring::new(s.pal != 0)),
                )?;
            }
            return Ok(id);
        }
        1 if s.end != 0 => Tasks::destroy(p.ram, t)?,
        1 if s.player != 0 => p.hot_spring(t, &f)?,
        2 => return p.create_strip(t, wall, fixed, release),
        3 | 4 if s.end != 0 => {
            Tasks::destroy(p.ram, t)?;
            return Ok(1);
        }
        3 => p.update_strip(t)?,
        5 => {
            let id = p.task(*b"CEIL", 456, ceiling, animate, 17)?;
            p.load(id + MODEL, 419)?;
            let xyz = p.host.files.regions.scenery.ceiling;
            p.ram.write(id + MODEL + POSITION, bytes_of(&xyz))?;
        }
        6 => return p.ceiling(t, retire),
        7 | 8 if s.active != 0 && p.visible(t + MODEL)? => {
            let m = t + MODEL;
            p.host
                .request(p.ram, op::AdvanceModel, [m, s.motion, 0, 0])?;
            p.host
                .request(p.ram, op::ModelBounds, [m, s.bounds, 0, 0])?;
            if action == 7 {
                p.submit(m, 2, false)?;
            }
        }
        9 if p.ram.read::<u16>(t + 32)? == 0 => {
            p.host
                .request(p.ram, op::DropAppearance, [t + MODEL, s.cloth, 0, 0])?;
            p.phase(t + 32, 1)?;
        }
        9 => Tasks::destroy(p.ram, t)?,
        _ => {}
    }
    Ok(0)
}

impl<S: ReadAt> Props<'_, '_, S> {
    fn hazard_task(
        &mut self,
        label: [u8; 4],
        size: u32,
        callback: u32,
        alternate: u32,
    ) -> Result<u32> {
        self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                label,
                size,
                callback,
                alternate,
                priority: 9150,
                group: 2,
            },
        )
    }
    fn hot_spring(&mut self, t: u32, f: &Frame) -> Result<()> {
        for a in self.host.story_players(self.ram, self.s.player)? {
            self.spring_player(t, f, a)?;
        }
        Ok(())
    }

    fn spring_player(&mut self, t: u32, f: &Frame, a: u32) -> Result<()> {
        let health = self.ram.read::<f32>(a + 72)?;
        if health < 1. {
            return Ok(());
        }
        let p = self.vec(a + 600)?;
        let active = self.ram.read::<u32>(a + 800)? & 2 != 0
            && p.x > 7050.
            && p.x < 8250.
            && p.z > -23850.
            && p.z < -22500.
            && p.y > -830.;
        let player = self.ram.read::<u8>(a + 915)?;
        let slot = if self.host.story_room() && crate::arena::is_player(player) {
            u32::from(player)
        } else {
            0
        };
        let state = t + 32 + slot * size_of::<Spring>() as u32;
        let mut spring = self.ram.read::<Spring>(state)?;
        let hz = if self.s.pal != 0 { 50 } else { 60 };
        let change = spring.step(active, hz, health, self.ram.read(a + 80)?);
        self.ram.write(state, bytes_of(&spring))?;
        if let Some((new, heal)) = change {
            self.ram.write(a + 84, bytes_of(&health))?;
            self.ram.write(a + 72, bytes_of(&new))?;
            if heal {
                // Preserve the retail task-relative clear outside story rooms.
                let target = if self.host.story_room() { a } else { t };
                actors::effects::clear(self.ram, target, f.status)?;
            }
            let index = u32::from(player) * 4;
            self.ram.write(f.after + index, bytes_of(&new))?;
            self.ram.write(f.before + index, bytes_of(&health))?;
        }
        Ok(())
    }
    fn create_strip(&mut self, i: u32, wall: u32, fixed: u32, release: u32) -> Result<u32> {
        let post = i >= 2;
        let id = self.hazard_task(
            *b"SINO",
            if post { 168 } else { 172 },
            if post { fixed } else { wall },
            release,
        )?;
        if post {
            let pos = self.host.files.regions.scenery.posts[(i - 2) as usize];
            Contacts::init_body(self.ram, id, 200., -400., 13010)?;
            self.ram.write(id + 32, bytes_of(&pos))?;
            self.ram.write(id + 165, &[1])?;
        } else {
            Contacts::init_body(self.ram, id, 60., -30., 13010)?;
            self.ram.write(id + 154, &[1])?;
            self.phase(id + 166, 2 + i as u16)?;
            self.ram.write(id + 168, &[u8::from(i == 0), 1])?;
        }
        self.ram.write(id + 134, &[1, 0, 0, 0])?;
        self.ram.write(id + 148, bytes_of(&2u32))?;
        self.ram.write(id + 76, bytes_of(&2f32))?;
        Ok(id)
    }
    fn update_strip(&mut self, t: u32) -> Result<()> {
        let visible = if self.ram.read::<u32>(t + 20)? == 168 {
            let pos = self.vec(t + 32)?.truncate();
            self.s
                .view
                .visible(pos, &self.host.terrain, &self.host.files.regions)
        } else {
            let along_z = self.ram.read::<u8>(t + 168)? != 0;
            let rows = &self.host.files.regions.scenery.wall_strips;
            let rows = if along_z { &rows[..2] } else { &rows[2..] };
            let mut contact = None;
            for actor in self.host.story_players(self.ram, self.s.player)? {
                if let Some(hit) = strip(self.vec(actor + 600)?.truncate(), rows, along_z) {
                    contact = Some(hit);
                    break;
                }
            }
            if let Some((point, dims)) = contact {
                self.ram.write(t + 32, bytes_of(&point))?;
                self.ram.write(t + 64, bytes_of(&dims))?;
                true
            } else {
                false
            }
        };
        self.ram.write(t + 137, &[if visible { 2 } else { 0 }])
    }
    fn ceiling(&mut self, t: u32, retire: u32) -> Result<u32> {
        let s = self.s;
        if s.end == 0 {
            if s.active == 0 {
                return Ok(0);
            }
            let mut c = self.ram.read::<Ceiling>(t + 32)?;
            if c.phase < CHECK && self.visitor(revolving::trap_area)?.is_none() {
                c.phase = EXIT;
                c.step = 0;
            }
            let easy = s.difficulty <= 0;
            let defeated = s.state & 16 != 0;
            if easy && c.phase < CHECK && self.ram.read::<f32>(s.player + 72)? == 0. {
                if !defeated {
                    return Ok(DRAW);
                }
                c.phase = FADE;
            }
            let mut flags = self.ram.read(s.signals)?;
            let position = t + MODEL + POSITION + 4;
            let mut y = self.ram.read(position)?;
            let faded =
                c.phase == FADE && self.host.request(self.ram, op::FadeComplete, [0; 4])? != 0;
            let cmd = c.advance(&mut y, &mut flags, easy, defeated, faded);
            if cmd != 0 {
                self.ram.write(s.signals, bytes_of(&flags))?;
                self.ram.write(position, bytes_of(&y))?;
                self.ram.write(t + 32, bytes_of(&c))?;
                return Ok(cmd);
            }
        }
        self.phase(t + 32, 0)?;
        self.ram.write(t, bytes_of(&[retire, 0]))?;
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spring_burns_on_the_last_tick_of_a_minute_and_reentry_restarts_the_cooldown() {
        for (pal, hz) in [(false, 60), (true, 50)] {
            let mut s = Spring::new(pal);
            for _ in 1..60 * hz {
                assert_eq!(s.step(true, hz, 50., 50.), Some((50., true)));
            }
            assert_eq!(s.step(true, hz, 1., 50.), Some((1., false)));
            for _ in 1..5 * hz {
                s.step(false, hz, 1., 50.);
            }
            assert_eq!(s.step(true, hz, 1., 50.), Some((1., false)));
            for _ in 0..5 * hz {
                s.step(false, hz, 1., 50.);
            }
            assert_eq!(s.step(true, hz, 1., 50.), Some((1. + s.heal, true)));
        }
    }
    #[test]
    fn first_ceiling_drop_skips_the_wait_and_the_last_step_branches_on_the_trapdoor() {
        let mut c = Ceiling::zeroed();
        let mut y = -5450.;
        let mut flags = 0;
        for i in 0..122 {
            let cmd = c.advance(&mut y, &mut flags, false, false, false);
            assert_eq!(cmd & LIGHT != 0, i % 8 == 0);
        }
        assert_eq!(
            c.advance(&mut y, &mut flags, false, false, false),
            DRAW | MEDIUM | SLIDE
        );
        assert_eq!(y, -5450.);
        c.advance(&mut y, &mut flags, false, false, false);
        assert_eq!(y, -5450. + 0.15);
        for _ in 0..2000 {
            c.advance(&mut y, &mut flags, false, false, false);
            if flags != 0 {
                break;
            }
        }
        assert_eq!(flags, 0x40000000);
        let mut closed = c;
        c.advance(&mut y, &mut flags, false, false, false);
        assert_eq!(c.phase, EXIT);
        flags |= 0x20000000;
        let before = y;
        assert_eq!(
            closed.advance(&mut y, &mut flags, false, false, false),
            DRAW | CRUSH | CAMERA
        );
        assert_eq!(y, before + 0.15);
    }
}

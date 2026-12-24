//! A single hive and five reusable contacts serve all sites on a map.
//! Only one bee can sting on each tick.
use super::*;
use crate::{
    actors,
    bodies::Contacts,
    math::{self, wrap},
};
use std::f32::consts::{FRAC_PI_2, PI};
mod flight;
use flight::{Bee, Flight};

const MODEL: u32 = 160;
const AT: u32 = MODEL + POSITION;
const DATA: u32 = MODEL + SIZE;
const BEE: u32 = DATA + 64;
const HIVE: u32 = DATA + 5 * BEE;
#[cfg(test)]
pub(crate) const TARGET: u32 = HIVE + std::mem::offset_of!(Hive, target) as u32;
const ATTACKED: u16 = 1;
const HIDDEN: u16 = 2;
const REGISTERED: u16 = 4;
const READY: u16 = 1;
const VISIBLE: u16 = 2;
const STING: u16 = 8;
const FLY: u32 = 0;
const CHASE: u32 = 1;
const LOAD: u32 = 1;
const UPDATE: u32 = 2;
const REDRAW: u32 = 3;
const WAIT: u32 = 4;
const RELEASE: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    callbacks: [u32; 5],
    bee: u32,
    hive: u32,
    split: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hive {
    phase: i16,
    flags: u16,
    alert: f32,
    target: u32,
    scale: f32,
    delay: i16,
    active: i16,
    height: f32,
    angle: f32,
    shake: f32,
    reserved: u32,
    count: i16,
    site: i16,
    sound: i16,
    pad: i16,
}

struct Swarm<'a, 'm, S> {
    p: Props<'a, 'm, S>,
    hive: Hive,
    task: u32,
    frame: Frame,
    commands: u32,
    emitted: u32,
}

fn bees(t: u32) -> [u32; 5] {
    std::array::from_fn(|i| t + DATA + i as u32 * BEE)
}

fn distance(a: Vec4, b: Vec4) -> f32 {
    let d = a - b;
    d.x * d.x + d.y * d.y + d.z * d.z
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [scene, frame, t, action]: [u32; 4],
) -> Result<u32> {
    let s: Scene = ram.read(scene)?;
    let f: Frame = ram.read(frame)?;
    if action == 0 {
        let (site, count) = match s.view.stage {
            3 => (0, 2),
            6 => (2, 1),
            _ => return Ok(0),
        };
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: f.callbacks[0],
                alternate: 0,
                label: *b"Bee\0",
                size: HIVE + 44,
                priority: 9150,
                group: 2,
            },
        )?;
        let point = host.files.regions.scenery.hives[site];
        ram.write(id + 32, bytes_of(&point))?;
        Contacts::init_body(ram, id, 65., -160., 20000)?;
        ram.write(id + 134, bytes_of(&1u16))?;
        let hive = Hive {
            count,
            scale: 1.,
            ..Hive::zeroed()
        };
        ram.write(id + HIVE, bytes_of(&hive))?;
        for (i, b) in bees(id).into_iter().enumerate() {
            let mut bee = Bee::zeroed();
            bee.hive = id;
            bee.index = i as i16;
            ram.write(b + DATA, bytes_of(&bee))?;
        }
        return Ok(id);
    }
    let hive = ram.read(t + HIVE)?;
    let mut swarm = Swarm {
        p: Props { host, ram, s },
        hive,
        task: t,
        commands: frame + 32,
        frame: f,
        emitted: 0,
    };
    match action {
        LOAD => swarm.load()?,
        RELEASE => swarm.release()?,
        _ if s.end != 0 => {
            swarm.callback(RELEASE)?;
            swarm.release()?;
        }
        REDRAW => {
            swarm.draw()?;
            for b in bees(t) {
                swarm.draw_bee(b, swarm.p.ram.read(b + DATA + 20)?)?;
            }
        }
        WAIT => swarm.wait()?,
        UPDATE => swarm.update()?,
        _ => unreachable!(),
    }
    swarm.p.ram.write(t + HIVE, bytes_of(&swarm.hive))?;
    Ok(swarm.emitted)
}

impl<S: ReadAt> Swarm<'_, '_, S> {
    fn callback(&mut self, action: u32) -> Result<()> {
        self.hive.phase = 0;
        self.p.ram.write(
            self.task,
            bytes_of(&self.frame.callbacks[action as usize - 1]),
        )
    }
    fn emit(&mut self, cmd: u32, b: u32) -> Result<()> {
        if self.emitted >= 8 {
            return Err("Too many RFD hive commands".into());
        }
        self.p
            .ram
            .write(self.commands + 8 * self.emitted, bytes_of(&[cmd, b]))?;
        self.emitted += 1;
        Ok(())
    }
    fn contact(&mut self, b: u32, flags: u16, enable: bool) -> Result<u16> {
        let mask = if b == self.task { REGISTERED } else { STING };
        if enable == (flags & mask != 0) {
            return Ok(flags);
        }
        if enable {
            self.emit(1, b)?;
            let serial = self.p.host.actors.serial();
            self.p.ram.write(b + 152, bytes_of(&serial))?;
        } else {
            self.emit(2, b)?;
        }
        Ok(flags ^ mask)
    }
    fn mesh(&mut self, b: u32, mesh: u32) -> Result<()> {
        self.p
            .host
            .request(self.p.ram, op::InitProp, [b + MODEL, mesh, 1, 1])?;
        self.p.ram.write(b + MODEL + 380, &[128; 2])?;
        self.p.phase(b + MODEL + 358, 30)
    }
    fn attach(&mut self, b: u32) -> Result<()> {
        self.p
            .host
            .request(self.p.ram, op::AttachModel, [b + MODEL, 0, 0, 0])?;
        Ok(())
    }
    fn load(&mut self) -> Result<()> {
        let t = self.task;
        match self.hive.phase {
            0 => self.mesh(t, self.frame.hive)?,
            1 => {
                self.attach(t)?;
                self.place(self.p.vec(t + 32)?)?;
                self.p.put(t + AT + 16, self.p.vec(t + 48)?)?;
            }
            2 => {
                let mut ready = true;
                for b in bees(t) {
                    let mut bee = self.p.ram.read::<Bee>(b + DATA)?;
                    if bee.phase == 0 {
                        self.mesh(b, self.frame.bee)?;
                        bee.phase = 1;
                        ready = false;
                    } else {
                        self.attach(b)?;
                        self.p.host.request(
                            self.p.ram,
                            op::BaseMotion,
                            [b + MODEL, self.p.s.motion, 0, 0],
                        )?;
                        let pos = self.p.vec(t + AT)?;
                        let rot = Vec4::Y * (self.p.host.rng.unit() * 2. * PI);
                        self.p.put(b + AT, pos)?;
                        self.p.put(b + AT + 16, rot)?;
                        self.p.put(b + 32, pos)?;
                        self.p.put(b + 48, rot)?;
                        bee.center = pos.to_array();
                        bee.flags |= READY;
                        Contacts::init_body(self.p.ram, b, 20., -10., 13007)?;
                        self.p.ram.write(b + 136, &[0, 3])?;
                        self.p.ram.write(b + 148, bytes_of(&0x8d0000u32))?;
                        self.p.ram.write(b + 76, bytes_of(&15f32))?;
                        bee.phase = 0;
                    }
                    self.p.ram.write(b + DATA, bytes_of(&bee))?;
                }
                if !ready {
                    return Ok(());
                }
            }
            3 => {
                self.hive.flags = self.contact(t, self.hive.flags, true)?;
                self.callback(UPDATE)?;
                return self.p.ram.write(t + 4, bytes_of(&self.frame.callbacks[2]));
            }
            _ => return Ok(()),
        }
        self.hive.phase += 1;
        Ok(())
    }
    fn release(&mut self) -> Result<()> {
        let t = self.task;
        match self.hive.phase {
            0 => {
                self.p.ram.write(t + 4, &[0; 4])?;
                self.hive.flags = self.contact(t, self.hive.flags, false)?;
                // Retail passes the hive to unregisterBee five times. Only
                // the first call can clear a bit through the overlaid field.
                let addr = t + DATA + 20;
                let flags = self.p.ram.read::<u16>(addr)?;
                if flags & STING != 0 {
                    self.emit(2, t)?;
                    self.p.phase(addr, flags & !STING)?;
                }
                self.hive.phase = 1;
            }
            1 | 2 => {
                let start = (self.hive.phase == 1).then_some(t);
                for b in start.into_iter().chain(bees(t)) {
                    self.p.host.request(
                        self.p.ram,
                        op::DropAppearance,
                        [b + MODEL, self.p.s.cloth, 0, 0],
                    )?;
                }
                self.hive.phase = 3;
            }
            3 => Tasks::destroy(self.p.ram, t)?,
            _ => {}
        }
        Ok(())
    }
    fn place(&mut self, mut pos: Vec4) -> Result<()> {
        self.p.put(self.task + AT, pos)?;
        self.hive.height = pos.y;
        pos.y -= self.p.ram.read::<f32>(self.task + 68)? * 0.5;
        self.p.put(self.task + 32, pos)
    }
    fn nearby(&self, i: i16) -> Result<Option<Vec4>> {
        let host = &self.p.host;
        let scene = self.p.s;
        let at = if self.hive.count == 1 { 2 } else { i as usize };
        let pos = Vec4::from_array(host.files.regions.scenery.hives[at]);
        if !host.story_room()
            && !scene
                .view
                .visible(pos.truncate(), &host.terrain, &host.files.regions)
        {
            return Ok(None);
        }
        for actor in host.story_players(self.p.ram, scene.player)? {
            if distance(pos, self.p.vec(actor + 600)?) < 7840000. {
                return Ok(Some(pos));
            }
        }
        Ok(None)
    }
    fn wait(&mut self) -> Result<()> {
        let t = self.task;
        for i in 0..self.hive.count {
            if let Some(pos) = self.nearby(i)? {
                self.hive.site = i;
                self.place(pos)?;
                self.callback(UPDATE)?;
                self.hive.flags = self.contact(t, self.hive.flags, true)? & !HIDDEN;
                for b in bees(t) {
                    self.p.put(b + AT, pos)?;
                    self.p.put(b + DATA, pos)?;
                    self.p.put(b + 32, pos)?;
                    self.p
                        .ram
                        .write(b + DATA + 16, bytes_of(&[0, 0, READY | VISIBLE]))?;
                }
                break;
            }
        }
        Ok(())
    }
    fn draw(&mut self) -> Result<()> {
        if self.hive.flags & HIDDEN == 0 {
            let m = self.task + MODEL;
            let a = self.p.vec(m + POSITION + 16)?;
            let mut matrix = math::rotation_x(a.x);
            matrix[0][0] = self.hive.scale;
            matrix[1][1] = self.hive.scale;
            matrix[2][2] = self.hive.scale;
            matrix = math::multiply(math::rotation_y(a.y), matrix);
            let mut translation = math::IDENTITY;
            translation[3] = self.p.vec(m + POSITION)?.truncate().extend(1.).to_array();
            matrix = math::multiply(matrix, translation);
            self.p.ram.write(m + 288, bytes_of(&matrix))?;
            self.p
                .host
                .request(self.p.ram, op::ResetJoints, [m, 0, 0, 0])?;
            self.p
                .host
                .request(self.p.ram, op::ModelBounds, [m, self.p.s.bounds, 0, 0])?;
            self.p.submit(m, 0x1002, false)?;
        }
        Ok(())
    }
    fn draw_bee(&mut self, b: u32, flags: u16) -> Result<()> {
        if flags & VISIBLE != 0 {
            self.p.ram.write(b + AT + 12, bytes_of(&1f32))?;
            self.p.draw_mode(b + MODEL, 0x1002)?;
        }
        Ok(())
    }
    fn nearest(&self, pos: Vec4) -> Result<u32> {
        let (players, others) = self.p.host.bodies.roster();
        let mut limit = 1000000.;
        let mut target = 0;
        let ram = &self.p.ram;
        let count = if self.p.host.story_room() {
            players.len()
        } else if self.frame.split != 0 {
            2
        } else {
            1
        };
        for &a in players[..count].iter().chain(others) {
            if a == 0
                || !actors::actor_damage_category(ram.read(a + 132)?)
                || actors::target::character(ram, a)? == 10
                || ram.read::<f32>(a + 72)? < 1.
            {
                continue;
            }
            let d = distance(self.p.vec(a + 32)?, pos);
            if d < limit {
                target = a;
                limit = d;
            }
        }
        Ok(target)
    }
    fn hit(&mut self) -> Result<bool> {
        let source = self.p.ram.read::<u32>(self.task + 144)?;
        if source == 0 || self.p.ram.read::<u8>(self.task + 138)? == 0 {
            return Ok(false);
        }
        match self.p.ram.read::<i16>(source + 132)? {
            13007 => return Ok(false),
            10005 | 10006 | 10008 | 10023 | 10027 | 10055 => {
                self.p
                    .host
                    .request(self.p.ram, op::RetireWorldItem, [source, 0, 0, 0])?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn update(&mut self) -> Result<()> {
        let t = self.task;
        if self.nearby(self.hive.site)?.is_none() {
            self.callback(WAIT)?;
            self.hive.flags = self.contact(t, self.hive.flags, false)? | HIDDEN;
            self.hive.shake = 0.;
            self.hive.alert = 0.;
            for b in bees(t) {
                let flags = self.contact(b, self.p.ram.read(b + DATA + 20)?, false)?;
                self.p.phase(b + DATA + 20, flags)?;
            }
            return Ok(());
        }
        let pal = self.p.s.pal != 0;
        if self.hive.alert > 0. {
            self.hive.alert -= if pal { 1.2 } else { 1. };
            self.hive.active = (self.hive.active + 1) % 5;
        } else {
            self.hive.flags &= !ATTACKED;
        }
        if self.hit()? {
            self.hive.flags |= ATTACKED;
            self.hive.alert = if pal { 300. } else { 360. };
            self.hive.target = self.nearest(self.p.vec(t + AT)?)?;
            self.hive.shake = 8.;
            self.p.ram.write(t + 136, &[2])?;
        } else if self.p.host.story_room()
            && self.hive.flags & ATTACKED != 0
            && self.hive.target != 0
            && self.p.ram.read::<f32>(self.hive.target + 72)? < 1.
        {
            self.hive.target = self.nearest(self.p.vec(t + AT)?)?;
        }
        let h = &mut self.hive;
        let y = if h.shake >= 0. {
            let y = h.angle.sin() * 5. + h.height;
            h.angle = wrap(h.angle + FRAC_PI_2);
            h.shake -= 1.;
            y
        } else {
            self.p.ram.write(t + 136, &[2])?;
            h.height
        };
        self.p.ram.write(t + AT + 4, bytes_of(&y))?;
        h.delay = h.delay.wrapping_sub(1);
        if h.delay < 0 {
            h.scale = if h.scale == 1. { 0.96 } else { 1. };
            h.delay = 4;
        }
        self.draw()?;
        let hive = self.p.vec(t + AT)?;
        for b in bees(t) {
            let mut bee = self.p.ram.read(b + DATA)?;
            self.behavior(b, &mut bee, hive)?;
            self.p.ram.write(b + DATA, bytes_of(&bee))?;
        }
        if self.hive.sound <= 0 {
            if self.hive.flags & ATTACKED != 0 {
                self.emit(3, t + DATA)?;
                self.hive.sound = 90;
            }
        } else {
            self.hive.sound -= 1;
        }
        Ok(())
    }
    fn destination(&self, hive: Vec4) -> Result<Vec4> {
        let a = self.hive.target;
        if a == 0 || self.hive.flags & ATTACKED == 0 {
            return Ok(hive);
        }
        let ram = &self.p.ram;
        if ram.read::<u32>(a + 800)? & 0x8000000 != 0 {
            return self.p.vec(a + AT);
        }
        let height = (ram.read::<f32>(ram.read::<u32>(a + 816)? + 40)? * 0.67).abs();
        if height > ram.read::<f32>(a + 68)?.abs() {
            return self.p.vec(a + AT);
        }
        let mut p = self.p.vec(a + 600)?;
        p.y -= height;
        Ok(p)
    }
    fn behavior(&mut self, b: u32, bee: &mut Bee, hive: Vec4) -> Result<()> {
        let chase = self.p.ram.read::<u32>(b)? == CHASE;
        let attacked = self.hive.flags & ATTACKED != 0;
        let pos = self.p.vec(b + AT)?;
        let target = if chase {
            if bee.phase == 0 {
                bee.flags |= VISIBLE;
                bee.path = 0;
                bee.phase = 1;
            }
            let target = self.destination(hive)?;
            if !attacked {
                let r = self.p.ram.read::<f32>(self.task + 64)?;
                if r * r >= distance(pos, hive) {
                    self.p.ram.write(b, bytes_of(&FLY))?;
                    bee.phase = 0;
                    return Ok(());
                }
            }
            bee.flags = self.contact(b, bee.flags, attacked)?;
            target
        } else {
            if attacked {
                self.p.ram.write(b, bytes_of(&CHASE))?;
                bee.phase = 0;
                return Ok(());
            }
            if bee.phase == 0 {
                bee.flags |= VISIBLE;
                bee.phase = 1;
                return self.draw_bee(b, bee.flags);
            }
            if bee.phase == 1 {
                bee.path = 0;
                bee.flight = self.p.host.rng.below(4) as i16;
                bee.phase = 2;
            }
            hive
        };
        let mut motion = Flight {
            rng: &mut self.p.host.rng,
            bee,
            pos,
            yaw: self.p.ram.read(b + MODEL + ROTATION_Y)?,
            body_yaw: self.p.ram.read(b + 52)?,
            pal: self.p.s.pal != 0,
        };
        if motion.advance(target, chase) && !chase {
            motion.bee.phase = 1;
        }
        let Flight {
            pos, yaw, body_yaw, ..
        } = motion;
        self.p.put(b + AT, pos)?;
        if chase || bee.flight != 2 {
            self.p.put(b + 32, pos)?;
        }
        self.p.ram.write(b + MODEL + ROTATION_Y, bytes_of(&yaw))?;
        self.p.ram.write(b + 52, bytes_of(&body_yaw))?;
        if chase {
            self.p.ram.write(
                b + 137,
                &[if self.hive.active == bee.index { 3 } else { 0 }],
            )?;
        }
        self.draw_bee(b, bee.flags)
    }
}

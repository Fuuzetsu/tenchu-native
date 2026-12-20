//! Stage doors share their records with item and event tasks. A manager
//! can visit both panels in one tick, including the second motion update
//! inside the stage draw callback.
use crate::{
    events::door,
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{
    ReadAt, Result,
    darkness::areas::doors::{Opening, Panel},
};

mod slide;
pub(crate) mod targets;

const FIRST: u32 = 1;
const SECOND: u32 = 2;
const LOCK: u32 = 3;
const ANIMATE: u32 = 4;
const DRAW: u32 = 5;
const SOUND: u32 = 6;
const FLASH: u32 = 7;
const UNLOCK: u32 = 8;
pub(crate) const BASE: u32 = 48;
pub(crate) const STRIDE: u32 = 844;
const MODEL: u32 = 28;
const OTHER: u32 = 436;
const POSITION: u32 = 112;
const LOCK_MODEL: u32 = 52;
const LIMIT: u8 = 48;

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Scene {
    args: [u32; 4],
    stage: u32,
    layout: u32,
    pal: u32,
    end: u32,
    active: u32,
    mission: u32,
    events: u32,
    area: i32,
    player: u32,
    hero: u32,
    lock: u32,
    release: u32,
    drop_prop: u32,
    cloth: u32,
    view: Activity,
}

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Door {
    unused: u8,
    definition: u8,
    open: u8,
    previous: u8,
    kind: u8,
    reserved: u8,
    locked: u8,
    resettable: u8,
    x: f32,
    z: f32,
    block: i32,
    close: i32,
    geometry: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct DistantPanel {
    pub door: u8,
    pub address: u32,
    pub xz: Option<[f32; 2]>,
}

struct Pass<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    s: Scene,
    reply: u32,
    task: u32,
}

fn placed(ram: &mut Memory<'_>, model: u32, p: Panel, def: Opening) -> Result<()> {
    ram.write(model + POSITION, bytes_of(&[p.x, def.y, p.z, 1.]))?;
    ram.write(model + 132, bytes_of(&def.yaw))
}
fn release(ram: &mut Memory<'_>, task: u32, callback: u32) -> Result<u32> {
    ram.write(task + 32, &[0; 2])?;
    ram.write(task, bytes_of(&[callback, 0]))?;
    Ok(0)
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [world, task, geometry, prev]: [u32; 4],
) -> Result<u32> {
    if op == op::DoorManager {
        let manager = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: world,
                alternate: task,
                priority: 7000,
                size: BASE + STRIDE * u32::from(LIMIT) + 4,
                label: *b"Door",
                group: 17,
            },
        )?;
        if manager != 0 {
            let delay = if geometry != 0 { 25f32 } else { 30f32 };
            ram.write(manager + 32, &[0; 3])?;
            ram.write(manager + 36, bytes_of(&[delay; 2]))?;
        }
        return Ok(manager);
    }
    let s = ram.read(world)?;
    let mut pass = Pass {
        host,
        ram,
        s,
        reply: world,
        task,
    };
    match op {
        op::RegisterDoor => pass.insert(geometry, prev),
        op::UpdateDoors | op::DrawDoors => pass.step(op == op::DrawDoors, prev),
        op::DoorLock => pass.lock(),
        op::ReleaseDoors => pass.release(),
        _ => unreachable!(),
    }
}

impl<S: ReadAt> Pass<'_, '_, S> {
    fn lookup(&self, id: u32) -> Result<Opening> {
        self.host
            .files
            .regions
            .doors
            .for_stage(self.s.stage)
            .get(id as usize)
            .copied()
            .ok_or_else(|| "Invalid RFD door placement".into())
    }
    fn call(&mut self, code: u32, args: [u32; 4]) -> Result<u32> {
        self.ram.write(self.reply, bytes_of(&args))?;
        Ok(code)
    }
    fn insert(&mut self, geometry: u32, prev: u32) -> Result<u32> {
        if !matches!(self.s.stage, 0 | 2 | 3 | 16 | 17 | 28 | 29 | 30) {
            return Ok(0);
        }
        let count = self.ram.read::<u8>(self.task + 34)?;
        if count >= LIMIT {
            return Ok(0);
        }
        let addr = self.task + BASE + STRIDE * u32::from(count);
        let p = self.lookup(u32::from(self.ram.read::<u16>(geometry + 4)?))?;
        if prev == 0 {
            let layout = p.layouts & (1 << self.s.layout) != 0;
            let d = Door {
                kind: self.ram.read(geometry + 3)?,
                definition: self.ram.read(geometry + 4)?,
                locked: if layout { p.locked } else { 0 },
                resettable: u8::from(layout),
                geometry,
                ..Door::zeroed()
            };
            self.ram.write(addr, bytes_of(&d))?;
            return self.call(
                FIRST,
                [addr + MODEL, p.first.offset, p.first.file as u32, 0],
            );
        }
        let d: Door = self.ram.read(addr)?;
        if prev == FIRST {
            placed(self.ram, addr + MODEL, p.first, p)?;
            if d.kind < 6 {
                return self.call(
                    SECOND,
                    [addr + OTHER, p.second.offset, p.second.file as u32, 0],
                );
            }
        } else if prev == SECOND {
            placed(self.ram, addr + OTHER, p.second, p)?;
        }
        if d.locked != 0 {
            let lock = if prev == LOCK {
                self.s.args[0] - LOCK_MODEL
            } else {
                let lock = self.host.tasks.schedule(
                    self.ram,
                    &mut self.host.pool,
                    Spec {
                        callback: self.s.lock,
                        alternate: self.s.lock,
                        priority: 7000,
                        size: 460,
                        label: *b"Kloc",
                        group: 17,
                    },
                )?;
                if lock == 0 {
                    return Err("RFD lock task allocation failed".into());
                }
                self.ram.write(lock + 48, bytes_of(&addr))?;
                lock
            };
            if matches!(self.s.stage, 2 | 3) {
                let index = if self.s.stage == 2 {
                    0
                } else {
                    1 + self.s.layout
                };
                let data = self.host.files.regions.doors.locks[index as usize];
                let model = lock + LOCK_MODEL;
                if prev != LOCK {
                    return self.call(LOCK, [model, data.offset, data.file as u32, 0]);
                }
                let [x, y, z, yaw] = data.at;
                self.ram.write(model + POSITION, bytes_of(&[x, y, z, 1.]))?;
                self.ram.write(model + 132, bytes_of(&yaw))?;
            }
            let delay = if self.s.pal != 0 { 75u16 } else { 90 };
            self.ram.write(lock + 32, bytes_of(&[0, delay, 0, 0]))?;
        }
        self.ram.write(self.task + 34, &[count + 1])?;
        Ok(0)
    }

    fn release(&mut self) -> Result<u32> {
        if self.ram.read::<u16>(self.task + 32)? != 0 {
            Tasks::destroy(self.ram, self.task)?;
        } else {
            let count = self.ram.read::<u8>(self.task + 34)?;
            for i in 0..count {
                self.ram.write(self.task + 35, &[i])?;
                let door = self.task + BASE + STRIDE * u32::from(i);
                let panels = if self.ram.read::<u8>(door + 4)? < 6 {
                    2
                } else {
                    1
                };
                for offset in [MODEL, OTHER].into_iter().take(panels) {
                    self.host.request(
                        self.ram,
                        op::DropAppearance,
                        [door + offset, self.s.cloth, 0, 0],
                    )?;
                }
            }
            self.ram.write(self.task + 35, &[count])?;
            self.ram.write(self.task + 32, bytes_of(&1u16))?;
        }
        Ok(0)
    }

    fn lock(&mut self) -> Result<u32> {
        let t = self.task;
        if self.s.end != 0 {
            return release(self.ram, t, self.s.drop_prop);
        }
        let door = self.ram.read::<u32>(t + 48)?;
        if self.ram.read::<u8>(door + 6)? == 0 {
            if self.ram.read::<f32>(t + 36)? == 0. {
                self.ram.write(t + 36, bytes_of(&1f32))?;
                return self.call(UNLOCK, [3129, 0, 0, 0]);
            }
            return Ok(0);
        }
        let [mut phase, mut delay] = self.ram.read::<[u16; 2]>(t + 32)?;
        let model = t + LOCK_MODEL;
        match phase {
            0 if delay == 0 => phase = 1,
            0 => delay -= 1,
            1 | 2 => {
                let mut scale = self.ram.read::<f32>(model + 160)?;
                if phase == 1 {
                    scale += 20.;
                    if scale >= 200. {
                        scale = 200.;
                        phase = 2;
                    }
                } else {
                    scale -= 20.;
                    if scale <= 128. {
                        scale = 128.;
                        delay = if self.s.pal != 0 { 75 } else { 90 };
                        phase = 0;
                    }
                }
                self.ram.write(model + 160, bytes_of(&[scale; 3]))?;
            }
            _ => {}
        }
        self.ram.write(t + 32, bytes_of(&[phase, delay]))?;
        self.call(FLASH, [model, 0, 0, 0])
    }
}

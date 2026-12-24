//! Castle revolving walls. The blend and the camera each acknowledge a
//! separate phase. The wall makes exactly sixty turns at either tick rate.
use crate::{
    actors::position,
    host::{Memory, op},
    math::wrap,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    Result,
    darkness::areas::{Regions, RevolvingWall},
};

const DRAW: u32 = 1;
const START_CAMERA: u32 = 2;
const FIRST_SOUND: u32 = 3;
const LAST_SOUND: u32 = 4;
const TRAP: u32 = 5;
const END_CAMERA: u32 = 6;
const MODEL: u32 = 52;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    player: u32,
    effects: u32,
    projection: u32,
    release: u32,
    end: u32,
    active: i32,
    room: i32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Motion {
    phase: u16,
    frames: u8,
    rider: u8,
    slot: u16,
    reserved: u16,
    turn: f32,
}

// Use the motion's padding byte to keep the rider with the wall through
// the camera and animation callbacks, including a mid-turn restore.
pub(crate) const RIDER: u32 = 40 + std::mem::offset_of!(Motion, rider) as u32;
pub(crate) const SLOT: u32 = 40 + std::mem::offset_of!(Motion, slot) as u32;

pub(crate) fn trap_area(room: i32) -> bool {
    matches!(room, 68 | 69 | 77)
}

fn slot(walls: &[RevolvingWall], index: usize) -> Result<&RevolvingWall> {
    walls
        .get(index)
        .ok_or_else(|| "Invalid RFD revolving wall".into())
}

fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    walls: &[RevolvingWall],
    [index, callback, alternate, output]: [u32; 4],
) -> Result<u32> {
    let index = index.wrapping_sub(16);
    let data = slot(walls, index as usize)?;
    let task = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate,
            group: 17,
            priority: 7000,
            size: MODEL + 408,
            label: *b"DOND",
        },
    )?;
    ram.write(task + 32, &[0; 4])?;
    ram.write(task + 40, &[0; 8])?;
    ram.write(task + 44, bytes_of(&(index as u16)))?;
    ram.write(output, bytes_of(&[data.offset, data.file]))?;
    ram.write(output + 8, bytes_of(&data.position))?;
    Ok(task)
}

impl Motion {
    fn step(
        &mut self,
        ram: &mut Memory<'_>,
        scene: &Scene,
        data: &RevolvingWall,
        task: u32,
        resume: u32,
        camera: u32,
    ) -> Result<u32> {
        let flags = ram.read::<u32>(scene.effects)?;
        let rotate = |ram: &mut Memory<'_>, angle: f32| {
            if scene.player == 0 {
                return Ok(());
            }
            position::rotate(ram, scene.player, scene.projection, data.position, angle)
        };
        match resume {
            START_CAMERA => {
                rotate(ram, 0.)?;
                self.turn = 0.05235988;
                self.frames = 30;
                self.phase = 3;
                return Ok(DRAW);
            }
            FIRST_SOUND => self.phase = 4,
            LAST_SOUND => {
                self.phase = 5;
                return Ok(if trap_area(scene.room) { TRAP } else { DRAW });
            }
            TRAP => return Ok(DRAW),
            END_CAMERA => {
                ram.write(scene.effects, bytes_of(&(flags & 0x1f9ec00)))?;
                self.phase = 0;
                self.rider = 0;
                return Ok(DRAW);
            }
            _ => {}
        }
        if self.phase == 0 && flags & (1 << self.slot) != 0 {
            self.phase = 1;
        }
        if self.phase == 1 {
            // A defeated rider cannot finish the cover animation. Once the
            // camera starts, let the wall finish turning even without a rider.
            if self.rider != 0 && scene.player == 0 {
                ram.write(
                    scene.effects,
                    bytes_of(&(flags & !(0x80000000 | (1 << self.slot)))),
                )?;
                self.phase = 0;
                self.rider = 0;
            } else if flags & 0x80000000 != 0 {
                self.phase = 2;
            }
        }
        match self.phase {
            2 => {
                ram.write(task + 36, &[0])?;
                ram.write(camera, bytes_of(&data.camera))?;
                return Ok(START_CAMERA);
            }
            3 => {
                if self.frames == 0 {
                    return Ok(FIRST_SOUND);
                }
                rotate(ram, 0.)?;
                self.frames -= 1;
            }
            4 => {
                rotate(ram, self.turn)?;
                let yaw = task + MODEL + 132;
                ram.write(yaw, bytes_of(&wrap(ram.read::<f32>(yaw)? + self.turn)))?;
                self.frames = self.frames.wrapping_add(1);
                if self.frames >= 60 {
                    return Ok(LAST_SOUND);
                }
            }
            5 => {
                if ram.read::<u8>(task + 36)? != 0 {
                    return Ok(END_CAMERA);
                }
                rotate(ram, 0.)?;
            }
            _ => {}
        }
        Ok(DRAW)
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    regions: &Regions,
    pool: &mut Pool,
    tasks: &mut Tasks,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, c, d] = args;
    let walls = &regions.revolving;
    match op {
        op::RevolvingZone => {
            let index = b.wrapping_sub(60);
            if let Some(wall) = walls.get(index as usize)
                && wall.zone.contains(ram.read(a)?)
            {
                let flags = ram.read::<u32>(c)?;
                ram.write(c, bytes_of(&(flags | (1 << index))))?;
                return Ok(1);
            }
        }
        op::TrapArea => return Ok(u32::from(trap_area(a as i32))),
        op::CreateRevolving => return create(ram, pool, tasks, walls, args),
        op::ReleaseRevolving => match ram.read::<u16>(a + 32)? {
            0 => {
                ram.write(a + 32, bytes_of(&1u16))?;
                return Ok(1);
            }
            1 => Tasks::destroy(ram, a)?,
            _ => {}
        },
        op::StepRevolving => {
            let scene: Scene = ram.read(b)?;
            if scene.end != 0 {
                ram.write(a + 32, &[0; 2])?;
                ram.write(a, bytes_of(&[scene.release, 0]))?;
            } else if scene.active != 0 {
                let mut motion: Motion = ram.read(a + 40)?;
                let wall = slot(walls, usize::from(motion.slot))?;
                let next = motion.step(ram, &scene, wall, a, c, d)?;
                ram.write(a + 40, bytes_of(&motion))?;
                return Ok(next);
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}

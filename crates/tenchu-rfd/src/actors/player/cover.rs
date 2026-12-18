//! Wall entry and the automatic turn into narrow passages.
mod action;
mod contact;
use crate::{
    host::{Memory, op},
    math::wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI};
use tenchu_assets::Result;

const YAW: u32 = 292;
const STAGE: u32 = 600;
const ROUTE: u32 = 696;
const WALL: u32 = 1744;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct Wall {
    passage: i16,
    time: i16,
    phase: i16,
    direction: i16,
    heading: f32,
    turn: f32,
    entry: f32,
    reserved: f32,
    animation: u32,
    edge_delay: i8,
    unknown: i8,
    state: i16,
    target: f32,
    jump_speed: f32,
    jump_direction: f32,
    padding: [u32; 2],
    ahead: i16,
    missing: i16,
    delay: i16,
    last: i16,
}

impl Wall {
    fn choose(&mut self, yaw: f32) {
        let angle = wrap(yaw + PI - self.heading);
        (self.animation, self.direction, self.turn) = if angle > -2.6179938 && angle <= -FRAC_PI_6 {
            (148, 2, FRAC_PI_2)
        } else if (FRAC_PI_6..2.6179938).contains(&angle) {
            (147, 1, -FRAC_PI_2)
        } else {
            (146, 0, PI)
        }
    }

    fn align(&mut self, yaw: f32, passage: i16, pal: bool) -> u32 {
        match self.phase {
            0 => {
                self.time = 0;
                self.phase = 1;
            }
            1 | 2 => {}
            3 => return 2,
            _ => return 0,
        }
        self.passage = passage;
        let heading = match passage {
            2 | 9 => -FRAC_PI_2,
            3 => FRAC_PI_2,
            4 | 8 => PI,
            5 => 0.,
            _ => {
                if self.phase == 2 {
                    self.phase = 0;
                }
                return 0;
            }
        };
        if self.phase == 1 {
            self.phase = 2;
            return 1;
        }
        self.heading = heading;
        // Facing away pauses the timer. Only leaving the box restarts it.
        if wrap(yaw - heading).abs() < FRAC_PI_4 {
            self.time = self.time.wrapping_add(1);
            if self.time > if pal { 2 } else { 3 } {
                self.phase = 3;
                return 2;
            }
        }
        1
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct World {
    center: [f32; 4],
    passage: i32,
    stage: i32,
    pal: u32,
    alert: i32,
    index: u32,
    spacing: f32,
}

pub(in crate::actors) fn follow(
    ram: &mut Memory<'_>,
    stage: &mut crate::collision::Stage,
    terrain: &crate::terrain::Terrain,
    actor: u32,
    spacing: f32,
) -> Result<u32> {
    let world = World {
        spacing,
        ..World::zeroed()
    };
    contact::movement(ram, stage, terrain, actor, &world, false, false)
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    stage: &mut crate::collision::Stage,
    terrain: &crate::terrain::Terrain,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [actor, address, _, _] = args;
    match op {
        op::AlignCover => align(ram, actor, &ram.read(address)?),
        op::EnterCover => contact::movement(
            ram,
            stage,
            terrain,
            actor,
            &ram.read(address)?,
            true,
            args[2] != 0,
        ),
        _ => unreachable!(),
    }
}

fn align(ram: &mut Memory<'_>, actor: u32, world: &World) -> Result<u32> {
    let mut wall: Wall = ram.read(actor + WALL)?;
    let yaw = ram.read(actor + YAW)?;
    if !matches!(world.stage, 0..=4 | 6 | 16 | 17 | 28 | 29) {
        return Ok(0);
    }
    let old = wall.phase;
    let result = wall.align(yaw, world.passage as i16, world.pal != 0);
    if old == 2 && result == 2 {
        let axis = if wall.heading.abs() == FRAC_PI_2 {
            2
        } else {
            0
        };
        let mut offset = [0f32; 4];
        let delta = 4 * axis as u32;
        offset[axis] = world.center[axis] - ram.read::<f32>(actor + STAGE + delta)?;
        ram.write(actor + YAW, bytes_of(&wall.heading))?;
        ram.write(actor + ROUTE, bytes_of(&offset))?;
    }
    ram.write(actor + WALL, bytes_of(&wall))?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_keeps_partial_time_until_leaving_the_passage() {
        for (pal, frames) in [(true, 3), (false, 4)] {
            let mut wall = Wall::default();
            assert_eq!(wall.align(0., 5, pal), 1);
            assert_eq!(wall.align(0., 5, pal), 1);
            assert_eq!(wall.align(FRAC_PI_4, 5, pal), 1);
            assert_eq!(wall.align(-FRAC_PI_4, 5, pal), 1);
            assert_eq!(wall.time, 1);
            assert_eq!(wall.align(0., 1, pal), 0);
            for _ in 0..frames {
                assert_eq!(wall.align(0., 5, pal), 1);
            }
            assert_eq!(wall.align(0., 5, pal), 2);
            assert_eq!(wall.align(PI, 0, pal), 2);
        }
    }
}

//! A hook that has reached the target keeps its last airborne pose.
//! The owner can start pulling only after the vertical ripple dies out.
use super::*;
use crate::{actors::flags, host::op, model::submit};

const ACTION: u32 = 172;
const OWNER_ACTION: u32 = 180;
const LOOSE: u32 = 1;
const CURVED: u32 = 2;
const TIGHT: u32 = 3;
const MODEL_ONLY: u32 = 4;
const FLASH: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Tasks {
    fly: u32,
    settle: u32,
    hold: u32,
    wait: u32,
    redraw: u32,
    empty: u32,
    loose: u32,
    curved: u32,
    tight: u32,
}

fn schedule(ram: &mut Memory<'_>, item: u32, action: u32) -> Result<()> {
    ram.write(item + ACTION, bytes_of(&action))?;
    ram.write(item + 164, &[0; 2])
}

fn fire(ram: &mut Memory<'_>, item: u32, tasks: &Tasks, shot: u32) -> Result<u32> {
    let [start, target, speed, skip] = ram.read::<[u32; 4]>(shot)?;
    let speed = f32::from_bits(speed);
    submit::attach(ram, item + MODEL, 0, 0, 0)?;
    let start: [f32; 4] = ram.read(start)?;
    let target: [f32; 4] = ram.read(target)?;
    ram.write(item + LAUNCH, bytes_of(&start))?;
    ram.write(item + POSITION, bytes_of(&start))?;
    ram.write(item + TARGET, bytes_of(&target))?;
    let diff = Vec3::from_slice(&target) - Vec3::from_slice(&start);
    let step = normalize(diff) * speed;
    let owner = ram.read::<u32>(item + OWNER)?;
    let rotation = ram.read::<[f32; 4]>(owner + 288)?;
    ram.write(item + ROTATION, bytes_of(&rotation))?;
    ram.write(item + STEP, bytes_of(&step.extend(start[3]).to_array()))?;
    let mut cable: Cable = ram.read(item + CABLE)?;
    cable.speed = speed;
    cable.duration = if step.y != 0. {
        diff.y / step.y
    } else if step.x != 0. {
        diff.x / step.x
    } else {
        diff.z
    };
    cable.points = 0;
    cable.side = 0.;
    cable.side_decay = 0.05;
    cable.side_step = cable.duration / 2. * cable.side_decay;
    cable.sag = 0.;
    cable.vertical_decay = 0.2;
    cable.vertical_step = cable.duration / 2. * cable.vertical_decay;
    ram.write(item + MODE, &[2])?;
    let alternate = if skip == 0 {
        schedule(ram, item, tasks.fly)?;
        cable.draw = tasks.curved;
        tasks.redraw
    } else {
        schedule(ram, item, tasks.wait)?;
        flags(ram, item + FLAGS, 0, TRIGGERED)?;
        tasks.empty
    };
    ram.write(item + 4, bytes_of(&alternate))?;
    ram.write(item + CABLE, bytes_of(&cable))?;
    Ok(u32::from(skip == 0))
}

impl Cable {
    fn advance(&mut self, ram: &mut Memory<'_>, item: u32, mode: i8, tasks: &Tasks) -> Result<u32> {
        let step: [f32; 4] = ram.read(item + STEP)?;
        let delta = Vec3::from_slice(&step);
        let mut p = Vec3::from_array(ram.read(item + POSITION)?) + delta;
        ram.write(item + POSITION, bytes_of(&p.extend(step[3]).to_array()))?;
        let height = ram.read::<f32>(item + TARGET + 4)?;
        if height > ram.read::<f32>(item + LAUNCH + 4)? {
            flags(ram, item + FLAGS, 0, BOUNCE)?;
            retire(ram, item)?;
            return Ok(0);
        }
        if height >= p.y {
            schedule(ram, item, tasks.settle)?;
            self.draw = if mode == 0 { tasks.loose } else { tasks.curved };
            return Ok(strip(mode) | FLASH);
        }
        self.points = self.points.wrapping_add(1);
        if (1..=3).contains(&mode) {
            self.side_step -= self.side_decay;
            self.side -= self.side_step;
            self.vertical_step -= self.vertical_decay;
            self.sag -= self.vertical_step;
            let yaw = ram.read(item + ROTATION + 4)?;
            cable::bend(&mut p, yaw, self.side, self.sag);
        }
        ram.write(item + HEAD, bytes_of(&p.extend(1.).to_array()))?;
        // The last scale in moveGrapple rereads the straight displacement.
        let length = (delta.x * delta.x + delta.z * delta.z).sqrt();
        let pitch = (-delta.y).atan2(length);
        let yaw = delta.x.atan2(delta.z);
        ram.write(item + ROTATION, bytes_of(&[pitch, yaw, 0., 0.]))?;
        Ok(strip(mode))
    }

    fn settle(&mut self, ram: &mut Memory<'_>, item: u32, mode: i8, tasks: &Tasks) -> Result<u32> {
        if self.vertical_decay <= 0. {
            flags(ram, item + FLAGS, 0, TRIGGERED)?;
            schedule(ram, item, tasks.hold)?;
            self.draw = tasks.tight;
        }
        match mode {
            0 => {
                self.side_decay -= 1.2;
                self.vertical_decay -= 0.6;
            }
            1..=3 => {
                if mode == 1 {
                    self.side_ripple = 0.24;
                    self.vertical_ripple = 0.1;
                }
                self.side_decay -= 0.01;
                self.vertical_decay -= if mode == 3 { 0.2 } else { 0.03 };
            }
            _ => {}
        }
        Ok(strip(mode))
    }
}

fn strip(mode: i8) -> u32 {
    match mode {
        0 => LOOSE,
        1..=3 => CURVED,
        _ => MODEL_ONLY,
    }
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    op: u32,
    [item, tasks, shot, _]: [u32; 4],
) -> Result<u32> {
    if op == op::GrappleStatus {
        let mask = ram.read::<u32>(item + FLAGS)?;
        return Ok(if mask & (RETIRE | BOUNCE) != 0 {
            1
        } else if mask & TRIGGERED != 0 {
            2
        } else {
            0
        });
    }
    let tasks = ram.read(tasks)?;
    if op == op::FireGrapple {
        return fire(ram, item, &tasks, shot);
    }
    let owner = ram.read::<u32>(item + OWNER)?;
    if u32::from(ram.read::<u16>(item + OWNER_ACTION)?) != ram.read::<u32>(owner + 808)? {
        retire(ram, item)?;
        ram.write(owner + 288, &[0; 4])?;
        return Ok(0);
    }
    match op {
        op::WaitGrapple => return Ok(0),
        op::HoldGrapple => {
            if ram.read::<u32>(owner + 800)? & 48 == 0 {
                retire(ram, item)?;
                return Ok(0);
            }
            return Ok(TIGHT);
        }
        _ => {}
    }
    let mut cable: Cable = ram.read(item + CABLE)?;
    let mode = ram.read(item + MODE)?;
    let result = match op {
        op::MoveGrapple => cable.advance(ram, item, mode, &tasks)?,
        op::SettleGrapple => cable.settle(ram, item, mode, &tasks)?,
        _ => unreachable!(),
    };
    ram.write(item + CABLE, bytes_of(&cable))?;
    Ok(result)
}

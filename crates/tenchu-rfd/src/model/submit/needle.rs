//! Tesshu's stealth needle follows a joint during both normal and
//! alternate passes. It stops drawing as soon as the owner changes action.
use super::{Memory, Result, Submission, World, attach, transformed_bounds};
use crate::{
    model::motion::{Rig, step},
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};

const LOAD: u32 = 1;
const RELEASE: u32 = 2;
const MODEL: u32 = 32;
const OWNER: u32 = MODEL + 408;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Needle {
    actor: u32,
    action: u32,
    joint: u16,
    phase: i16,
    reserved: u32,
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    [actor, joint, callback, _]: [u32; 4],
) -> Result<u32> {
    let task = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            priority: 20000,
            group: 2,
            alternate: 0,
            size: OWNER + size_of::<Needle>() as u32,
            label: *b"Hari",
        },
    )?;
    let needle = Needle {
        actor,
        action: ram.read(actor + 808)?,
        joint: joint as u16,
        ..Needle::zeroed()
    };
    ram.write(task + OWNER, bytes_of(&needle))?;
    Ok(task)
}

impl Needle {
    fn setup(&self, ram: &mut Memory<'_>, task: u32) -> Result<()> {
        let model = task + MODEL;
        let callback = ram.read::<u32>(task)?;
        ram.write(task + 4, bytes_of(&callback))?;
        ram.write(model + 358, bytes_of(&30u16))?;
        ram.write(model + 128, &[0; 16])?;
        ram.write(model + 112, bytes_of(&[0f32, 3., -10., 1.]))?;
        attach(ram, model, self.actor + 160, self.joint, 0)?;
        ram.write(model + 380, &[128; 2])?;
        let flags = ram.read::<u32>(model + 80)? | crate::model::NO_MOTION;
        ram.write(model + 80, bytes_of(&flags))
    }
}

impl Submission {
    pub(crate) fn needle(
        &self,
        ram: &mut Memory<'_>,
        priorities: &[u16],
        rig: &Rig,
        [task, addr, resume, _]: [u32; 4],
    ) -> Result<u32> {
        let world: World = ram.read(addr)?;
        let model = task + MODEL;
        let mut n: Needle = ram.read(task + OWNER)?;
        if n.phase == 0 && resume == 0 {
            return Ok(LOAD);
        }
        if n.phase == 0 || n.phase == 1 {
            n.setup(ram, task)?;
            step::place(ram, model, rig, world.display, world.resources)?;
            transformed_bounds(ram, model, world.bounds)?;
            n.phase = 2;
        }
        match n.phase {
            2 if world.end != 0 || ram.read::<u32>(n.actor + 808)? != n.action => {
                ram.write(task + 4, &[0; 4])?;
                n.phase = 100;
            }
            2 => {
                step::place(ram, model, rig, world.display, world.resources)?;
                transformed_bounds(ram, model, world.bounds)?;
                self.draw(ram, priorities, &world, model, 0x1002, false)?;
            }
            100 if resume == 0 => return Ok(RELEASE),
            100 => n.phase = 101,
            101 => Tasks::destroy(ram, task)?,
            _ => {}
        }
        ram.write(task + OWNER, bytes_of(&n))?;
        Ok(0)
    }
}

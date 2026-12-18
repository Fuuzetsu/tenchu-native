//! The skill demonstration and multi-actor cutaways borrow their models
//! from active characters but have independent animation and task clocks.
use super::flags;
use crate::{
    bodies::Contacts,
    host::Memory,
    model::motion::{self, Rig},
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const POSITION: u32 = 32;
const MODEL: u32 = 160;
const STAGE_POSITION: u32 = 600;
const REQUESTS: u32 = 760;
const PHASE: u32 = 762;
const REPEATS: u32 = 764;
const RELEASE: u32 = 766;
const ACTION: u32 = 780;
const FLAGS: u32 = 796;
const KIND: u32 = 816;
const PLAYER: u32 = 915;
const READY: u32 = 1;
const ACTIVE: u32 = 2;
const ENDED: u32 = 8;

pub(super) fn copy_character(ram: &mut Memory<'_>, actor: u32, player: u32) -> Result<u32> {
    let kind: u32 = ram.read(player + KIND)?;
    let index: u8 = ram.read(player + PLAYER)?;
    let clips: u32 = ram.read(kind + 28)?;
    let blends: u32 = ram.read(kind + 16)?;
    ram.write(actor + KIND, bytes_of(&kind))?;
    ram.write(actor + 1172, bytes_of(&[clips, blends]))?;
    ram.write(actor + PLAYER, &[index])?;
    Ok(kind)
}

pub(crate) fn performer(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    player: u32,
    size: u32,
    callback: u32,
) -> Result<u32> {
    if player == 0 {
        return Ok(0);
    }
    let mut origin = ram.read::<[f32; 4]>(player + STAGE_POSITION)?;
    origin[1] -= 100000.;
    let actor = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate: 0,
            priority: 150,
            size,
            group: 2,
            label: *b"SSPL",
        },
    )?;
    let kind = copy_character(ram, actor, player)?;
    ram.write(actor + POSITION, bytes_of(&origin))?;
    let [radius, height] = ram.read::<[f32; 2]>(kind + 36)?;
    let category = ram.read(kind + 2)?;
    Contacts::init_body(ram, actor, radius, height, category)?;
    Ok(actor)
}

pub(crate) fn load(ram: &mut Memory<'_>, [actor, update, action, resume]: [u32; 4]) -> Result<u32> {
    let mut phase: i16 = ram.read(actor + PHASE)?;
    if phase == 0 {
        if resume == 0 {
            return Ok(1);
        }
        phase = 1;
        ram.write(actor + PHASE, bytes_of(&phase))?;
    }
    if phase == 1 {
        if resume != 2 {
            return Ok(2);
        }
        let position = ram.read::<[f32; 4]>(actor + POSITION)?;
        ram.write(actor + MODEL + 112, bytes_of(&position))?;
        ram.write(actor + STAGE_POSITION, bytes_of(&position))?;
        ram.write(actor + MODEL + 128, &[0; 16])?;
        ram.write(actor + MODEL + 380, &[0; 2])?;
        if action == 0 {
            ram.write(actor + 48, &[0; 16])?;
        } else {
            ram.write(actor + ACTION, bytes_of(&action))?;
        }
        phase = 2;
    }
    if phase == 2 {
        flags(ram, actor + FLAGS, 0, READY)?;
        phase = 3;
    }
    if phase == 3 && ram.read::<u32>(actor + FLAGS)? & ACTIVE != 0 {
        ram.write(actor, bytes_of(&update))?;
        phase = 0;
    }
    ram.write(actor + PHASE, bytes_of(&phase))?;
    Ok(0)
}

fn next_animation(ram: &mut Memory<'_>, actor: u32, draw: u32) -> Result<Option<u32>> {
    let phase: i16 = ram.read(actor + PHASE)?;
    let ended = ram.read::<u32>(actor + FLAGS)? & ENDED != 0;
    let clip = match phase {
        0 => {
            ram.write(actor + 4, bytes_of(&draw))?;
            173
        }
        1 if ended => 174,
        2 => {
            let mut repeats: i16 = ram.read(actor + REPEATS)?;
            if ended {
                flags(ram, actor + FLAGS, ENDED, 0)?;
                repeats = repeats.wrapping_add(1);
                ram.write(actor + REPEATS, bytes_of(&repeats))?;
            }
            if repeats <= 3 {
                return Ok(None);
            }
            175
        }
        3 if ended => 176,
        4 if ended => {
            ram.write(actor + REQUESTS, bytes_of(&1u16))?;
            ram.write(actor + PHASE, bytes_of(&5i16))?;
            return Ok(None);
        }
        _ => return Ok(None),
    };
    Ok(Some(clip))
}

pub(crate) fn perform(
    ram: &mut Memory<'_>,
    rig: &Rig,
    [actor, draw, resources, files]: [u32; 4],
) -> Result<()> {
    if let Some(clip) = next_animation(ram, actor, draw)? {
        motion::play_action(ram, rig, [resources, files], actor, clip, 0)?;
        let phase = ram.read::<i16>(actor + PHASE)?;
        ram.write(actor + PHASE, bytes_of(&(phase + 1)))?;
        if clip == 174 {
            ram.write(actor + REPEATS, &[0; 2])?;
        }
    }
    Ok(())
}

pub(crate) fn remove(ram: &mut Memory<'_>, actor: u32, release: u32) -> Result<()> {
    ram.write(actor, bytes_of(&[release, 0]))?;
    flags(ram, actor + MODEL + 212, 0, 0x400)?;
    ram.write(actor + RELEASE, &[0; 2])
}

pub(crate) fn release(ram: &mut Memory<'_>, [actor, joint, resume, _]: [u32; 4]) -> Result<u32> {
    let phase: i16 = ram.read(actor + RELEASE)?;
    let attached = joint != 0;
    if phase == 0 && attached && resume == 0 {
        return Ok(1);
    }
    if phase == 1 && resume == 0 {
        return Ok(2);
    }
    if phase == 0 || (phase == 1 && attached) {
        ram.write(actor + RELEASE, bytes_of(&(phase + 1)))?;
    } else if phase == 1 || (phase == 2 && attached) {
        Tasks::destroy(ram, actor)?;
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_frame_is_counted_only_when_the_end_flag_is_raised_again() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        ram.write(actor + PHASE, bytes_of(&2i16))?;
        for _ in 0..3 {
            flags(&mut ram, actor + FLAGS, 0, ENDED)?;
            assert_eq!(next_animation(&mut ram, actor, 0)?, None);
            assert_eq!(next_animation(&mut ram, actor, 0)?, None);
        }
        flags(&mut ram, actor + FLAGS, 0, ENDED | ACTIVE)?;
        assert_eq!(next_animation(&mut ram, actor, 0)?, Some(175));
        assert_eq!(ram.read::<u32>(actor + FLAGS)?, ACTIVE);
        Ok(())
    }

    #[test]
    fn loading_a_joint_actor_clears_both_rotations_and_keeps_its_assigned_action() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        ram.write(actor + ACTION, bytes_of(&123u32))?;
        ram.write(actor + FLAGS, bytes_of(&ACTIVE))?;
        ram.write(actor + 48, bytes_of(&[0., 1.5f32, 0., 1.]))?;
        ram.write(actor + MODEL + 128, bytes_of(&[1f32; 4]))?;
        assert_eq!(load(&mut ram, [actor, 99, 0, 0])?, 1);
        assert_eq!(load(&mut ram, [actor, 99, 0, 1])?, 2);
        assert_eq!(load(&mut ram, [actor, 99, 0, 2])?, 0);
        assert_eq!(ram.read::<u32>(actor + ACTION)?, 123);
        assert_eq!(ram.read::<[f32; 4]>(actor + 48)?, [0.; 4]);
        assert_eq!(ram.read::<[f32; 4]>(actor + MODEL + 128)?, [0.; 4]);
        assert_eq!(ram.read::<u32>(actor)?, 99);
        assert_eq!(ram.read::<u32>(actor + FLAGS)?, ACTIVE | READY);
        Ok(())
    }
}

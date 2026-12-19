//! Exit hooks run on interruption, detachment and scripted defeat.
//! The alternate character slots can carry two capture trails.
use crate::{
    actors::player,
    effects::spirit,
    host::{Host, Memory},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const EFFECT: u32 = 1388;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    auras: [u32; 2],
    charges: [u32; 2],
    breath: u32,
    locks: u32,
    music: i32,
}

pub(crate) fn stop_ring(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let ring = ram.read::<u32>(actor + EFFECT)?;
    if ring != 0 {
        ram.write(ring + 54, bytes_of(&1i16))?;
        ram.write(actor + EFFECT, bytes_of(&0u32))?;
    }
    Ok(())
}

pub(crate) fn stop_poison(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let cloud = ram.read::<u32>(actor + EFFECT)?;
    if cloud != 0 {
        ram.write(cloud + 3112, bytes_of(&60i16))?;
        ram.write(actor + EFFECT, bytes_of(&0u32))?;
    }
    Ok(())
}

impl<S> Host<S> {
    pub(super) fn exit_action(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        character: u32,
        scene: u32,
    ) -> Result<u32> {
        let scene: Scene = ram.read(scene)?;
        match character {
            25..=27 => {
                for aura in scene.auras {
                    if aura != 0 && ram.read::<u32>(aura + 32)? == actor + 160 {
                        ram.write(aura + 548, bytes_of(&[0i16; 2]))?;
                        break;
                    }
                }
            }
            29 => stop_ring(ram, actor)?,
            33 | 34 => {
                let locks = ram.read::<u32>(scene.locks)?;
                if locks & 16 != 0 {
                    ram.write(scene.locks, bytes_of(&(locks & !16)))?;
                    self.audio.limit_music(0x3fff, scene.music as i8);
                }
            }
            36 => {
                let slot = match ram.read::<u8>(actor + 915)? {
                    2 => 0,
                    x => x,
                };
                if let Some(&charge) = scene.charges.get(slot as usize)
                    && charge != 0
                {
                    ram.write(charge + 48, bytes_of(&2i16))?;
                }
                return Ok(1);
            }
            43 => stop_poison(ram, actor)?,
            61 | 72 => player::cancel_breath(ram, actor, scene.breath)?,
            63 => {
                let trail = ram.read::<u32>(actor + EFFECT)?;
                if trail != 0 {
                    spirit::retract(ram, trail)?;
                    ram.write(actor + EFFECT, bytes_of(&0u32))?;
                    return Ok(1);
                }
            }
            104..=107 => player::set_capture_trail(ram, actor, false, character & 1 == 0)?,
            _ => {}
        }
        Ok(0)
    }
}

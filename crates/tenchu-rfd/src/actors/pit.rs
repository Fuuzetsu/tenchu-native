//! Detachment starts the distance test. Landing or dying elsewhere does
//! not start the stage's fall timer.
use super::{actions, flags, health, strikes};
use crate::{
    enemy,
    host::{Host, Memory},
    trapdoors::{FORCE_ACTION, LOCK},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const RESPONSE: u32 = 933;
const LAYER: u32 = 1348;
const CAMERA: u32 = 768;
const START: u32 = 872;
const CENTER: u32 = 600;
const DETACH: u32 = 8;
const VOICE: u32 = 2;
const AURA: u32 = 3;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Area {
    layer: u32,
    fall: u32,
    castle: u32,
    room: u32,
    zones: u32,
    effects: u32,
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn check_response(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        address: u32,
    ) -> Result<u32> {
        if ram.read::<u32>(actor + 808)? == 80 || ram.read::<u8>(actor + RESPONSE)? == 1 {
            return Ok(1);
        }
        let area: Area = ram.read(address)?;
        let p = ram.read::<[f32; 3]>(actor + CENTER)?;
        let layer = enemy::layer(area.layer, p, ram.read(actor + LAYER)?, |slot| {
            self.terrain.area(p, slot)
        });
        ram.write(actor + LAYER, bytes_of(&layer))?;
        // Stage 7 is the only stage with a non-null actor response.
        let result = if area.castle != 0 {
            self.trap_response(ram, [actor, area.room, area.zones, area.effects])?
        } else {
            0
        };
        let lock = result & LOCK;
        if result & FORCE_ACTION != 0 {
            ram.write(actor + RESPONSE, &[2])?;
            actions::set(ram, actor, 80)?;
            return Ok(lock | 1);
        }
        if self
            .terrain
            .in_fall_zone(&self.files.regions, area.fall, p, layer)
        {
            ram.write(actor + RESPONSE, &[1])?;
            ram.write(actor + CAMERA, bytes_of(&43u32))?;
            ram.write(actor + START, bytes_of(&p[1]))?;
            return Ok(lock | DETACH | 1);
        }
        ram.write(actor + RESPONSE, &[0])?;
        Ok(lock)
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    before: u32,
    after: u32,
    counts: u32,
    pending: u32,
    split: u32,
}

fn begin(ram: &mut Memory<'_>, a: u32) -> Result<Option<u32>> {
    if ram.read::<u8>(a + RESPONSE)? != 1 {
        return Ok(Some(0));
    }
    ram.write(a + CAMERA, bytes_of(&43u32))?;
    flags(ram, a + 796, 0, 0x2002880)?;
    ram.write(a + 800, bytes_of(&0x280u32))?;
    ram.write(a + 640, &[0; 4])?;
    ram.write(a + 632, &[0; 4])?;
    let distance = ram.read::<f32>(a + CENTER + 4)? - ram.read::<f32>(a + START)?;
    if distance > 800. {
        if ram.read::<u16>(a + 376)? != 15 {
            strikes::visibility(ram, a + 160, true, false)?;
        }
        flags(ram, a + 1228, 0, 0x10000000)?;
        if ram.read::<f32>(a + 72)? >= 1. {
            ram.write(a + 1160, bytes_of(&[a; 3]))?;
            return Ok(Some(VOICE));
        }
        return Ok(None);
    }
    Ok(Some(1))
}

pub(super) fn count_defeat(ram: &mut Memory<'_>, counts: u32) -> Result<()> {
    let [active, defeated] = ram.read::<[i16; 2]>(counts)?;
    ram.write(
        counts,
        bytes_of(&[active.wrapping_sub(1), defeated.wrapping_add(1)]),
    )
}

impl Scene {
    fn defeat(&self, ram: &mut Memory<'_>, a: u32) -> Result<bool> {
        let health = ram.read::<f32>(a + 72)?;
        ram.write(a + 84, bytes_of(&health))?;
        ram.write(a + 72, &[0; 4])?;
        let player = ram.read::<u8>(a + 915)?;
        if player <= 1 {
            let offset = 4 * u32::from(player);
            let shown = ram.read::<f32>(self.after + offset)?;
            ram.write(self.before + offset, bytes_of(&shown))?;
            ram.write(self.after + offset, &[0; 4])?;
        } else {
            health::fallen(ram, self.pending, a)?;
        }
        ram.write(a + 1224, bytes_of(&16u16))?;
        ram.write(a + 1264, bytes_of(&10000000f32))?;
        flags(ram, a + 236, 0, 0x80)?;
        let attachment = ram.read(a + 876)?;
        actions::highlight(ram, attachment, false)?;
        ram.write(a + 800, bytes_of(&0x8200u32))?;
        if player > 1 {
            if ram.read::<u16>(a + 1408)? & 4 == 0 {
                count_defeat(ram, self.counts)?;
            }
            if ram.read::<u16>(a + 376)? == 44 {
                ram.write(a + 84, &[0; 4])?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub(crate) fn update(ram: &mut Memory<'_>, [a, address, resume, _]: [u32; 4]) -> Result<u32> {
    if resume == 0
        && let Some(event) = begin(ram, a)?
    {
        return Ok(event);
    }
    let scene: Scene = ram.read(address)?;
    if resume == AURA {
        ram.write(a + 1347, &[1])?;
        let phase = ram.read::<i16>(a + 762)?;
        ram.write(a + 762, bytes_of(&phase.wrapping_add(1)))?;
    } else if scene.defeat(ram, a)? {
        return Ok(AURA);
    }
    let requests = ram.read::<u16>(a + 760)?;
    let next = requests | if scene.split != 0 { 4 } else { 1 };
    ram.write(a + 760, bytes_of(&next))?;
    Ok(1)
}

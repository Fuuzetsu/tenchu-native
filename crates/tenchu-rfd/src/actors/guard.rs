//! Guard checks happen before damage. A non-player may select a defense
//! at the point of impact, changing the buttons used by the second half.
use super::{actions, target};
use crate::{
    host::Memory,
    items::{flight::spread, world},
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;

const MISSED: u32 = 0;
const BLOCKED: u32 = 1;
const BROKEN: u32 = 2;
const PARRIED: u32 = 3;
const PARRYING: u32 = 4;
const DECIDE: u32 = u32::MAX;
const BUTTON_B: u32 = 0x200;
const BOOST_DAMAGE: u32 = 0x2000000;
const DURATION: u32 = 88;
const STATE: u32 = 800;
const PLAYER: u32 = 915;
const ATTACHMENT: u32 = 876;
const TYPE: u32 = 816;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Setup {
    standby: u32,
    skills: u32,
    codes: u32,
    player: u32,
}

pub(super) fn reversible(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    if matches!(spread::action(ram, actor)?, 10003 | 10058) && ram.read::<i16>(actor + 762)? >= 1 {
        let item = ram.read::<u32>(actor + 804)?;
        return Ok(item == 0 || ram.read::<u32>(item + world::FLAGS)? & 0x10000 != 0);
    }
    Ok(matches!(ram.read::<i32>(actor + 792)?, 70 | 72 | 80))
}

fn facing(ram: &Memory<'_>, actor: u32, source: u32) -> Result<bool> {
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 32)?;
    let [sx, _, sz] = ram.read::<[f32; 3]>(source + 32)?;
    let angle = target::relative(sx - x, sz - z, ram.read(actor + 292)?);
    Ok((-FRAC_PI_2..=FRAC_PI_2).contains(&angle))
}

impl Setup {
    fn test(self, ram: &Memory<'_>, actor: u32, source: u32) -> Result<Option<u32>> {
        let player = self.player != 0;
        if player && !actions::available(ram, actor, 29, self.standby)? {
            return Ok(Some(MISSED));
        }
        let state = ram.read::<u32>(actor + STATE)?;
        if state & 0x1000000 != 0 {
            return Ok(Some(PARRYING));
        }
        if state & 0x4000 != 0 {
            return Ok(Some(BLOCKED));
        }
        if ram.read::<u32>(source + 148)? & 0x80 != 0 {
            return Ok(Some(MISSED));
        }
        let action = ram.read::<u32>(actor + 808)?;
        let ready = if player {
            action < 3
        } else {
            action != 18 && action < 23
        };
        if !ready && !reversible(ram, actor)? {
            return Ok(Some(MISSED));
        }
        if !player {
            let item = ram.read::<u32>(actor + ATTACHMENT)?;
            if item != 0 && matches!(ram.read::<u16>(item + 164)?, 22 | 24) {
                return Ok(Some(MISSED));
            }
        }
        if !facing(ram, actor, source)? {
            return Ok(Some(MISSED));
        }
        if (!player || ram.read::<u8>(actor + PLAYER)? > 1) && self.codes & BOOST_DAMAGE == 0 {
            return Ok(Some(DECIDE));
        }
        Ok(None)
    }

    fn resolve(
        self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        actor: u32,
        source: u32,
    ) -> Result<u32> {
        if ram.read::<u32>(actor + 824)? & BUTTON_B == 0 {
            return Ok(u32::from(
                self.player != 0 && ram.read::<u8>(actor + 914)? & 1 != 0 && rng.below(100) < 20,
            ));
        }
        let remaining = ram
            .read::<i16>(actor + DURATION)?
            .wrapping_sub(ram.read(source + 90)?);
        if ram.read::<u32>(source + 148)? & 64 != 0 || remaining <= 0 {
            let profile = ram.read::<u32>(actor + TYPE)?;
            let full = ram.read::<i16>(profile + 94)?.wrapping_mul(8);
            ram.write(actor + DURATION, bytes_of(&full))?;
            return Ok(BROKEN);
        }
        ram.write(actor + DURATION, bytes_of(&remaining))?;
        if self.player != 0 {
            let index = u32::from(ram.read::<u8>(actor + PLAYER)?);
            if ram.read::<u16>(self.skills + index * 2)? & 1 != 0
                && ram.read::<i8>(actor + 846)? > 0
            {
                return Ok(PARRIED);
            }
        }
        Ok(BLOCKED)
    }
}

pub(crate) fn check(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    [actor, source, context, resume]: [u32; 4],
) -> Result<u32> {
    let setup: Setup = ram.read(context)?;
    if resume == 0
        && let Some(result) = setup.test(ram, actor, source)?
    {
        return Ok(result);
    }
    setup.resolve(ram, rng, actor, source)
}

pub(crate) fn deflect(ram: &mut Memory<'_>, actor: u32, defender: u32) -> Result<u32> {
    ram.write(actor + 1160, bytes_of(&[actor, defender, defender]))?;
    ram.write(actor + 1760, bytes_of(&defender))?;
    let reaction = match ram.read::<u16>(actor + 376)? {
        47 | 48 => 0x8f0002,
        41 | 55 | 56 => 0x8f0001,
        _ if ram.read::<u32>(actor + STATE)? & 0x200 != 0 => return Ok(0x8f0004),
        _ => {
            actions::set(ram, actor, 87)?;
            return Ok(0);
        }
    };
    ram.write(defender + 76, &[0; 4])?;
    Ok(reaction)
}

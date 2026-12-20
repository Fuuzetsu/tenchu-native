//! Fields shared by active stage items. Each action starts at phase zero.
use crate::host::Memory;
use bytemuck::bytes_of;
use tenchu_assets::Result;

pub(crate) const POSITION: u32 = 32;
pub(super) const CATEGORY: u32 = 132;
pub(super) const SHARED_MODEL: u32 = 2;
pub(super) const ACTIVE: u32 = 4;
pub(super) const RESERVED: u32 = 32;
pub(crate) const FLAGS: u32 = 160;
pub(crate) const PHASE: u32 = 164;
pub(crate) const MODE: u32 = 166;
pub(crate) const OWNER: u32 = 168;
pub(crate) const ACTION: u32 = 172;
pub(crate) const POST: u32 = 176;
pub(crate) const OWNER_ACTION: u32 = 180;
pub(crate) const CULLED: u32 = 0x8000;
pub(super) const SHADOW: u32 = 648;
pub(crate) const JOINT: u32 = 182;
pub(super) const ATTACHED: u32 = 0x1000;
pub(super) const LAYER: u32 = 188;
pub(crate) const MODEL: u32 = 192;
pub(crate) const HEAD: u32 = MODEL + 112;
pub(crate) const ROTATION: u32 = MODEL + 128;
pub(crate) const STEP: u32 = 600;
pub(crate) const SURFACE_NORMAL: u32 = 616;
pub(crate) const SPEED: u32 = 632;
pub(crate) const VELOCITY: u32 = 680;
pub(crate) const IGNORE_OWNER: u32 = 0x200;
pub(super) const HAS_FUSE: u32 = 0x80000;
pub(crate) const HIT_BODY: u32 = 712;
pub(super) const HEADING: u32 = 708;
pub(super) const TIMER: u32 = 704;
pub(crate) const TIME: u32 = 706;
pub(crate) const RETIRE: u32 = 8;
pub(super) const FALLEN: u32 = 16;
pub(super) const NO_SHADOW: u32 = 0x800;
pub(crate) const BOUNCE: u32 = 0x400;
pub(crate) const TRIGGERED: u32 = 0x4000;
pub(crate) const CONSUMED: u32 = 0x10000;

pub(crate) fn schedule(ram: &mut Memory<'_>, item: u32, action: u32) -> Result<()> {
    ram.write(item + ACTION, bytes_of(&action))?;
    ram.write(item + PHASE, &[0; 2])
}

pub(super) fn moved_on(ram: &Memory<'_>, item: u32) -> Result<bool> {
    let owner = ram.read::<u32>(item + OWNER)?;
    Ok(u32::from(ram.read::<u16>(item + OWNER_ACTION)?) != ram.read::<u32>(owner + 808)?)
}

pub(super) fn action_slot(ram: &Memory<'_>, item: u32, definitions: u32, slot: u32) -> Result<u32> {
    let index = i32::from(ram.read::<i16>(item + CATEGORY)?) - super::BASE;
    let actions = ram.read::<u32>(definitions.wrapping_add_signed(index * 8) + 4)?;
    ram.read(actions + 4 * slot)
}

pub(crate) fn give(ram: &mut Memory<'_>, item: u32, owner: u32, definitions: u32) -> Result<()> {
    if item != 0 {
        ram.write(item + OWNER, bytes_of(&owner))?;
        let action = ram.read::<u32>(owner + 808)? as i16;
        ram.write(item + OWNER_ACTION, bytes_of(&action))?;
        schedule(ram, item, action_slot(ram, item, definitions, 0)?)?;
        crate::actors::flags(ram, item + FLAGS, 0, ATTACHED)?;
    }
    Ok(())
}

pub(super) fn damage_body(ram: &mut Memory<'_>, item: u32, mask: u32) -> Result<()> {
    ram.write(item + 136, &[0, 2])?;
    let flags = ram.read::<u16>(item + 134)?;
    ram.write(item + 134, bytes_of(&(flags | 5)))?;
    ram.write(item + 148, bytes_of(&mask))
}

pub(crate) fn retire(ram: &mut Memory<'_>, item: u32) -> Result<()> {
    crate::actors::flags(ram, item + FLAGS, 0, RETIRE)?;
    ram.write(item + 136, &[0; 2])
}

pub(crate) fn retire_held(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let item = ram.read::<u32>(actor + 804)?;
    if item != 0 {
        retire(ram, item)?;
        ram.write(actor + 804, &[0; 4])?;
    }
    Ok(())
}

pub(super) fn pulse(frame: i32) -> f32 {
    ((frame % 30) * 12) as f32 / 180. * std::f32::consts::PI
}

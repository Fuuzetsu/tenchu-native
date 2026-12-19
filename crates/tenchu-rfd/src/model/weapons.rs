//! The weapon effect pool is shared by arrows and loose equipment.
//! Updates can activate or retire later slots in the same pass.
mod arrow;
mod held;
mod segment;
use super::{appearance, slots};
use crate::{
    effects::fire,
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const SLOTS: u32 = 32;
const FIRST: u32 = 48;
const SIZE: u32 = 636;
const MODEL: u32 = 168;
const PHASE: u32 = 160;
const OWNER: u32 = 576;
const ACTIVE: u32 = 592;
const FIRE: u32 = 600;

pub(crate) fn curse_pair(ram: &Memory<'_>, item: u32) -> Result<[glam::Vec3; 2]> {
    Ok(preceding_pair(ram, item)?.map(|p| glam::Vec3::from_slice(&p)))
}

/// The curse cue and Ayame's sparks do not wrap at slot zero.
pub(crate) fn preceding_pair(ram: &Memory<'_>, item: u32) -> Result<[[f32; 4]; 2]> {
    let slot = i32::from(ram.read::<i16>(item + held::INDEX)?) - 1;
    ram.read((item + held::TRAIL).wrapping_add_signed(slot * 32))
}

pub(crate) fn trail_pair(ram: &Memory<'_>, item: u32, previous: bool) -> Result<[[f32; 4]; 2]> {
    let index = ram
        .read::<u16>(item + held::INDEX)?
        .wrapping_sub(u16::from(previous))
        & 7;
    ram.read(item + held::TRAIL + 32 * u32::from(index))
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Profile {
    model: u32,
    offset: u32,
    radius: f32,
    flags: u32,
    start: [f32; 4],
    end: [f32; 4],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Bindings {
    resources: u32,
    fly: u32,
    loose: u32,
    fire: u32,
    owner: u32,
    parent: u32,
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [callback, alternate, legacy, _]: [u32; 4],
) -> Result<u32> {
    let master = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 0x23f0,
            group: 17,
            size: FIRST + SLOTS * SIZE + 8 * 32,
            label: *b"WepM",
        },
    )?;
    ram.write(master + 32, &[0; 8])?;
    for slot in 0..SLOTS {
        let effect = master + FIRST + slot * SIZE;
        appearance::request(
            ram,
            &mut host.pool,
            op::InitProp,
            [effect + MODEL, legacy, 1, 1],
        )?;
        ram.write(effect + PHASE, bytes_of(&[0u16, 0, 23, 0]))?;
        ram.write(effect + OWNER, &[0; 20])?;
        ram.write(effect + 140, &[0; 4])?;
    }
    host.air.clear();
    Ok(master)
}

fn release<S>(host: &mut Host<S>, ram: &mut Memory<'_>, master: u32) -> Result<u32> {
    match ram.read::<u16>(master + 32)? {
        0 => ram.write(master + 32, bytes_of(&1u16))?,
        1 => {
            for slot in 0..SLOTS {
                let model = master + FIRST + slot * SIZE + MODEL;
                appearance::request(ram, &mut host.pool, op::DropAppearance, [model, 0, 0, 0])?;
            }
            Tasks::destroy(ram, master)?;
            return Ok(1);
        }
        _ => {}
    }
    Ok(0)
}

fn next(ram: &mut Memory<'_>, master: u32, cursor: u32, alternate: bool) -> Result<u32> {
    for slot in ram.read::<u32>(cursor)?..SLOTS {
        let effect = master + FIRST + slot * SIZE;
        if ram.read::<u32>(effect + ACTIVE)? != 0
            && (!alternate || ram.read::<u32>(effect + 4)? != 0)
        {
            ram.write(cursor, bytes_of(&(slot + 1)))?;
            return Ok(effect);
        }
    }
    Ok(0)
}

fn allocate<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [master, preset, joint, bindings]: [u32; 4],
) -> Result<u32> {
    if master == 0 {
        return Ok(0);
    }
    let hooks: Bindings = ram.read(bindings)?;
    spawn(host, ram, master, preset, joint, hooks)
}

pub(crate) fn guard_arrow<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    master: u32,
    owner: u32,
    resources: u32,
    loose: u32,
) -> Result<u32> {
    let hooks = Bindings {
        resources,
        fly: 0,
        loose,
        fire: 0,
        owner,
        parent: owner + 160,
    };
    if master == 0 {
        return Ok(0);
    }
    spawn(host, ram, master, 23, 7, hooks)
}

fn spawn<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    master: u32,
    preset: u32,
    joint: u32,
    hooks: Bindings,
) -> Result<u32> {
    for slot in 0..SLOTS {
        let effect = master + FIRST + slot * SIZE;
        if ram.read::<u32>(effect + ACTIVE)? != 0 {
            continue;
        }
        let id = preset as u16;
        let profile = host
            .files
            .weapons
            .get(usize::from(id))
            .ok_or("Invalid RFD weapon preset")?;
        if matches!(preset, 23 | 26) {
            ram.write(effect, bytes_of(&hooks.loose))?;
        } else {
            ram.write(effect, bytes_of(&hooks.fly))?;
            let flames = fire::create(
                ram,
                &mut host.pool,
                &mut host.tasks,
                effect + 32,
                hooks.fire,
            )?;
            ram.write(effect + FIRE, bytes_of(&flames))?;
        }
        ram.write(effect + PHASE, bytes_of(&[0u16, 0, id, 0]))?;
        let model = effect + MODEL;
        let base = ram.read::<u32>(hooks.resources + slots::SIZE * profile.model)?;
        let resource = base.wrapping_add(profile.offset);
        ram.write(model + 32, bytes_of(&[resource, resource]))?;
        ram.write(effect + 588, &[0; 4])?;
        ram.write(effect + OWNER, bytes_of(&[hooks.owner, hooks.parent]))?;
        ram.write(model + 68, &[0; 4])?;
        ram.write(model + 220, &[0; 2])?;
        ram.write(effect + 584, bytes_of(&[0u16, joint as u16]))?;
        ram.write(effect + 140, &[0; 8])?;
        ram.write(effect + 90, bytes_of(&80i16))?;
        ram.write(effect + ACTIVE, bytes_of(&1u32))?;
        if hooks.parent != 0 {
            let flags = ram.read::<u32>(hooks.parent + 212)?;
            ram.write(hooks.parent + 212, bytes_of(&(flags & !0x60000000)))?;
        }
        ram.write(effect + 152, bytes_of(&host.actors.serial()))?;
        return Ok(effect);
    }
    Ok(0)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, c, _] = args;
    match service {
        op::LaunchArrow => {
            return arrow::launch(ram, &mut host.rng, host.files.rig.tables.axes, args);
        }
        op::DrawFlyingModel => return arrow::flight::draw(ram, args),
        op::ReadyArrow => return arrow::flight::ready(ram, a),
        op::ArrowFlight => return arrow::flight::update(host, ram, args),
        op::PrepareHeld..=op::RedrawHeld => return held::request(host, ram, service, args),
        op::WeaponProfiles => ram.write(a, bytemuck::cast_slice(&host.files.weapons))?,
        op::StartWeapons => return start(host, ram, args),
        op::StopWeapons if a != 0 => ram.write(a, bytes_of(&b))?,
        op::StopWeapons => {}
        op::ReleaseWeapons => return release(host, ram, a),
        op::NextWeapon => {
            let result = next(ram, a, b, c != 0)?;
            if result == 0 && c == 0 {
                host.air.decay();
            }
            return Ok(result);
        }
        op::AllocateWeapon => return allocate(host, ram, args),
        _ => unreachable!(),
    }
    Ok(0)
}

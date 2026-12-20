//! Each weapon samples the last completed pair in its eight-frame trail.
//! Passing a slot in the 16-entry ring retires the cloud that still owns it.
use super::{Cloud, Drift, bridge};
use crate::{
    effects::{ripple, spray},
    host::{Host, Memory, op},
    model::weapons,
    tasks::{Spec, Tasks, callback},
    weather::scatter,
};
use glam::Vec3;
use tenchu_assets::Result;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Blade {
    item: u32,
    flags: u32,
    water: bool,
    pub scale: f32,
    pub reach: f32,
    previous: Vec3,
    slot: usize,
    pub active: [bool; 16],
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    water: bool,
    [item, flags, scale, _]: [u32; 4],
) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepBladeDust),
            alternate: 0,
            priority: 23000,
            group: 2,
            size: 116,
            label: *b"wDus",
        },
    )?;
    let [base, tip] = weapons::trail_pair(ram, item, !water)?;
    let previous = Vec3::from_slice(&tip);
    host.dust.blades.insert(
        id,
        Blade {
            item,
            flags,
            water,
            scale: ram.read(scale)?,
            reach: previous.distance(Vec3::from_slice(&base)) / 80.,
            previous,
            slot: 0,
            active: [false; 16],
        },
    );
    Ok(id)
}

pub(crate) fn step<S>(host: &mut Host<S>, ram: &mut Memory<'_>, id: u32, end: bool) -> Result<()> {
    let stage = ram.read::<u16>(host.layout.stage)?.into();
    if end {
        host.dust.blades.remove(&id);
        return Tasks::destroy(ram, id);
    }
    let blade = host
        .dust
        .blades
        .get_mut(&id)
        .ok_or("Missing RFD dust attachment")?;
    let [base, tip] = weapons::trail_pair(ram, blade.item, true)?;
    let position = Vec3::from_slice(&tip);
    let previous = std::mem::replace(&mut blade.previous, position);
    if ram.read::<u32>(blade.flags)? & 0x1000 == 0 {
        return Ok(());
    }
    let mut source = position;
    let width = if blade.water {
        let (_, level) = host
            .terrain
            .water_at(stage, position, &host.files.regions.shallows);
        source.y = level.unwrap_or(position.y);
        10.
    } else {
        let (floor, hit) = host.collision.effect_floor(&host.terrain, position);
        if let Some(hit) = hit {
            let b = host.cues.roles;
            let index = ram.read::<u32>(b.buffer)? + b.hit;
            ram.write(index, bytemuck::bytes_of(&hit))?;
        }
        source.y = floor;
        20.
    };
    source = scatter(source, width, &mut host.rng);
    if position.distance(previous) > 10. && source.y - position.y < 100. * blade.scale {
        let slot = blade.slot;
        blade.slot = (slot + 1) & 15;
        blade.active[blade.slot] = false;
        if blade.water {
            let point = source.extend(tip[3]).to_array();
            ripple::start(host, ram, point, stage, stage != 16)?;
            spray::splash(host, ram, point, stage)?;
        } else {
            let base = Vec3::from_slice(&base);
            blade.reach = position.distance(base) / 80.;
            blade.active[slot] = true;
            let mut delta = position - base;
            delta.y = 0.;
            let velocity = delta * blade.scale * 0.05;
            let cloud = Cloud::Weapon {
                drift: Drift::new(source, 50),
                owner: id,
                slot,
                velocity,
            };
            bridge::spawn(host, ram, cloud, *b"wDst", 316)?;
        }
    }
    Ok(())
}

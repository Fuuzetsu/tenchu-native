//! The fire arrow's flash and trail take a copy of the launch point.
//! Flames and smoke follow the moving arrow until its stop request.
mod particles;
use super::{Frame, Material, Point, View, tag};
use crate::{
    host::{Host, Memory, op},
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks, callback, pair},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use tenchu_assets::Result;

const HEADER: u32 = 32;
const FLAMES: u32 = 0;
const SMOKE: u32 = 1;
const FLASH: u32 = 2;
const TRAIL: u32 = 3;
const GROUP: u32 = 26;
const FLAME_PHASE: u32 = 258;
const SMOKE_PHASE: u32 = 270;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fire {
    children: [u32; 4],
    position: u32,
    phase: i16,
    stop: i16,
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    position: u32,
) -> Result<u32> {
    let id = tasks.schedule(
        ram,
        pool,
        Spec {
            callback: callback(op::StepBurningWeapon),
            alternate: 0,
            group: 2,
            label: *b"fire",
            priority: 0,
            size: HEADER + size_of::<Fire>() as u32,
        },
    )?;
    let fire = Fire {
        position,
        ..Fire::zeroed()
    };
    ram.write(id + HEADER, bytes_of(&fire))?;
    Ok(id)
}

pub(crate) fn control(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    id: u32,
    ending: bool,
) -> Result<()> {
    if ending {
        return Tasks::destroy(ram, id);
    }
    let mut fire: Fire = ram.read(id + HEADER)?;
    if fire.stop != 0 {
        for (child, offset) in fire.children.into_iter().zip([FLAME_PHASE, SMOKE_PHASE]) {
            if child != 0 {
                ram.write(child + offset + 2, bytes_of(&1i16))?;
            }
        }
        return Tasks::destroy(ram, id);
    }
    match fire.phase {
        0 => fire.phase = 1,
        1 => {
            let steps = [
                pair(op::StepFireParticles, op::DrawFireParticles),
                pair(op::StepFireSmoke, op::DrawFireSmoke),
                pair(op::StepFireFlash, op::DrawFireFlash),
                pair(op::StepFireTrail, op::DrawFireTrail),
            ];
            let children = [
                (*b"FAfi", 264),
                (*b"FAsm", 276),
                (*b"FAfl", 56),
                (*b"FAsm", 816),
            ];
            for (i, ([callback, alternate], (label, size))) in
                steps.into_iter().zip(children).enumerate()
            {
                let child = tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        callback,
                        alternate,
                        label,
                        priority: 0x59d8,
                        size,
                        group: 2,
                    },
                )?;
                fire.children[i] = child;
                match i as u32 {
                    FLAMES | SMOKE => {
                        ram.write(child + HEADER, bytes_of(&fire.position))?;
                        let phase = if i == 0 { FLAME_PHASE } else { SMOKE_PHASE };
                        ram.write(child + phase, &[0; 4])?;
                    }
                    FLASH => {
                        let point = ram.read::<[f32; 4]>(fire.position)?;
                        ram.write(child + HEADER, bytes_of(&point))?;
                        ram.write(child + 52, &[255])?;
                        ram.write(child + 54, &[0; 2])?;
                    }
                    TRAIL => {
                        let point = ram.read::<[f32; 4]>(fire.position)?;
                        ram.write(child + HEADER, bytes_of(&[point; 20]))?;
                        ram.write(child + 814, &[0; 2])?;
                    }
                    _ => unreachable!(),
                }
            }
            fire.phase = 2;
        }
        _ => return Ok(()),
    }
    ram.write(id + HEADER, bytes_of(&fire))
}

fn card(view: &mut View, position: [f32; 4], material: Material, points: [Point; 4]) {
    let [x, y, z, _] = position;
    let mut world = view.world;
    world[3] = [x, -y, z, 1.];
    let (depth, culled) = view.test_point(world[3]);
    if !culled {
        view.enqueue(depth, material, world, points);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Flash {
    position: [f32; 4],
    size: f32,
    alpha: u8,
    pad: u8,
    phase: i16,
}

impl Flash {
    fn draw(self, view: &mut View) {
        let r = self.size;
        let color = (u32::from(self.alpha) << 24) | 0xa0a080;
        let quad = std::array::from_fn(|i| Point {
            position: [
                if i & 1 == 0 { -r } else { r },
                if i < 2 { -r } else { r },
                0.,
            ],
            color,
            uv: [
                if i & 1 == 0 { 128. } else { 191. },
                if i < 2 { 64. } else { 127. },
            ]
            .map(|v| v / 256.),
        });
        card(view, self.position, Material::Add(6), quad);
    }
}

fn flash(ram: &mut Memory<'_>, id: u32, frame: Frame, update: bool) -> Result<()> {
    let mut effect: Flash = ram.read(id + HEADER)?;
    if update {
        if effect.alpha < 20 {
            return Tasks::destroy(ram, id);
        }
        match effect.phase {
            0 => {
                ram.write(id + GROUP, &[17])?;
                effect.size = 0.;
                effect.alpha = 255;
                effect.phase = 1;
                return ram.write(id + HEADER, bytes_of(&effect));
            }
            1 => {
                effect.size += 20.;
                if effect.alpha >= 40 {
                    effect.alpha -= 40;
                }
                ram.write(id + HEADER, bytes_of(&effect))?;
            }
            _ => return Ok(()),
        }
    }
    if effect.phase != 0 {
        frame.draw_views(ram, |view| effect.draw(view))?;
    }
    Ok(())
}

pub(crate) fn layer<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &super::story::Scene,
    kind: u32,
    update: bool,
) -> Result<()> {
    if update && scene.end {
        return Tasks::destroy(ram, id);
    }
    let frame = scene.frame;
    match kind {
        FLASH => flash(ram, id, frame, update),
        TRAIL => particles::trail(ram, id, &mut host.rng, frame, update),
        kind => {
            let smoke = kind == SMOKE;
            let phase = if smoke { SMOKE_PHASE } else { FLAME_PHASE };
            if update && ram.read::<i16>(id + phase + 2)? != 0 {
                return Tasks::destroy(ram, id);
            }
            let step = ram.read::<i16>(id + phase)?;
            let initial = step == 0 && update;
            if !initial
                && (step == 0
                    || !Activity::sample(host, ram)?.visible(
                        glam::Vec3::from_array(ram.read(ram.read(id + HEADER)?)?),
                        &host.terrain,
                        &host.files.regions,
                    ))
            {
                return Ok(());
            }
            let mut cloud = particles::Cloud::read(ram, id, smoke)?;
            if initial {
                ram.write(id + GROUP, &[17])?;
                cloud.reset(&mut host.rng, ram.read(cloud.data.origin)?, smoke);
                cloud.store(ram, id, smoke)?;
                return ram.write(id + phase, bytes_of(&1i16));
            }
            if update {
                cloud.step(&mut host.rng, ram.read(cloud.data.origin)?, smoke);
                cloud.store(ram, id, smoke)?;
            }
            frame.draw_views(ram, |view| cloud.draw(view, smoke))
        }
    }
}

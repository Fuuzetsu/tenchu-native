//! A bow carries its loose arrow on a joint until the release signal.
//! Fire arrows launch on entry, including shots from stage traps.
pub(super) mod flight;
use super::{MODEL, OWNER, PHASE};
use crate::{
    bodies::Contacts,
    effects::flare::angles,
    host::Memory,
    items::aim,
    math::{self, Matrix},
    model,
    random::Random,
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const POSITION: u32 = MODEL + 112;
const ROTATION: u32 = MODEL + 128;
const TRANSFORM: u32 = MODEL + 288;
const VELOCITY: u32 = 604;
const TARGET: u32 = 620;
const FLAGS: u32 = 588;
const JOINT: u32 = 586;
const PARENT: u32 = 580;
const RENDER: u32 = 212;
const RELEASE: u32 = 0x60000000;
const ORIGIN: [f32; 4] = [0., 0., 0., 1.];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Launch {
    arrow: u32,
    fire: u32,
    redraw: u32,
    display: u32,
    resources: u32,
    bounds: u32,
    shutdown: u32,
}

fn velocity(ram: &mut Memory<'_>, rng: &mut Random, id: u32, bounds: u32) -> Result<[f32; 4]> {
    let power = aim::power(ram, ram.read(id + OWNER)?)?;
    if ram.read::<u32>(id + FLAGS)? & 2 != 0 {
        let position = ram.read::<[f32; 4]>(id + POSITION)?;
        let offset = Vec3::from_array(ram.read(id + TARGET)?) - Vec3::from_slice(&position);
        let range = offset.length();
        let mut step = normalize(offset) * (power * 20.);
        step.y -= range * 0.001 + rng.unit() * 2.;
        Ok(step.extend(position[3]).to_array())
    } else {
        let mut basis: Matrix = ram.read(id + TRANSFORM)?;
        basis[3] = ram.read(id + VELOCITY)?;
        ram.write(bounds, bytes_of(&basis))?;
        let mut launch = basis[3];
        launch[2] = -20.;
        let mut v = math::transform(&basis, launch);
        for c in &mut v[..3] {
            *c *= power;
        }
        v[1] -= rng.unit() * 2.5;
        Ok(v)
    }
}

impl Launch {
    fn prepare(
        &self,
        ram: &mut Memory<'_>,
        id: u32,
        fire: bool,
        parent: u32,
        joint: u32,
    ) -> Result<()> {
        ram.write(id + VELOCITY, bytes_of(&ORIGIN))?;
        ram.write(id + MODEL + 380, &[128, 128])?;
        ram.write(id + MODEL + 172, bytes_of(&128f32))?;
        if parent != 0 {
            let light = ram.read::<u16>(parent + 352)?;
            ram.write(
                id + MODEL + 352,
                bytes_of(&[light, 1, 2, if fire { 0 } else { 30 }]),
            )?;
        }
        if fire {
            let (position, yaw) = if parent == 0 {
                let owner = ram.read::<u32>(id + OWNER)?;
                (ram.read(owner + 32)?, ram.read(owner + 52)?)
            } else {
                (
                    model::joint_point(ram, parent, joint)?,
                    ram.read(parent + 132)?,
                )
            };
            ram.write(id + POSITION, bytes_of(&position))?;
            ram.write(
                id + TRANSFORM,
                bytes_of(&math::multiply(math::IDENTITY, math::rotation_y(yaw))),
            )?;
        } else {
            ram.write(id + POSITION, bytes_of(&ORIGIN))?;
            ram.write(id + ROTATION, &[0; 16])?;
        }
        ram.write(id + 4, bytes_of(&self.redraw))
    }

    fn shoot(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        id: u32,
        fire: bool,
        parent: u32,
    ) -> Result<()> {
        ram.write(id, bytes_of(if fire { &self.fire } else { &self.arrow }))?;
        let v = velocity(ram, rng, id, self.bounds)?;
        ram.write(id + VELOCITY, bytes_of(&v))?;
        ram.write(id + PHASE, &[0; 2])?;
        let rotation = angles(Vec3::from_slice(&v))
            .extend(0.)
            .extend(0.)
            .to_array();
        ram.write(id + ROTATION, bytes_of(&rotation))?;
        let pose = ram.read::<[f32; 8]>(id + POSITION)?;
        ram.write(id + 32, bytes_of(&pose))?;
        Contacts::init_body(ram, id, 15., 10., if fire { 10018 } else { 10031 })?;
        ram.write(id + 136, &[if fire { 0 } else { 2 }, 2])?;
        ram.write(
            id + 148,
            bytes_of(&if fire { 0xcf0002u32 } else { 0x40000 }),
        )?;
        ram.write(id + 154, &[0; 2])?;
        let collision = if fire {
            4
        } else {
            ram.read::<u16>(id + 134)? | 4
        };
        ram.write(id + 134, bytes_of(&collision))?;
        ram.write(id + 76, bytes_of(&if fire { 50f32 } else { 10. }))?;
        ram.write(id + 166, bytes_of(&if fire { 0i16 } else { 3 }))?;
        if !fire {
            let flags = ram.read::<u32>(parent + RENDER)?;
            ram.write(parent + RENDER, bytes_of(&(flags & !RELEASE)))?;
        }
        ram.write(id + PARENT, &[0; 4])
    }
}

pub(super) fn launch(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    axes: Matrix,
    [id, context, kind, resume]: [u32; 4],
) -> Result<u32> {
    let fire = kind != 0;
    let scene: Launch = ram.read(context)?;
    let parent = ram.read::<u32>(id + PARENT)?;
    let joint = u32::from(ram.read::<u16>(id + JOINT)?);
    let mut phase = ram.read::<u16>(id + PHASE)?;
    if fire || phase == 0 {
        if resume == 0 {
            return Ok(1);
        }
        scene.prepare(ram, id, fire, parent, joint)?;
        phase = 1;
    }
    if fire {
        scene.shoot(ram, rng, id, true, parent)?;
    } else if phase == 1 {
        if parent != 0 {
            model::submit::attach(ram, id + MODEL, parent, joint as u16, 0)?;
            phase = 2;
        }
        ram.write(id + PHASE, bytes_of(&phase))?;
    } else if phase == 2 && scene.shutdown == 0 {
        let model = id + MODEL;
        let [mode, attached] = ram.read::<[u16; 2]>(model + 218)?;
        let matrix = model::motion::step::socket(
            ram,
            ram.read(model + 68)?,
            u32::from(attached),
            [scene.display, scene.resources, u32::from(mode)],
            axes,
        )?;
        ram.write(id + TRANSFORM, bytes_of(&matrix))?;
        let point = model::joint_point(ram, parent, joint)?;
        ram.write(id + POSITION, bytes_of(&point))?;
        let flags = ram.read::<u32>(parent + RENDER)?;
        if flags & RELEASE != 0 {
            ram.write(model + 64, &[0; 4])?;
            if flags & 0x40000000 != 0 {
                let flags = ram.read::<u32>(id + FLAGS)?;
                ram.write(id + FLAGS, bytes_of(&(flags & !2)))?;
            }
            scene.shoot(ram, rng, id, false, parent)?;
        }
    }
    let point = ram.read::<[f32; 4]>(id + POSITION)?;
    ram.write(id + TRANSFORM + 48, bytes_of(&point))?;
    Ok(0)
}

//! Enemy gun and boss projectile bodies. The joint discharge keeps
//! moving after its range limit, then unregisters in a separate callback.
use super::Record;
use crate::{
    actors::{damage, health},
    effects::gun,
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];
const EM08: u32 = 0;
const EM25: u32 = 1;
const BS04: u32 = 2;
const DISCHARGE: u32 = 3;
const MODEL: u32 = 160;
const TARGET: u32 = 1268;
const PLAYER: u32 = 915;
const MODEL_ROTATION: u32 = MODEL + 128;
const BODY: u32 = 32;
const PULSE: u32 = 160;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Pulse {
    direction: Vector,
    owner: u32,
    effect: u32,
    hit: i16,
    triggered: i16,
    speed: f32,
    distance: f32,
    parameter: f32,
    phase: i16,
    timer: i16,
}

fn heading(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0., -yaw.cos())
}

fn direction(
    ram: &mut Memory<'_>,
    actor: u32,
    kind: u32,
    point: Vector,
    projection: u32,
) -> Result<Vector> {
    let [pitch, yaw, _, _] = ram.read::<Vector>(actor + MODEL_ROTATION)?;
    let axis = if kind == EM08 {
        if ram.read::<u32>(actor + 800)? & 0x200 == 0 {
            heading(yaw)
        } else {
            let matrix = math::pitch_yaw(pitch, yaw);
            ram.write(projection, bytes_of(&matrix))?;
            Vec3::from_slice(&math::transform(&matrix, [0., 0., -1., 0.]))
        }
    } else if kind == BS04 && ram.read::<u8>(actor + PLAYER)? < 2 {
        normalize(heading(yaw))
    } else {
        let target = ram.read::<u32>(actor + TARGET)?;
        normalize(model::joint(ram, target + MODEL, 9)? - Vec3::from_slice(&point))
    };
    Ok(axis.extend(1.).to_array())
}

fn discharge<S>(host: &mut Host<S>, ram: &Memory<'_>, actor: u32) -> Result<(Vector, Vector)> {
    let muzzle = model::joint_point(ram, actor + MODEL, 12)?;
    let target = ram.read::<u32>(actor + TARGET)?;
    let axis = if ram.read::<u8>(actor + PLAYER)? > 1 && target != 0 {
        let joint = host.rng.below(29) as u32 + 1;
        let point = model::joint(ram, target + MODEL, joint)?;
        normalize(point - Vec3::from_slice(&muzzle))
    } else {
        heading(ram.read(actor + MODEL_ROTATION + 4)?)
    };
    // normalizeIntoXYZ leaves the spare stack component unwritten.
    Ok((muzzle, axis.extend(0.).to_array()))
}

fn launch<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, kind, value, context]: [u32; 4],
) -> Result<u32> {
    let [callback, projection, pal, split, origin, axis] = ram.read::<[u32; 6]>(context)?;
    let gun = kind == DISCHARGE;
    let mut pulse = Pulse {
        owner: actor,
        ..Pulse::zeroed()
    };
    let mut body = Record::zeroed();
    if gun {
        let speed = f32::from_bits(value);
        if origin == 0 {
            (body.position, pulse.direction) = discharge(host, ram, actor)?;
            pulse.speed = if pal != 0 { speed * 6. / 5. } else { speed };
        } else {
            body.position = ram.read(origin)?;
            pulse.direction = ram.read(axis)?;
            pulse.speed = speed;
        }
        body.rotation = ram.read(actor + 48)?;
        body.impact_time = 80;
        body.damage_flags = 0x80001;
        body.shape = super::super::CYLINDER;
    } else {
        body.rotation = ram.read(actor + MODEL_ROTATION)?;
        body.position = model::joint_point(ram, actor + MODEL, value)?;
        pulse.direction = direction(ram, actor, kind, body.position, projection)?;
        pulse.speed = if pal != 0 { 36. } else { 30. };
        body.modes[0] = u8::from(kind != EM08 || split == 0);
        body.damage_flags = 0x800000;
        body.shape = super::super::SPHERE;
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            group: 16,
            priority: if gun { 23000 } else { 9300 },
            // The original gun requests just the body and direction. The
            // remaining fields live in the same 256-byte allocation.
            size: if gun {
                176
            } else {
                PULSE + size_of::<Pulse>() as u32
            },
            label: if gun { *b"ge_h" } else { *b"FMGB" },
        },
    )?;
    body.category = 13000;
    body.damage = 10.;
    body.radius = 10.;
    body.height = if kind == BS04 { 0. } else { -10. };
    body.flags = 5;
    body.serial = host.actors.serial();
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

const REMOVE: u32 = 1;
const RETIRE: u32 = 2;
const IMPACT: u32 = 4;
const BOSS_IMPACT: u32 = 8;
const FIRE_SOUND: u32 = 16;

fn fly<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, mode, release, callbacks]: [u32; 4],
) -> Result<u32> {
    let kind = mode & 3;
    let gun = kind == DISCHARGE;
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    if mode & 4 != 0 || pulse.phase >= 4 {
        if !gun {
            return Ok(REMOVE | RETIRE);
        }
        pulse.phase = 0;
        ram.write(id, bytes_of(&release))?;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(0);
    }
    if pulse.phase == 0 {
        pulse.phase = 1;
        if kind == BS04 {
            ram.write(id + PULSE, bytes_of(&pulse))?;
            return Ok(FIRE_SOUND);
        }
    }
    let range = match kind {
        EM08 => 800.,
        BS04 => 2400.,
        _ => 2000.,
    };
    let mut delta = Vec3::from_slice(&pulse.direction) * pulse.speed;
    if pulse.phase == 1 && pulse.distance >= range {
        pulse.phase = 2;
    } else if pulse.phase == 2 && gun {
        delta.y = pulse.speed;
    }
    if pulse.phase == 3 || (!gun && pulse.phase == 2) {
        let result = if pulse.phase == 2 { REMOVE } else { 0 };
        pulse.phase += 1;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(result);
    }
    let mut body: Record = ram.read(id + BODY)?;
    let start = Vec3::from_slice(&body.position);
    let point = if !gun && pulse.hit != 0 {
        start
    } else if let Some(hit) = host.collision.shot_hit(
        start,
        delta,
        body.radius,
        if kind == EM25 { 0x800010 } else { 0x800000 },
    ) {
        if kind == BS04 {
            pulse.hit = 1;
        }
        hit
    } else {
        let next = start + delta;
        body.position = next.extend(pulse.direction[3]).to_array();
        pulse.distance += pulse.speed;
        ram.write(id + BODY, bytes_of(&body))?;
        let landed = next.y >= host.terrain.height(next, false).0;
        if !landed {
            ram.write(id + PULSE, bytes_of(&pulse))?;
            return Ok(0);
        }
        if kind == BS04 {
            pulse.hit = 1;
        }
        if gun { next - delta } else { next }
    };
    if gun {
        host.stop_gun_trails = true;
    }
    gun::impact(host, ram, point.extend(1.).to_array(), callbacks, false)?;
    pulse.phase = 3;
    if gun {
        body.shape = 0;
        ram.write(id + BODY, bytes_of(&body))?;
    }
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(match kind {
        DISCHARGE => IMPACT,
        BS04 => BOSS_IMPACT | REMOVE,
        _ => IMPACT | REMOVE,
    })
}

fn release(ram: &mut Memory<'_>, id: u32) -> Result<u32> {
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    match pulse.phase {
        0 => {
            pulse.phase = 1;
            ram.write(id + PULSE, bytes_of(&pulse))?;
            return Ok(REMOVE);
        }
        1 => Tasks::destroy(ram, id)?,
        _ => {}
    }
    Ok(0)
}

fn shoot_held<S>(host: &mut Host<S>, ram: &mut Memory<'_>, actor: u32, scene: u32) -> Result<u32> {
    ram.write(actor + 76, bytes_of(&5f32))?;
    ram.write(actor + 148, bytes_of(&0x80001u32))?;
    let victim = ram.read::<u32>(actor + 1160)?;
    let force = damage::request(host, ram, op::ProtectedDamage, [victim, actor, 0, 0])?;
    ram.write(victim + 1780, &[0])?;
    damage::request(host, ram, op::DamageActor, [victim, actor, force, scene])?;
    Ok(victim)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    match op {
        op::FireShot => launch(host, ram, args),
        op::FlyShot => fly(host, ram, args),
        op::ReleaseShot => release(ram, args[0]),
        op::ShootHeld => shoot_held(host, ram, args[0], args[1]),
        op::HeldImpact => {
            let [shooter, victim, queue, callbacks] = args;
            gun::impact(
                host,
                ram,
                model::joint_point(ram, victim + MODEL, 1)?,
                callbacks,
                true,
            )?;
            health::show_nonplayer(ram, victim, shooter, queue)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

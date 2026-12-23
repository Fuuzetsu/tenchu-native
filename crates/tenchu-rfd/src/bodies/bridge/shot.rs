//! Enemy gun and boss projectile bodies. The joint discharge keeps
//! moving after its range limit, then unregisters in a separate callback.
mod blood;
mod charm;
mod counter;
mod hadou;
mod spells;
pub(crate) mod spirit;
mod wave;
use super::Record;
use crate::{
    actors::{damage, health},
    effects::{gun, impact},
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks, callback},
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
const FIRE: u32 = 4;
const EM11: u32 = 5;
const BLAST: u32 = 6;
const LARGE: u32 = 7;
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

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Attack {
    damage: f32,
    radius: f32,
    height: f32,
    flags: u32,
    shape: i32,
}

impl Record {
    fn attack(&mut self, attack: Attack) {
        self.category = 13000;
        self.solid = 0;
        self.shape = attack.shape as i8;
        self.modes[0] = 1;
        self.damage_flags = attack.flags;
        self.flags = 5;
        self.damage = attack.damage;
        self.radius = attack.radius;
        self.height = attack.height;
    }
}

fn heading(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0., -yaw.cos())
}

// The charged thrust uses the actor's embedded body. Retail leaves
// two lanes of its offset uninitialized. Use the portable Y=0, W=1.
pub(crate) fn thrust(
    ram: &mut Memory<'_>,
    address: u32,
    actor: u32,
    serial: u16,
    pal: bool,
) -> Result<()> {
    let mut body: Record = ram.read(address + BODY)?;
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    body.position = model::joint_point(ram, actor + MODEL, 4)?;
    let direction = heading(body.rotation[1]);
    body.position[0] += direction.x * 100.;
    body.position[1] += 0.;
    body.position[2] += direction.z * 100.;
    body.position[3] = 1.;
    body.init(30., 0., 13000);
    body.attack(Attack::sphere(20., 30., 0., 0));
    body.serial = serial;
    let mut pulse: Pulse = ram.read(address + PULSE)?;
    pulse.owner = actor;
    pulse.direction = direction.extend(1.).to_array();
    pulse.speed = if pal { 18. } else { 15. };
    ram.write(address + 26, &[16])?;
    ram.write(address + BODY, bytes_of(&body))?;
    ram.write(address + PULSE, bytes_of(&pulse))
}

pub(crate) fn advance_thrust(ram: &mut Memory<'_>, address: u32) -> Result<()> {
    let pulse: Pulse = ram.read(address + PULSE)?;
    let mut position: Vector = ram.read(address + BODY)?;
    for (value, axis) in position[..3].iter_mut().zip(pulse.direction) {
        *value += axis * pulse.speed;
    }
    position[3] = pulse.direction[3];
    ram.write(address + BODY, bytes_of(&position))
}

fn direction(
    ram: &mut Memory<'_>,
    actor: u32,
    kind: u32,
    point: Vector,
    projection: u32,
) -> Result<Vector> {
    let [pitch, yaw, _, _] = ram.read::<Vector>(actor + MODEL_ROTATION)?;
    let axis = if kind == FIRE {
        heading(yaw)
    } else if kind == EM08 {
        if ram.read::<u32>(actor + 800)? & 0x200 == 0 {
            heading(yaw)
        } else {
            let matrix = math::pitch_yaw(pitch, yaw);
            ram.write(projection, bytes_of(&matrix))?;
            Vec3::from_slice(&math::transform(&matrix, [0., 0., -1., 0.]))
        }
    } else if kind == BS04 && crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?) {
        normalize(heading(yaw))
    } else {
        let target = ram.read::<u32>(actor + TARGET)?;
        let aim = normalize(model::joint(ram, target + MODEL, 9)? - Vec3::from_slice(&point));
        if kind == EM11 {
            let mut axis = heading(yaw);
            axis.y = aim.y;
            axis
        } else {
            aim
        }
    };
    Ok(axis.extend(1.).to_array())
}

fn discharge<S>(host: &mut Host<S>, ram: &Memory<'_>, actor: u32) -> Result<(Vector, Vector)> {
    let muzzle = model::joint_point(ram, actor + MODEL, 12)?;
    let target = ram.read::<u32>(actor + TARGET)?;
    let axis = if !crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?) && target != 0 {
        let joint = host.rng.below(29) as u32 + 1;
        let point = model::joint(ram, target + MODEL, joint)?;
        normalize(point - Vec3::from_slice(&muzzle))
    } else {
        heading(ram.read(actor + MODEL_ROTATION + 4)?)
    };
    // normalizeIntoXYZ leaves the spare stack component unwritten.
    Ok((muzzle, axis.extend(0.).to_array()))
}

impl Attack {
    fn sphere(damage: f32, radius: f32, height: f32, flags: u32) -> Self {
        Self {
            damage,
            radius,
            height,
            flags,
            shape: super::super::SPHERE.into(),
        }
    }
}

fn blast(
    ram: &Memory<'_>,
    actor: u32,
    large: bool,
    body: &mut Record,
    pulse: &mut Pulse,
) -> Result<()> {
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    if large || ram.read::<u16>(actor + MODEL + 216)? == 43 {
        body.position = model::joint_point(ram, actor + MODEL, 0)?;
        let distance = if large { 50. } else { 25. };
        body.position[0] -= body.rotation[1].sin() * distance;
        body.position[2] -= body.rotation[1].cos() * distance;
    } else {
        body.position = model::joint_point(ram, actor + MODEL, 6)?;
    }
    let (damage, radius) = if large { (100., 300.) } else { (50., 35.) };
    body.attack(Attack::sphere(damage, radius, 0., 0xc90090));
    body.modes[0] = 0;
    pulse.owner = 0;
    pulse.direction = [0., 0., 0., 1.];
    Ok(())
}

fn launch<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, kind, value, context]: [u32; 4],
) -> Result<u32> {
    let [projection, pal, split, origin, axis] = ram.read::<[u32; 5]>(context)?;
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
        body.attack(Attack {
            damage: 10.,
            radius: 10.,
            height: -10.,
            flags: 0x80001,
            shape: super::super::CYLINDER.into(),
        });
        body.modes[0] = 0;
    } else if matches!(kind, BLAST | LARGE) {
        blast(ram, actor, kind == LARGE, &mut body, &mut pulse)?;
    } else {
        body.rotation = ram.read(actor + MODEL_ROTATION)?;
        body.position = model::joint_point(ram, actor + MODEL, value)?;
        pulse.direction = direction(ram, actor, kind, body.position, projection)?;
        pulse.speed = match (kind, pal != 0) {
            (FIRE, true) => 12.,
            (FIRE, false) => 10.,
            (_, true) => 36.,
            (_, false) => 30.,
        };
        body.attack(match kind {
            FIRE => Attack::sphere(4., 10., 0., 0xc00000),
            BS04 => Attack::sphere(10., 10., 0., 0x800000),
            EM11 => Attack::sphere(10., 10., 0., 0x800100),
            _ => Attack::sphere(10., 10., -10., 0x800000),
        });
        if kind == EM08 && split != 0 {
            body.modes[0] = 0;
        }
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(match kind {
                EM08 => op::StepEm08Shot,
                EM25 => op::StepEm25Shot,
                BS04 => op::StepBs04Shot,
                DISCHARGE => op::StepJointDischarge,
                FIRE => op::StepFirePulse,
                EM11 => op::StepEm11Shot,
                BLAST | LARGE => op::StepGuardBlast,
                _ => unreachable!(),
            }),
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
            label: match kind {
                DISCHARGE => *b"ge_h",
                FIRE => *b"FIRE",
                EM11 => *b"SYAK",
                BLAST | LARGE => *b"SHOT",
                _ => *b"FMGB",
            },
        },
    )?;
    body.serial = host.actors.serial();
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

const REMOVE: u32 = 1;
const RETIRE: u32 = 2;
const IMPACT: u32 = 4;
const BOSS_IMPACT: u32 = 8;

impl Pulse {
    fn trace<S>(
        &mut self,
        host: &mut Host<S>,
        body: &mut Record,
        step: Vector,
        exclude: u32,
        gun: bool,
    ) -> Option<Vec3> {
        if !gun && self.hit != 0 {
            return Some(Vec3::from_slice(&body.position));
        }
        self.move_until_hit(host, body, step, exclude, gun)
    }

    fn move_until_hit<S>(
        &mut self,
        host: &mut Host<S>,
        body: &mut Record,
        step: Vector,
        exclude: u32,
        gun: bool,
    ) -> Option<Vec3> {
        let start = Vec3::from_slice(&body.position);
        let delta = Vec3::from_slice(&step);
        if let Some(hit) = host
            .collision
            .shot_hit(start, delta, body.radius, 0xffffff, exclude)
        {
            return Some(hit);
        }
        let next = start + delta;
        body.position = next.extend(step[3]).to_array();
        self.distance += self.speed;
        let landed = next.y >= host.terrain.height(next, false).0;
        landed.then(|| if gun { next - delta } else { next })
    }
}

fn fly<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    kind: u32,
    ending: bool,
) -> Result<u32> {
    let gun = kind == DISCHARGE;
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    if ending || pulse.phase >= 4 {
        if !gun {
            return Ok(REMOVE | RETIRE);
        }
        pulse.phase = 0;
        ram.write(id, bytes_of(&callback(op::ReleaseShot)))?;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(0);
    }
    if pulse.phase == 0 {
        pulse.phase = 1;
        if kind == BS04 {
            host.audio.actor_sound(
                ram,
                host.layout.players,
                ram.read(host.layout.stage)?,
                0xc84,
                id,
            )?;
        }
    }
    if kind == BLAST && pulse.phase == 1 {
        let timer = pulse.timer;
        pulse.timer = pulse.timer.wrapping_add(1);
        if timer < 10 {
            ram.write(id + PULSE, bytes_of(&pulse))?;
            return Ok(0);
        }
        pulse.phase = 2;
    }
    let range = match kind {
        FIRE => 200.,
        EM08 | EM11 => 800.,
        BS04 => 2400.,
        _ => 2000.,
    };
    let mut delta = Vec3::from_slice(&pulse.direction) * pulse.speed;
    let expanding = kind == FIRE && pulse.phase == 1;
    if pulse.phase == 1 && pulse.distance >= range {
        pulse.phase = 2;
    } else if pulse.phase == 2 && gun {
        delta.y = pulse.speed;
    }
    if pulse.phase == 3 || (!gun && !expanding && pulse.phase == 2) {
        let result = if pulse.phase == 2 { REMOVE } else { 0 };
        pulse.phase += 1;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(result);
    }
    let mut body: Record = ram.read(id + BODY)?;
    let start = Vec3::from_slice(&body.position);
    if expanding {
        body.position = (start + delta).extend(pulse.direction[3]).to_array();
        pulse.distance += pulse.speed;
        body.radius += 4.;
        ram.write(id + BODY, bytes_of(&body))?;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(0);
    }
    let exclude = if kind == EM25 { 0x800010 } else { 0x800000 };
    let step = delta.extend(pulse.direction[3]).to_array();
    let hit = pulse.trace(host, &mut body, step, exclude, gun);
    ram.write(id + BODY, bytes_of(&body))?;
    let Some(point) = hit else {
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(0);
    };
    if kind == BS04 && pulse.hit == 0 {
        pulse.hit = 1;
    }
    if gun {
        host.stop_gun_trails = true;
    }
    let origin = point.extend(1.).to_array();
    if kind == EM11 {
        impact::start(host, ram, origin)?;
    } else {
        gun::impact(host, ram, origin, false)?;
    }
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

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
) -> Result<()> {
    let end = ram.read::<u32>(host.sky_data.signals)? & 1;
    let action = match service {
        op::StepWeaponWave | op::StepBloodPulse => {
            let pal = ram.read::<u32>(host.layout.flags)? & 0x08000000;
            let args = [id, end, pal, 0];
            let action = if service == op::StepWeaponWave {
                wave::step(&mut host.collision, ram, args)?
            } else {
                blood::step(ram, args)?
            };
            if action == 2 { REMOVE | RETIRE } else { action }
        }
        op::ReleaseShot => release(ram, id)?,
        _ => fly(host, ram, id, service - op::StepEm08Shot, end != 0)?,
    };
    if action & (IMPACT | BOSS_IMPACT) != 0 {
        let cue = if action & IMPACT != 0 { 0xc36 } else { 0xc38 };
        host.audio.actor_sound(
            ram,
            host.layout.players,
            ram.read(host.layout.stage)?,
            cue,
            id,
        )?;
    }
    if action & REMOVE != 0 {
        host.bodies
            .lists(ram, &mut host.pool, op::BodyActor, [id, 0, 0, 0])?;
    }
    if action & RETIRE != 0 {
        Tasks::destroy(ram, id)?;
    }
    Ok(())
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
        op::AttackBody => {
            let [id, owner, attack, _] = args;
            let mut body: Record = ram.read(id + BODY)?;
            body.attack(ram.read(attack)?);
            ram.write(id + BODY, bytes_of(&body))?;
            ram.write(id + PULSE + 16, bytes_of(&owner))?;
            Ok(0)
        }
        op::CounterBody..=op::StepCounterCircle => counter::request(host, ram, op, args),
        op::CastSpell | op::StepSpell => spells::request(host, ram, op, args),
        op::CastCharm => charm::cast(host, ram, args),
        op::StepCharmShot => charm::step(host, ram, args),
        op::CreateHadou => hadou::create(host, ram, args),
        op::FlyHadou => hadou::fly(host, ram, args),
        op::StartWeaponWave | op::StartBloodPulse | op::FireShot => {
            let id = match op {
                op::StartWeaponWave => wave::create(host, ram, args)?,
                op::StartBloodPulse => blood::create(host, ram, args)?,
                _ => launch(host, ram, args)?,
            };
            if id != 0 {
                host.bodies
                    .lists(ram, &mut host.pool, op::BodyActor, [id, 1, 0, 0])?;
            }
            Ok(id)
        }
        op::StepEm09Cloud => spirit::step(host, ram, args),
        op::ShootHeld => shoot_held(host, ram, args[0], args[1]),
        op::HeldImpact => {
            let [shooter, victim, queue, _] = args;
            gun::impact(host, ram, model::joint_point(ram, victim + MODEL, 1)?, true)?;
            health::show_nonplayer(ram, victim, shooter, queue)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

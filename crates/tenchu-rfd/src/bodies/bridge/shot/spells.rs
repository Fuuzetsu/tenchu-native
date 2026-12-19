//! BS00 and BS16 spell bodies. The ring and both waves are emitters.
//! They schedule new attacks at their current position before moving.
use super::*;

const ICE: u32 = 0;
const THUNDER: u32 = 1;
const WAVE: u32 = 2;
const RING: u32 = 3;
const ROCK: u32 = 4;
const CURVE: u32 = 5;
const QUAKE: u32 = 6;
const POISON: u32 = 7;
const LABELS: [[u8; 4]; 8] = [
    *b"T_IC", *b"T_TN", *b"T_ER", *b"BS02", *b"T_ER", *b"T1_E", *b"BS01", *b"BS02",
];
const REGISTER: u32 = 4;
const CREATE_ICE: u32 = 8;
const SHATTER: u32 = 16;
const BOULDER: u32 = 32;
const CIRCLE: u32 = 64;
const SPARK: u32 = 128;
const ICE_SOUND: u32 = 256;
const ROCK_SOUND: u32 = 512;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    callbacks: u32,
    pal: u32,
    end: u32,
    spawn: u32,
    point: Vector,
}

fn cylinder(damage: f32, radius: f32, flags: u32) -> Attack {
    Attack {
        damage,
        radius,
        height: -200.,
        flags,
        shape: 2,
    }
}

impl Scene {
    fn spawn<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        kind: u32,
        mut body: Record,
        p: Pulse,
    ) -> Result<u32> {
        let label = *LABELS.get(kind as usize).ok_or("Unknown RFD spell")?;
        let callback = ram.read(self.callbacks + kind * 4)?;
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                label,
                alternate: 0,
                group: 2,
                priority: 9300,
                size: PULSE + size_of::<Pulse>() as u32,
            },
        )?;
        self.spawn = id;
        let mut flags = 0;
        if !matches!(kind, WAVE | CURVE) {
            body.attack(match kind {
                ICE => Attack::sphere(30., 10., 0., 0x800000),
                THUNDER => cylinder(15., 100., 0x800090),
                ROCK => cylinder(20., 50., 0x800082),
                RING => Attack::sphere(15., 100., -200., 0),
                QUAKE => cylinder(25., 200., 0x800004),
                POISON => Attack::sphere(10., 10., 0., 0x800100),
                _ => unreachable!(),
            });
            body.serial = host.actors.serial();
            if kind != RING {
                flags |= REGISTER;
            }
            if kind == ICE {
                flags |= CREATE_ICE;
            }
        }
        ram.write(id + BODY, bytes_of(&body))?;
        ram.write(id + PULSE, bytes_of(&p))?;
        Ok(flags)
    }

    fn cast<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        owner: u32,
        kind: u32,
        angle: f32,
    ) -> Result<u32> {
        let mut body = Record {
            position: ram.read(owner + MODEL + 112)?,
            rotation: ram.read(owner + MODEL_ROTATION)?,
            ..Record::zeroed()
        };
        let mut p = Pulse {
            owner,
            direction: [0., 0., 0., 1.],
            ..Pulse::zeroed()
        };
        if matches!(kind, ICE | THUNDER | WAVE) {
            p.direction = heading(angle).extend(1.).to_array();
        }
        match kind {
            ICE => body.position = model::joint_point(ram, owner + MODEL, 1)?,
            THUNDER => body.position = ram.read(owner + BODY)?,
            WAVE | CURVE => {
                let profile = ram.read::<u32>(owner + 816)?;
                [body.radius, body.height] = ram.read(profile + 36)?;
                body.category = 13000;
                body.modes[0] = 1;
                body.flags = 5;
                if kind == CURVE {
                    body.flags = 4;
                    p.direction[1] = angle;
                }
            }
            QUAKE => {
                let delta = heading(body.rotation[1]).extend(1.).to_array();
                let origin = ram.read::<Vector>(owner + BODY)?;
                body.position = std::array::from_fn(|i| delta[i] + origin[i]);
            }
            POISON => {
                body.position = model::joint_point(ram, owner + MODEL, 10)?;
                p.direction = heading(body.rotation[1]).extend(1.).to_array();
                p.speed = if self.pal != 0 { 12. } else { 10. };
            }
            RING => {}
            _ => return Err("Invalid RFD spell emitter".into()),
        }
        self.spawn(host, ram, kind, body, p)
    }

    fn child<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        kind: u32,
        owner: u32,
        rotation: Vector,
    ) -> Result<u32> {
        let body = Record {
            position: self.point,
            rotation,
            ..Record::zeroed()
        };
        self.spawn(
            host,
            ram,
            kind,
            body,
            Pulse {
                owner,
                ..Pulse::zeroed()
            },
        )
    }

    fn wave<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        body: &mut Record,
        p: &mut Pulse,
        curve: bool,
    ) -> Result<u32> {
        if self.end != 0 || p.phase >= 2 {
            return Ok(RETIRE);
        }
        if p.phase == 0 {
            p.timer = 0;
            p.speed = if self.pal != 0 { 12. } else { 10. };
            if curve {
                p.direction[0] = 0.08726647;
            }
            p.phase = 1;
        }
        let axis = if curve {
            let v = heading(p.direction[1]);
            p.direction[1] += math::wrap(p.direction[0]);
            p.direction[0] *= 0.98;
            v
        } else {
            Vec3::from_slice(&p.direction)
        };
        p.timer = p.timer.wrapping_add(1);
        let mut flags = 0;
        if p.timer % 12 == 0 {
            self.point = body.position;
            flags = self.child(host, ram, ROCK, p.owner, body.rotation)? | BOULDER;
        }
        if p.distance < if curve { 800. } else { 2000. } {
            advance(body, p, axis * p.speed);
        } else {
            p.phase = 2;
        }
        Ok(flags)
    }

    fn ring_point(&mut self, body: &Record, index: i16) {
        let angle = f32::from(index) * 45. * 0.017453292;
        let p = heading(angle) * 500. + Vec3::from_slice(&body.position);
        self.point = p.extend(body.position[3]).to_array();
    }

    fn ring<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        body: &Record,
        p: &mut Pulse,
    ) -> Result<u32> {
        if self.end != 0 || p.phase > 3 {
            return Ok(RETIRE);
        }
        let interval = if self.pal != 0 { 6 } else { 8 };
        if p.phase == 0 {
            p.timer = 0;
            p.phase = 1;
        }
        let mut flags = 0;
        // The eight warnings and the eight strikes share a signed ring
        // index in the slot used as the trigger flag by other pulses.
        if p.phase == 1 {
            self.ring_point(body, p.triggered);
            p.phase = 2;
            flags = CIRCLE;
        }
        p.timer = p.timer.wrapping_add(1);
        if p.phase == 2 {
            if p.timer >= interval {
                p.triggered += 1;
                p.timer = 0;
                if p.triggered < 8 {
                    p.phase = 1;
                } else {
                    p.triggered = 0;
                    p.phase = 3;
                }
            }
        } else if p.timer % interval == 0 {
            self.ring_point(body, p.triggered);
            flags = self.child(host, ram, THUNDER, p.owner, body.rotation)? | SPARK;
            p.triggered += 1;
            if p.triggered >= 8 {
                p.phase = 4;
            }
        }
        Ok(flags)
    }
}

fn advance(body: &mut Record, p: &mut Pulse, delta: Vec3) {
    body.position = (Vec3::from_slice(&body.position) + delta)
        .extend(1.)
        .to_array();
    p.distance += p.speed;
}

fn strike<S>(
    host: &mut Host<S>,
    scene: &Scene,
    kind: u32,
    body: &mut Record,
    p: &mut Pulse,
    resume: bool,
) -> u32 {
    if scene.end != 0 || p.phase >= 4 {
        return REMOVE | RETIRE | if kind == ICE { SHATTER } else { 0 };
    }
    if p.phase >= 2 {
        p.phase += 1;
        return if p.phase == 3 { REMOVE } else { 0 };
    }
    let pal = scene.pal != 0;
    if p.phase == 0 {
        if !resume {
            match kind {
                ICE => return ICE_SOUND,
                ROCK => return ROCK_SOUND,
                _ => {}
            }
        }
        p.phase = 1;
        p.timer = 0;
        if kind == ICE {
            p.speed = if pal { 18. } else { 15. };
        }
    }
    match kind {
        POISON => {
            if p.distance >= 200. {
                p.phase = 2;
            }
            advance(body, p, Vec3::from_slice(&p.direction) * p.speed);
            body.radius += 4.;
        }
        ICE => {
            if p.distance >= 2000. {
                p.phase = 3;
                return REMOVE;
            }
            let delta = Vec3::from_slice(&p.direction) * p.speed;
            if p.trace(host, body, delta.extend(1.).to_array(), 0x800000, false)
                .is_some()
            {
                p.hit = 1;
                p.phase = 3;
                return REMOVE | SHATTER;
            }
        }
        _ => {
            let limit = match kind {
                ROCK => {
                    body.height += 6.;
                    if pal { 26 } else { 32 }
                }
                QUAKE => {
                    if pal {
                        25
                    } else {
                        30
                    }
                }
                _ => {
                    if pal {
                        8
                    } else {
                        10
                    }
                }
            };
            p.timer = p.timer.wrapping_add(1);
            if p.timer >= limit || p.hit != 0 {
                p.phase = 3;
                return REMOVE;
            }
        }
    }
    0
}

pub(super) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [id, kind, arg, world]: [u32; 4],
) -> Result<u32> {
    let mut scene = ram.read::<Scene>(world)?;
    let flags = if op == op::CastSpell {
        scene.cast(host, ram, id, kind, f32::from_bits(arg))?
    } else {
        let mut body = ram.read::<Record>(id + BODY)?;
        let mut p = ram.read::<Pulse>(id + PULSE)?;
        let flags = match kind {
            RING => scene.ring(host, ram, &body, &mut p)?,
            WAVE | CURVE => scene.wave(host, ram, &mut body, &mut p, kind == CURVE)?,
            _ => strike(host, &scene, kind, &mut body, &mut p, arg != 0),
        };
        ram.write(id + BODY, bytes_of(&body))?;
        ram.write(id + PULSE, bytes_of(&p))?;
        flags
    };
    if flags & (REGISTER | BOULDER | SPARK | CIRCLE) != 0 {
        ram.write(world, bytes_of(&scene))?;
    }
    Ok(flags)
}

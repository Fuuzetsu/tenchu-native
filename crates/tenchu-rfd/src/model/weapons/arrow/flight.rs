//! Arrows face their velocity after drag. Fire arrows face it before
//! drag and wait one more callback to burst on a scenery hit.
use super::*;
use crate::{host::Host, model::weapons::FIRE};

const TIMER: u32 = 166;
const EMBEDDING: u32 = 584;
const DISTANCE: u32 = 596;
const CONTACT: u32 = 140;
const SOURCE: u32 = 144;
const BODY: u32 = 32;
const COUNT: u32 = 36;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    master: u32,
    embed: u32,
    burst: u32,
    cancel: u32,
    display: u32,
    resources: u32,
    shutdown: u32,
    projection: u32,
    index: u32,
    sound: u32,
    point: [f32; 4],
    registration: i32,
    flash: u32,
    explosion: u32,
}

fn countdown(ram: &mut Memory<'_>, id: u32) -> Result<i16> {
    let timer = ram.read::<i16>(id + TIMER)?;
    ram.write(id + TIMER, bytes_of(&timer.wrapping_sub(1)))?;
    Ok(timer)
}

fn advance(ram: &mut Memory<'_>, id: u32, timer: i16) -> Result<()> {
    let phase = ram.read::<u16>(id + PHASE)?;
    ram.write(id + PHASE, bytes_of(&phase.wrapping_add(1)))?;
    ram.write(id + TIMER, bytes_of(&timer))
}

fn register(ram: &mut Memory<'_>, id: u32, enabled: bool) -> Result<()> {
    let flags = ram.read::<u32>(id + FLAGS)?;
    ram.write(id + FLAGS, bytes_of(&(flags & !1 | u32::from(enabled))))
}

pub(in crate::model::weapons) fn ready(ram: &mut Memory<'_>, id: u32) -> Result<u32> {
    if ram.read::<u16>(id + PHASE)? == 0 && countdown(ram, id)? < 0 {
        register(ram, id, true)?;
        ram.write(id + PHASE, bytes_of(&1u16))?;
        return Ok(1);
    }
    Ok(0)
}

fn render_flags(ram: &Memory<'_>, id: u32) -> Result<u32> {
    let parent = ram.read::<u32>(id + PARENT)?;
    if parent == 0 {
        Ok(0)
    } else {
        ram.read(parent + RENDER)
    }
}

pub(in crate::model::weapons) fn draw(
    ram: &mut Memory<'_>,
    [id, bounds, shutdown, cancel]: [u32; 4],
) -> Result<u32> {
    if shutdown != 0 || render_flags(ram, id)? & 0x400 != 0 {
        ram.write(id, bytes_of(&cancel))?;
        return Ok(0);
    }
    if render_flags(ram, id)? & 0x200 != 0 {
        return Ok(0);
    }
    model::submit::update_bounds(ram, id + MODEL, bounds)?;
    model::motion::step::reset(ram, id + MODEL)?;
    Ok(1)
}

fn closest(ram: &mut Memory<'_>, id: u32, body: u32) -> Result<u16> {
    if ram.read::<i16>(body + 132)? >= 10000 {
        return Ok(0);
    }
    let parent = body + 160;
    let at = Vec3::from_array(ram.read(id + BODY)?);
    let mut best = 1_000_000f32;
    let mut index = 0;
    for joint in 8..ram.read::<u16>(parent + 362)? {
        let point = model::joint_point(ram, parent, u32::from(joint))?;
        let distance = Vec3::from_slice(&point).distance_squared(at);
        if distance < best {
            ram.write(id + TARGET, bytes_of(&point))?;
            best = distance;
            index = joint;
        }
    }
    ram.write(id + DISTANCE, bytes_of(&best))?;
    if index != 0 {
        ram.write(id + PARENT, bytes_of(&parent))?;
        ram.write(id + JOINT, bytes_of(&index))?;
    }
    Ok(index)
}

fn drag(ram: &mut Memory<'_>, id: u32, velocity: &mut [f32; 4]) -> Result<()> {
    for v in &mut velocity[..3] {
        *v *= 0.9998;
    }
    velocity[1] += 0.09;
    ram.write(id + VELOCITY, bytes_of(velocity))
}

fn position(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    let p = ram.read::<[f32; 4]>(id + POSITION)?;
    ram.write(id + TRANSFORM + 48, bytes_of(&p))
}

fn fade(ram: &mut Memory<'_>, id: u32, cancel: u32) -> Result<bool> {
    if countdown(ram, id)? < 0 {
        ram.write(id, bytes_of(&cancel))?;
        return Ok(false);
    }
    let alpha = ram.read::<f32>(id + MODEL + 172)?;
    ram.write(id + MODEL + 172, bytes_of(&(alpha * 0.68)))?;
    Ok(true)
}

impl Scene {
    fn trace<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        id: u32,
        velocity: Vec3,
        mut end: [f32; 4],
        sound: bool,
    ) -> Result<bool> {
        let step = velocity * 2.5;
        let p = Vec3::from_array(ram.read(id + POSITION)?);
        let basis: Matrix = ram.read(id + TRANSFORM)?;
        ram.write(self.projection, bytes_of(&basis))?;
        end[3] = 1.;
        let offset = Vec3::from_slice(&math::transform(&basis, end));
        let start = offset + (p - step);
        let hit = host
            .collision
            .arrow_hit(ram, self.index, start, step, ram.read(id + 64)?)?;
        let hit = if hit {
            if sound {
                self.sound = 19;
            }
            true
        } else {
            if start.y > 100. {
                ram.write(id + BODY, bytes_of(&start.extend(1.).to_array()))?;
                return Ok(true);
            }
            let terrain = host
                .terrain
                .triangle_side(start)
                .is_some_and(|side| side != 1);
            if sound && terrain {
                self.sound = 18;
            }
            terrain
        };
        self.point = start.extend(1.).to_array();
        ram.write(id + BODY, bytes_of(&(offset + p).extend(1.).to_array()))?;
        Ok(hit)
    }

    fn socket(&self, ram: &Memory<'_>, id: u32, mode: u16, axes: Matrix) -> Result<Matrix> {
        model::motion::step::socket(
            ram,
            ram.read(id + MODEL + 68)?,
            u32::from(ram.read::<u16>(id + MODEL + 220)?),
            [self.display, self.resources, u32::from(mode)],
            axes,
        )
    }

    fn embed(&mut self, ram: &mut Memory<'_>, id: u32, axes: Matrix) -> Result<()> {
        self.sound = 17;
        self.point = ram.read(id + BODY)?;
        ram.write(id + PHASE, &[0; 2])?;
        ram.write(id, bytes_of(&self.embed))?;
        let parent = ram.read::<u32>(id + PARENT)?;
        ram.write(id + MODEL + 68, bytes_of(&parent))?;
        let p = Vec3::from_array(ram.read(id + POSITION)?);
        let target = ram.read::<[f32; 4]>(id + TARGET)?;
        let inset = if ram.read::<f32>(id + DISTANCE)? > 400. {
            0.35
        } else {
            0.7
        };
        let delta = (p - Vec3::from_slice(&target)) * inset;
        ram.write(id + POSITION, bytes_of(&delta.extend(target[3]).to_array()))?;
        ram.write(id + TARGET, bytes_of(&ORIGIN))?;
        let mut basis = self.socket(ram, id, 0, axes)?;
        basis[3] = ORIGIN;
        position(ram, id)?;
        let local = math::multiply(
            ram.read(id + TRANSFORM)?,
            math::inverse(&basis).unwrap_or(basis),
        );
        let joint = ram.read::<u32>(id + MODEL + 40)?;
        ram.write(joint + 80, bytes_of(&local))?;
        let index = if self.master != 0 {
            let n = ram.read::<i32>(self.master + COUNT)?;
            ram.write(self.master + COUNT, bytes_of(&n.wrapping_add(1)))?;
            n as i16
        } else {
            1
        };
        ram.write(id + EMBEDDING, bytes_of(&index))?;
        ram.write(id + TIMER, bytes_of(&180i16))
    }

    fn embedded(&self, ram: &mut Memory<'_>, id: u32, axes: Matrix) -> Result<bool> {
        if render_flags(ram, id)? & 0x400 != 0 {
            ram.write(id, bytes_of(&self.cancel))?;
            return Ok(false);
        }
        if self.shutdown == 0 {
            match ram.read::<u16>(id + PHASE)? {
                0 => {
                    let index = i32::from(ram.read::<i16>(id + EMBEDDING)?);
                    if index + 4 < ram.read::<i32>(self.master + COUNT)? || countdown(ram, id)? <= 0
                    {
                        advance(ram, id, 10)?;
                    }
                }
                1 if countdown(ram, id)? < 0 => advance(ram, id, 30)?,
                2 if !fade(ram, id, self.cancel)? => return Ok(false),
                _ => {}
            }
            let basis = self.socket(ram, id, ram.read(id + MODEL + 218)?, axes)?;
            let joint = ram.read::<u32>(id + MODEL + 40)?;
            let transform = math::multiply(ram.read(joint + 80)?, basis);
            ram.write(id + TRANSFORM, bytes_of(&transform))?;
        }
        Ok(true)
    }

    fn unregister(&mut self, ram: &mut Memory<'_>, id: u32) -> Result<()> {
        self.registration = -1;
        register(ram, id, false)
    }

    fn burst<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>, id: u32) -> Result<()> {
        ram.write(id + CONTACT, &[0; 4])?;
        let phase = ram.read::<u16>(id + PHASE)?;
        if phase == 0 {
            ram.write(id + 76, bytes_of(&50f32))?;
            ram.write(id + 64, bytes_of(&10f32))?;
            ram.write(id + 137, &[3])?;
            let flags = ram.read::<u16>(id + 134)?;
            ram.write(id + 134, bytes_of(&(flags | 5)))?;
            ram.write(id + 152, bytes_of(&host.actors.serial()))?;
            self.explosion = 1;
            if ram.read::<u32>(id + FLAGS)? & 1 == 0 {
                self.registration = 1;
                register(ram, id, true)?;
            }
            advance(ram, id, 8)?;
        }
        if phase <= 1 {
            let radius = ram.read::<f32>(id + 64)?;
            ram.write(id + 64, bytes_of(&(radius + 20.)))?;
            if countdown(ram, id)? < 0 {
                self.unregister(ram, id)?;
                ram.write(id, bytes_of(&self.cancel))?;
            }
        }
        Ok(())
    }

    fn impact<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        id: u32,
        contact: u32,
        velocity: [f32; 4],
        end: [f32; 4],
    ) -> Result<bool> {
        if contact == 0 {
            if !self.trace(host, ram, id, Vec3::from_slice(&velocity), end, false)? {
                return Ok(false);
            }
            let p = Vec3::from_array(ram.read(id + POSITION)?);
            let previous = p - Vec3::from_slice(&velocity);
            ram.write(
                id + POSITION,
                bytes_of(&previous.extend(velocity[3]).to_array()),
            )?;
            ram.write(id + 4, &[0; 4])?;
        }
        ram.write(id, bytes_of(&self.burst))?;
        ram.write(id + PHASE, &[0; 2])?;
        if contact != 0 {
            self.burst(host, ram, id)?;
        }
        ram.write(id + SOURCE, &[0; 4])?;
        let fire = ram.read::<u32>(id + FIRE)?;
        ram.write(fire + 54, bytes_of(&1i16))?;
        Ok(true)
    }

    fn fly<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        id: u32,
        fire: bool,
    ) -> Result<bool> {
        let preset = ram.read::<u16>(id + 164)?;
        let end = host
            .files
            .weapons
            .get(usize::from(preset))
            .ok_or("Invalid RFD arrow profile")?
            .end;
        match ram.read::<u16>(id + PHASE)? {
            0 | 1 => {
                let mut v = ram.read::<[f32; 4]>(id + VELOCITY)?;
                let next = Vec3::from_array(ram.read(id + POSITION)?) + Vec3::from_slice(&v);
                ram.write(id + POSITION, bytes_of(&next.extend(v[3]).to_array()))?;
                if !fire {
                    drag(ram, id, &mut v)?;
                }
                let rotation = angles(Vec3::from_slice(&v))
                    .extend(0.)
                    .extend(0.)
                    .to_array();
                ram.write(id + ROTATION, bytes_of(&rotation))?;
                let basis = math::pitch_yaw(rotation[0], rotation[1]);
                ram.write(id + TRANSFORM, bytes_of(&basis))?;
                let contact = ram.read::<u32>(id + CONTACT)?;
                if fire {
                    if self.impact(host, ram, id, contact, v, end)? {
                        return Ok(false);
                    }
                    drag(ram, id, &mut v)?;
                } else if ram.read::<u32>(id + SOURCE)? != 0 && ram.read::<i8>(id + 138)? == 1 {
                    ram.write(id + 136, &[0; 2])?;
                    advance(ram, id, 10)?;
                    self.flash = 1;
                } else if contact != 0 && contact != ram.read::<u32>(id + OWNER)? {
                    let joint = closest(ram, id, contact)?;
                    ram.write(id + MODEL + 220, bytes_of(&joint))?;
                    if joint == 0 {
                        advance(ram, id, 10)?;
                        self.flash = 1;
                    } else {
                        self.embed(ram, id, host.files.rig.tables.axes)?;
                    }
                    self.unregister(ram, id)?;
                } else if self.trace(host, ram, id, Vec3::from_slice(&v), end, true)? {
                    advance(ram, id, 10)?;
                    self.unregister(ram, id)?;
                    self.flash = 2;
                }
            }
            2 if !fire && countdown(ram, id)? < 0 => advance(ram, id, 30)?,
            3 if !fire && !fade(ram, id, self.cancel)? => return Ok(false),
            _ => {}
        }
        position(ram, id)?;
        if fire {
            let basis: Matrix = ram.read(id + TRANSFORM)?;
            ram.write(self.projection, bytes_of(&basis))?;
            ram.write(id + BODY, bytes_of(&math::transform(&basis, end)))?;
            ram.write(id + CONTACT, &[0; 4])?;
        }
        Ok(true)
    }
}

pub(in crate::model::weapons) fn update<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, kind, context, _]: [u32; 4],
) -> Result<u32> {
    let mut scene: Scene = ram.read(context)?;
    let draw = match kind {
        0 | 1 => scene.fly(host, ram, id, kind == 1)?,
        2 => scene.embedded(ram, id, host.files.rig.tables.axes)?,
        3 => {
            scene.burst(host, ram, id)?;
            false
        }
        _ => unreachable!(),
    };
    ram.write(context, bytes_of(&scene))?;
    Ok(u32::from(draw))
}

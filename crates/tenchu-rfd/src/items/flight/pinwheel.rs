//! Pinwheels have independent tasks for the explosive and its spinning blade.
//! Attaching to a character saves a tilted transform in the nearest joint's space.
use super::*;
use crate::{
    math::{self, Matrix},
    model::{self, submit::attach},
};
use std::f32::consts::FRAC_PI_3;

const GRAVITY: u32 = 708;
const PARENT: u32 = MODEL + 68;
const PARENT_JOINT: u32 = MODEL + 220;
const MATRIX: u32 = MODEL + 288;
const ORIGIN: [f32; 4] = [0., 0., 0., 1.];

fn local(ram: &Memory<'_>, item: u32) -> Result<u32> {
    Ok(ram.read::<u32>(item + MODEL + 40)? + 80)
}

fn embedded(
    ram: &mut Memory<'_>,
    item: u32,
    axes: Matrix,
    display: u32,
    blade: bool,
) -> Result<()> {
    let parent = ram.read(item + PARENT)?;
    let joint = ram.read::<u16>(item + PARENT_JOINT)?;
    let world = model::attachment(ram, parent, u32::from(joint), display, axes)?;
    let mut basis = math::multiply(ram.read(local(ram, item)?)?, world);
    if blade {
        let angle = ram.read(item + ROTATION + 4)?;
        basis = math::multiply(math::rotation_y(angle), basis);
    }
    ram.write(item + MATRIX, bytes_of(&basis))
}

impl Flight<'_, '_> {
    fn stick(&mut self) -> Result<bool> {
        let source = self.read::<u32>(144)?;
        if source != 0 && self.read::<i8>(138)? == 0 {
            if source == self.read::<u32>(OWNER)? {
                return Ok(false);
            }
            let category = self.ram.read::<i16>(source + CATEGORY)?;
            let target = source + 160;
            if matches!(category,1..=4|100..=9999)
                && let Some(hit) =
                    model::closest_joint(self.ram, target, Vec3::from_array(self.read(POSITION)?))?
            {
                let p = Vec3::from_array(self.read(HEAD)?);
                let offset = (p - Vec3::from_slice(&hit.point)) * model::inset(hit.distance);
                let delta = offset.extend(1.).to_array();
                self.write(HEAD, delta)?;
                attach(self.ram, self.item + MODEL, target, hit.index, 0)?;
                self.write(HIT_BODY, source)?;
                let mut socket = model::attachment(
                    self.ram,
                    target,
                    u32::from(hit.index),
                    self.frame.display,
                    self.axes,
                )?;
                socket[3] = ORIGIN;
                let mut transform: Matrix = self.read(MATRIX)?;
                transform[3] = delta;
                let inverse = math::inverse(&socket).unwrap_or(socket);
                let tilted = math::multiply(transform, math::rotation_x(-FRAC_PI_3));
                self.write(MATRIX, tilted)?;
                let basis = math::multiply(tilted, inverse);
                self.ram
                    .write(local(self.ram, self.item)?, bytes_of(&basis))?;
                self.contact(true)?;
                self.flags(0, NO_SHADOW | ATTACHED)?;
                self.write(136, [0i8; 2])?;
                if lifetime::register(self.ram, self.actors, self.item, false)? {
                    self.effects |= UNREGISTER;
                }
            }
        }
        Ok(self.read::<u32>(HIT_BODY)? != 0)
    }

    fn move_wheel(&mut self) -> Result<()> {
        let hit = self.move_by(Vec3::from_array(self.read(STEP)?), 0.)?;
        if hit == 0 {
            self.write(
                STEP + 4,
                self.read::<f32>(STEP + 4)? + self.read::<f32>(GRAVITY)?,
            )?;
            let speed = self.read::<f32>(SPEED)? - 0.06;
            return self.write(SPEED, if 0. >= speed { 0. } else { speed });
        }
        let settle =
            hit & motion::FLOOR != 0 || self.read::<u32>(FLAGS)? & motion::SPECIAL_WALL == 0;
        if settle {
            self.schedule(self.frame.land_wheel)?;
            for at in [HEAD + 4, POSITION + 4] {
                self.write(at, self.read::<f32>(at)? - 10.)?;
            }
        } else {
            self.schedule(self.frame.bounce_wheel)?;
        }
        self.write(64, [10f32, -10.])?;
        if settle {
            self.activate(true)?;
        }
        Ok(())
    }

    fn aim_wheel(&mut self) -> Result<()> {
        self.flags(0, IGNORE_OWNER)?;
        self.write(64, [10f32, 20.])?;
        self.write(136, [2i8, 0])?;
        self.write(HIT_BODY, 0u32)?;
        self.write(SURFACE_NORMAL, [0f32; 4])?;
        self.write(POST, self.frame.pinwheel)?;
        self.register()?;
        self.write(HEAD, self.read::<[f32; 4]>(POSITION)?)?;
        let owner = self.read::<u32>(OWNER)?;
        let speed = if self.pal() { 28.8 } else { 24. };
        let speed = speed * aim::power(self.ram, owner)?;
        let rotation = self.ram.read::<[f32; 4]>(owner + 48)?;
        let yaw = wrap(rotation[1] + 0.05235988);
        self.write(ROTATION, rotation)?;
        let dir = aim::pinwheel(
            self.ram,
            self.motion.stage,
            self.motion.terrain,
            self.item,
            yaw,
            self.frame.views,
            self.frame.spacing,
        )?;
        self.write(TIMER, 0i16)?;
        self.start(dir, speed, dir.y * speed + 0.)?;
        self.write(GRAVITY, 0f32)
    }

    pub(super) fn wheel(&mut self, op: u32, phase: i16) -> Result<()> {
        match op {
            op::LaunchPinwheel => {
                match phase {
                    0 => self.aim_wheel()?,
                    1 if self.stick()? => return Ok(()),
                    1 => self.write(GRAVITY, self.read::<f32>(GRAVITY)? + 0.008)?,
                    _ => {}
                }
                self.horizontal(true)?;
                self.move_wheel()?;
                self.shot_rotation()?;
                self.effects |= DRAW | PROJECT;
            }
            op::BouncePinwheel => {
                match phase {
                    0 => {
                        self.write(GRAVITY, 0f32)?;
                        self.write(STEP, [0f32; 4])?;
                        self.write(PHASE, 1i16)?;
                    }
                    1 => self.write(GRAVITY, self.read::<f32>(GRAVITY)? + 0.008)?,
                    _ => {}
                }
                self.move_wheel()?;
                // The reference passes an unwritten direction. The portable build
                // resolves it to zero, including the signed zeros for yaw.
                let angles = crate::effects::flare::angles(Vec3::ZERO);
                self.write(ROTATION, [angles.x, angles.y, 0., 0.])?;
                self.effects |= DRAW | PROJECT;
            }
            op::LandPinwheel => {
                let parent = self.read::<u32>(PARENT)?;
                if parent == 0 {
                    if phase == 0 {
                        if self.read::<f32>(ROTATION)? > -0.3 {
                            self.write(ROTATION, FRAC_PI_3)?;
                        }
                        self.write(PHASE, 1i16)?;
                    }
                    self.check_support(self.frame.bounce_wheel)?;
                    self.effects |= DRAW;
                } else if self.ram.read::<u32>(parent + 212)? & 0x400 != 0 {
                    return retire(self.ram, self.item);
                } else {
                    self.effects |= EMBEDDED;
                }
                self.effects |= STAGGER;
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

const BASE: u32 = VELOCITY;
const SPIN: u32 = BASE + 8;
const GOAL: u32 = BASE + 4;
const HOLD: u32 = BASE + 12;
const RANGE: f32 = 0.34906587;
const STEP_SPEED: f32 = 0.0034906587;

fn spin(ram: &mut Memory<'_>, rng: &mut Random, item: u32) -> Result<()> {
    let mut remaining = ram.read::<i16>(item + HOLD)?;
    let mut goal = ram.read::<f32>(item + GOAL)?;
    if remaining <= 0 {
        remaining = (rng.below(40) + 40) as i16;
        goal = rng.unit() * RANGE;
        ram.write(item + GOAL, bytes_of(&goal))?;
    }
    let mut speed = ram.read::<f32>(item + SPIN)?;
    let change = goal - speed;
    if change > STEP_SPEED {
        speed += STEP_SPEED;
    } else if change < -STEP_SPEED {
        speed -= STEP_SPEED;
    } else {
        speed = goal;
        remaining -= 1;
    }
    let angle = wrap(ram.read::<f32>(item + ROTATION + 4)? + speed);
    ram.write(item + SPIN, bytes_of(&speed))?;
    ram.write(item + HOLD, bytes_of(&remaining))?;
    ram.write(item + ROTATION + 4, bytes_of(&angle))
}

fn mount(ram: &mut Memory<'_>, item: u32, base: u32) -> Result<()> {
    attach(
        ram,
        item + MODEL,
        ram.read(base + PARENT)?,
        ram.read(base + PARENT_JOINT)?,
        0,
    )
}

fn align(ram: &mut Memory<'_>, item: u32, base: u32) -> Result<()> {
    let pos = ram.read::<[f32; 4]>(base + HEAD)?;
    ram.write(item + HEAD, bytes_of(&pos))?;
    ram.write(item + POSITION, bytes_of(&pos))?;
    let pitch = wrap(ram.read(base + ROTATION)?);
    ram.write(item + ROTATION, bytes_of(&pitch))?;
    let roll = math::multiply(
        math::IDENTITY,
        math::rotation_y(ram.read(item + ROTATION + 4)?),
    );
    let tilt = math::multiply(roll, math::rotation_x(pitch));
    let axes = math::multiply(tilt, math::rotation_y(ram.read(base + ROTATION + 4)?));
    let mut shift = math::IDENTITY;
    shift[3][..3].copy_from_slice(&pos[..3]);
    ram.write(item + MATRIX, bytes_of(&math::multiply(axes, shift)))
}

pub(crate) fn blade(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    axes: Matrix,
    op: u32,
    [item, links, end, display]: [u32; 4],
) -> Result<u32> {
    if op == op::PosePinwheel {
        embedded(ram, item, axes, display, false)?;
        return Ok(0);
    }
    let [tick, draw, held, free, stuck, shutdown] = ram.read::<[u32; 6]>(links)?;
    let base = ram.read::<u32>(item + BASE)?;
    let flags = ram.read::<u32>(base + FLAGS)?;
    let parent = ram.read::<u32>(base + PARENT)?;
    let phase = ram.read::<i16>(item + PHASE)?;
    match op {
        op::InitPinwheelBlade => {
            if phase == 1 {
                mount(ram, item, base)?;
                ram.write(item + ROTATION, &[0; 16])?;
                ram.write(item + HEAD, bytes_of(&ORIGIN))?;
                ram.write(item + MODEL + 380, &[128; 2])?;
                ram.write(item, bytes_of(&[tick, draw]))?;
                ram.write(item + MODE, &[0])?;
                schedule(ram, item, held)?;
                let first = (rng.unit() - 0.5) * RANGE;
                ram.write(item + GOAL, bytes_of(&[first; 2]))?;
            }
            return Ok(0);
        }
        op::StepPinwheelBlade => {
            if flags & (CONSUMED | FALLEN | RETIRE) != 0
                || end != 0
                || ram.read::<u32>(base + MODEL + 212)? & 0x400 != 0
            {
                ram.write(item, bytes_of(&shutdown))?;
                ram.write(item + PHASE, &[0; 2])?;
                return Ok(1);
            }
            spin(ram, rng, item)?;
            return Ok(0);
        }
        op::HeldPinwheelBlade => {
            if phase == 0 {
                mount(ram, item, base)?;
                let p = ram.read::<[f32; 4]>(base + HEAD)?;
                ram.write(item + HEAD, bytes_of(&p))?;
                ram.write(item + PHASE, bytes_of(&1i16))?;
            } else if phase != 1 {
                return Ok(0);
            }
            if parent == 0 {
                attach(ram, item + MODEL, 0, 0, 0)?;
                schedule(ram, item, free)?;
                // The detached blade skips the draw on its release tick.
                return Ok(0);
            }
        }
        op::FreePinwheelBlade if parent == 0 => {
            align(ram, item, base)?;
            if flags & CULLED == 0 {
                model::motion::step::reset(ram, item + MODEL)?;
                return Ok(2);
            }
            return Ok(0);
        }
        op::FreePinwheelBlade | op::StuckPinwheelBlade => {
            if op == op::FreePinwheelBlade {
                schedule(ram, item, stuck)?;
                mount(ram, item, base)?;
                let transform: Matrix = ram.read(local(ram, base)?)?;
                ram.write(local(ram, item)?, bytes_of(&transform))?;
            }
            embedded(ram, item, axes, display, true)?;
            return Ok(if flags & CULLED == 0 { 3 } else { 0 });
        }
        _ => unreachable!(),
    }
    Ok(u32::from(flags & CULLED == 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blade_hold_starts_on_arrival_and_reseeds_on_the_next_tick() -> Result<()> {
        let mut ram = Memory(&mut [0; 1024]);
        let mut rng = Random(37);
        ram.write(GOAL, bytes_of(&(2. * STEP_SPEED)))?;
        ram.write(HOLD, bytes_of(&1i16))?;
        spin(&mut ram, &mut rng, 0)?;
        assert_eq!(ram.read::<i16>(HOLD)?, 1);
        assert_eq!(ram.read::<f32>(SPIN)?, STEP_SPEED);
        spin(&mut ram, &mut rng, 0)?;
        assert_eq!(ram.read::<i16>(HOLD)?, 0);
        assert_eq!(ram.read::<f32>(ROTATION + 4)?, 3. * STEP_SPEED);
        assert_eq!(rng.0, 37);
        spin(&mut ram, &mut rng, 0)?;
        assert_ne!(rng.0, 37);
        assert!((39..80).contains(&ram.read::<i16>(HOLD)?));
        Ok(())
    }
}

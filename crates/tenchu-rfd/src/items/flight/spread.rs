//! A spread group holds one more item on each call, then releases all
//! eight together. Odd shots trace on the opposite tick from even shots.
use super::*;
use crate::items::spawn::{self, Factory};
use std::f32::consts::{FRAC_PI_3, FRAC_PI_6, PI};

const COUNT: u32 = 228;
const NEEDLES: u32 = 230;
const SHOTS: u32 = 192;
const TURN: u32 = 696;
const ANGLE: u32 = 700;
const DRIFT: u32 = 704;
const FALL: u32 = 708;
const TRACE: u32 = 712;
const RING: u32 = 714;

pub(crate) fn action(ram: &Memory<'_>, actor: u32) -> Result<u16> {
    if ram.read::<i32>(actor + 808)? == 90 {
        ram.read(actor + 1360)
    } else {
        Ok(u16::MAX)
    }
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    [manager, owner, code, callback]: [u32; 4],
) -> Result<u32> {
    let group = manager::allocate(ram, manager, callback, callback, 1)?;
    if group != 0 {
        ram.write(group + OWNER, bytes_of(&owner))?;
        ram.write(group + CATEGORY, bytes_of(&13011i16))?;
        ram.write(group + 224, &[0; 6])?;
        ram.write(group + NEEDLES, bytes_of(&i16::from(code == 10027)))?;
    }
    Ok(group)
}

pub(crate) fn group(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    [context, group, end, pal]: [u32; 4],
) -> Result<()> {
    let factory: Factory = ram.read(context)?;
    let owner = ram.read::<u32>(group + OWNER)?;
    if !matches!(action(ram, owner)?, 10023 | 10027) || end != 0 {
        return manager::release(ram, factory.manager, group);
    }
    let count = ram.read::<u16>(group + COUNT)?;
    match ram.read::<i16>(group + PHASE)? {
        0 => {
            let code = if ram.read::<i16>(group + NEEDLES)? != 0 {
                10027
            } else {
                10023
            };
            let shot = factory.spawn(ram, owner, code, 0)?;
            if shot == 0 {
                return Err("No RFD item slot for a spread shot".into());
            }
            ram.write(group + SHOTS + 4 * u32::from(count), bytes_of(&shot))?;
            ram.write(shot + 716, bytes_of(&count))?;
            ram.write(group + COUNT, bytes_of(&(count + 1)))?;
            if count >= 7 {
                ram.write(group + PHASE, bytes_of(&1i16))?;
            }
        }
        1 if ram.read::<u32>(group + FLAGS)? & TRIGGERED != 0 => {
            let duration = if pal != 0 { 21.666666 } else { 26. };
            for i in 0..count {
                let shot = ram.read::<u32>(group + SHOTS + 4 * u32::from(i))?;
                spawn::release(ram, shot, factory.definitions)?;
                let mut rotation = ram.read::<[f32; 4]>(owner + 48)?;
                let angle = FRAC_PI_3 - (f32::from(i) * (FRAC_PI_6 * 0.5) + FRAC_PI_6 * 0.25);
                let jitter = rng.unit() * PI / 90.;
                rotation[1] = angle + if i >= 4 { -jitter } else { jitter };
                ram.write(shot + 48, bytes_of(&rotation))?;
                ram.write(shot + TURN, bytes_of(&(-rotation[1] / duration)))?;
                ram.write(shot + ROTATION, bytes_of(&rotation))?;
                ram.write(shot + TRACE, bytes_of(&i16::from(i % 2 == 0)))?;
            }
            manager::release(ram, factory.manager, group)?;
        }
        _ => {}
    }
    Ok(())
}

impl Flight<'_, '_> {
    fn start_spread(&mut self) -> Result<()> {
        self.damage_body(0x30000)?;
        self.write(76, 30f32)?;
        self.write(64, [45f32, 30.])?;
        self.write(MODE, 0i8)?;
        let speed = if self.pal() { 38.4 } else { 32. };
        // The original looks up the status byte relative to the shot,
        // so a field in the following slot can boost this throw.
        let speed = (speed - self.rng.unit() * 2.) * aim::power(self.ram, self.item)?;
        self.write(SPEED, speed)?;
        let owner = self.read::<u32>(OWNER)?;
        self.write(
            52,
            self.read::<f32>(52)? + self.ram.read::<f32>(owner + 160 + 132)?,
        )?;
        self.register()?;
        manager::trail(self.ram, self.frame.manager, self.item, RING)?;
        self.write(4, self.frame.redraw_spread)?;
        self.write(STEP + 4, 0f32)?;
        let mut fall = -(self.rng.unit() * 4. - 2.);
        if self.ram.read::<u32>(owner + 824)? & 0x2000 != 0 {
            let (eye, target) = aim::camera(self.ram, owner)?;
            let dir = normalize(Vec3::from_slice(&target) - Vec3::from_slice(&eye));
            fall += dir.y * 18.;
        }
        self.write(FALL, fall)?;
        self.write(STEP + 12, 0f32)?;
        self.write(ANGLE, [0f32, 0.])?;
        self.write(VELOCITY, self.read::<[f32; 4]>(POSITION)?)?;
        self.write(PHASE, 1i16)
    }

    pub(super) fn spread(&mut self, mut phase: i16) -> Result<()> {
        if phase == 0 {
            self.start_spread()?;
            phase = 1;
        }
        if phase == 1 || phase == 2 {
            let turn = self.read::<f32>(TURN)?;
            if phase == 1 {
                let angle = self.read::<f32>(ANGLE)? + turn;
                self.write(ANGLE, angle)?;
                if angle.abs() >= FRAC_PI_6 {
                    self.write(PHASE, 2i16)?;
                }
            }
            let speed = self.read::<f32>(SPEED)?;
            let yaw = self.read::<f32>(52)?;
            let heading = wrap(yaw);
            self.write(52, wrap(yaw + turn))?;
            let drift = self.read::<f32>(DRIFT)?;
            let fall = self.read::<f32>(FALL)? + drift;
            self.write(DRIFT, [drift + 0.001, fall])?;
            self.write(STEP, [-heading.sin() * speed, fall, -heading.cos() * speed])?;
        }
        let step = self.read::<[f32; 4]>(STEP)?;
        let position = self.read::<[f32; 4]>(POSITION)?;
        if self.read::<i16>(TRACE)? != 0 {
            let previous = self.read::<[f32; 4]>(VELOCITY)?;
            let step = std::array::from_fn::<_, 4, _>(|i| position[i] + step[i] - previous[i]);
            self.write(STEP, step)?;
            self.write(POSITION, previous)?;
            self.trace_shot(step, self.frame.hit_spread)?;
            self.write(TRACE, 0i16)?;
        } else {
            self.write(VELOCITY, position)?;
            let next = Vec3::from_slice(&position) + Vec3::from_slice(&step);
            self.write(POSITION, next.extend(step[3]).to_array())?;
            self.write(HEAD, next.to_array())?;
            self.write(TRACE, 1i16)?;
        }
        self.write(ROTATION + 4, wrap(self.read::<f32>(52)?))?;
        self.write(HEAD + 12, 1f32)?;
        self.effects |= DRAW_SPREAD;
        Ok(())
    }

    pub(super) fn hit_spread(&mut self, phase: i16, played: bool) -> Result<()> {
        if phase == 0 {
            if !played && self.flash()? {
                return Ok(());
            }
            self.write(PHASE, 1i16)?;
            retire(self.ram, self.item)?;
        }
        Ok(())
    }
}

//! Ceiling grip, warning pulses and the release into a fall.
use super::*;
use crate::input::{Input, Pulse};
use std::f32::consts::{FRAC_PI_4, PI};

const STAMINA: u32 = 1358;
const COST: u32 = 1212;
const WARNING_DELAY: u32 = 772;
const DROP_HEIGHT: u32 = WORK + 56;
const STRENGTH: u32 = DROP_HEIGHT + 4;
const WARNING: u32 = STRENGTH + 2;
const POSITION_Y: u32 = MODEL + 116;
const ON_CEILING: u32 = 0x08000000;
const WALL_KICK: u32 = 167;
const LAND_NOISE: u32 = 168;
const ALERT: u32 = 18;
const SOUND: u32 = 28;

fn direction(axis: i8, speed: i16, heading: f32) -> i8 {
    if speed > 0 {
        let angle = wrap(heading - PI);
        if (-3. * FRAC_PI_4..=-FRAC_PI_4).contains(&angle) {
            return 1;
        }
        if (FRAC_PI_4..=3. * FRAC_PI_4).contains(&angle) {
            return -1;
        }
    }
    if axis <= 0 {
        -1
    } else if axis >= 7 {
        1
    } else {
        0
    }
}

impl Player<'_, '_> {
    fn ceiling_pulse(
        &mut self,
        input: &mut Input,
        pulse: Pulse,
        strength: i16,
        duration: i32,
    ) -> Result<()> {
        let [enabled, _] = self.ram.read::<[u32; 2]>(self.scene.args[2])?;
        if enabled != 0 {
            let id = u32::from(self.read::<u8>(915)?);
            input.request(
                self.ram,
                op::Vibrate,
                [id, strength as u32, duration as u32, pulse as u32],
            )?;
        }
        Ok(())
    }
    fn ceiling_start(&mut self) -> Result<()> {
        self.write(STATE, ON_CEILING | 0x200)?;
        self.change(FLAGS, 0, 0x100080)?;
        self.change(FLAGS, 0x160000, 0)?;
        actions::release(self.ram, self.actor, false)?;
        self.write(POSITION_Y, self.read::<f32>(684)?)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(166, 0)?;
        self.change(MOTION, 1, 0)?;
        let (cost, hz) = if self.scene.pal != 0 {
            (6i16, 50)
        } else {
            (5i16, 60)
        };
        self.write(COST, cost)?;
        self.write(CAMERA, 16i32)?;
        let delay = i32::from(self.read::<i16>(STAMINA)? / cost) - hz * 6;
        self.write(WARNING_DELAY, delay.max(0))?;
        self.write(WARNING, 0i16)?;
        self.phase(1)
    }
    fn ceiling_turn(&mut self) -> Result<()> {
        let side = direction(self.read(840)?, self.read(STICK_SPEED)?, self.read(928)?);
        if side != 0 {
            let amount = if self.scene.pal != 0 {
                0.031_415_93
            } else {
                0.02617994
            };
            self.turn(f32::from(side) * amount)?;
        }
        if self.read::<u32>(ANIMATION)? != 168 {
            self.play(168, 8)?;
        }
        Ok(())
    }
    fn ceiling_warning(&mut self, input: &mut Input) -> Result<()> {
        let phase = self.read::<i16>(WARNING)?;
        if phase == 0 {
            self.write(STRENGTH, 50i16)?;
            self.write(WARNING, 1i16)?;
        }
        if phase == 0 || phase == 1 {
            let delay = self.read::<i32>(WARNING_DELAY)?.wrapping_sub(1);
            self.write(WARNING_DELAY, delay)?;
            if delay >= 0 {
                return Ok(());
            }
            self.write(WARNING, 2i16)?;
        } else if phase != 2 {
            return Ok(());
        }
        let delay = if self.scene.pal != 0 { 50 } else { 60 };
        self.write(WARNING_DELAY, delay)?;
        let strength = self.read::<i16>(STRENGTH)?;
        self.ceiling_pulse(input, Pulse::Ceiling, strength, delay)?;
        self.write(STRENGTH, strength.wrapping_add(15))?;
        self.write(WARNING, 1i16)
    }
    fn ceiling_grip(&mut self, input: &mut Input) -> Result<u32> {
        let remaining = self.read::<i16>(STAMINA)?.wrapping_sub(self.read(COST)?);
        self.write(STAMINA, remaining)?;
        let phase = self.read::<i16>(PHASE)?;
        if (!self.has(HELD, LEFT)? && phase >= 2) || remaining < 0 {
            self.write(CAMERA, 17i32)?;
            self.play(167, 0)?;
            self.change(MOTION, 0, 1)?;
            self.change(FLAGS, 0, 0x2002000)?;
            self.phase(20)?;
            self.write(DROP_HEIGHT, self.read::<f32>(604)?)?;
            self.ceiling_pulse(input, Pulse::Ceiling, 0, 1)?;
            return self.call_out(SOUND, 67);
        }
        if (2..100).contains(&phase) {
            if self.animal_call()? {
                self.phase(100)?;
                return Ok(0);
            }
            if self.has(RECENT, Y)? {
                self.write(WORK + 70, 8i16)?;
                self.write(WORK + 80, [169i16, 168])?;
                self.write(WORK + 70, 8i16)?;
                self.write(WORK + 92, 2i16)?;
                return Ok(ITEM);
            }
        }
        self.ceiling_warning(input)?;
        Ok(0)
    }
    fn ceiling_release(&mut self) -> Result<()> {
        self.write(872, self.read::<f32>(POSITION_Y)? + 50.)?;
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, ON_CEILING, 0)?;
            self.change(FLAGS, 0x2002000, 0x40000)?;
            self.write(880, [0.2f32, 0., 7.7])?;
            let post = self.ram.read::<u32>(self.scene.args[2] + 8)?;
            self.write(784, post)?;
            self.phase(21)?;
        }
        Ok(())
    }
    fn ceiling_fall(&mut self, input: &mut Input, resume: u32, success: bool) -> Result<u32> {
        match resume {
            0 => return Ok(WALL_KICK),
            LAND_NOISE => {
                self.phase(22)?;
                return Ok(0);
            }
            _ if success => return Ok(0),
            STEALTH => {
                self.action(54)?;
                return Ok(0);
            }
            _ => {}
        }
        if self.has(HELD, X)? {
            if crate::arena::is_player(self.read::<u8>(915)?) {
                return Ok(STEALTH);
            }
            self.action(54)?;
        } else if self.has(FLAGS, 0x20000)? {
            self.change(FLAGS, 0x260000, 0)?;
            self.change(STATE, 0x200, 0)?;
            actions::release(self.ram, self.actor, false)?;
            let start = self.read::<f32>(DROP_HEIGHT)?;
            // Event selection sees the height before snapping to the floor.
            let long = start - self.read::<f32>(POSITION_Y)? < -180.;
            self.write(EVENTS, self.scene.args[usize::from(long)])?;
            let floor = self.read::<f32>(684)?;
            self.write(POSITION_Y, floor)?;
            self.write(784, self.scene.idle)?;
            if !self.has(HELD, LEFT)? && start - floor < -600. {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(84, 0)?;
                self.write(LANDING, 68u8)?;
                self.change(STATE, 0, 0x800000)?;
                if crate::arena::is_player(self.read::<u8>(915)?) {
                    self.ceiling_pulse(input, Pulse::HardLanding, 100, 30)?;
                    if self.ram.read::<i32>(self.scene.args[2] + 4)? > 1 {
                        return Ok(LAND_NOISE);
                    }
                }
            } else {
                self.play(70, 0)?;
                self.write(LANDING, 10u8)?;
            }
            self.phase(22)?;
        }
        Ok(0)
    }
    fn ceiling_landed(&mut self, resume: u32) -> Result<u32> {
        if resume == 0 {
            if self.read::<u32>(ANIMATION)? != 84 && self.has(HELD, LEFT)? {
                self.play(135, 4)?;
                self.action(16)?;
                return Ok(0);
            }
            return self.events(self.read(EVENTS)?);
        }
        if self.has(FLAGS, ENDED)? {
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            self.finish(self.read(LANDING)?)?;
        }
        Ok(0)
    }
    pub(super) fn ceiling(&mut self, input: &mut Input, resume: u32, success: bool) -> Result<u32> {
        if resume == SOUND {
            return Ok(0);
        }
        if resume == ITEM {
            if !success {
                self.ceiling_warning(input)?;
            }
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                self.ceiling_start()?;
                return Ok(0);
            }
            1 | 102 if self.has(FLAGS, ENDED)? => {
                self.play(168, 0)?;
                self.phase(2)?;
            }
            2 => self.ceiling_turn()?,
            20 => {
                self.ceiling_release()?;
                return Ok(0);
            }
            21 => return self.ceiling_fall(input, resume, success),
            22 => return self.ceiling_landed(resume),
            100 => {
                self.play(171, 4)?;
                self.phase(101)?;
            }
            101 if resume == ALERT => self.phase(102)?,
            101 if self.read::<i32>(MODEL + 96)? > 32 => return Ok(ALERT),
            _ => {}
        }
        self.ceiling_grip(input)
    }
}

#[test]
fn a_lateral_stick_overrides_the_axis_only_while_moving() {
    assert_eq!(direction(0, 0, FRAC_PI_4 * 2.), -1);
    assert_eq!(direction(0, 1, FRAC_PI_4 * 2.), 1);
    assert_eq!(direction(7, 1, -FRAC_PI_4 * 2.), -1);
    assert_eq!(direction(6, 1, PI), 0);
    assert_eq!(direction(7, 1, PI), 1);
}

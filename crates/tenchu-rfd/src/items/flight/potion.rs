use super::*;
use crate::{math, model};
use std::f32::consts::{FRAC_PI_6, PI};

const VERTICAL: u32 = 700;

impl Flight<'_, '_> {
    fn move_potion(&mut self) -> Result<()> {
        let hit = self.sweep()?;
        if hit & motion::FLOOR != 0 {
            self.schedule(self.frame.land_potion)?;
        } else if hit != 0 {
            if hit & motion::CEILING != 0 {
                self.write(STEP + 4, 0f32)?;
            }
            self.schedule(self.frame.bounce_item)?;
        } else {
            self.write(STEP + 4, self.read::<f32>(STEP + 4)? + 0.5)?;
        }
        Ok(())
    }

    pub(super) fn toss_potion(&mut self, phase: i16) -> Result<()> {
        if phase == 0 {
            let owner = self.read::<u32>(OWNER)?;
            let yaw = wrap(self.ram.read::<f32>(owner + 52)? - 2.792527);
            self.start(aim::heading(yaw), if self.pal() { 8.4 } else { 7. }, 8.)?;
            self.write(TIMER, 0i16)?;
        }
        self.horizontal(true)?;
        self.move_potion()?;
        self.effects |= DRAW | PROJECT;
        Ok(())
    }

    fn potion_bounce(&mut self) -> Result<bool> {
        let timer = self.read::<i16>(TIMER)?;
        if timer == 0 {
            self.write(REBOUND, -6f32)?;
            self.write(TIME, 0i16)?;
        }
        self.write(TIMER, timer.wrapping_add(1))?;
        if timer.wrapping_add(1) > 3 {
            self.write(PHASE, 2i16)?;
            self.write(ROTATION, 0f32)?;
            for field in [HEAD, POSITION] {
                self.write(field + 4, self.read::<f32>(field + 4)? - 2.)?;
            }
            return Ok(false);
        }
        let rebound = self.read::<f32>(REBOUND)?;
        let mut vertical = self.rng.unit() * -2. + rebound;
        self.write(REBOUND, rebound * 0.8)?;
        let mut speed = self.rng.unit() + 1.4;
        if self.pal() {
            speed *= 1.2;
            vertical *= 1.2;
        }
        self.write(VERTICAL, vertical)?;
        self.write(SPEED, speed)?;
        let angle = wrap(self.read::<f32>(52)? + self.rng.unit() * -PI);
        self.write(ROTATION + 4, angle)?;
        self.write(PHASE, 1i16)?;
        Ok(true)
    }

    fn potion_pose(&mut self) -> Result<()> {
        let [pitch, yaw] = self.read::<[f32; 2]>(ROTATION)?;
        let x = math::multiply(math::IDENTITY, math::rotation_x(pitch));
        let xy = math::multiply(x, math::rotation_y(yaw));
        let mut shift = math::IDENTITY;
        shift[3][..3].copy_from_slice(&self.read::<[f32; 3]>(HEAD)?);
        self.write(MODEL + 288, math::multiply(xy, shift))?;
        model::motion::step::reset(self.ram, self.item + MODEL)
    }

    pub(super) fn land_potion(&mut self, phase: i16) -> Result<()> {
        let consumed = self.read::<u32>(FLAGS)? & CONSUMED != 0;
        if phase == 1 || (phase == 0 && self.potion_bounce()?) {
            // Both horizontal axes use the same sine in the game.
            let side = -self.read::<f32>(ROTATION + 4)?.sin() * self.read::<f32>(SPEED)?;
            let dy = self.read::<f32>(VERTICAL)?;
            self.write(STEP, [side, dy, side])?;
            self.write(VERTICAL, dy + 0.5)?;
            self.write(ROTATION, wrap(self.read::<f32>(ROTATION)? + FRAC_PI_6))?;
            self.move_potion()?;
        } else if phase == 2 {
            if consumed {
                self.write(PHASE, 3i16)?;
            } else {
                self.activate(true)?;
                self.write(ROTATION + 8, 0f32)?;
                self.write(ROTATION, 0f32)?;
                self.write(PHASE, 4i16)?;
            }
        } else if phase == 4 {
            self.check_support(self.frame.throw_item)?;
        }
        let elapsed = self.read::<i16>(TIME)?;
        if consumed && elapsed >= 40 {
            return retire(self.ram, self.item);
        }
        let stride = if consumed { elapsed / 10 + 1 } else { 1 };
        self.potion_pose()?;
        self.write(TIME, elapsed.wrapping_add(1))?;
        if elapsed.checked_rem(stride) == Some(0) {
            self.effects |= DRAW;
        }
        self.effects |= PROJECT | STAGGER;
        Ok(())
    }
}

//! Tesshu's power punch, animal call and enrage skill.
use super::sequence::BLEND;
use super::*;

const CREATE_CHARGE: u32 = 165;
const RELEASE_CHARGE: u32 = 166;
const CALL: u32 = 18;
const DAMAGE: u32 = 76;
const IMPACT: u32 = 90;
const SLIDE: u32 = 892;
const TIME: u32 = 924;
const ENRAGE: u32 = 1370;
const POWER: u32 = WORK + 76;
const FRAME: u32 = MODEL + 96;

#[derive(Debug, PartialEq)]
struct Charge {
    tier: i16,
    ticks: f32,
    slide: f32,
    damage: f32,
    impact: f32,
}
impl Charge {
    fn hold(&mut self, pal: bool) {
        let speed = if pal { 1.2 } else { 1. };
        // The original switch falls through on the exact threshold tick.
        if self.tier == 0 && self.ticks >= 15. {
            self.slide += 3.;
            self.tier = 1;
        }
        if self.tier == 1 {
            self.slide += 0.5 * speed;
            self.damage += (1. / 3.) * speed;
            self.impact += 0.5 * speed;
            if self.ticks >= 60. {
                self.tier = 2;
            }
        }
        if self.tier == 2 {
            self.slide += 0.5 * speed;
            self.damage += 0.5 * speed;
            self.impact += 0.5 * speed;
            if self.ticks >= 180. {
                self.damage += 20.;
                self.impact += 20.;
                self.tier = 3;
                return;
            }
        }
        self.ticks += speed;
    }
}

impl Player<'_, '_> {
    fn charge_track(&self, index: u32) -> Result<u32> {
        self.ram.read(self.scene.args[0] + 4 * index)
    }
    fn finish_skill(&mut self, blend: u32) -> Result<()> {
        match self.swing_drop()? {
            1 => {
                actions::finish(self.ram, self.actor)?;
                actions::release(self.ram, self.actor, true)?;
                self.rest(blend)?;
            }
            2 => self.action(28)?,
            _ => {}
        }
        Ok(())
    }
    fn charge_release(&mut self) -> Result<u32> {
        let tier = self.read::<i16>(FRAMES)?;
        if !self.has(HELD, X)? || tier >= 3 {
            self.write(EVENTS, self.charge_track((tier as u32).min(2))?)?;
            self.play(if tier == 0 { 120 } else { 121 }, 2)?;
            self.write(IMPACT, self.read::<f32>(POWER)? as i32 as i16)?;
            self.change(FLAGS, 0, 0x200)?;
            target::request(
                self.ram,
                self.bodies,
                op::AttackTarget,
                [
                    self.actor,
                    self.scene.stage,
                    self.scene.args[1],
                    self.scene.args[2],
                ],
            )?;
            return Ok(RELEASE_CHARGE);
        }
        let mut charge = Charge {
            tier,
            ticks: self.read(TIME)?,
            slide: self.read(SLIDE)?,
            damage: self.read(DAMAGE)?,
            impact: self.read(POWER)?,
        };
        charge.hold(self.scene.pal != 0);
        self.write(TIME, charge.ticks)?;
        self.write(SLIDE, charge.slide)?;
        self.write(DAMAGE, charge.damage)?;
        self.write(POWER, charge.impact)?;
        self.write(FRAMES, charge.tier)?;
        Ok(0)
    }
    fn punch(&mut self) -> Result<()> {
        let frame = self.read::<i32>(FRAME)?;
        if (10..=19).contains(&frame) {
            let speed = self.read::<f32>(SLIDE)?;
            let limit = if self.scene.pal != 0 { 35. } else { 45. };
            self.scaled_slide(if speed > limit { limit } else { speed }, 0.2)?;
            self.write(SLIDE, speed * 0.7)?;
        }
        if !self.has(STATE, 0x200)? {
            if self.read::<i16>(FRAMES)? == 0 && (23..=26).contains(&frame) && self.combo(58)? {
                return Ok(());
            }
            if target::player(self.ram, self.actor)? {
                target::request(
                    self.ram,
                    self.bodies,
                    op::AttackContact,
                    [self.actor, 0, 0, 0],
                )?;
            }
        }
        self.finish_skill(self.read(BLEND)?)
    }
    pub(super) fn tesshu_charge(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, CREATE_CHARGE) => {
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            (0, _) => {
                self.unanchor()?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(118, 2)?;
                if self.read::<u32>(WORK)? != 0 {
                    let negative = self.read::<f32>(WORK + 4)? < 0.;
                    self.write(784, self.scene.args[if negative { 1 } else { 2 }])?;
                }
                return Ok(CREATE_CHARGE);
            }
            (1, _) if self.has(FLAGS, ENDED)? => {
                self.change(MOTION, 1, 0)?;
                self.play(119, 2)?;
                self.write(DAMAGE, 10f32)?;
                self.write(POWER, 50f32)?;
                self.write(TIME, 0f32)?;
                self.write(SLIDE, 12f32)?;
                self.phase(2)?;
                self.write(FRAMES, 0i16)?;
                return self.charge_release();
            }
            (2, RELEASE_CHARGE) => self.phase(3)?,
            (2, _) => return self.charge_release(),
            (3, PLAY) => self.punch()?,
            (3, _) => return self.events(self.read(EVENTS)?),
            _ => {}
        }
        Ok(0)
    }
    pub(super) fn tesshu_call(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.change(FLAGS, 0, 32)?;
                self.play(128, 4)?;
                self.phase(1)?;
            }
            1 if self.read::<i32>(FRAME)? > 32 => {
                if resume != CALL {
                    return Ok(CALL);
                }
                self.phase(2)?;
            }
            1 if !self.has(HELD, LEFT)? => self.rest(4)?,
            1 | 2 if self.has(FLAGS, ENDED)? => {
                self.play(135, 0)?;
                self.action(16)?;
            }
            _ => {}
        }
        Ok(0)
    }
    pub(super) fn enrage(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(STATE, 0u32)?;
                self.change(FLAGS, 0, 32)?;
                self.write(CAMERA, 0i32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(172, 4)?;
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 | 2 => {
                if resume == PLAY {
                    self.finish_skill(0)?;
                } else {
                    if self.read::<i16>(PHASE)? == 1 && self.read::<i32>(FRAME)? >= 119 {
                        self.write(ENRAGE, if self.scene.pal != 0 { 500i16 } else { 600 })?;
                        self.phase(2)?;
                    }
                    return self.events(self.charge_track(3)?);
                }
            }
            _ => {}
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn charge_crosses_two_tiers_in_a_tick_and_freezes_time_at_full_power() {
        let mut punch = Charge {
            tier: 1,
            ticks: 60.,
            slide: 37.5,
            damage: 25.,
            impact: 72.5,
        };
        punch.hold(false);
        assert_eq!((punch.tier, punch.slide, punch.impact), (2, 38.5, 73.5));
        for _ in 0..120 {
            punch.hold(false);
        }
        assert_eq!(
            (punch.tier, punch.ticks, punch.slide, punch.impact),
            (3, 180., 98.5, 153.5)
        );
    }
}

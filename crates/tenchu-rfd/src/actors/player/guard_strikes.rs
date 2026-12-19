//! The guards share their weapon handling across several profiles.
//! EM11 chooses whether to stop at the end of a volley. EM25 rolls
//! its burst size once, then waits only before the first shot.
use super::*;
use sequence::HOLD;
use std::f32::consts::FRAC_PI_2;

const FRAME: u32 = MODEL + 96;
const COMBAT: u32 = 1228;
const INHIBIT: u32 = 0x10000;
const VARIANT: u32 = 766;
const SPEED: u32 = 892;
const TIMER: u32 = WORK + 52;
const STEP: u32 = TIMER + 2;
const BURST: u32 = WORK + 70;
const FIRE_11: u32 = 162;
const FIRE_25: u32 = 163;

impl Player<'_, '_> {
    pub(super) fn em11_melee(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                self.change(COMBAT, 0, INHIBIT)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                let variant = self.read::<i16>(VARIANT)?;
                self.phase(if variant == 0 { 1 } else { variant })?;
            }
            1 => {
                self.play(116, 10)?;
                let repeat = self.rng.next() & 1 != 0;
                self.phase(if repeat { 2 } else { 500 })?;
            }
            50 | 100 | 150 => {
                self.play(116 + phase as u32 / 50, 10)?;
                self.phase(500)?;
            }
            2 | 500 => {
                if resume == 0 {
                    let event = self.four_events()?;
                    if event != 0 {
                        return Ok(event);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.unanchor()?;
                    if phase == 2 {
                        self.play(117, 10)?;
                        self.phase(500)?;
                    } else {
                        self.finish(69)?;
                        self.change(COMBAT, INHIBIT, 0)?;
                    }
                }
            }
            _ => {}
        }
        Ok(0)
    }

    fn em11_stop(&mut self) -> Result<bool> {
        let last = self.read::<f32>(MODEL + 88)?;
        if self.read::<i32>(FRAME)? < (last - 1.) as i32 {
            return Ok(false);
        }
        Ok(match self.read::<i16>(HOLD)? {
            0 => self.rng.next() & 1 != 0,
            1 => self.rng.below(100) > 70,
            2 => self.rng.below(100) > 30,
            _ => false,
        })
    }

    pub(super) fn em11_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let volley = service == op::Em11Volley;
        let strike = service == op::Em11Strike;
        if phase == 0 {
            self.set_attack_state(32)?;
            self.write(HOLD, 0i16)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(if strike { 119 } else { 116 }, 5)?;
            self.phase(1)?;
            return Ok(0);
        }
        if strike {
            if phase != 1 {
                return Ok(0);
            }
            if resume == 0 {
                return self.events(self.scene.args[1]);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            actions::release(self.ram, self.actor, false)?;
        } else {
            if !(1..=if volley { 4 } else { 3 }).contains(&phase) {
                return Ok(0);
            }
            if phase == 1 {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(117, 5)?;
                self.phase(2)?;
            }
            if phase <= 2 {
                if resume == 0 {
                    if volley {
                        target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                    }
                    if self.read::<i32>(FRAME)? == 30 {
                        return Ok(FIRE_11);
                    }
                }
                if volley {
                    if self.em11_stop()? {
                        self.phase(3)?;
                    }
                    return Ok(0);
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
            }
            if phase <= 2 || volley && phase == 3 {
                self.play(118, 5)?;
                self.phase(if volley { 4 } else { 3 })?;
            }
        }
        if self.has(FLAGS, ENDED)? {
            self.finish(69)?;
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, INHIBIT, 0)?;
        }
        Ok(0)
    }

    fn charge_approach(&mut self, service: u32) -> Result<()> {
        let frame = self.read::<i32>(FRAME)?;
        if matches!(service, op::Em15Lunge | op::Em15Charge) || !(9..=27).contains(&frame) {
            return Ok(());
        }
        let speed = self.read::<f32>(SPEED)?;
        if service == op::Em15BackLunge {
            self.slide_forward(speed)?;
        } else {
            target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
            let turn = if service == op::Em15LeftLunge {
                -FRAC_PI_2
            } else {
                FRAC_PI_2
            };
            let heading = wrap(self.read::<f32>(HEADING)? + turn);
            strikes::movement(self.ram, self.actor, heading, speed)?;
        }
        self.write(SPEED, speed * 0.87)
    }

    pub(super) fn em15_lunge(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let charge = service == op::Em15Charge;
        if !(0..=3).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            if resume == 0 {
                self.start_strike()?;
                let (clip, speed) = match service {
                    op::Em15Charge => (122, 60f32),
                    op::Em15Lunge => (116, 70.),
                    op::Em15BackLunge => (117, -30.),
                    _ => (117, 20.),
                };
                self.write(SPEED, speed)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(clip, 8)?;
                if !charge && self.read::<i32>(FRAME)? == 16 {
                    return self.call_out(standing::SOUND, 24);
                }
            }
            self.phase(1)?;
        }
        if phase <= 1 {
            if phase == 1 && resume == standing::SOUND {
                if service == op::Em15BackLunge {
                    self.write(SPEED, 70f32)?;
                }
                self.phase(2)?;
            } else {
                self.charge_approach(service)?;
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(if charge { 123 } else { 120 }, 0)?;
                if matches!(service, op::Em15LeftLunge | op::Em15RightLunge) {
                    self.write(SPEED, 70f32)?;
                }
                return self.call_out(standing::SOUND, if charge { 0xd8b } else { 65 });
            }
        }
        let decay = if charge { 0.92 } else { 0.85 };
        if phase <= 2 {
            if resume != PLAY {
                return self.events(self.scene.args[1]);
            }
            self.slide_hit(if charge { 3 } else { 5 }, i32::MAX, decay)?;
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            if charge {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
            }
            self.play(if charge { 124 } else { 121 }, 0)?;
            self.phase(3)?;
        }
        self.slide_hit(i32::MIN, if charge { 29 } else { 4 }, decay)?;
        if self.has(FLAGS, ENDED)? {
            self.clear_strike()?;
            if charge {
                self.turn(-FRAC_PI_2)?;
                self.change(MOTION, 16, 0)?;
            }
            self.finish(69)?;
        }
        Ok(0)
    }

    pub(super) fn em22_strike(&mut self, double: bool, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.start_strike()?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            if double {
                self.play(115, 8)?;
            } else {
                self.play(116, 10)?;
                self.write(HOLD, 0i16)?;
            }
            self.phase(1)?;
            if !double {
                return Ok(0);
            }
        } else if phase == 1 && !double {
            strikes::end(self.ram, self.actor)?;
            self.phase(2)?;
        } else if phase != if double { 1 } else { 2 } {
            return Ok(0);
        }
        if resume == 0 {
            return self.events(self.scene.args[1]);
        }
        if self.has(FLAGS, ENDED)? {
            if double {
                self.clear_strike()?;
            }
            actions::release(self.ram, self.actor, false)?;
            self.finish(if double { 53 } else { 69 })?;
            if !double {
                self.clear_strike()?;
            }
        }
        Ok(0)
    }

    fn em25_fire(&mut self, phase: i16, burst: bool, resume: u32) -> Result<bool> {
        if phase <= 1 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(false);
            }
            self.phase(2)?;
        }
        if phase <= 2 {
            if resume == 0 {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                let timer = self.read::<i16>(TIMER)?;
                self.write(TIMER, timer.wrapping_add(1))?;
                return Ok(timer >= if self.scene.pal != 0 { 25 } else { 30 });
            }
            self.play(117, 0)?;
            self.phase(3)?;
        }
        if phase <= 3 {
            target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
            if !self.has(FLAGS, ENDED)? {
                return Ok(false);
            }
            if burst {
                let step = self.read::<i16>(STEP)?.wrapping_add(1);
                self.write(STEP, step)?;
                if i32::from(step) < i32::from(self.read::<u16>(BURST)?) {
                    self.phase(2)?;
                    return Ok(false);
                }
            }
            self.change(MOTION, 1, 0)?;
            self.play(118, 0)?;
            self.phase(4)?;
        }
        Ok(false)
    }

    pub(super) fn em25_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let strike = service == op::Em25Strike;
        let burst = service == op::Em25Burst;
        if !(0..=if strike { 1 } else { 4 }).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.start_strike()?;
            self.write(TIMER, [0i16; 2])?;
            if burst {
                let size = (self.rng.next() & 5) + 1;
                self.write(BURST, size as u16)?;
            }
            self.write(FRAMES, 0i16)?;
            self.play(if strike { 119 } else { 116 }, 8)?;
            self.change(MOTION, 0, 1)?;
            self.phase(1)?;
        }
        if strike {
            if resume == 0 {
                return self.events(self.scene.args[1]);
            }
        } else {
            if self.em25_fire(phase, burst, resume)? {
                return Ok(FIRE_25);
            }
            if self.read::<i16>(PHASE)? != 4 {
                return Ok(0);
            }
        }
        if self.has(FLAGS, ENDED)? {
            self.clear_strike()?;
            self.finish(52)?;
        }
        Ok(0)
    }
}

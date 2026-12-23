//! The first floor contact can be rolled out of. Otherwise a second
//! animated drop runs before the usual knockdown timer.
use super::*;

const LOSE: u32 = 37;
pub(super) const LOSE_AND_RETURN: u32 = 38;

impl Player<'_, '_> {
    pub(super) fn snap_contact(&mut self) -> Result<()> {
        let [x, y, z] = self.read::<[f32; 3]>(680)?;
        self.write(STAGE, x)?;
        self.write(POSITION + 4, y)?;
        self.write(STAGE + 8, z)
    }
    pub(super) fn snap_landing(&mut self) -> Result<()> {
        self.snap_contact()?;
        idle(self.ram, self.actor, self.scene.idle)
    }

    pub(super) fn step_drop(&mut self, service: u32) -> Result<bool> {
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            5.,
            0.2,
            self.scene.pal != 0,
        )? == 0
        {
            return Ok(false);
        }
        actions::finish(self.ram, self.actor)?;
        let launched = matches!(service, op::LandHeavy | op::LandHooked);
        let rear = matches!(service, op::LandRepeat | op::LandRear);
        self.write(STATE, if rear { 0x801400u32 } else { 0x1400 })?;
        self.change(MOTION, 1, 0)?;
        self.change(FLAGS, IN_EVENT | if launched { 0x90 } else { 0x80 }, 0)?;
        actions::release(self.ram, self.actor, true)?;
        if launched {
            self.play(self.read(DOWN)?, 0)?;
        } else {
            self.play(41, 0)?;
            self.write(DOWN, [41u32, 42])?;
            self.write(KNOCKED_DOWN, 0u32)?;
        }
        Ok(true)
    }

    fn hit_contact(&mut self, service: u32, resume: u32) -> Result<u32> {
        if resume == 0 {
            if !self.has(FLAGS, LANDED)? {
                return Ok(0);
            }
            if service == op::LandHeavy {
                self.change(FLAGS, LANDED | DESCENDING, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.snap_landing()?;
            } else {
                if service != op::LandRear {
                    self.change(STATE, 0x200, 0)?;
                }
                self.change(FLAGS, 0x62000, 0)?;
                self.snap_landing()?;
                self.change(FLAGS, 0, IN_EVENT)?;
            }
            if self.ukemi_input(true, true)? {
                return Ok(0);
            }
            if service == op::LandHeavy {
                return Ok(LOSE);
            }
        }
        if service == op::LandHeavy {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(self.read(FALL)?, 0)?;
            self.change(MOTION, 0, 1)?;
            self.write(STATE, 0x801000u32)?;
            self.change(FLAGS, 0, IN_EVENT)?;
            self.write(LANDING_PHASE, 2i32)?;
            actions::start(self.ram, self.actor)?;
            return Ok(0);
        }
        if resume == LOSE {
            self.write(LANDING_PHASE, 3i32)?;
            return Ok(0);
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        actions::start(self.ram, self.actor)?;
        if service == op::LandFront {
            self.play(37, 4)?;
            self.change(MOTION, 0, 1)?;
            self.write(STATE, 0x801000u32)?;
            self.write(LANDING_PHASE, 4i32)?;
        } else {
            self.change(COMBAT, 0, 8)?;
            self.play(28, 12)?;
            self.change(MOTION, 0, 1)?;
            self.write(STATE, 0x1000u32)?;
            if service == op::LandRear {
                return Ok(LOSE);
            }
            self.write(LANDING_PHASE, 2i32)?;
            self.write(766, 0i16)?;
        }
        Ok(LOSE_AND_RETURN)
    }

    fn pre_contact(&mut self, service: u32, phase: i32) -> Result<u32> {
        match service {
            op::LandHeavy if phase == 0 => {
                self.change(STATE, 0, 0x200)?;
                self.write(POST, self.scene.args[0])?;
                self.write(LANDING_PHASE, 1i32)?;
            }
            op::LandRepeat => {
                if phase == 0 && self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 0, 8)?;
                    self.play(185, 24)?;
                    self.write(LANDING_PHASE, 1i32)?;
                }
                let delay = self.read::<i16>(REACTION_DELAY)?;
                self.write(REACTION_DELAY, delay.wrapping_add(1))?;
                if delay > if self.scene.pal != 0 { 12 } else { 15 } {
                    self.change(FLAGS, IN_EVENT, 0)?;
                }
            }
            op::LandFront | op::LandRear if phase < 2 => {
                if self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 0, 8)?;
                    if (phase == 0) == (service == op::LandRear) {
                        self.change(FLAGS, IN_EVENT, 0)?;
                    }
                    if phase == 0 {
                        self.play(184, 3)?;
                        self.write(POST, self.scene.args[0])?;
                        self.write(DELAY, 0i16)?;
                    } else {
                        self.play(185, 16)?;
                    }
                    self.write(LANDING_PHASE, phase + 1)?;
                }
                return Ok(0);
            }
            op::LandFront if phase == 2 && self.has(FLAGS, ENDED)? => {
                self.change(COMBAT, 0, 8)?;
                self.play(186, 16)?;
                self.write(REACTION_DELAY, 0i16)?;
                self.write(LANDING_PHASE, 3i32)?;
            }
            _ => {}
        }
        self.hit_contact(service, 0)
    }

    pub(in crate::actors::player) fn land_hit(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i32>(LANDING_PHASE)?;
        let drop = match service {
            op::LandHeavy | op::LandRepeat => 2,
            op::LandRear => 3,
            op::LandFront => 4,
            _ => unreachable!(),
        };
        if phase < 0 || phase > drop + 2 {
            return Ok(0);
        }
        if phase < drop {
            return if resume == 0 {
                self.pre_contact(service, phase)
            } else {
                self.hit_contact(service, resume)
            };
        }
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        if phase == drop {
            if matches!(service, op::LandHeavy | op::LandFront) {
                if resume == 0 {
                    return self.events(self.scene.args[1]);
                }
            } else if service == op::LandRear || !self.has(COMBAT, FRONT)? {
                strikes::movement(self.ram, self.actor, self.read(HEADING)?, 6.)?;
            }
            if !self.step_drop(service)? {
                return Ok(0);
            }
            knockdown_time(
                self.ram,
                self.actor,
                if player { 30 } else { 60 },
                self.scene.pal != 0,
            )?;
            self.write(DRIFT, 0f32)?;
        }
        if phase == drop + 2 {
            return self.knockdown(player, resume);
        }
        self.write(FRAMES, 0i16)?;
        self.write(LANDING_PHASE, drop + 2)?;
        self.knockdown(player, 0)
    }
}

//! NPC00 has a smaller input set. The civilian profile accepts gestures
//! while walking and turning, and can switch to a run without resting.
use super::*;

const TRANSITION: u32 = CHANGING | INHIBIT;
const TIMER: u32 = 1280;

impl Player<'_, '_> {
    fn civilian_gesture(&mut self) -> Result<u32> {
        let mut buttons = self.read::<u32>(HELD)?;
        if buttons & u32::from(Pad::BACK) != 0 {
            buttons |= 1u32 << (self.rng.below(13) + 19);
            self.write(HELD, buttons)?;
        }
        if buttons & u32::from(Pad::LEFT_THUMB) != 0 {
            return self.gesture(op::CivilianAlarm, 0);
        }
        let (clip, blend, lock) = if buttons & 0x8000000 != 0 {
            (1, 8, INHIBIT)
        } else if buttons & 0x80000000 != 0 {
            (164, 10, TRANSITION)
        } else if buttons & 0x10000000 != 0 {
            (165, 12, INHIBIT)
        } else if buttons & 0x20000000 != 0 {
            (166, 12, TRANSITION)
        } else {
            let index = (buttons >> 19).trailing_zeros();
            match index {
                0..=4 => (167 + index, 12, INHIBIT),
                5 => (172, 10, TRANSITION),
                _ => return Ok(0),
            }
        };
        self.action(3)?;
        self.play(clip, blend)?;
        if matches!(clip, 165 | 166) {
            self.channel(0, 7, 0)?;
            self.channel(1, if clip == 165 { 6 } else { 2 }, 0)?;
        }
        self.change(COMBAT, 0, lock)?;
        self.phase(4)?;
        Ok(1)
    }

    fn civilian_change(&mut self, npc: bool, alarm: bool) -> Result<u32> {
        if alarm {
            self.gesture(op::CivilianRecovery, 0)
        } else if npc {
            self.gesture(op::CivilianAlarm, 0)
        } else {
            self.civilian_gesture()
        }
    }

    fn civilian_walk(&mut self, npc: bool) -> Result<u32> {
        let alarm = self.has(COMBAT, ALERT)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                self.play(if alarm { 2 } else { 13 }, 8)?;
                let speed = self.kind::<f32>(56)?;
                self.write(SPEED, if alarm { speed * 0.66 } else { speed })?;
                self.write(TURN, self.kind::<f32>(72)? * 0.8)?;
                self.change(FLAGS, 16, 0)?;
                self.phase(1)?;
            }
            1 => {}
            _ => return Ok(0),
        }
        self.change(COMBAT, CHANGING, 0)?;
        let gesture = self.civilian_change(npc, alarm)?;
        if gesture != 0 {
            return Ok(gesture);
        }
        if !npc && self.directional_jump()? {
            self.change(COMBAT, 0, CHANGING)?;
            return Ok(0);
        }
        let required = if !npc && alarm { UP | BLACK } else { UP };
        if self.read::<u32>(HELD)? & required == required {
            return self.walk_forward(true);
        }
        if !npc && alarm {
            self.action(5)?;
        } else {
            self.finish(67)?;
            self.change(COMBAT, 0, CHANGING)?;
        }
        Ok(0)
    }

    fn civilian_run(&mut self, npc: bool, resume: u32) -> Result<u32> {
        if resume == PLAY {
            if !self.has(HELD, UP)? {
                self.finish(29)?;
            } else {
                self.slide_forward(self.kind(64)?)?;
                self.patrol_steer(self.kind(72)?, false)?;
            }
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                self.change(FLAGS, 16, 0)?;
                if npc {
                    self.write(CAMERA, 2i32)?;
                }
                self.play(
                    if npc || self.has(COMBAT, ALERT)? {
                        6
                    } else {
                        7
                    },
                    8,
                )?;
                self.phase(1)?;
            }
            1 => return self.motion_events(1),
            _ => {}
        }
        Ok(0)
    }

    fn civilian_turn(&mut self, npc: bool, left: bool, resume: u32) -> Result<u32> {
        if resume == standing::VOICE {
            self.gesture(op::CivilianRecovery, resume)?;
        } else {
            match self.read::<i16>(PHASE)? {
                0 => {
                    self.play(if left { 20 } else { 21 }, 8)?;
                    self.phase(1)?;
                }
                1 => {
                    self.change(COMBAT, CHANGING, 0)?;
                    let gesture = self.civilian_change(npc, self.has(COMBAT, ALERT)?)?;
                    if gesture > 1 {
                        return Ok(gesture);
                    }
                    if gesture == 0 && !self.has(HELD, if left { WEST } else { EAST })? {
                        self.finish(if left { 26 } else { 27 })?;
                        self.change(COMBAT, 0, CHANGING)?;
                        return Ok(0);
                    }
                }
                _ => {}
            }
        }
        // A gesture still gets this tick's turn. Releasing the button does not.
        self.turn(self.kind::<f32>(72)? * if left { -1.66 } else { 1.66 })?;
        Ok(0)
    }

    fn civilian_idle(&mut self, npc: bool, alarm: bool) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 0)?;
            self.change(COMBAT, 0, TRANSITION)?;
            self.reset()?;
            self.write(STATE, 0u32)?;
            self.phase(1)?;
            phase = 1;
        }
        if phase == 1 {
            if alarm != self.has(COMBAT, ALERT)? {
                if alarm {
                    self.change(COMBAT, 0, ALERT)?;
                    self.channel(0, 1, 1)?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(if npc { 9 } else { 176 }, 8)?;
                } else {
                    self.channel(0, 0, 1)?;
                    self.play(if npc { 10 } else { 1 }, 10)?;
                }
                self.phase(5)?;
                return Ok(0);
            }
            self.phase(2)?;
            phase = 2;
        }
        if phase == 2 {
            if self.has(FLAGS, BLENDING)? {
                return Ok(0);
            }
            self.change(COMBAT, TRANSITION, 0)?;
            self.phase(3)?;
            phase = 3;
        }
        match phase {
            3 | 4 => {
                let gesture = self.civilian_change(npc, alarm)?;
                if gesture != 0 {
                    return Ok(gesture);
                }
                if phase == 3 {
                    let stance = match (npc, alarm) {
                        (true, false) => Stance::Walk,
                        (true, true) => Stance::Flee,
                        (false, false) => Stance::Civilian,
                        (false, true) => Stance::Escape,
                    };
                    if self.standing_input(stance, 0, false)? != 0 {
                        self.change(COMBAT, 0, CHANGING)?;
                    }
                } else if self.has(FLAGS, ENDED)? {
                    if alarm && self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, false)?;
                    }
                    self.play(if alarm { 0 } else { 12 }, 8)?;
                    if !alarm {
                        self.channel(0, 0, 1)?;
                    }
                    self.channel(1, 2, 1)?;
                    self.phase(2)?;
                }
            }
            5 | 6 => {
                if phase == 5 {
                    self.phase(6)?;
                }
                if alarm {
                    target::approach(
                        self.ram,
                        self.actor,
                        self.read(1268)?,
                        std::f32::consts::PI,
                        self.scene.pal != 0,
                    )?;
                }
                if self.has(FLAGS, ENDED)? {
                    if alarm {
                        actions::release(self.ram, self.actor, false)?;
                    } else {
                        self.change(COMBAT, ALERT, 0)?;
                    }
                    self.play(if alarm { 0 } else { 12 }, 10)?;
                    self.phase(2)?;
                }
            }
            20 if alarm && self.has(FLAGS, ENDED)? => {
                self.play(174, 0)?;
                let hold = self.rng.below(360) + 240;
                self.write(TIMER, hold)?;
                self.phase(21)?;
            }
            21 if alarm => {
                let hold = self.read::<i32>(TIMER)?;
                self.write(TIMER, hold.wrapping_sub(1))?;
                if hold <= 0 {
                    self.play(175, 8)?;
                    self.phase(22)?;
                }
            }
            22 if alarm && self.has(FLAGS, ENDED)? && self.has(FLAGS, 16)? => {
                actions::release(self.ram, self.actor, false)?;
                self.play(0, 10)?;
                self.phase(2)?;
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn civilian_motion(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let npc = self.scene.args[0] != 0;
        let alternate = self.scene.args[1] != 0;
        if service == op::CivilianTurn {
            return self.civilian_turn(npc, alternate, resume);
        }
        if resume == standing::VOICE {
            return self.gesture(op::CivilianRecovery, resume);
        }
        match service {
            op::CivilianGesture => self.civilian_gesture(),
            op::CivilianWalk if resume == PLAY => Ok(0),
            op::CivilianWalk => self.civilian_walk(npc),
            op::CivilianRun => self.civilian_run(npc, resume),
            op::CivilianIdle => self.civilian_idle(npc, alternate),
            _ => unreachable!(),
        }
    }
}

//! Guard turns continue through a gesture, including the pivot on the
//! tick the gesture takes over. Releasing the direction skips the pivot.
use super::*;

impl Player<'_, '_> {
    pub(super) fn guard_gesture(&mut self, alert: bool, resume: u32) -> Result<u32> {
        self.gesture(
            if alert {
                op::AlertGesture
            } else {
                op::PatrolGesture
            },
            resume,
        )
    }

    pub(in crate::actors::player) fn guard_turn(&mut self, left: bool, resume: u32) -> Result<u32> {
        if resume == PLAY {
            return Ok(0);
        }
        if resume != 0 {
            self.guard_gesture(self.has(COMBAT, ALERT)?, resume)?;
            return self.patrol_pivot(false, left);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                let side = u32::from(!left);
                if self.has(HELD, BLACK)? {
                    self.guard_clip(3 + side, 3 + side)?
                } else {
                    self.guard_clip(20 + side, 14 + side)?
                }
            }
            1 | 2 => {
                self.change(COMBAT, CHANGING, 0)?;
                let gesture = self.guard_gesture(self.has(COMBAT, ALERT)?, 0)?;
                if gesture > 1 {
                    return Ok(gesture);
                }
                if gesture == 0 {
                    if self.has(RECENT, A)? {
                        self.action(if left { 33 } else { 34 })?;
                    } else if !self.has(HELD, if left { WEST } else { EAST })? {
                        self.finish(26)?;
                    } else {
                        return self.patrol_pivot(false, left);
                    }
                    self.change(COMBAT, 0, CHANGING)?;
                    return Ok(0);
                }
            }
            _ => {}
        }
        self.patrol_pivot(false, left)
    }

    pub(in crate::actors::player) fn guard_walk(&mut self, resume: u32) -> Result<u32> {
        if resume == PLAY {
            return Ok(0);
        }
        let alert = self.has(COMBAT, ALERT)?;
        if resume != 0 {
            self.guard_gesture(alert, resume)?;
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => self.begin_guard_walk(alert)?,
            1 => {}
            _ => return Ok(0),
        }
        if self.guard_sprint(alert)? {
            return Ok(0);
        }
        self.change(COMBAT, CHANGING, 0)?;
        let gesture = self.guard_gesture(alert, 0)?;
        if gesture != 0 {
            return Ok(gesture);
        }
        if self.directional_jump()? {
            self.change(COMBAT, 0, CHANGING)?;
            return Ok(0);
        }
        let required = if alert { UP | BLACK } else { UP };
        if self.read::<u32>(HELD)? & required != required {
            if alert {
                self.action(5)?
            } else {
                self.finish(67)?;
                self.change(COMBAT, 0, CHANGING)?;
            }
            return Ok(0);
        }
        self.walk_forward(true)
    }

    pub(in crate::actors::player) fn guard_forward(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(STATE, 0x100u32)?;
                self.change(COMBAT, 0, INHIBIT)?;
                self.face_enemy()?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(115, 8)?;
                self.write(EVENTS, actions::handler(self.ram, self.actor, 32, 7)?)?;
                self.write(LANDING, 53u8)?;
                self.channel(1, 4, 1)?;
                self.phase(1)?;
            }
            1 if resume != PLAY => return self.motion_events(7),
            1 if self.has(FLAGS, ENDED)? => {
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.channel(0, 1, 1)?;
                self.channel(1, 2, 1)?;
                self.finish(69)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                self.change(COMBAT, INHIBIT, 0)?;
            }
            _ => {}
        }
        Ok(0)
    }
}

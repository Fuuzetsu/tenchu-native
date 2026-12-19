//! Guard stances. Weapon visibility is tied to character-specific frames,
//! while alertness can change earlier in the same animation.
use super::*;
use crate::enemy::noise;
use std::f32::consts::TAU;

fn weapon_frame(character: u8, alert: bool) -> i32 {
    let (hide, show) = match character {
        39 | 46 | 49 | 57 | 73 | 111 => (36, 30),
        52 | 55 => (40, 17),
        53 | 56 => (41, 21),
        54 => (56, 21),
        63 => (122, 30),
        71 => (56, 50),
        108 => (42, 32),
        _ => (122, 50),
    };
    if alert { show } else { hide }
}

fn spotting_frame(character: u8) -> i32 {
    match character {
        39 => 21,
        46 | 49 | 81 | 108 => 34,
        47 | 50 | 66 | 82 | 109 => 27,
        48 | 51 | 65 | 110 => 24,
        52 | 55 | 64 | 80 => 31,
        53 | 56 => 40,
        54 | 71 => 51,
        _ => 0,
    }
}

impl Player<'_, '_> {
    fn guard_ready(&mut self, alert: bool, gesture: bool) -> Result<()> {
        if alert {
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            self.play(0, if gesture { 8 } else { 10 })?;
        } else {
            if !gesture {
                self.change(COMBAT, ALERT, 0)?;
                actions::release(self.ram, self.actor, false)?;
            }
            self.play(12, 8)?;
            if gesture {
                self.channel(0, 0, 1)?;
            }
        }
        if gesture {
            self.channel(1, 2, 1)?;
        }
        self.phase(2)
    }

    fn guard_weapon(&mut self, alert: bool, phase: i16, resume: u32) -> Result<u32> {
        let frame = self.read::<i32>(MODEL + 96)?;
        if phase == 50 {
            let attachment = self.kind::<u16>(4)?;
            let model = self.read::<u16>(MODEL + 216)?;
            if matches!(attachment, 17 | 21 | 22 | 24) || alert && model == 40 {
                self.phase(51)?;
            } else if frame >= weapon_frame(self.kind(0)?, alert) && !self.has(FLAGS, BLENDING)? {
                if resume == 0 {
                    self.change(COMBAT, ALERT, if alert { ALERT } else { 0 })?;
                    if attachment != 0 && !matches!(model, 18 | 40 | 43 | 46 | 61 | 62) {
                        return self.call_out(standing::SOUND, if alert { 41 } else { 45 });
                    }
                }
                strikes::visibility(self.ram, self.actor + MODEL, alert, false)?;
                self.phase(51)?;
            }
        }
        if alert {
            target::approach(
                self.ram,
                self.actor,
                self.read(1268)?,
                TAU * 0.75,
                self.scene.pal != 0,
            )?;
            if frame >= 10 {
                self.change(COMBAT, 0, ALERT)?;
            }
        }
        if self.has(FLAGS, ENDED)? {
            self.guard_ready(alert, false)?;
        }
        Ok(0)
    }

    fn guard_controls(&mut self, alert: bool, resume: u32, success: bool) -> Result<u32> {
        let result = self.standing_input(
            if alert { Stance::Alert } else { Stance::Patrol },
            resume,
            success,
        )?;
        if result == 1 {
            self.change(COMBAT, 0, CHANGING)?;
        }
        Ok(result)
    }

    pub(in crate::actors::player) fn guard_alert(
        &mut self,
        alert: bool,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if resume == PLAY {
            if self.has(FLAGS, ENDED)? {
                self.guard_ready(true, true)?;
            }
            return Ok(0);
        }
        if resume != 0 {
            if resume == standing::SOUND {
                if phase == 50 {
                    return self.guard_weapon(alert, phase, resume);
                }
                if phase == 60 {
                    self.phase(61)?;
                    return Ok(0);
                }
            }
            if matches!(resume, standing::SOUND | standing::VOICE) {
                return self.guard_gesture(alert, resume);
            }
            return self.guard_controls(alert, resume, success);
        }
        if phase == 0 {
            self.reset()?;
            actions::behavior(self.ram, self.actor, 0)?;
            self.change(COMBAT, 0, INHIBIT | CHANGING)?;
            self.write(STATE, 0u32)?;
            self.phase(1)?;
            phase = 1;
        }
        if phase == 1 {
            if alert != self.has(COMBAT, ALERT)? {
                self.channel(0, u32::from(alert), 1)?;
                if alert {
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(9, 8)?;
                    noise::record(
                        self.ram,
                        self.scene.args[0],
                        self.scene.pal != 0,
                        self.actor + 32,
                        2250000.,
                    )?;
                } else {
                    self.play(10, 10)?;
                }
                self.phase(50)?;
                return Ok(0);
            }
            self.phase(2)?;
            phase = 2;
        }
        if phase == 2 {
            if self.has(FLAGS, BLENDING)? {
                return Ok(0);
            }
            if alert && self.has(COMBAT, 1)? {
                self.change(COMBAT, 1, 0)?;
                if self.read::<f32>(1304)? >= 100. {
                    self.play(223, 8)?;
                    self.phase(60)?;
                    return Ok(0);
                }
            }
            self.change(COMBAT, INHIBIT | CHANGING, 0)?;
            self.phase(3)?;
            phase = 3;
        }
        match phase {
            3 | 4 => {
                let gesture = self.guard_gesture(alert, 0)?;
                if gesture != 0 {
                    return Ok(gesture);
                }
                if phase == 3 {
                    return self.guard_controls(alert, 0, false);
                }
                if self.has(FLAGS, ENDED)? {
                    self.guard_ready(alert, true)?;
                }
            }
            10 if alert => return self.motion_events(16),
            50 | 51 => return self.guard_weapon(alert, phase, 0),
            60 if alert && self.read::<i32>(MODEL + 96)? >= spotting_frame(self.kind(0)?) => {
                return self.call_out(standing::SOUND, 78);
            }
            61 if alert && self.has(FLAGS, ENDED)? => self.guard_ready(true, false)?,
            _ => {}
        }
        Ok(0)
    }
}

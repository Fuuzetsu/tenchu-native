//! A lethal hit sets the camera and the event track before it counts
//! the enemy. Death from a prior reaction skips the initial cut effect.
use super::*;
use crate::actors::{effects, pit};

const CUT: u32 = 55;
const ATTACKER_FEEDBACK: u32 = 56;
const HEALTH: u32 = 57;
const AURA: u32 = 58;
pub(super) const STEP_DEFEAT: u32 = 59;

impl Player<'_, '_> {
    fn choose_death(&mut self) -> Result<bool> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(1224, 0u16)?;
        let kind = self.kind::<u8>(0)?;
        self.write(
            CAMERA,
            if matches!(kind, 95 | 100 | 103) {
                0i32
            } else {
                49
            },
        )?;
        self.change(FLAGS, 0, 0x2020)?;
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, true)?;
        }
        if self.has(FLAGS, 0x400000)? {
            target::rotate(self.ram, self.actor, PI)?;
            self.change(MOTION, 0, 0x100)?;
        }
        self.change(FLAGS, 0x81b40, 0)?;
        effects::clear(self.ram, self.actor, self.scene.args[0])?;
        end_attack(self.ram, self.actor)?;
        strikes::guard(self.ram, self.actor, false)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.write(1160, [self.actor; 2])?;
        let reaction = self.read::<u8>(WORK + 36)? != 0;
        let (shot, track) = if reaction {
            (52u32, 36)
        } else {
            let shot = if !self.has(COMBAT, FRONT)? {
                47
            } else if self.rng.next() & 1 != 0 {
                48
            } else {
                49
            };
            (
                shot,
                if kind == 67 {
                    38
                } else {
                    35 + (shot - 47) as usize
                },
            )
        };
        self.write(772, shot)?;
        self.write(EVENTS, self.scene.scripts[track])?;
        Ok(!reaction)
    }

    fn begin_death(&mut self, resume: u32) -> Result<u32> {
        if resume == 0 && self.choose_death()? {
            return Ok(CUT);
        }
        if resume == CUT {
            self.write(1408, self.read::<u16>(1408)? | 4)?;
        }
        self.change(MOTION, 0, 1)?;
        if !self.has(STATE, 0x8080)? {
            if !crate::arena::is_player(self.read::<u8>(915)?) {
                pit::count_defeat(self.ram, self.scene.args[1])?;
                if self.read::<u16>(MODEL + 216)? == 44 {
                    self.write(84, 0f32)?;
                    return Ok(AURA);
                }
            }
            let voice = self.death_voice()?;
            if voice != 0 {
                return Ok(voice);
            }
        }
        self.show_death()
    }

    pub(super) fn mark_fallen(&mut self) -> Result<()> {
        self.write(1224, 16u16)?;
        self.write(1264, 10000000f32)?;
        self.change(MODEL + 76, 0, 0x80080)?;
        let attachment = self.read(876)?;
        actions::highlight(self.ram, attachment, false)
    }

    fn show_death(&mut self) -> Result<u32> {
        self.write(STATE, 0x80u32)?;
        self.mark_fallen()?;
        let last = self.read::<u32>(1168)?;
        if !crate::arena::is_player(self.read::<u8>(915)?)
            || (self.scene.online != 0
                && last != 0
                && crate::arena::is_player(self.ram.read::<u8>(last + 915)?))
        {
            return Ok(HEALTH);
        }
        self.play_death()
    }

    fn play_death(&mut self) -> Result<u32> {
        idle(self.ram, self.actor, self.scene.idle)?;
        actions::start(self.ram, self.actor)?;
        self.change(COMBAT, 0, 64)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let shot = self.read::<u32>(772)?;
        self.play(if shot == 52 { 180 } else { shot }, 16)?;
        Ok(ATTACKER_FEEDBACK)
    }

    pub(in crate::actors::player) fn lethal_hit(&mut self, resume: u32) -> Result<u32> {
        match resume {
            CUT => return self.begin_death(resume),
            AURA => {
                self.write(1347, 1i8)?;
                return Ok(0);
            }
            knockdown::DEATH_VOICE => {
                self.mark_death_voice()?;
                return self.show_death();
            }
            HEALTH => return self.play_death(),
            ATTACKER_FEEDBACK => {
                delay(self.ram, self.actor, self.read(SOURCE)?)?;
                self.write(FRAMES, 0i16)?;
                self.phase(1)?;
                return Ok(0);
            }
            PLAY => return Ok(STEP_DEFEAT),
            _ => {}
        }
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            return self.begin_death(resume);
        }
        if !(1..=4).contains(&phase) {
            return Ok(0);
        }
        if phase == 1 {
            if self.has(FLAGS, BLENDING)? {
                return Ok(0);
            }
            self.phase(2)?;
        }
        if phase <= 2 {
            if self.scene.args[2] != 0 && self.read::<i32>(MODEL + 96)? < 10 {
                return Ok(0);
            }
            self.change(FLAGS, IN_EVENT, 0)?;
            self.phase(3)?;
        }
        if phase <= 3 && self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.5 {
            self.write(136, 0i8)?;
            self.phase(4)?;
        }
        self.events(self.read(EVENTS)?)
    }
}

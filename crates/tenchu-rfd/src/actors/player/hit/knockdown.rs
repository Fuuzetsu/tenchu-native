//! Player and enemy reactions share the delay and get-up animation.
//! Only players can interrupt the recovery with an attack.
use super::*;

pub(super) const GET_UP: u32 = DOWN + 4;
const DURATION: u32 = 1344;
const HOVER_OFFSET: u32 = 1352;
const CHANGE: u32 = 1408;
const FLIPPED: u32 = 0x400000;
const HOVERING: u32 = 0x800;
const VISIBLE: u32 = 0x80000000;
const TARGET: u32 = 1268;
pub(super) const DEATH_VOICE: u32 = 25;

impl Player<'_, '_> {
    pub(super) fn restore_heading(&mut self) -> Result<()> {
        if self.has(FLAGS, FLIPPED)? {
            target::rotate(self.ram, self.actor, PI)?;
            self.change(FLAGS, FLIPPED, 0)?;
        }
        Ok(())
    }

    pub(super) fn mark_death_voice(&mut self) -> Result<()> {
        self.write(CHANGE, self.read::<u16>(CHANGE)? | 64)
    }

    fn die_prone(&mut self, player: bool) -> Result<u32> {
        actions::behavior(self.ram, self.actor, 6)?;
        if !player {
            self.write(136, 0i8)?;
        }
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, !player)?;
        }
        self.restore_heading()?;
        self.change(FLAGS, 0, IN_EVENT)?;
        self.write(STATE, 0x80u32)?;
        self.change(COMBAT, 0, 8)?;
        self.change(MOTION, 0, 0x301)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let front = self.read::<u32>(GET_UP)? == 44;
        self.play(if front { 216 } else { 217 }, 0)?;
        self.write(772, if front { 50i32 } else { 51 })?;
        let camera = if player && matches!(self.kind::<u8>(0)?, 95 | 100 | 103) {
            0
        } else {
            49
        };
        self.write(CAMERA, camera)?;
        self.write(1160, [self.actor; 2])?;
        self.change(FLAGS, 0, 0x400)?;
        self.action(24)?;
        if player {
            return Ok(DEATH_VOICE);
        }
        self.death_voice()
    }

    pub(super) fn death_voice(&mut self) -> Result<u32> {
        if self.read::<u16>(CHANGE)? & 64 == 0 {
            let target = self.read::<u32>(TARGET)?;
            if !(9000..=9200).contains(&self.read::<i16>(132)?)
                || (target != 0 && self.ram.read::<f32>(target + 72)? >= 1.)
            {
                return Ok(DEATH_VOICE);
            }
            self.mark_death_voice()?;
        }
        Ok(0)
    }

    fn start_recovery(&mut self, player: bool) -> Result<()> {
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, true)?;
        }
        self.change(STATE, 0x400, 0)?;
        if player {
            self.change(MOTION, 1, 0)?;
        }
        self.change(FLAGS, 0, IN_EVENT)?;
        self.restore_heading()?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let clip = self.read::<u32>(GET_UP)?;
        self.play(clip, 0)?;
        if player {
            self.write(DELAY, if clip == 42 { 80i16 } else { 116 })?;
            strikes::anchors(self.ram, self.actor)?;
        } else {
            self.change(MOTION, 1, 0)?;
            self.change(MODEL + 212, 0x60000, 0)?;
            if self.has(COMBAT, 0x8000)? {
                self.change(COMBAT, 0, VISIBLE)?;
            }
        }
        self.write(FRAMES, 3i16)?;
        let entry = self.read::<u32>(1172)? + 6 * self.read::<u32>(ANIMATION)?;
        let index = match self.ram.read::<u16>(entry)? {
            54 => 20,
            37 => 21,
            38 => 22,
            _ => 19,
        };
        self.write(EVENTS, self.scene.scripts[index])
    }

    fn recover_attack(&mut self, pal: bool) -> Result<bool> {
        if self.read::<f32>(MODEL + 84)? > self.read::<f32>(MODEL + 88)? * 0.7
            && self.has(HELD, RIGHT)?
        {
            target::face_recovery(self.ram, self.bodies, self.actor, self.scene.stage, pal)?;
        }
        if self.read::<i32>(MODEL + 96)? > i32::from(self.read::<i16>(DELAY)?)
            && self.has(RECENT, X)?
        {
            self.change(STATE, 0x1000, 2)?;
            if self.read::<i16>(STICK_SPEED)? > 0 {
                self.write(HEADING, self.read::<f32>(STICK)?)?;
            }
            self.action(60)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn finish_recovery(&mut self, player: bool, pal: bool) -> Result<()> {
        self.change(STATE, if player { 0x801000 } else { 0x1000 }, 0)?;
        self.change(FLAGS, IN_EVENT, 0)?;
        if player {
            self.change(COMBAT, 0, 8)?;
        }
        actions::release(self.ram, self.actor, true)?;
        if player {
            self.finish(58)?;
        }
        self.channel(0, 1, 1)?;
        self.channel(1, 2, 1)?;
        if player {
            self.write(1412, if pal { 10i16 } else { 12 })?;
        } else {
            recover(self.ram, self.actor, self.scene.enemies)?;
            self.write(FLAME_HITS, 0i16)?;
            self.finish(58)?;
            if self.has(COMBAT, HOVERING)? {
                self.write(HOVER_OFFSET, 100f32)?;
            }
            // Xbox clears flameHits before checking whether to give an enemy grace.
        }
        self.write(FLAME_HITS, 0i16)?;
        self.write(1410, if pal { 50i16 } else { 60 })?;
        self.write(1375, 0u8)
    }

    pub(in crate::actors::player) fn knockdown(
        &mut self,
        player: bool,
        resume: u32,
    ) -> Result<u32> {
        if resume == DEATH_VOICE {
            if !player {
                self.mark_death_voice()?;
            }
            return Ok(0);
        }
        let frame = self.read::<i16>(FRAMES)?;
        if frame == 0 {
            if player {
                self.change(MOTION, 0, 1)?;
            } else if self.has(COMBAT, HOVERING)? {
                self.write(HOVER_OFFSET, 0f32)?;
            }
            if self.read::<f32>(72)? < 1. {
                return self.die_prone(player);
            }
            self.write(STATE, 0x801400u32)?;
            let time = self.read::<i16>(DURATION)?;
            if time >= 0 {
                self.write(DELAY, time)?;
                self.write(DURATION, -1i16)?;
            }
            self.write(FRAMES, 1i16)?;
        }
        if matches!(frame, 0 | 1) {
            let remaining = self.read::<i16>(DELAY)?.wrapping_sub(1);
            self.write(DELAY, remaining)?;
            if remaining > 0 {
                return Ok(0);
            }
            self.write(FRAMES, 2i16)?;
        }
        if matches!(frame, 0..=2) && self.has(FLAGS, ENDED)? {
            self.start_recovery(player)?;
        } else if frame == 3 {
            let pal = self.scene.pal != 0;
            if resume == 0 {
                if player {
                    if self.recover_attack(pal)? {
                        return Ok(0);
                    }
                } else if self.has(COMBAT, VISIBLE)? {
                    if self.scene.mission & 2 != 0 {
                        target::turn_toward(self.ram, self.actor, pal)?;
                    } else {
                        let target = self.read(TARGET)?;
                        target::approach(self.ram, self.actor, target, 3.0543263, pal)?;
                    }
                }
                return self.events(self.read(EVENTS)?);
            }
            if self.has(FLAGS, ENDED)? {
                self.finish_recovery(player, pal)?;
            }
        }
        Ok(0)
    }
}

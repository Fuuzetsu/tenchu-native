//! BS13 and BS19 share three clips. The order of movement and event
//! playback differs, as does the second swing under player control.
use super::{
    sequence::{AIM, BLEND, CLIP, COUNTERS, DELAY, HOLD, NEXT_PHASE, NEXT_WINDOW, READER},
    *,
};

const COMBAT: u32 = 1228;
const INHIBIT: u32 = 0x10000;
const FRAME: u32 = MODEL + 96;
const SPEED: u32 = 892;
const CHAIN_EVENTS: u32 = 141;

fn track(clip: u32) -> Option<u32> {
    (116..=118).contains(&clip).then(|| clip - 108)
}

impl Player<'_, '_> {
    fn bs13_begin(&mut self, service: u32) -> Result<()> {
        let slide = matches!(service, op::Bs13Special | op::Bs19Slide);
        if service != op::Bs19Attack59 {
            self.write(STATE, 0x100u32)?;
        }
        self.change(FLAGS, 0, 32)?;
        self.change(COMBAT, 0, INHIBIT)?;
        if !slide {
            self.write(SPEED, 8f32)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(if slide { 116 } else { 117 }, 5)?;
        self.write(HOLD, 0i16)?;
        if slide {
            self.write(SPEED, if service == op::Bs19Slide { 4f32 } else { 9. })?;
        }
        self.phase(1)
    }

    fn bs13_move(&mut self, factor: f32) -> Result<()> {
        let speed = self.read::<f32>(SPEED)? * factor;
        self.write(SPEED, speed)?;
        self.slide_forward(speed)
    }

    fn bs13_decelerate(&mut self) -> Result<()> {
        let speed = (self.read::<f32>(SPEED)? - 0.2).max(0.);
        self.write(SPEED, speed)?;
        self.slide_forward(speed)
    }

    fn bs13_end(&mut self) -> Result<()> {
        self.finish(69)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        self.change(FLAGS, 32, 0)?;
        self.change(COMBAT, INHIBIT, 0)
    }

    fn bs13_slide(&mut self, phase: i16, early: bool, resume: u32) -> Result<u32> {
        if phase != 1 && !(early && phase == 2) {
            return Ok(0);
        }
        if resume == 0 {
            if early {
                let frame = self.read::<i32>(FRAME)?;
                if phase == 1 {
                    if frame <= 14 {
                        self.bs13_move(0.8)?;
                    } else {
                        self.write(SPEED, 9f32)?;
                        self.phase(2)?;
                    }
                }
                if (26..=37).contains(&frame) {
                    self.bs13_move(0.9)?;
                }
            }
            if let Some(index) = track(self.read(ANIMATION)?) {
                return self.motion_events(index);
            }
        }
        if !early && (26..=37).contains(&self.read::<i32>(FRAME)?) {
            self.bs13_move(0.9)?;
        }
        if self.has(FLAGS, ENDED)? {
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            self.bs13_end()?;
        }
        Ok(0)
    }

    fn bs13_strike(&mut self, phase: i16, free_aim: bool, resume: u32) -> Result<u32> {
        if phase == 1 {
            strikes::end(self.ram, self.actor)?;
            self.phase(2)?;
            return Ok(0);
        }
        if phase != 2 {
            return Ok(0);
        }
        let clip = self.read::<u32>(ANIMATION)?;
        if resume == 0
            && let Some(index) = track(clip)
        {
            return self.motion_events(index);
        }
        if clip == 118 && self.read::<i32>(FRAME)? <= 10 {
            self.bs13_decelerate()?;
        }
        if self.has(FLAGS, ENDED)? {
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            if clip == 117 {
                self.write(HOLD, 0i16)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(118, 0)?;
                if !free_aim || !target::player(self.ram, self.actor)? {
                    self.face_enemy()?;
                }
            } else {
                self.bs13_end()?;
            }
        }
        Ok(0)
    }

    fn bs19_rush(&mut self, phase: i16, resume: u32) -> Result<u32> {
        if phase == 0 {
            self.change(STATE, 0, 0x100)?;
            self.change(FLAGS, 0, 32)?;
            self.change(COMBAT, 0, INHIBIT)?;
            self.write(COUNTERS + 4, [0i16; 2])?;
            self.write(FRAMES, 0i16)?;
            self.write(SPEED, 25f32)?;
            let [_, negative, positive] = self.scene.args;
            target::request(
                self.ram,
                self.bodies,
                op::AttackTarget,
                [self.actor, self.scene.stage, negative, positive],
            )?;
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(119, 6)?;
            self.phase(1)?;
        } else if phase != 1 {
            return Ok(0);
        }
        if resume == 0 {
            if self.read::<i32>(FRAME)? <= 38 {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
            }
            return self.motion_events(14);
        }
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, INHIBIT, 0)?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(52)?;
        }
        Ok(0)
    }

    fn bs19_combo(&mut self, phase: i16, resume: u32) -> Result<u32> {
        let [hooks, negative, positive] = self.scene.args;
        if resume == 0 {
            if phase == 0 {
                let [reader, window] = self.ram.read::<[u32; 2]>(hooks)?;
                self.write(CLIP, 116i32)?;
                self.write(READER, reader)?;
                self.write(NEXT_WINDOW, [window; 2])?;
                self.write(NEXT_PHASE, 1u16)?;
                self.write(BLEND, 12i32)?;
                self.write(SPEED, 8f32)?;
                self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 32)?)?;
                self.write(DELAY, 0u16)?;
                self.write(AIM, 1u16)?;
                self.write(COUNTERS, [0u32; 3])?;
            } else if matches!(phase, 1 | 2) {
                if phase == 1 && (41..=51).contains(&self.read::<i32>(FRAME)?) {
                    self.bs13_decelerate()?;
                }
                if let Some(index) = track(self.read(ANIMATION)?) {
                    return self.motion_events(index);
                }
            }
        }
        // The clip track and the attack's saved event list both run,
        // even when they refer to the same script.
        if matches!(resume, 0 | PLAY) {
            self.events(self.read(EVENTS)?)?;
            return Ok(CHAIN_EVENTS);
        }
        self.attack_chain(op::AttackChain, resume, [negative, positive])
    }

    pub(super) fn bs13_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match service {
            op::ReadBs19Guard => {
                if self.scene.enemies == 0 {
                    self.write(HELD, if self.has(COMBAT, 0x8000)? { B } else { 0 })?;
                }
            }
            op::Bs19Attack58 => return self.bs19_rush(phase, resume),
            op::Bs19Combo => return self.bs19_combo(phase, resume),
            _ if phase == 0 => self.bs13_begin(service)?,
            op::Bs13Special | op::Bs19Slide => {
                return self.bs13_slide(phase, service == op::Bs19Slide, resume);
            }
            op::Bs13Combo | op::Bs19Attack59 => {
                return self.bs13_strike(phase, service == op::Bs19Attack59, resume);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

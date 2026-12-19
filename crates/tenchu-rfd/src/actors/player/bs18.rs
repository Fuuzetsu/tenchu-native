//! BS18 fires a random volley under AI control. In the playable
//! version each fresh press queues one shot before the clip repeats.
use super::{
    sequence::{CLIP, CONTINUE, FOLLOWUP, HOLD},
    *,
};
const SHOTS: u32 = 1212;
const VARIANT: u32 = 766;
const FRAME: u32 = MODEL + 96;
const SPEED: u32 = 892;
const PRESSED: u32 = 832;
const COMBAT: u32 = 1228;
const INHIBIT: u32 = 0x10000;
const BLANK: u32 = 149;

impl Player<'_, '_> {
    fn bs18_guard(&mut self) -> Result<()> {
        if self.scene.enemies == 0 {
            self.write(HELD, 0u32)?;
            if self.has(COMBAT, 0x8000)? && self.rng.below(100) < 95 {
                self.write(HELD, B)?;
            }
        }
        Ok(())
    }

    fn bs18_chain(&mut self, slide: bool, phase: i16, resume: u32) -> Result<u32> {
        let [hooks, negative, positive] = self.scene.args;
        if resume == 0 {
            let tracks = self.kind::<u32>(32)?;
            if phase == 0 {
                let [reader, window] = self.ram.read::<[u32; 2]>(hooks)?;
                self.initial_combo(reader, window, 6)?;
                self.write(FOLLOWUP, CONTINUE)?;
                if slide {
                    self.write(EVENTS, self.ram.read::<u32>(tracks + 8 * 4)?)?;
                    self.write(SPEED, 12f32)?;
                } else {
                    self.write(CLIP, 126i32)?;
                    self.write(EVENTS, self.ram.read::<u32>(tracks + 14 * 4)?)?;
                }
            } else if !slide && phase == 2 {
                self.write(EVENTS, self.ram.read::<u32>(tracks + 8 * 4)?)?;
            } else if slide && phase == 1 && (30..=45).contains(&self.read::<i32>(FRAME)?) {
                let speed = self.read::<f32>(SPEED)?;
                self.slide_forward(speed)?;
                self.write(SPEED, speed * 0.92)?;
            }
            return self.events(self.read(EVENTS)?);
        }
        self.attack_chain(op::AttackChain, resume, [negative, positive])
    }

    fn bs18_begin(&mut self, service: u32) -> Result<()> {
        let special = service == op::Bs18Special;
        let single = service == op::Bs18SingleShot;
        if service == op::Bs18Attack58 {
            self.write(CAMERA, 6i32)?;
        }
        if single {
            self.change(COMBAT, 0, INHIBIT)?;
        } else {
            self.set_attack_state(if special { 0x20 } else { 0x30 })?;
            if special {
                self.change(FLAGS, 0x400, 0)?;
            }
        }
        let clip = match service {
            op::Bs18SingleShot if self.read::<i16>(VARIANT)? < 0 => 11,
            op::Bs18SingleShot => 126,
            op::Bs18Special => 118,
            _ => 121,
        };
        if service != op::Bs18Volley && self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(clip, if special { 0 } else { 6 })?;
        match service {
            op::Bs18Volley => {
                let count = self.rng.below(5) + 1;
                self.write(HOLD, count as i16)?;
            }
            op::Bs18Attack58 => {
                self.write(SHOTS, 5i16)?;
                self.write(FRAMES, 1i16)?;
            }
            _ => {
                self.write(HOLD, 0i16)?;
                if special {
                    self.write(SPEED, 4f32)?;
                }
            }
        }
        self.phase(1)
    }

    fn bs18_events(&mut self, resume: u32) -> Result<u32> {
        let track = match self.read::<u32>(ANIMATION)? {
            116 => 8,
            121 => 9,
            122 => 10,
            123 => 11,
            118 => 13,
            126 => 14,
            11 => {
                if resume == 0 && self.read::<i32>(FRAME)? == 34 {
                    return Ok(BLANK);
                }
                if self.read::<i16>(VARIANT)? == -1 {
                    return self.events(self.scene.args[0]);
                }
                16
            }
            _ => return Ok(0),
        };
        self.motion_events(track)
    }

    fn bs18_repeat(&mut self, manual: bool) -> Result<()> {
        let field = if manual { FRAMES } else { HOLD };
        let remaining = self.read::<i16>(field)?.wrapping_sub(1);
        self.write(field, remaining)?;
        if remaining <= 0 {
            if manual {
                self.write(CAMERA, 0i32)?;
            }
            self.play(123, 0)?;
            self.change(MOTION, 0, 1)?;
            self.phase(if manual { 3 } else { 2 })?;
        } else {
            self.play(122, 0)?;
            if manual {
                self.phase(1)?;
            }
        }
        Ok(())
    }

    fn bs18_finish(&mut self, single: bool) -> Result<()> {
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        self.finish(69)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        if !single {
            self.change(STATE, 0x100, 0)?;
        }
        self.change(COMBAT, INHIBIT, 0)?;
        if single {
            self.write(VARIANT, 0i16)
        } else {
            self.change(FLAGS, 0x30, 0)
        }
    }

    pub(super) fn bs18_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if service == op::ReadBs18Guard {
            self.bs18_guard()?;
            return Ok(0);
        }
        if matches!(service, op::Bs18Combo | op::Bs18Attack59) {
            return self.bs18_chain(service == op::Bs18Attack59, phase, resume);
        }
        let manual = service == op::Bs18Attack58;
        match (phase, service) {
            (0, _) => {
                self.bs18_begin(service)?;
                return Ok(0);
            }
            (1, op::Bs18Special | op::Bs18SingleShot) => {
                strikes::end(self.ram, self.actor)?;
                self.phase(2)?;
                return Ok(0);
            }
            (1, op::Bs18Volley) => {
                if resume == 0 {
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                }
            }
            (1 | 2, op::Bs18Attack58) => {
                if resume == 0 {
                    let left = self.read::<i16>(SHOTS)?;
                    if phase == 1 && self.has(PRESSED, X)? && left > 0 {
                        self.write(SHOTS, left - 1)?;
                        self.write(FRAMES, self.read::<i16>(FRAMES)?.wrapping_add(1))?;
                        self.phase(2)?;
                    }
                    target::request(
                        self.ram,
                        self.bodies,
                        op::StickTurn,
                        [self.actor, 0.013962635f32.to_bits(), 0, 0],
                    )?;
                }
            }
            (2, op::Bs18Special) => {
                if resume == 0 && (30..=40).contains(&self.read::<i32>(FRAME)?) {
                    self.slide_forward(self.read(SPEED)?)?;
                }
            }
            (2, op::Bs18SingleShot | op::Bs18Volley) | (3, op::Bs18Attack58) => {}
            _ => return Ok(0),
        }
        if resume != PLAY {
            let event = self.bs18_events(resume)?;
            if event != 0 {
                return Ok(event);
            }
        }
        if self.has(FLAGS, ENDED)? {
            if manual && phase < 3 || service == op::Bs18Volley && phase == 1 {
                self.bs18_repeat(manual)?;
            } else {
                self.bs18_finish(service == op::Bs18SingleShot)?;
            }
        }
        Ok(0)
    }
}

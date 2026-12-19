//! BS22 can enter the repeated swing at different points in the chain.
//! The next input reader depends on how the actor got there.
use super::sequence::{
    AIM, BLEND, CLIP, CONTINUE, COUNTERS, DELAY, FOLLOWUP, HOLD, NEXT_PHASE, NEXT_READER,
    NEXT_WINDOW, READER, START_BLEND,
};
use super::*;
use crate::{Pad, actors::chain};

const COMBAT: u32 = 1228;
const FRAME: u32 = MODEL + 96;
const PRESSED: u32 = 832;
const SECOND: usize = 0;
const AFTER_BACK: usize = 1;
const AFTER_REPEAT: usize = 2;
const REPEAT: usize = 3;
const FINISH: usize = 4;
const THIRD: usize = 5;
const FOURTH: usize = 6;
const FIFTH: usize = 7;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    turns: [u32; 2],
    poll: u32,
    inputs: [[u32; 8]; 2],
    windows: u32,
    tracks: u32,
}

impl Hooks {
    fn window(&self, clip: u32) -> u32 {
        self.windows + 6 * (clip - 116)
    }

    fn track(&self, ram: &Memory<'_>, clip: u32) -> Result<u32> {
        ram.read(self.tracks + 4 * (clip - 116))
    }

    fn readers(&self, guard: bool) -> &[u32; 8] {
        &self.inputs[usize::from(!guard)]
    }
}

pub(crate) fn set_capture_trail(
    ram: &mut Memory<'_>,
    actor: u32,
    enabled: bool,
    both: bool,
) -> Result<()> {
    let attachment = ram.read::<u32>(actor + 876)?;
    if attachment == 0 {
        return Ok(());
    }
    let value = u32::from(enabled);
    ram.write(attachment + 588, bytes_of(&value))?;
    if both {
        let secondary = ram.read::<u32>(attachment + 592)?;
        if secondary != 0 {
            ram.write(secondary + 588, bytes_of(&value))?;
        }
    }
    Ok(())
}

impl Player<'_, '_> {
    fn bs22_back(&self, guard: bool) -> Result<bool> {
        if guard {
            self.has(HELD, u32::from(Pad::DOWN))
        } else {
            chain::directional(self.ram, self.actor, self.scene.args[2] != 0)
        }
    }

    fn bs22_input(&mut self, h: &Hooks, guard: bool) -> Result<()> {
        if !guard && chain::accept(self.ram, self.actor, op::ChainAction, self.scene.idle)? {
            return Ok(());
        }
        if !self.has(PRESSED, X)? {
            return Ok(());
        }
        let input = h.readers(guard);
        let idle = self.scene.idle;
        let phase = self.read::<i16>(NEXT_PHASE)?;
        let inc = phase.wrapping_add(1);
        let (clip, next, advance, blend) = match self.scene.args[0] as usize {
            SECOND if self.bs22_back(guard)? => (118, input[AFTER_REPEAT], 2, 10i32),
            SECOND => (119, input[FINISH], 2, 8i32),
            AFTER_BACK if self.bs22_back(guard)? => (118, input[REPEAT], 2, 10i32),
            AFTER_BACK => (119, input[THIRD], 2, 8i32),
            AFTER_REPEAT if self.bs22_back(guard)? => (118, h.poll, 3, 10i32),
            AFTER_REPEAT => (119, input[FINISH], 3, 8i32),
            REPEAT if self.bs22_back(guard)? => {
                if phase >= 4 {
                    return Ok(());
                }
                (118, input[REPEAT], inc, 10i32)
            }
            REPEAT | FINISH => (120, idle, inc, 8i32),
            THIRD => (118, input[FOURTH], 3, 8i32),
            FOURTH if self.bs22_back(guard)? => (120, idle, 4, 8i32),
            FOURTH => (119, input[FIFTH], 4, 8i32),
            FIFTH => (120, idle, 5, 8i32),
            _ => return Err("Invalid RFD BS22 input reader".into()),
        };
        self.write(CLIP, clip)?;
        self.write(READER, h.poll)?;
        self.write(NEXT_READER, next)?;
        self.write(NEXT_WINDOW, h.window(clip))?;
        self.write(NEXT_PHASE, advance)?;
        self.write(FOLLOWUP, CONTINUE)?;
        self.write(BLEND, blend)
    }

    fn bs22_chain(&mut self, h: &Hooks, guard: bool, resume: u32) -> Result<u32> {
        if resume == 0 {
            match self.read::<i16>(PHASE)? {
                0 => {
                    let back = (guard || self.has(HELD, RIGHT)?) && self.bs22_back(guard)?;
                    let (clip, reader, blend) = if back {
                        (117, AFTER_BACK, 10i32)
                    } else {
                        (116, SECOND, 8)
                    };
                    self.write(CLIP, clip)?;
                    self.write(READER, h.readers(guard)[reader])?;
                    self.write(NEXT_WINDOW, [h.window(clip); 2])?;
                    self.write(NEXT_PHASE, 1i16)?;
                    self.write(HOLD, i16::from(back))?;
                    self.write(BLEND, blend)?;
                    self.write(EVENTS, h.track(self.ram, clip)?)?;
                    self.write(DELAY, 0i16)?;
                    self.write(AIM, 1i16)?;
                    self.write(COUNTERS, [0u32; 3])?;
                }
                2..=5 => {
                    let clip = self.read::<u32>(ANIMATION)?;
                    if (116..=120).contains(&clip) {
                        self.write(EVENTS, h.track(self.ram, clip)?)?;
                    }
                }
                _ => {}
            }
            return self.events(self.read(EVENTS)?);
        }
        self.attack_chain(
            if guard {
                op::GuardChain
            } else {
                op::AttackChain
            },
            resume,
            h.turns,
        )
    }

    pub(super) fn boss_slide(&mut self, resume: u32, bs21: bool) -> Result<u32> {
        if resume == 0 {
            match self.read::<i16>(PHASE)? {
                0 => {
                    if self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, false)?;
                    }
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.write(CLIP, 115i32)?;
                    self.write(START_BLEND, 0i32)?;
                    self.write(892, 5f32)?;
                    self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 28)?)?;
                    self.write(LANDING, 53u8)?;
                }
                1 => {
                    let frame = self.read::<i32>(FRAME)?;
                    if bs21 && (0..=36).contains(&frame) {
                        self.scaled_slide(self.read(892)?, 0.2)?;
                    }
                    let window = if bs21 { 35..=60 } else { 24..=35 };
                    if window.contains(&frame) && self.combo(58)? {
                        return Ok(0);
                    }
                }
                _ => {}
            }
        }
        let next = self.attack_combo(op::AttackCombo, resume)?;
        if next == 0 && self.read::<u32>(ANIMATION)? == 0 {
            self.change(FLAGS, 64, 0)?;
            actions::release(self.ram, self.actor, false)?;
        }
        Ok(next)
    }

    pub(super) fn capture_trail(&mut self, enabled: bool, both: bool) -> Result<()> {
        set_capture_trail(self.ram, self.actor, enabled, both)
    }

    fn bs22_windup(&mut self, resume: u32) -> Result<u32> {
        let [windup, release, _] = self.scene.args;
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.change(STATE, 0, 0x100)?;
            self.change(FLAGS, 0, 32)?;
            self.change(COMBAT, 0, 0x10000)?;
            self.write(COUNTERS + 4, [0i16; 2])?;
            self.write(FRAMES, 0i16)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(114, 8)?;
            self.capture_trail(true, false)?;
            self.phase(1)?;
        }
        match phase {
            0 | 1 => {
                if resume == 0 {
                    if self.has(PRESSED, B)? {
                        self.phase(100)?;
                        return Ok(0);
                    }
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                    return self.events(windup);
                }
                if self.read::<i32>(FRAME)? <= 53 {
                    return Ok(0);
                }
                self.play(121, 8)?;
                self.phase(2)?;
                return self.events(release);
            }
            2 | 100 => {
                if resume == 0 {
                    return self.events(if phase == 2 { release } else { windup });
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(STATE, 0x100, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    self.change(COMBAT, 0x10000, 0)?;
                    if phase == 2 {
                        actions::release(self.ram, self.actor, false)?;
                    }
                    self.finish(52)?;
                    self.capture_trail(false, false)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn bs22_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        match service {
            op::Bs22Attack58 => self.bs22_windup(resume),
            op::Bs22Attack59 => self.boss_slide(resume, false),
            op::Bs22GuardInput | op::Bs22Input => {
                self.bs22_input(
                    &self.ram.read(self.scene.args[1])?,
                    service == op::Bs22GuardInput,
                )?;
                Ok(0)
            }
            op::Bs22GuardCombo | op::Bs22Combo => self.bs22_chain(
                &self.ram.read(self.scene.args[1])?,
                service == op::Bs22GuardCombo,
                resume,
            ),
            _ => unreachable!(),
        }
    }
}

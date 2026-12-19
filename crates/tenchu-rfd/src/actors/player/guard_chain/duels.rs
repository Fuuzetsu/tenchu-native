//! PL20, PL01 and PL02 use the guard chain clock. Their queued input
//! readers stay inside Rust, identified by the original XBE addresses.
use super::*;
use crate::actors::player::sequence;

const PL20_SECOND: u32 = 0x8c130;
const PL20_THIRD: u32 = 0x8c0b0;
const PL20_DOWN: u32 = 0x8c030;
const PL20_FOURTH: u32 = 0x8bfb0;
const PL01_SECOND: u32 = 0x8c620;
const PL01_THIRD: u32 = 0x8c5a0;
const PL01_DOWN: u32 = 0x8c520;
const PL01_FOURTH: u32 = 0x8c4b0;
const PL02_SECOND: u32 = 0x8d410;
const PL02_LAST: u32 = 0x8d350;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Duel {
    turns: [u32; 2],
    windows: u32,
    finisher: u32,
}

impl Duel {
    fn window(&self, index: u32) -> u32 {
        self.windows + 6 * index
    }
}

impl Player<'_, '_> {
    fn duel_reader(&mut self, d: Duel) -> Result<()> {
        if !self.has(PRESSED, X)? {
            return Ok(());
        }
        let reader = self.read::<u32>(READER)?;
        let idle = self.scene.idle;
        let down = self.has(HELD, Pad::DOWN as u32)?;
        let (clip, next, phase, window) = match reader {
            PL20_SECOND => (118, if down { PL20_DOWN } else { PL20_THIRD }, 2, 1),
            PL20_THIRD => (120, PL20_FOURTH, 3, 2),
            PL20_FOURTH => (126, idle, 4, 2),
            PL20_DOWN => (124, idle, 3, 2),
            PL01_SECOND if down => (118, PL01_DOWN, 2, 7),
            PL01_SECOND => (118, PL01_THIRD, 2, 4),
            PL01_THIRD => (120, PL01_FOURTH, 3, 5),
            PL01_FOURTH => (122, idle, 4, 6),
            PL01_DOWN => (119, idle, 3, 7),
            PL02_SECOND => (117, PL02_LAST, 2, 9),
            PL02_LAST => {
                let slow = self.rng.below(100) > 70;
                self.write(EXTRA, if slow { 121i32 } else { 120 })?;
                self.write(DELAY, if slow { 0u16 } else { 30 })?;
                (118, idle, 3, 10)
            }
            _ if reader == idle => return Ok(()),
            _ => return Err("Invalid RFD duel reader".into()),
        };
        self.write(CLIP, clip)?;
        if next != idle {
            self.write(READER, idle)?;
        }
        self.write(NEXT_READER, next)?;
        self.write(NEXT_PHASE, phase as u16)?;
        self.write(FOLLOWUP, CONTINUE)?;
        self.write(BLEND, if reader == PL01_FOURTH { 0i32 } else { 2 })?;
        self.write(HIT_PLAYER, 0i16)?;
        if reader != PL01_DOWN {
            self.write(NEXT_WINDOW, d.window(window))?;
        }
        match reader {
            PL20_FOURTH | PL20_DOWN => self.write(SLIDE, 8f32),
            PL01_DOWN => self.write(SLIDE, 7f32),
            PL02_SECOND => self.write(SLIDE, 3f32),
            _ => Ok(()),
        }
    }

    fn duel_track(&mut self, slot: u32) -> Result<()> {
        self.write(EVENTS, actions::handler(self.ram, self.actor, 32, slot)?)
    }
    fn pl20(&mut self, d: Duel) -> Result<()> {
        match self.read::<i32>(ANIMATION)? {
            118 => self.duel_track(9)?,
            120 => self.duel_track(10)?,
            124 => {
                self.write(EVENTS, d.finisher)?;
                self.slide_hit(16, 34, 0.94)?;
            }
            126 => {
                self.duel_track(11)?;
                self.slide_hit(7, 17, 0.93)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn pl01(&mut self, phase: i16) -> Result<()> {
        if phase == 2 {
            self.slide_hit(i32::MIN, 16, 0.94)?;
        }
        match self.read::<i32>(ANIMATION)? {
            118 => self.duel_track(9)?,
            120 => self.duel_track(10)?,
            119 => {
                self.slide_hit(15, 26, 0.6)?;
                self.duel_track(12)?;
            }
            122 => self.duel_track(11)?,
            _ => {}
        }
        Ok(())
    }

    fn pl02(&mut self) -> Result<bool> {
        match self.read::<i32>(ANIMATION)? {
            116 => self.slide_hit(4, 14, 0.9)?,
            117 => {
                self.duel_track(9)?;
                self.slide_hit(4, 14, 0.9)?;
            }
            118 if self.has(FLAGS, ENDED)? => self.play(119, 2)?,
            119 => {
                let delay = self.read::<u16>(DELAY)?.wrapping_add(1);
                self.write(DELAY, delay)?;
                if delay < 30 {
                    return Ok(false);
                }
                strikes::end(self.ram, self.actor)?;
                actions::release(self.ram, self.actor, false)?;
                let clip = self.read::<u32>(EXTRA)?;
                self.play(clip, 2)?;
                self.write(SLIDE, if clip != 121 { 7f32 } else { 50. })?;
            }
            120 => {
                self.slide_hit(4, 14, 0.9)?;
                self.write(76, 20f32)?;
                self.write(90, 20i16)?;
                self.duel_track(10)?;
            }
            121 => {
                self.write(76, 50f32)?;
                self.write(90, 50i16)?;
                self.duel_track(12)?;
                let speed = self.read::<f32>(SLIDE)?;
                self.slide_forward(speed)?;
                let next = speed - 5.;
                self.write(SLIDE, if next < 0. { 0. } else { next })?;
            }
            _ => {}
        }
        Ok(true)
    }

    pub(in crate::actors::player) fn duel_combo(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let d = self.ram.read::<Duel>(self.scene.args[0])?;
        if resume != 0 {
            let event = self.attack_chain(op::GuardChain, resume, d.turns)?;
            if event == sequence::INPUT {
                self.duel_reader(d)?;
                return self.attack_chain(op::GuardChain, event, d.turns);
            }
            return Ok(event);
        }
        let phase = self.read::<i16>(PHASE)?;
        match (service, phase) {
            (_, 0) => {
                let (reader, window, speed) = match service {
                    op::Pl20Combo => (PL20_SECOND, 0, 8.5f32),
                    op::Pl01Combo => (PL01_SECOND, 3, 8.5),
                    _ => (PL02_SECOND, 8, 3.),
                };
                self.initial_combo(reader, d.window(window), 0)?;
                self.write(SLIDE, speed)?;
                self.duel_track(8)?;
            }
            (op::Pl20Combo, 2..=5) => self.pl20(d)?,
            (op::Pl01Combo, 2..=5) => self.pl01(phase)?,
            (op::Pl02Combo, 1..=5) if !self.pl02()? => return Ok(0),
            _ => {}
        }
        self.events(self.read(EVENTS)?)
    }
}

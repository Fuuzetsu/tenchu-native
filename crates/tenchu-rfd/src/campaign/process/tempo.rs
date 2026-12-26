//! Stage openings and the optional idle and time limits.
use super::*;
use crate::tasks::{Spec, Tasks};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Timing {
    track: Option<u16>,
    timer: u32,
}

fn opening(stage: u32, layout: u32) -> Result<usize> {
    let column = if layout > 2 { 0 } else { layout };
    // Three contiguous tables. Stage 26 looks at the original layout,
    // even when the story table would have fallen back to column zero.
    Ok(match stage {
        0..=9 => stage * 3 + column,
        29 | 30 => 30 + (stage - 29) * 3 + column,
        10..=28 => 36 + stage - 10 + u32::from(stage == 26 && layout != 0),
        _ => return Err("Unknown RFD intro stage".into()),
    } as usize)
}

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn begin_intro(&mut self) -> Result<()> {
        let w = self.w;
        if w.stage == u32::from(crate::extra::STAGE) {
            self.host.timing.track = None;
            self.host.graphics.overlay.fade.start(60, FROM_BLACK);
            return self.ram.write(w.controller, &[0; 2]);
        }
        let intro = self.host.files.regions.intros[opening(w.stage, w.layout)?];
        self.host.timing.track = intro.track;
        if intro.fade {
            self.host
                .graphics
                .overlay
                .fade
                .start(intro.frames, intro.mode);
        } else {
            revive::control_lock(self.ram, w.locks, w.recovery.lock, true)?;
        }
        self.ram
            .write(w.controller, bytes_of(&u16::from(!intro.fade)))
    }
    pub(super) fn load_intro(&mut self) -> Result<u32> {
        if let Some(track) = self.host.timing.track
            && !self.music(op::LoadSong, [u32::from(track), 1, 0, 0])?
        {
            return Ok(0);
        }
        self.flow.phase = 3;
        Ok(0)
    }
    pub(super) fn play_intro(&mut self) -> Result<bool> {
        Ok(self.host.timing.track.is_none() || self.music(op::PlaySong, [0; 4])?)
    }
    pub(super) fn start_clock(&mut self) -> Result<()> {
        let spec = Spec {
            callback: self.w.timer,
            priority: 32000,
            size: 32 + size_of::<Timer>() as u32,
            label: *b"TIma",
            alternate: 0,
            group: 2,
        };
        let timer = self
            .host
            .tasks
            .schedule(self.ram, &mut self.host.pool, spec)?;
        let start = self.ram.read(self.w.clock.frames + 8)?;
        let state = Timer {
            idle: u32::from(self.flow.idle as u16) * 60,
            limit: u32::from(self.flow.limit as u16) * 60,
            last_input: start,
            start,
        };
        self.ram.write(timer + 32, bytes_of(&state))?;
        self.ram.write(self.w.limits, &[0; 4])?;
        self.host.timing.timer = timer;
        Ok(())
    }
    pub(super) fn stop_clock(&mut self) -> Result<()> {
        Tasks::destroy(self.ram, self.host.timing.timer)
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Timer {
    idle: u32,
    limit: u32,
    last_input: u32,
    start: u32,
}

#[derive(Debug, PartialEq)]
enum Event {
    Waiting,
    Stop,
    Idle,
    Expired,
    Countdown(u8),
}

impl Timer {
    fn tick(&mut self, mode: u16, frame: u32, input: bool) -> Event {
        if mode == 12 {
            return Event::Stop;
        }
        // Both retail comparisons subtract the current frame from the
        // saved frame and negate only zero. Preserve unsigned wraparound.
        if self.idle != 0 {
            if input {
                self.last_input = frame;
            } else if self.last_input.wrapping_sub(frame) >= self.idle {
                return Event::Idle;
            }
        }
        if self.limit != 0 {
            let elapsed = self.start.wrapping_sub(frame);
            if elapsed >= self.limit {
                return Event::Expired;
            }
            let seconds = (self.limit - elapsed) / 60;
            if mode == 3 && seconds < 60 {
                return Event::Countdown(seconds as u8);
            }
        }
        Event::Waiting
    }
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    [task, clock, limits, controls]: [u32; 4],
) -> Result<u32> {
    let clock = ram.read::<Clock>(clock)?;
    let mut timer = ram.read::<Timer>(task + 32)?;
    let mode = ram.read(clock.mode)?;
    let [right, speed, held, text] = ram.read::<[u32; 4]>(controls)?;
    let input = timer.idle != 0
        && mode != 12
        && (ram.read::<[i16; 2]>(right)? != [0; 2]
            || ram.read::<[i16; 2]>(speed)? != [0; 2]
            || ram.read::<[u32; 2]>(held)? != [0; 2]);
    let event = timer.tick(mode, ram.read(clock.frames + 8)?, input);
    if input {
        ram.write(task + 32, bytes_of(&timer))?;
    }
    match event {
        Event::Waiting => return Ok(0),
        Event::Countdown(seconds) => {
            ram.write(text, &[b'0' + seconds / 10, b'0' + seconds % 10, 0])?;
            return Ok(if seconds < 10 { 0x40000080 } else { 0x40808080 });
        }
        Event::Stop => {}
        Event::Idle => {
            clock.change(ram, 12)?;
        }
        Event::Expired => ram.write(limits, bytes_of(&0x80u32))?,
    }
    ram.write(task, &[0; 4])?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonus_columns_and_training_use_different_layout_fallbacks() -> Result<()> {
        assert_eq!(opening(9, 2)?, 29);
        assert_eq!(opening(29, 1)?, 31);
        assert_eq!(opening(30, 4)?, 33);
        assert_eq!(opening(10, 1)?, 36);
        assert_eq!(opening(26, 0)?, 52);
        assert_eq!(opening(26, 3)?, opening(27, 0)?);
        assert_eq!(opening(28, 2)?, 54);
        Ok(())
    }

    #[test]
    fn forward_ticks_wrap_to_expiry_and_idle_precedes_the_time_limit() {
        let mut timer = Timer {
            idle: 60,
            limit: 600,
            last_input: 40,
            start: 40,
        };
        assert_eq!(timer.tick(3, 40, false), Event::Countdown(10));
        assert_eq!(timer.tick(3, 41, false), Event::Idle);
        assert_eq!(timer.tick(3, 41, true), Event::Expired);
        assert_eq!(timer.last_input, 41);
        assert_eq!(timer.tick(12, 42, true), Event::Stop);
        assert_eq!(timer.last_input, 41);
    }

    #[test]
    fn countdown_only_draws_during_play_and_for_the_final_minute() {
        let mut timer = Timer {
            idle: 0,
            limit: 3600,
            last_input: 0,
            start: 0,
        };
        assert_eq!(timer.tick(3, 0, false), Event::Waiting);
        assert_eq!(timer.tick(4, u32::MAX, false), Event::Waiting);
        assert_eq!(timer.tick(3, u32::MAX, false), Event::Countdown(59));
        assert_eq!(
            timer.tick(3, 0u32.wrapping_sub(3599), false),
            Event::Countdown(0)
        );
        assert_eq!(
            timer.tick(3, 0u32.wrapping_sub(3600), false),
            Event::Expired
        );
    }
}

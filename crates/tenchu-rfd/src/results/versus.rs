//! Versus completion. A zero on the clock is still a playable tick.
//! The result panel returns the action to request on the first player.
use super::Objective;
use crate::{
    actors::flags,
    host::{Host, Memory},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Match {
    players: [u32; 2],
    locks: u32,
    record: u32,
    choice: u32,
    online: u32,
    signals: u32,
    display: [u32; 4],
}

#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq, Eq)]
#[repr(C)]
struct Score {
    wins: [u8; 2],
    streak: u8,
    winner: u8,
}

impl Score {
    fn result(&mut self, first: f32, second: f32, online: bool) {
        let winner = match (first < 1., second < 1.) {
            (true, true) => Some(0),
            (true, false) => Some(2),
            (false, true) => Some(1),
            _ => None,
        };
        if let Some(next) = winner {
            if !online {
                if next == 0 {
                    self.streak = 0;
                } else {
                    self.streak = if self.winner == next {
                        self.streak.wrapping_add(1)
                    } else {
                        1
                    };
                    let wins = &mut self.wins[next as usize - 1];
                    *wins = wins.wrapping_add(1);
                }
            }
            self.winner = next;
        }
        if !online {
            self.wins = self.wins.map(|wins| wins.min(99));
            self.streak = self.streak.min(99);
        }
    }
}

fn duration(limits: [i32; 4], choice: u32, pal: bool) -> Result<i32> {
    let frames = *limits
        .get(choice as usize)
        .ok_or("Invalid RFD versus duration")?;
    Ok(if pal {
        (frames as f32 / 1.2) as i32
    } else {
        frames
    })
}

#[repr(u32)]
enum Cue {
    None,
    Intro,
    TimeUp,
    Verdict,
    Signal,
    Results,
    OnlineResults,
}

impl Match {
    fn step<S>(
        self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        event: &mut Objective,
    ) -> Result<Cue> {
        let [a, b] = self.players;
        match event.phase {
            0 if b != 0 && ram.read::<u32>(b + 796)? & 2 != 0 => {
                event.done = 0;
                event.time = duration(
                    host.files.objectives.limits,
                    self.choice,
                    self.display[0] != 0,
                )?;
                event.phase = 1;
                return Ok(Cue::Intro);
            }
            1 if event.done != 0 => {
                flags(ram, self.locks, 7, 0)?;
                event.phase = 2;
            }
            2 => {
                if self.choice != 3 {
                    host.draw_objective(ram, *event, 10, self.display)?;
                    if event.time < 0 {
                        event.time = 0;
                        event.done = 0;
                        event.phase = 100;
                        return Ok(Cue::TimeUp);
                    }
                    event.time -= 1;
                }
                if ram.read::<u16>(a + 760)? & 4 != 0 || ram.read::<u16>(b + 760)? & 4 != 0 {
                    let mut score = ram.read::<Score>(self.record)?;
                    score.result(ram.read(a + 72)?, ram.read(b + 72)?, self.online != 0);
                    ram.write(self.record, bytes_of(&score))?;
                    flags(ram, self.locks, 0, 7)?;
                    if self.online != 0 {
                        event.phase = 1000;
                        return Ok(Cue::Signal);
                    }
                    event.done = 0;
                    event.phase = 100;
                    return Ok(Cue::Verdict);
                }
            }
            100 | 1001 if event.done != 0 => {
                let online = event.phase == 1001;
                event.done = 0;
                event.phase = 101;
                return Ok(if online {
                    Cue::OnlineResults
                } else {
                    Cue::Results
                });
            }
            101 if (1..=3).contains(&event.done) => {
                let request = [super::REMATCH, super::CHANGE_MATCH, super::LEAVE_MATCH]
                    [event.done as usize - 1];
                let action = ram.read::<u16>(a + 760)? | request;
                ram.write(a + 760, bytes_of(&action))?;
                event.phase = 102;
            }
            1000 if self.signals & 4 != 0 => {
                event.done = 0;
                event.phase = 1001;
                return Ok(Cue::Verdict);
            }
            _ => {}
        }
        Ok(Cue::None)
    }
}

impl<S> Host<S> {
    pub(crate) fn versus(&mut self, ram: &mut Memory<'_>, event: u32, context: u32) -> Result<u32> {
        let mut objective = ram.read(event + 60)?;
        let cue = ram
            .read::<Match>(context)?
            .step(self, ram, &mut objective)?;
        ram.write(event + 60, bytes_of(&objective))?;
        Ok(cue as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pal_limits_truncate_after_the_single_precision_division() -> Result<()> {
        let limits = [18000, 36000, 54000, 356400];
        assert_eq!(duration(limits, 0, true)?, 14999);
        assert_eq!(duration(limits, 1, true)?, 29999);
        assert_eq!(duration(limits, 2, true)?, 45000);
        Ok(())
    }

    #[test]
    fn draw_ends_the_run_without_changing_match_totals() {
        let mut record = Score {
            wins: [99, 2],
            streak: 99,
            winner: 1,
        };
        record.result(1., 0., false);
        assert_eq!((record.wins, record.streak), ([99, 2], 99));
        record.result(0., 0., false);
        assert_eq!((record.wins, record.streak, record.winner), ([99, 2], 0, 0));
        record.result(0., 1., false);
        assert_eq!((record.wins, record.streak, record.winner), ([99, 3], 1, 2));
    }
}

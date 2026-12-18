//! Music requests first poll the pending track. A request for a different
//! track while opening the previous one still reports the previous result.
use crate::{
    files::Files,
    host::{Memory, op},
};
use std::collections::VecDeque;
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(i32)]
enum State {
    #[default]
    Idle = 1,
    Loading = 2,
    Paused = 4,
    Fading = 5,
    Playing = 6,
    Stopped = 10,
}

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(i32)]
enum Pending {
    Extract,
    Open,
    #[default]
    Ready,
}

#[derive(Debug, PartialEq, Eq)]
#[repr(u32)]
enum Action {
    Wait,
    Ready,
    Extract,
    Open,
    Close,
}

#[derive(Default)]
struct Cache(VecDeque<(u16, u16)>);

impl Cache {
    fn request(&mut self, track: u16) -> (bool, Option<u16>) {
        let mut plays = 1;
        let mut evict = None;
        if let Some(i) = self.0.iter().position(|&(id, _)| id == track) {
            let (_, count) = self.0.remove(i).unwrap();
            if count == 5 {
                evict = Some(track);
            } else {
                plays = count + 1;
            }
        }
        if self.0.len() >= 10 {
            evict = self.0.pop_front().map(|(id, _)| id);
        }
        self.0.push_back((track, plays));
        (plays > 1, evict)
    }
}

#[derive(Default)]
pub(crate) struct Player {
    track: Option<u16>,
    cache: Cache,
    pending: Pending,
    state: State,
    repeat: bool,
    level: i32,
    fading: bool,
    amount: i32,
    step: i32,
}

const MAX: u32 = 0x3fff;

fn attenuation(value: u32, range: u32) -> i32 {
    (value.min(MAX) * range / MAX) as i32 - 6400
}

fn setting(percent: i8) -> u16 {
    (percent as u16).wrapping_mul(164).min(MAX as u16)
}

impl Player {
    fn load(&mut self, id: u16, repeat: bool, stream: bool) -> (Action, Option<u16>) {
        match self.pending {
            Pending::Extract => return (Action::Extract, None),
            Pending::Open => {
                self.pending = Pending::Ready;
                self.state = State::Loading;
                return (Action::Open, None);
            }
            Pending::Ready if self.track == Some(id) => return (Action::Ready, None),
            Pending::Ready => {}
        }
        let close = self.track.is_some() && stream;
        let track = if id >= 66 { 0 } else { id };
        self.track = Some(track);
        self.state = State::Loading;
        self.repeat = repeat;
        let (hit, evict) = self.cache.request(track);
        self.pending = if hit { Pending::Open } else { Pending::Extract };
        (if close { Action::Close } else { Action::Wait }, evict)
    }

    fn fade(&mut self, active: bool, step: i32) {
        self.fading = active;
        if active {
            self.step = step;
            self.state = State::Fading;
        } else {
            self.state = State::Idle;
            self.amount = 0;
        }
    }

    fn update(&mut self, ended: bool) -> (Option<i32>, bool) {
        let mut level = None;
        let mut stop = false;
        if self.fading {
            self.amount = self.amount.wrapping_sub(self.step);
            level = Some(self.level.wrapping_add(self.amount).max(-6400));
            if self.amount <= -6400 {
                self.state = State::Idle;
                self.fading = false;
                self.amount = 0;
                stop = true;
            }
        }
        if ended {
            self.state = State::Stopped;
        }
        (level, stop)
    }

    pub fn request(
        &mut self,
        files: &mut Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::InitSongs => self.state = State::Idle,
            op::LoadSong => {
                let (action, evict) = self.load(a as u16, b != 0, c != 0);
                if let Some(old) = evict {
                    files.evict_music(old)?;
                }
                if matches!(action, Action::Extract | Action::Open) {
                    let id = self.track.ok_or("Missing RFD music selection")?;
                    let path = files.music_path(id);
                    ram.write(d, path.as_bytes())?;
                    ram.write(d + path.len() as u32, &[0])?;
                }
                return Ok(action as u32);
            }
            op::SongExtracted => self.pending = Pending::Open,
            op::CloseSong => {
                if a != 0 {
                    self.state = State::Idle;
                    self.track = None;
                }
            }
            op::PlaySong => {
                self.state = State::Playing;
                ram.write(a, &self.level.to_le_bytes())?;
                return Ok(self.repeat.into());
            }
            op::PauseSong => self.state = State::Paused,
            op::ResumeSong => self.state = State::Playing,
            op::StopSong => self.state = State::Stopped,
            op::FadeSong => self.fade(a != 0, b as i32),
            op::FadeMusic => {
                let fraction = b as f32 / MAX as f32;
                self.fade(a != 0, (fraction * 6400.) as i32);
            }
            op::UpdateSong => {
                let (level, stop) = self.update(a != 0);
                if let Some(level) = level {
                    ram.write(b, &level.to_le_bytes())?;
                }
                return Ok(u32::from(level.is_some()) | u32::from(stop) << 1);
            }
            op::SongState => return Ok(self.state as u32),
            op::SongRepeat => self.repeat = a != 0,
            op::SongVolume => {
                self.level = attenuation(a, 6400);
                return Ok(self.level as u32);
            }
            op::ChannelLevel => return Ok(attenuation(a, 6400) as u32),
            op::EffectLevel => return Ok(attenuation(a, 5400) as u32),
            op::VolumeSetting => return Ok(setting(a as i8) as u32),
            _ => unreachable!(),
        }
        Ok(0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sixth_request_forces_extraction_and_hits_refresh_the_eviction_order() {
        let mut cache = Cache::default();
        for track in 0..10 {
            assert_eq!(cache.request(track), (false, None));
        }
        assert_eq!(cache.request(0), (true, None));
        assert_eq!(cache.request(10), (false, Some(1)));
        for _ in 0..3 {
            assert_eq!(cache.request(0), (true, None));
        }
        assert_eq!(cache.request(0), (false, Some(0)));
        assert_eq!(cache.request(0), (true, None));
    }

    #[test]
    fn opening_a_track_satisfies_the_poll_even_if_the_caller_requested_another() {
        let mut player = Player::default();
        assert_eq!(player.load(3, true, false).0, Action::Wait);
        assert_eq!(player.load(4, false, false).0, Action::Extract);
        player.pending = Pending::Open;
        assert_eq!(player.load(4, false, false).0, Action::Open);
        assert_eq!(player.track, Some(3));
        assert!(player.repeat);
        assert_eq!(player.load(4, false, true).0, Action::Close);
    }

    #[test]
    fn fade_end_uses_the_amount_even_after_the_output_reaches_minimum() {
        let mut player = Player {
            level: -3500,
            ..Default::default()
        };
        player.fade(true, 3200);
        assert_eq!(player.update(false), (Some(-6400), false));
        assert_eq!(player.update(false), (Some(-6400), true));
        assert_eq!(player.amount, 0);
        assert_eq!(player.update(false), (None, false));
    }
}

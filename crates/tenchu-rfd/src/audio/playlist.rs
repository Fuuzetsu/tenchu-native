//! Music requests first poll the pending track. A request for a different
//! track while opening the previous one still reports the previous result.
use super::{
    Decoder,
    stream::{STORAGE, Track},
};
use crate::{
    files::{self, Container, Files},
    host::{Memory, op},
};
use std::collections::VecDeque;
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(i32)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) enum State {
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
#[derive(serde::Serialize, serde::Deserialize)]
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Player {
    pub stream: Option<Track>,
    retired: Option<Vec<u8>>,
    storage: Option<Vec<u8>>,
    pub sequence: Option<u64>,
    pub track: Option<u16>,
    cache: Cache,
    pending: Pending,
    pub(super) state: State,
    repeat: bool,
    level: i32,
    fading: bool,
    amount: i32,
    step: i32,
}

const MAX: u32 = 0x3fff;

pub(super) fn attenuation(value: u32, range: u32) -> i32 {
    (value.min(MAX) * range / MAX) as i32 - 6400
}

pub(crate) fn setting(percent: i8) -> u16 {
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
        let track = if id >= tenchu_assets::darkness::music::TRACK_COUNT {
            0
        } else {
            id
        };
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

    fn close(&mut self) {
        if let Some(track) = self.stream.take() {
            self.retired = Some(track.into_storage());
            self.sequence = None;
        }
    }

    pub fn service(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        if let Some(track) = &mut self.stream {
            track.update(files)?;
        }
        if let Some(data) = self.retired.take() {
            self.storage = Some(data);
        }
        Ok(())
    }

    pub fn tick(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        let Some(track) = self.stream.as_ref() else {
            return Ok(());
        };
        let (level, stop) = self.update(track.stopped);
        let track = self.stream.as_mut().unwrap();
        if let Some(level) = level {
            track.level(level);
        }
        if stop {
            track.stop(files)?;
        }
        Ok(())
    }

    pub(super) fn limit(&mut self, value: u32, percent: i8) -> u32 {
        self.volume(value.min(u32::from(setting(percent))))
    }

    fn volume(&mut self, value: u32) -> u32 {
        self.level = attenuation(value, 6400);
        self.stream
            .as_mut()
            .is_none_or(|track| track.level(self.level))
            .into()
    }

    pub fn request(
        &mut self,
        files: &mut Files<impl ReadAt>,
        pool: &mut crate::pool::Pool,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, _, _]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::InitSongs => self.state = State::Idle,
            op::LoadSong => {
                let (action, evict) = self.load(a as u16, b != 0, self.stream.is_some());
                if let Some(old) = evict {
                    files.evict_music(old)?;
                }
                match action {
                    Action::Wait => {}
                    Action::Ready => return Ok(1),
                    Action::Extract => {
                        let path = files.music_path(self.track.unwrap()).to_owned();
                        if files.extract(ram, pool, Container::Music, &path[7..], &path)? {
                            self.pending = Pending::Open;
                        }
                    }
                    Action::Open => {
                        self.close();
                        let path = files::path(files.music_path(self.track.unwrap()))?;
                        let decoder = Decoder::open(path, files)?;
                        let mut track = Track::open(
                            decoder,
                            self.storage.take().unwrap_or_else(|| vec![0; STORAGE]),
                        );
                        track.level(self.level);
                        self.stream = Some(track);
                        return Ok(1);
                    }
                    Action::Close => self.close(),
                }
                return Ok(0);
            }
            op::CloseSong => {
                if self.stream.is_some() {
                    self.close();
                    self.state = State::Idle;
                    self.track = None;
                }
            }
            op::PlaySong => {
                if let Some(track) = &mut self.stream {
                    track.stop(files)?;
                    track.play(self.repeat);
                    track.level(self.level);
                    self.state = State::Playing;
                }
            }
            op::PauseSong | op::ResumeSong => {
                if let Some(track) = &mut self.stream {
                    let pause = op == op::PauseSong;
                    self.state = if pause { State::Paused } else { State::Playing };
                    track.pause(pause);
                }
            }
            op::FadeMusic => self.fade(
                self.stream.is_some(),
                ((a as f32 / MAX as f32) * 6400.) as i32,
            ),
            op::SongState => return Ok(self.state as u32),
            op::SongVolume => return Ok(self.volume(a)),
            op::LimitSongVolume => return Ok(self.limit(a, b as i8)),
            op::ChannelLevel => return Ok(attenuation(a, 6400) as u32),
            op::VolumeSetting => return Ok(setting(a as i8) as u32),
            _ => unreachable!(),
        }
        Ok(1)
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

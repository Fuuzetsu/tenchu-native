//! The event music player issues one stream operation per manager tick.
//! There is only one pending request. Later commands can overwrite it
//! while the current music is fading or loading.
use crate::{
    audio::Song,
    host::{Host, Memory, op},
};
use tenchu_assets::{ReadAt, Result};

#[repr(u8)]
#[derive(Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
enum Request {
    #[default]
    None,
    Stop,
    Change,
    Close,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Music {
    action: Request,
    step: u8,
    track: u16,
    once: bool,
    playing_once: bool,
    queued: Request,
    queued_track: i8,
    queued_once: bool,
}

impl Music {
    pub(super) fn reset(&mut self) {
        self.action = Request::None;
        self.once = false;
        self.playing_once = false;
    }
    pub(super) fn restore(&mut self, stage: usize) {
        const SOUNDTRACK: [u16; 10] = [0, 3, 8, 7, 9, 18, 20, 21, 31, 31];
        self.action = Request::Change;
        self.step = 0;
        self.track = SOUNDTRACK.get(stage).copied().unwrap_or_default();
    }
    pub(super) fn busy(&self) -> bool {
        self.action != Request::None
    }
    pub(super) fn queue(&mut self, opcode: u32, id: u16) {
        let request = match opcode {
            0x37 => Request::Stop,
            0x39 => Request::Close,
            _ => Request::Change,
        };
        let once = opcode == 0x38;
        if self.busy() {
            self.queued = request;
            if request == Request::Change {
                self.queued_once = once;
                self.queued_track = id as i8;
            }
        } else {
            self.action = request;
            self.step = 0;
            self.queued = Request::None;
            if request == Request::Change {
                self.once = once;
                self.track = id;
            }
        }
    }

    fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        mode: u32,
        pal: u32,
    ) -> Result<()> {
        use Request::*;
        match (self.action, self.step) {
            (None, _) => {}
            (_, 0) => match host.audio.song() {
                Song::Playing | Song::Stopped => self.step = 1,
                Song::Fading => self.step = 2,
                Song::Idle if self.action == Change => self.step = 3,
                Song::Idle => self.action = None,
                Song::Loading | Song::Paused => {}
            },
            (_, 1) => {
                let ok = if self.action == Close || self.playing_once {
                    host.request(ram, op::CloseSong, [0; 4])?
                } else {
                    host.request(ram, op::FadeMusic, [550, mode, pal, 0])?
                };
                if ok != 0 {
                    self.step = 2;
                }
            }
            (_, 2) if host.audio.song() == Song::Idle => {
                if self.action == Change {
                    self.step = 3;
                } else {
                    self.action = None;
                }
            }
            (Change, 3)
                if host.request(
                    ram,
                    op::LoadSong,
                    [self.track.into(), u32::from(!self.once), 0, 0],
                )? != 0 =>
            {
                self.playing_once = self.once;
                self.step = 4;
            }
            (Change, 4) if host.request(ram, op::PlaySong, [0; 4])? != 0 => self.action = None,
            _ => {}
        }
        if !self.busy() && self.queued != None {
            self.action = std::mem::take(&mut self.queued);
            self.step = 0;
            self.once = self.queued_once;
            self.track = self.queued_track as u16;
        }
        Ok(())
    }
}

pub(super) fn advance(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    mode: u32,
    pal: u32,
) -> Result<()> {
    let mut music = std::mem::take(&mut host.events.music);
    let result = music.update(host, ram, mode, pal);
    host.events.music = music;
    result
}

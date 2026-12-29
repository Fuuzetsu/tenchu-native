//! GameBGMCtrl and the independent SPU2 block-transfer consumer.
use super::{Assets, Music, ReadAt, Result};
use tenchu_assets::kurenai::audio::{HALF_FRAMES, Track};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    #[default]
    Idle,
    Ready,
    Playing,
    Fading,
    Paused,
    Ended,
}

#[derive(Default, Clone, Copy)]
enum Step {
    #[default]
    Check,
    Close,
    CheckClose,
    Wait,
    Open,
    Start,
}

pub(super) struct Controller {
    request: Option<Music>,
    pending: Option<Music>,
    last: Music,
    step: Step,
    pub status: Status,
    pub track: Option<u8>,
    stream: Option<Stream>,
    maximum: [u16; 2],
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            request: None,
            pending: None,
            last: Music::Loop(0),
            step: Step::Check,
            status: Status::Idle,
            track: None,
            stream: None,
            maximum: [0x7ffe; 2],
        }
    }
}

impl Controller {
    pub fn request(&mut self, request: Music) {
        let next = Some(if request == Music::Resume {
            self.last
        } else {
            request
        });
        if self.request.is_some() {
            self.pending = next;
        } else {
            self.request = next;
            self.pending = None;
            self.step = Step::Check;
        }
    }

    pub fn volume(&mut self, gain: [u16; 2]) {
        self.maximum = gain.map(|v| v << 1);
        if let Some(stream) = &mut self.stream {
            stream.volume = self.maximum;
        }
    }

    pub fn pause(&mut self, paused: bool) {
        if self.track.is_none() {
            return;
        }
        if let Some(stream) = &mut self.stream {
            stream.pause_requested = paused;
            if !paused && self.status == Status::Paused {
                stream.index = 0;
                self.status = Status::Playing;
            }
        }
    }

    pub fn tick(&mut self, assets: &Assets<impl ReadAt>, paused: bool) -> Result<()> {
        let Some(command) = self.request else {
            return Ok(());
        };
        let playing = matches!(command, Music::Loop(_) | Music::Once(_));
        match self.step {
            Step::Check => match self.status {
                Status::Playing | Status::Ended => self.step = Step::Close,
                Status::Fading => self.step = Step::Wait,
                Status::Idle if playing => self.step = Step::Open,
                Status::Idle => self.request = None,
                _ => {}
            },
            Step::Close => {
                if self.status == Status::Ended {
                    self.status = Status::Idle;
                } else if let Some(stream) = &mut self.stream {
                    self.track = None;
                    if command == Music::Stop || matches!(self.last, Music::Once(_)) {
                        stream.close = true;
                    } else {
                        self.status = Status::Fading;
                    }
                }
                self.step = Step::CheckClose;
            }
            Step::CheckClose | Step::Wait => {
                if self.status == Status::Idle {
                    if playing {
                        self.step = Step::Open;
                    } else {
                        self.request = None;
                    }
                } else if self.status == Status::Ended && matches!(self.step, Step::CheckClose) {
                    self.step = Step::Close;
                }
            }
            Step::Open => {
                if self.status == Status::Ended {
                    self.step = Step::Close;
                } else if self.status == Status::Idle
                    && let Music::Loop(id) | Music::Once(id) = command
                {
                    self.stream =
                        Some(Stream::open(assets, id, matches!(command, Music::Once(_)))?);
                    self.status = Status::Ready;
                    self.last = command;
                    self.step = Step::Start;
                }
            }
            Step::Start => {
                if !paused
                    && self.status == Status::Ready
                    && let Music::Loop(id) | Music::Once(id) = command
                {
                    self.track = Some(id);
                    self.stream.as_mut().unwrap().volume = self.maximum;
                    self.status = Status::Playing;
                    self.request = None;
                }
            }
        }
        if self.request.is_none() {
            self.request = self.pending.take();
            self.step = Step::Check;
        }
        Ok(())
    }

    pub fn frame(&mut self, assets: &Assets<impl ReadAt>) -> Result<[i32; 2]> {
        if !matches!(self.status, Status::Playing | Status::Fading) {
            return Ok([0; 2]);
        }
        let stream = self.stream.as_mut().unwrap();
        let sample = stream.dma[stream.index];
        let output = if stream.pause_requested {
            [0; 2]
        } else {
            std::array::from_fn(|c| (i32::from(sample[c]) * i32::from(stream.volume[c])) >> 15)
        };
        stream.index += 1;
        if stream.index.is_multiple_of(HALF_FRAMES) {
            self.status = stream.interrupt(assets, self.status)?;
            if matches!(self.status, Status::Idle | Status::Ended) {
                self.stream = None;
            }
        }
        Ok(output)
    }
}

const RING_HALVES: usize = 32;
const READ_HALVES: usize = 4;

struct Stream {
    file: Track,
    once: bool,
    dma: Vec<[i16; 2]>,
    index: usize,
    ring: Vec<[i16; 2]>,
    read: usize,
    filled: usize,
    next: u32,
    draining: bool,
    pause_requested: bool,
    close: bool,
    volume: [u16; 2],
}

impl Stream {
    fn open(assets: &Assets<impl ReadAt>, id: u8, once: bool) -> Result<Self> {
        let file = assets.music_track(id)?;
        // _BG_PreLoad primes both DMA halves BEFORE the 32-half read, so
        // the first pass and subsequent wraps have different padding.
        let dma = assets.music_read(&file, 0, 2)?;
        let ring = assets.music_read(&file, 2, RING_HALVES as u32)?;
        Ok(Self {
            file,
            once,
            dma,
            ring,
            index: 0,
            read: 0,
            filled: RING_HALVES,
            next: RING_HALVES as u32 + 2,
            draining: false,
            pause_requested: false,
            close: false,
            volume: [0; 2],
        })
    }

    fn interrupt(&mut self, assets: &Assets<impl ReadAt>, status: Status) -> Result<Status> {
        let destination = &mut self.dma[self.index - HALF_FRAMES..self.index];
        self.index %= 2 * HALF_FRAMES;
        if self.filled == 0 {
            destination.fill([0; 2]);
            return Ok(if self.close {
                Status::Idle
            } else {
                Status::Ended
            });
        }
        let start = self.read * HALF_FRAMES;
        destination.copy_from_slice(&self.ring[start..start + HALF_FRAMES]);
        self.read = (self.read + 1) % RING_HALVES;
        self.filled -= 1;
        if self.draining {
            return Ok(if self.close { Status::Idle } else { status });
        }
        if self.read.is_multiple_of(READ_HALVES) {
            let start = (self.read + RING_HALVES - READ_HALVES) % RING_HALVES * HALF_FRAMES;
            let source = assets.music_read(&self.file, self.next, READ_HALVES as u32)?;
            self.ring[start..start + source.len()].copy_from_slice(&source);
            self.filled += READ_HALVES;
            self.next += READ_HALVES as u32;
            if self.next >= self.file.halves() {
                self.next = 0;
                self.draining = self.once;
            }
        }
        if self.close {
            return Ok(Status::Idle);
        }
        if status == Status::Fading {
            if self.volume == [0; 2] {
                return Ok(Status::Idle);
            }
            // SCP_BGMFadeOut shifts the requested step to the left by one.
            self.volume = [self.volume[0].saturating_sub(550 << 1); 2];
        }
        Ok(if self.pause_requested {
            Status::Paused
        } else {
            status
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encore_snapshots_the_last_opened_track_and_replaces_the_pending_slot() {
        let mut ctrl = Controller {
            last: Music::Once(31),
            ..Controller::default()
        };
        ctrl.request(Music::Loop(7));
        ctrl.request(Music::Stop);
        ctrl.request(Music::Resume);
        assert_eq!(ctrl.request, Some(Music::Loop(7)));
        assert_eq!(ctrl.pending, Some(Music::Once(31)));
    }
}

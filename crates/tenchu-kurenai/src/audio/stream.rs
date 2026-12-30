//! GameBGMCtrl and the independent SPU2 block-transfer consumer.
use super::{Assets, Music, ReadAt, Result, custom::Choices};
use std::sync::Arc;
use tenchu_assets::{
    audio::stream::Clip,
    kurenai::audio::{HALF_FRAMES, Track},
};
use tenchu_audio::library::{Library, Original, Shared, kurenai};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Status {
    #[default]
    Idle,
    Ready,
    Playing,
    Fading,
    Paused,
    Ended,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Step {
    #[default]
    Check,
    Close,
    CheckClose,
    Wait,
    Open,
    Start,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Controller {
    request: Option<Music>,
    pending: Option<Music>,
    last: Music,
    step: Step,
    pub status: Status,
    pub track: Option<u8>,
    #[serde(skip)]
    stream: Option<Stream>,
    // Only needed after a host pause. Keep the source DMA index separate
    // because later fades and stop acknowledgements depend on it.
    #[serde(skip)]
    playback: Option<Box<Stream>>,
    #[serde(skip)]
    pub(super) custom: [Option<Arc<Clip>>; 3],
    #[serde(skip)]
    pub(super) fallback: Option<Arc<Clip>>,
    pub(super) episode: Option<u8>,
    #[serde(skip)]
    choices: Choices,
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
            playback: None,
            custom: Default::default(),
            fallback: None,
            episode: None,
            choices: Choices::default(),
            maximum: [0x7ffe; 2],
        }
    }
}

impl Controller {
    pub(super) fn busy(&self) -> bool {
        self.request.is_some()
    }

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
            stream.cursor.volume = self.maximum;
        }
    }

    pub fn pause(&mut self, paused: bool) {
        if self.track.is_none() {
            return;
        }
        if let Some(stream) = &mut self.stream {
            let cursor = &mut stream.cursor;
            if !paused && cursor.pause_requested {
                // BG_Restart restores the play volume directly even
                // when it cancels a pause before the interrupt.
                cursor.output_volume = cursor.volume;
                if self.status == Status::Paused {
                    cursor.index = 0;
                    self.status = Status::Playing;
                }
            }
            cursor.pause_requested = paused;
        }
    }

    pub fn tick(
        &mut self,
        assets: &Assets<impl ReadAt>,
        paused: bool,
        library: Option<&Shared>,
    ) -> Result<()> {
        let Some(command) = self.request else {
            return Ok(());
        };
        let playing = matches!(command, Music::Loop(_) | Music::Once(_));
        match self.step {
            // SCP_BGMGetStat returns -1 until BG_Thread acknowledges a
            // pause at the next transfer or BG_Restart cancels it.
            Step::Check if self.cursor().is_some_and(|c| c.pause_requested) => {}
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
                        stream.cursor.close = true;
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
                    let cursor = &mut self.stream.as_mut().unwrap().cursor;
                    cursor.volume = self.maximum;
                    cursor.output_volume = self.maximum;
                    self.status = Status::Playing;
                    if let Some(library) = library {
                        self.select(&mut library.lock().unwrap(), true);
                    }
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

    fn shortcut(&self) -> Option<usize> {
        match self.last {
            Music::Loop(10..=21) => Some(0),
            Music::Loop(22 | 23) => Some(1),
            Music::Loop(24 | 25) => Some(2),
            _ => None,
        }
    }

    pub(super) fn select(&mut self, library: &mut Library, record: bool) {
        if !matches!(
            self.status,
            Status::Playing | Status::Paused | Status::Fading
        ) {
            return;
        }
        let (Music::Loop(id) | Music::Once(id)) = self.last else {
            return;
        };
        let slot = self.shortcut();
        let episode = self.episode.filter(|_| slot == Some(0));
        let shortcut = slot.map(|i| [kurenai::MISSION, kurenai::BOSS, kurenai::FINAL][i]);
        let key = kurenai::music(id);
        let specific = episode.map(kurenai::episode);
        if record {
            library.record(
                key.clone(),
                format!("Kurenai · music {id:02}"),
                Original::KurenaiMusic(id),
            );
            if let (Some(episode), Some(key)) = (episode, &specific) {
                library.record(
                    key.clone(),
                    format!("Kurenai · {} music", crate::menu::stage_label(episode)),
                    Original::KurenaiMusic(id),
                );
            }
        }
        self.choices = Choices::select(library, &key, specific.as_deref(), shortcut, record);
    }

    pub(super) fn mission_loop(&self) -> bool {
        !self.busy()
            && self.status == Status::Playing
            && matches!(self.last, Music::Loop(10..=26))
            && self
                .cursor()
                .is_some_and(|c| !c.pause_requested && !c.close)
    }

    pub(super) fn frame(
        &mut self,
        assets: &Assets<impl ReadAt>,
        host_paused: bool,
    ) -> Result<[i32; 2]> {
        if !matches!(self.status, Status::Playing | Status::Fading) {
            return Ok([0; 2]);
        }
        // self.last survives the start of a fade after self.track is cleared.
        let slot = self.shortcut();
        let stream = self.stream.as_mut().unwrap();
        if host_paused && self.playback.is_none() {
            self.playback = Some(Box::new(stream.clone()));
        }
        let source = self.playback.as_deref().unwrap_or(stream);
        let index = source.cursor.index;
        let sample = self
            .choices
            .sample(
                slot.and_then(|i| self.custom[i].as_deref()),
                slot.and(self.fallback.as_deref()),
                || {
                    let half = source.cursor.dma[index / HALF_FRAMES]?;
                    Some(u64::from(half) * HALF_FRAMES as u64 + (index % HALF_FRAMES) as u64)
                },
                !stream.cursor.once,
            )
            .unwrap_or(source.dma[index]);
        let output = if stream.cursor.pause_requested {
            [0; 2]
        } else {
            std::array::from_fn(|c| {
                (i32::from(sample[c]) * i32::from(stream.cursor.output_volume[c])) >> 15
            })
        };
        if let Some(playback) = &mut self.playback
            && !stream.cursor.pause_requested
        {
            playback.advance(assets, Status::Playing)?;
        }
        if !host_paused {
            self.status = stream.advance(assets, self.status)?;
            if matches!(self.status, Status::Idle | Status::Ended) {
                self.stream = None;
                self.playback = None;
                self.choices = Choices::default();
            }
        }
        Ok(output)
    }
}

const RING_HALVES: usize = 32;
const READ_HALVES: usize = 4;

#[derive(Clone)]
struct Stream {
    file: Track,
    dma: Vec<[i16; 2]>,
    ring: Vec<[i16; 2]>,
    cursor: Cursor,
}

/// Record the source of both DMA halves independently. Resuming from a
/// pause resets the playback index without rewinding the ring consumer.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Cursor {
    once: bool,
    dma: [Option<u32>; 2],
    ring: [u32; RING_HALVES / READ_HALVES],
    index: usize,
    read: usize,
    filled: usize,
    next: u32,
    draining: bool,
    pause_requested: bool,
    close: bool,
    volume: [u16; 2],
    output_volume: [u16; 2],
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
            dma,
            ring,
            cursor: Cursor {
                once,
                dma: [Some(0), Some(1)],
                ring: std::array::from_fn(|i| (2 + i * READ_HALVES) as u32),
                index: 0,
                read: 0,
                filled: RING_HALVES,
                next: RING_HALVES as u32 + 2,
                draining: false,
                pause_requested: false,
                close: false,
                volume: [0; 2],
                output_volume: [0; 2],
            },
        })
    }

    fn advance(&mut self, assets: &Assets<impl ReadAt>, status: Status) -> Result<Status> {
        self.cursor.index += 1;
        if self.cursor.index.is_multiple_of(HALF_FRAMES) {
            self.interrupt(assets, status)
        } else {
            Ok(status)
        }
    }

    fn interrupt(&mut self, assets: &Assets<impl ReadAt>, status: Status) -> Result<Status> {
        let cursor = &mut self.cursor;
        let half = cursor.index / HALF_FRAMES - 1;
        let destination = &mut self.dma[cursor.index - HALF_FRAMES..cursor.index];
        cursor.index %= 2 * HALF_FRAMES;
        if cursor.filled == 0 {
            destination.fill([0; 2]);
            cursor.dma[half] = None;
            return Ok(if cursor.close {
                Status::Idle
            } else {
                Status::Ended
            });
        }
        cursor.dma[half] =
            Some(cursor.ring[cursor.read / READ_HALVES] + (cursor.read % READ_HALVES) as u32);
        let start = cursor.read * HALF_FRAMES;
        destination.copy_from_slice(&self.ring[start..start + HALF_FRAMES]);
        cursor.read = (cursor.read + 1) % RING_HALVES;
        cursor.filled -= 1;
        if cursor.draining {
            return Ok(if cursor.close { Status::Idle } else { status });
        }
        if cursor.read.is_multiple_of(READ_HALVES) {
            let start = (cursor.read + RING_HALVES - READ_HALVES) % RING_HALVES * HALF_FRAMES;
            let source = assets.music_read(&self.file, cursor.next, READ_HALVES as u32)?;
            cursor.ring[start / (HALF_FRAMES * READ_HALVES)] = cursor.next;
            self.ring[start..start + source.len()].copy_from_slice(&source);
            cursor.filled += READ_HALVES;
            cursor.next += READ_HALVES as u32;
            if cursor.next >= self.file.halves() {
                cursor.next = 0;
                cursor.draining = cursor.once;
            }
        }
        if cursor.close {
            return Ok(Status::Idle);
        }
        if status == Status::Fading {
            if cursor.volume == [0; 2] {
                return Ok(Status::Idle);
            }
            // SCP_BGMFadeOut shifts the requested step to the left by one.
            cursor.volume = [cursor.volume[0].saturating_sub(550 << 1); 2];
        }
        // BG_SetVolume changes the play volume immediately. BG_Thread
        // programs the device on transfer, after the draining check.
        cursor.output_volume = cursor.volume;
        Ok(if cursor.pause_requested {
            Status::Paused
        } else {
            status
        })
    }
}

impl Controller {
    pub(super) fn cursor(&self) -> Option<&Cursor> {
        self.stream.as_ref().map(|s| &s.cursor)
    }

    pub(super) fn reload(
        &mut self,
        assets: &Assets<impl ReadAt>,
        cursor: Option<Cursor>,
        old: &mut Self,
    ) -> Result<()> {
        if self.episode.is_some_and(|episode| episode >= 18)
            || matches!(self.status, Status::Idle | Status::Ended) != cursor.is_none()
        {
            return Err("Invalid Kurenai stream state".into());
        }
        let Some(cursor) = cursor else { return Ok(()) };
        let (id, once) = match self.last {
            Music::Loop(id) => (id, false),
            Music::Once(id) => (id, true),
            _ => return Err("Missing Kurenai stream track".into()),
        };
        let existing = old.stream.as_ref().filter(|_| self.last == old.last);
        if cursor.index >= 2 * HALF_FRAMES
            || cursor.read >= RING_HALVES
            || cursor.filled > RING_HALVES
            || cursor.once != once
        {
            return Err("Invalid Kurenai stream cursor".into());
        }
        if let Some(stream) = existing
            && cursor.dma == stream.cursor.dma
            && cursor.ring == stream.cursor.ring
        {
            self.stream = old.stream.take();
            self.stream.as_mut().unwrap().cursor = cursor;
            return Ok(());
        }
        let file = assets.music_track(id)?;
        let mut dma = Vec::with_capacity(HALF_FRAMES * 2);
        let mut ring = Vec::with_capacity(HALF_FRAMES * RING_HALVES);
        for (destination, source) in cursor.dma.iter().enumerate() {
            if let Some(stream) = existing.filter(|s| s.cursor.dma[destination] == *source) {
                dma.extend_from_slice(
                    &stream.dma[destination * HALF_FRAMES..(destination + 1) * HALF_FRAMES],
                );
            } else if let Some(offset) = source.filter(|&i| i < file.halves()) {
                dma.extend(assets.music_read(&file, offset, 1)?);
            } else {
                dma.resize(dma.len() + HALF_FRAMES, [0; 2]);
            }
        }
        for (destination, &source) in cursor.ring.iter().enumerate() {
            let size = READ_HALVES * HALF_FRAMES;
            if let Some(stream) = existing.filter(|s| s.cursor.ring[destination] == source) {
                ring.extend_from_slice(&stream.ring[destination * size..(destination + 1) * size]);
            } else if source < file.halves() {
                ring.extend(assets.music_read(&file, source, READ_HALVES as u32)?);
            } else {
                ring.resize(ring.len() + size, [0; 2]);
            }
        }
        self.stream = Some(Stream {
            file,
            dma,
            ring,
            cursor,
        });
        Ok(())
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

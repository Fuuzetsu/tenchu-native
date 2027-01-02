#[cfg(test)]
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};
use tenchu_assets::Result;

mod capture;
#[cfg(not(target_arch = "wasm32"))]
mod compression;
pub mod recording;
pub use capture::Recorder;

const MEMORY_LIMIT: usize = 96 * 1024 * 1024;
// The Xbox campaigns retain two views, decoded textures and audio banks.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Limits {
    rate: u32,
    bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            rate: tenchu_core::TICKS_PER_SECOND,
            bytes: MEMORY_LIMIT,
        }
    }
}
impl Limits {
    const XBOX: Self = Self {
        rate: 60,
        bytes: 512 * 1024 * 1024,
    };
    fn for_disc(executable: &str) -> Self {
        if executable == tenchu_assets::darkness::EXECUTABLE {
            Self::XBOX
        } else if executable == tenchu_taizen::EXECUTABLE {
            Self {
                rate: tenchu_taizen::TICK_RATE,
                bytes: 256 * 1024 * 1024,
            }
        } else if executable == tenchu_assets::kurenai::EXECUTABLE {
            Self {
                rate: 60,
                bytes: MEMORY_LIMIT,
            }
        } else {
            Self::default()
        }
    }
}

#[derive(Clone, Copy)]
pub struct Timeline {
    pub rate: u32,
    pub start: u64,
    pub end: u64,
    pub tick: u64,
    pub playing: bool,
    pub preview: bool,
    pub selection: [u64; 2],
    pub forward: bool,
    pub recorded_visuals: Option<bool>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Resource {
    bytes: Box<[u8]>,
    decoded_length: usize,
}

impl Resource {
    fn new(bytes: Vec<u8>, stable: bool) -> Self {
        let decoded_length = bytes.len();
        let stored = stable
            .then(|| lz4_flex::compress(&bytes))
            .filter(|b| b.len() < bytes.len())
            .unwrap_or(bytes);
        Self {
            bytes: stored.into_boxed_slice(),
            decoded_length,
        }
    }

    fn append(&self, output: &mut Vec<u8>) -> Result<()> {
        if self.bytes.len() == self.decoded_length {
            output.extend_from_slice(&self.bytes);
        } else {
            let start = output.len();
            output.resize(start + self.decoded_length, 0);
            let length = lz4_flex::decompress_into(&self.bytes, &mut output[start..])
                .map_err(|e| e.to_string())?;
            if length != self.decoded_length {
                return Err("Incomplete rewind resource".into());
            }
        }
        Ok(())
    }

    fn size(&self) -> usize {
        self.bytes.len() + std::mem::size_of::<Self>()
    }
}

#[derive(Clone)]
enum Segment {
    Shared {
        offset: usize,
        bytes: Arc<Resource>,
    },
    Words {
        range: std::ops::Range<usize>,
        little_endian: bool,
    },
}

impl Segment {
    fn resource(&self) -> Option<&Arc<Resource>> {
        match self {
            Self::Shared { bytes, .. } => Some(bytes),
            Self::Words { .. } => None,
        }
    }

    fn extra_bytes(&self) -> usize {
        match self {
            Self::Shared { bytes, .. } => bytes.decoded_length,
            Self::Words { range, .. } => range.len() / 2,
        }
    }
}

#[derive(Default)]
pub struct Snapshot {
    data: Vec<u8>,
    segments: Vec<Segment>,
}

impl Snapshot {
    #[cfg(test)]
    pub fn encode(value: &impl Serialize) -> Result<Self> {
        Ok(Self {
            data: postcard::to_allocvec(value).map_err(|e| e.to_string())?,
            segments: Vec::new(),
        })
    }

    pub fn decode<T: DeserializeOwned>(&self) -> Result<T> {
        if self.segments.is_empty() {
            postcard::from_bytes(&self.data).map_err(|e| e.to_string())
        } else {
            postcard::from_bytes(&self.bytes()?).map_err(|e| e.to_string())
        }
    }

    pub fn bytes(&self) -> Result<Vec<u8>> {
        let size = self.data.len()
            + self
                .segments
                .iter()
                .map(Segment::extra_bytes)
                .sum::<usize>();
        let mut bytes = Vec::with_capacity(size);
        let mut offset = 0;
        for segment in &self.segments {
            let start = match segment {
                Segment::Shared { offset, .. } => *offset,
                Segment::Words { range, .. } => range.start,
            };
            bytes.extend_from_slice(&self.data[offset..start]);
            match segment {
                Segment::Shared { bytes: shared, .. } => {
                    shared.append(&mut bytes)?;
                    offset = start;
                }
                Segment::Words {
                    range,
                    little_endian,
                } => {
                    // VRAM is copied in bulk while recording; expand its varints only on restore.
                    for word in self.data[range.clone()].chunks_exact(2) {
                        let mut value = if *little_endian {
                            u16::from_le_bytes([word[0], word[1]])
                        } else {
                            u16::from_be_bytes([word[0], word[1]])
                        };
                        while value >= 128 {
                            bytes.push(value as u8 | 128);
                            value >>= 7;
                        }
                        bytes.push(value as u8);
                    }
                    offset = range.end;
                }
            }
        }
        bytes.extend_from_slice(&self.data[offset..]);
        Ok(bytes)
    }

    fn apply(&mut self, block: &Block, length: usize, scratch: &mut Vec<u8>) -> Result<()> {
        scratch.resize(block.encoded_length, 0);
        if lz4_flex::decompress_into(&block.bytes, scratch).map_err(|e| e.to_string())?
            != block.encoded_length
        {
            return Err("Incomplete rewind frame".into());
        }
        self.data.resize(scratch.len(), 0);
        for (value, delta) in self.data.iter_mut().zip(scratch) {
            *value ^= *delta;
        }
        self.data.truncate(length);
        Ok(())
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Block {
    bytes: Box<[u8]>,
    encoded_length: usize,
}

impl Block {
    fn compress(delta: &[u8]) -> Self {
        Self {
            bytes: lz4_flex::compress(delta).into_boxed_slice(),
            encoded_length: delta.len(),
        }
    }
}

pub struct Entry {
    pub tick: u64,
    pub input: Option<Box<recording::Input>>,
    length: usize,
    before: Option<Block>,
    segments: Vec<Segment>,
}

impl Entry {
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .input
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<recording::Input>())
            + self.segments.capacity() * std::mem::size_of::<Segment>()
            + self.before.as_ref().map_or(0, |b| b.bytes.len())
    }
}

#[derive(Default)]
pub struct History {
    limits: Limits,
    #[cfg(not(target_arch = "wasm32"))]
    compressor: std::cell::OnceCell<Option<compression::Worker>>,
    pending_bytes: usize,
    pub entries: VecDeque<Entry>,
    pub bytes: usize,
    shared: HashMap<usize, (usize, usize)>,
    tail: Snapshot,
    cursor: Option<(usize, Snapshot)>,
    anchor: Option<(usize, Snapshot)>,
    scratch: Vec<u8>,
    pub recorder: Recorder,
}

impl History {
    pub fn for_disc(executable: &str) -> Self {
        Self {
            limits: Limits::for_disc(executable),
            ..Self::default()
        }
    }
    pub fn rate(&self) -> u32 {
        self.limits.rate
    }

    pub fn clear(&mut self) {
        *self = Self {
            limits: self.limits,
            ..Self::default()
        };
    }

    pub fn due(&self, tick: u64) -> bool {
        self.entries.back().is_none_or(|entry| tick > entry.tick)
    }

    // Only the newest reverse delta can be in flight. Complete it before
    // moving the tail, reading earlier frames, or exporting a recording.
    fn finish_pending(&mut self) -> Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.pending_bytes != 0 {
            let worker = self
                .compressor
                .get()
                .and_then(Option::as_ref)
                .ok_or("Missing rewind compressor")?;
            let (block, buffer) = worker.finish()?;
            self.pending_bytes = 0;
            self.recorder.recycle(buffer);
            // A short history may already have evicted the predecessor.
            if self.entries.len() > 1 {
                self.bytes += block.bytes.len();
                self.entries.back_mut().unwrap().before = Some(block);
            }
        }
        Ok(())
    }

    fn reverse_delta(&mut self, current: &[u8]) -> Result<Option<Block>> {
        self.finish_pending()?;
        if self.entries.is_empty() {
            return Ok(None);
        }
        let mut delta = std::mem::take(&mut self.tail.data);
        delta.resize(delta.len().max(current.len()), 0);
        for (value, now) in delta.iter_mut().zip(current) {
            *value ^= now;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.limits == Limits::XBOX
            && let Some(worker) = self.compressor.get_or_init(compression::Worker::start)
        {
            self.pending_bytes = worker.submit(delta)?;
            return Ok(None);
        }
        let block = Block::compress(&delta);
        self.recorder.recycle(delta);
        Ok(Some(block))
    }

    pub fn push(
        &mut self,
        tick: u64,
        seconds: u16,
        mut state: Snapshot,
        input: Option<recording::Input>,
    ) -> Result<()> {
        self.cursor = None;
        self.anchor = None;
        let largest = self
            .entries
            .iter()
            .map(|e| e.length)
            .max()
            .unwrap_or(0)
            .max(state.data.len());
        let before = self.reverse_delta(&state.data)?;
        let entry = Entry {
            tick,
            input: input.map(Box::new),
            length: state.data.len(),
            before,
            segments: std::mem::take(&mut state.segments),
        };
        self.tail = state;
        self.bytes += entry.bytes();
        for resource in entry.segments.iter().filter_map(Segment::resource) {
            let id = Arc::as_ptr(resource) as usize;
            let count = self.shared.entry(id).or_insert_with(|| {
                self.bytes += resource.size();
                (0, resource.size())
            });
            count.0 += 1;
        }
        self.entries.push_back(entry);
        // The recorder and history reference the same immutable resources.
        let buffers =
            self.tail.data.capacity() + self.scratch.capacity() + largest * 2 + self.pending_bytes;
        let budget = self
            .limits
            .bytes
            .saturating_sub(buffers + self.recorder.bytes(|id| self.shared.contains_key(&id)));
        let oldest = tick.saturating_sub(u64::from(seconds.min(30)) * u64::from(self.limits.rate));
        self.trim(oldest, budget);
        if self.bytes > budget {
            self.clear();
            return Err(format!(
                "State exceeds the {} MiB rewind memory limit",
                self.limits.bytes >> 20
            ));
        }
        Ok(())
    }

    fn remove(&mut self, entry: Entry) {
        self.bytes -= entry.bytes();
        for resource in entry.segments.iter().filter_map(Segment::resource) {
            let id = Arc::as_ptr(resource) as usize;
            let count = self.shared.get_mut(&id).unwrap();
            count.0 -= 1;
            if count.0 == 0 {
                self.bytes -= count.1;
                self.shared.remove(&id);
            }
        }
    }

    fn trim(&mut self, oldest: u64, limit: usize) {
        while self.entries.len() > 1
            && (self.bytes > limit || self.entries.front().is_some_and(|e| e.tick < oldest))
        {
            let entry = self.entries.pop_front().unwrap();
            self.remove(entry);
            if let Some(before) = self.entries.front_mut().unwrap().before.take() {
                self.bytes -= before.bytes.len();
            }
            self.cursor = None;
        }
    }

    pub fn snapshot(&mut self, index: usize) -> Result<&Snapshot> {
        self.finish_pending()?;
        if index >= self.entries.len() {
            return Err("Rewind position is unavailable".into());
        }
        if self.anchor.as_ref().is_some_and(|(at, _)| {
            at.abs_diff(index) <= self.entries.len() - 1 - index
                && at.abs_diff(index)
                    < self
                        .cursor
                        .as_ref()
                        .map_or(usize::MAX, |(at, _)| at.abs_diff(index))
        }) {
            std::mem::swap(&mut self.cursor, &mut self.anchor);
        }
        let (mut at, mut state) = if self
            .cursor
            .as_ref()
            .is_some_and(|(at, _)| at.abs_diff(index) <= self.entries.len() - 1 - index)
        {
            self.cursor.take().unwrap()
        } else {
            self.anchor = self.cursor.take();
            (
                self.entries.len() - 1,
                Snapshot {
                    data: self.tail.data.clone(),
                    segments: Vec::new(),
                },
            )
        };
        while at > index {
            state.apply(
                self.entries[at].before.as_ref().unwrap(),
                self.entries[at - 1].length,
                &mut self.scratch,
            )?;
            at -= 1;
        }
        while at < index {
            at += 1;
            state.apply(
                self.entries[at].before.as_ref().unwrap(),
                self.entries[at].length,
                &mut self.scratch,
            )?;
        }
        state.segments.clone_from(&self.entries[index].segments);
        self.cursor = Some((index, state));
        Ok(&self.cursor.as_ref().unwrap().1)
    }

    pub fn previous(&self, tick: u64) -> Option<usize> {
        self.entries.iter().rposition(|entry| entry.tick < tick)
    }

    pub fn branch(&mut self, index: usize) -> Result<()> {
        self.snapshot(index)?;
        self.anchor = None;
        let (_, mut state) = self.cursor.take().unwrap();
        state.segments.clear();
        self.recorder
            .recycle(std::mem::replace(&mut self.tail, state).data);
        while self.entries.len() > index + 1 {
            let entry = self.entries.pop_back().unwrap();
            self.remove(entry);
        }
        Ok(())
    }

    pub fn ticks(&self, tick: u64) -> u64 {
        self.entries
            .front()
            .map_or(0, |s| tick.saturating_sub(s.tick))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xbox_history_exports_the_last_tick_and_resumes_after_eviction() -> Result<()> {
        exported_history(
            tenchu_assets::darkness::EXECUTABLE,
            tenchu_assets::kurenai::EXECUTABLE,
        )
    }

    #[test]
    fn kurenai_preserves_sixty_updates_and_rejects_other_discs() -> Result<()> {
        exported_history(
            tenchu_assets::kurenai::EXECUTABLE,
            tenchu_assets::darkness::EXECUTABLE,
        )
    }

    fn exported_history(executable: &str, other: &str) -> Result<()> {
        let mut history = History::for_disc(executable);
        let value = |i: u64| vec![i as u8; 1024 + (i % 5) as usize * 256];
        for i in 0..66 {
            history.push(i, 1, Snapshot::encode(&value(i))?, None)?;
        }
        let bytes = history.export_for([5, 65], String::new(), executable)?;
        assert!(History::import_for(&bytes, other).is_err());
        let (mut imported, _) = History::import_for(&bytes, executable)?;
        for source in [&mut history, &mut imported] {
            for index in [60, 0, 29] {
                assert_eq!(
                    source.snapshot(index)?.decode::<Vec<u8>>()?,
                    value(index as u64 + 5)
                );
            }
            source.branch(29)?;
            source.push(35, 1, Snapshot::encode(&value(75))?, None)?;
            source.branch(29)?;
            assert_eq!(source.snapshot(29)?.decode::<Vec<u8>>()?, value(34));
            source.push(99, 1, Snapshot::encode(&value(99))?, None)?;
            assert_eq!(source.entries.len(), 1);
            assert_eq!(source.snapshot(0)?.decode::<Vec<u8>>()?, value(99));
            assert!(source.entries[0].before.is_none());
            assert_eq!(source.bytes, source.entries[0].bytes());
        }
        Ok(())
    }

    #[test]
    #[ignore = "memory stress: a shared 49 MiB resource must fit the 96 MiB rewind budget"]
    fn immutable_resources_count_once_toward_the_rewind_budget() {
        use tenchu_assets::checkpoint::Capture;

        let mut seed = 1u32;
        let value = Arc::new(
            (0..MEMORY_LIMIT / 2 + 1024 * 1024)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed as u8
                })
                .collect::<Vec<_>>(),
        );
        let mut history = History::default();
        for tick in 0..5 {
            history.recorder.begin();
            history.recorder.value(&tick).unwrap();
            history.recorder.shared_arc(&value, true).unwrap();
            let snapshot = history.recorder.finish().unwrap();
            history.push(tick, 30, snapshot, None).unwrap();
        }
        assert_eq!(history.entries.len(), 5);
        for index in [4, 0] {
            let (tick, restored): (u64, Vec<u8>) =
                history.snapshot(index).unwrap().decode().unwrap();
            assert_eq!(tick, index as u64);
            assert_eq!(&restored, value.as_ref());
        }
    }

    #[test]
    fn reverse_deltas_restore_variable_length_states_and_branch_after_eviction() {
        let mut seed = 1u32;
        let base: Vec<u8> = (0..200000)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as u8
            })
            .collect();
        let mut history = History::default();
        let mut expected = Vec::new();
        for tick in 0..120u64 {
            let mut value = base.clone();
            value.truncate(value.len() - (tick as usize % 7) * 51);
            value[tick as usize * 17] ^= 1;
            history
                .push(tick, 2, Snapshot::encode(&value).unwrap(), None)
                .unwrap();
            expected.push(value);
        }
        assert!(history.bytes < base.len() * 5);
        assert!(history.entries.front().unwrap().before.is_none());
        for index in (0..history.entries.len()).rev() {
            let tick = history.entries[index].tick;
            assert_eq!(
                history
                    .snapshot(index)
                    .unwrap()
                    .decode::<Vec<u8>>()
                    .unwrap(),
                expected[tick as usize]
            );
        }
        for index in [5, 13, 0, 29, 7] {
            let tick = history.entries[index].tick;
            assert_eq!(
                history
                    .snapshot(index)
                    .unwrap()
                    .decode::<Vec<u8>>()
                    .unwrap(),
                expected[tick as usize]
            );
        }
        history.branch(10).unwrap();
        let tick = history.entries.back().unwrap().tick;
        let replacement = vec![123u8; 100];
        history
            .push(tick + 1, 2, Snapshot::encode(&replacement).unwrap(), None)
            .unwrap();
        let last = history.entries.len() - 1;
        assert_eq!(
            history.snapshot(last).unwrap().decode::<Vec<u8>>().unwrap(),
            replacement
        );
        assert_eq!(
            history
                .snapshot(last - 1)
                .unwrap()
                .decode::<Vec<u8>>()
                .unwrap(),
            expected[tick as usize]
        );
    }
}

//! Playback preferences and recent source sounds; independent of game state/RNG.
pub mod kurenai;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex, Weak},
};
use tenchu_assets::audio::{bank::Bank, context::Context, stream::Clip};

pub type Shared = Arc<Mutex<Library>>;
pub const RECENT_LIMIT: usize = 256;
const PREVIEW_BYTES: usize = 128 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Selection {
    #[default]
    Random,
    Cycle,
    First,
}

#[derive(Clone)]
pub struct Rule {
    pub clips: Vec<Arc<Clip>>,
    pub selection: Selection,
    pub gain: f32,
    pub muted: bool,
}

impl Rule {
    fn replacement(&self, index: usize) -> Replacement {
        if self.muted {
            Replacement {
                clip: None,
                gain: 0.0,
                original: false,
            }
        } else if self.clips.is_empty() {
            Replacement {
                clip: None,
                gain: 1.0,
                original: true,
            }
        } else {
            Replacement {
                clip: Some(self.clips[index].clone()),
                gain: self.gain,
                original: false,
            }
        }
    }
}

#[derive(Clone)]
pub enum Original {
    Voice { bank: Arc<Bank>, id: i16, note: u8 },
    Stream(Arc<Clip>),
    RfdMusic(String),
    KurenaiMusic(u8),
    KurenaiSample(Arc<tenchu_assets::audio::adpcm::Sample>, u32),
    Effect(Arc<Clip>),
    Weather(bool),
    Thunder(super::ThunderCue),
}

impl Original {
    pub fn prepare_preview(&self) -> Option<Arc<Clip>> {
        if let Self::KurenaiSample(sample, rate) = self {
            return Some(Arc::new(Clip {
                rate: *rate,
                frames: sample.frames.iter().map(|&v| [v; 2]).collect(),
            }));
        }
        let mut mixer = crate::Mixer::new(22050);
        mixer.volume = 1.0;
        let seconds = match self {
            Self::Weather(rain) => {
                mixer.ambience(crate::Ambience {
                    rain: f32::from(*rain),
                    wind: f32::from(!*rain),
                    exposure: 1.0,
                });
                5
            }
            Self::Thunder(cue) => {
                mixer.thunder(Some(crate::ThunderCue {
                    strength: 1.0,
                    pan: 0.0,
                    ..*cue
                }));
                10
            }
            _ => return None,
        };
        let frames = (0..22050 * seconds)
            .map(|_| {
                mixer
                    .frame()
                    .map(|v| (v * 32767.0).clamp(-32768.0, 32767.0) as i16)
            })
            .collect();
        Some(Arc::new(Clip {
            rate: 22050,
            frames,
        }))
    }
    fn allocation(&self) -> (usize, usize) {
        match self {
            Self::Voice { bank, .. } => (
                Arc::as_ptr(bank) as usize,
                bank.samples.iter().map(|s| s.frames.len() * 2).sum(),
            ),
            Self::KurenaiSample(sample, _) => {
                (Arc::as_ptr(sample) as usize, sample.frames.len() * 2)
            }
            Self::Stream(clip) | Self::Effect(clip) => {
                (Arc::as_ptr(clip) as usize, clip.frames.len() * 4)
            }
            _ => (0, 0),
        }
    }
}

#[derive(Clone)]
pub struct Recent {
    pub id: String,
    pub name: String,
    pub count: u64,
    pub original: Original,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Replacement {
    pub clip: Option<Arc<Clip>>,
    pub gain: f32,
    pub original: bool,
}

#[derive(Default)]
pub struct Library {
    pub enabled: bool,
    pub generation: u64,
    pub recent: VecDeque<Recent>,
    pub preview: (bool, bool),
    private_playback: bool,
    rules: BTreeMap<String, Rule>,
    last: BTreeMap<String, usize>,
    random: u64,
    banks: Vec<(Weak<Bank>, BTreeMap<i16, String>)>,
    streams: Vec<(Weak<Clip>, String)>,
}

impl Library {
    /// Export uses a snapshot and its own choices, without changing live recency/RNG.
    pub fn isolated_playback(&self) -> Self {
        Self {
            enabled: self.enabled,
            generation: self.generation,
            rules: self.rules.clone(),
            last: self.last.clone(),
            random: self.random,
            private_playback: true,
            ..Default::default()
        }
    }
    pub fn install(&mut self, enabled: bool, rules: BTreeMap<String, Rule>) {
        self.enabled = enabled;
        self.rules = rules;
        self.last.clear();
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn record(&mut self, id: String, name: String, original: Original) {
        if self.private_playback {
            return;
        }
        let count = self
            .recent
            .iter()
            .position(|s| s.id == id)
            .and_then(|i| self.recent.remove(i))
            .map_or(1, |s| s.count.saturating_add(1));
        self.recent.push_front(Recent {
            id,
            name,
            count,
            original,
        });
        self.recent.truncate(RECENT_LIMIT);
        let mut allocations = BTreeMap::new();
        let mut bytes = 0;
        let keep = self
            .recent
            .iter()
            .take_while(|s| {
                let (ptr, size) = s.original.allocation();
                if allocations.insert(ptr, ()).is_none() {
                    bytes += size;
                }
                bytes <= PREVIEW_BYTES
            })
            .count();
        self.recent.truncate(keep);
    }

    /// Restoring a playing sound reuses the latest local variant. If this
    /// library has never played the cue, use its first clip without drawing.
    pub fn current(&self, id: &str) -> Option<Replacement> {
        if !self.enabled {
            return None;
        }
        let rule = self.rules.get(id)?;
        Some(rule.replacement(self.last.get(id).copied().unwrap_or_default()))
    }

    pub fn choose(&mut self, id: &str) -> Option<Replacement> {
        if !self.enabled {
            return None;
        }
        let rule = self.rules.get(id)?;
        if rule.muted || rule.clips.is_empty() {
            return Some(rule.replacement(0));
        }
        let len = rule.clips.len();
        let last = self.last.get(id).copied();
        let index = match rule.selection {
            Selection::First => 0,
            Selection::Cycle => last.map_or(0, |i| (i + 1) % len),
            Selection::Random => {
                self.random = self.random.wrapping_add(0x9e3779b97f4a7c15);
                let mut x = self.random;
                x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
                x ^= x >> 31;
                if len > 1
                    && let Some(last) = last
                {
                    let n = x as usize % (len - 1);
                    n + usize::from(n >= last)
                } else {
                    x as usize % len
                }
            }
        };
        self.last.insert(id.into(), index);
        Some(rule.replacement(index))
    }
}

pub fn contextual_id(context: Context, source: &str) -> String {
    format!("action:{}:{source}", context.key())
}

pub fn context_source(id: &str) -> Option<(Context, &str)> {
    let (key, source) = id.strip_prefix("action:")?.split_once(':')?;
    let context = Context::ALL.into_iter().find(|c| c.key() == key)?;
    (source.starts_with("sample:") && valid_id(source)).then_some((context, source))
}

pub fn valid_id(id: &str) -> bool {
    if id.starts_with("kurenai:") {
        return kurenai::valid(id);
    }
    if let Some(track) = id.strip_prefix("rfd:music:") {
        return track.len() == 2
            && track.bytes().all(|b| b.is_ascii_digit())
            && track
                .parse::<u16>()
                .is_ok_and(|n| n < tenchu_assets::darkness::music::TRACK_COUNT);
    }
    if id.starts_with("action:") {
        return context_source(id).is_some();
    }
    matches!(
        id,
        "generated:rain"
            | "generated:wind"
            | "generated:thunder:simple"
            | "generated:thunder:rolling"
            | "generated:thunder:retro"
            | "generated:thunder:natural"
    ) || ["sample:", "stream:"].into_iter().any(|prefix| {
        id.strip_prefix(prefix).is_some_and(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
    })
}

/// Prepare identities on the producer thread, before submitting an audio command.
pub fn prepare_bank(library: &Shared, bank: &Arc<Bank>) {
    if library
        .lock()
        .unwrap()
        .banks
        .iter()
        .any(|(p, _)| p.ptr_eq(&Arc::downgrade(bank)))
    {
        return;
    }
    let samples: Vec<_> = bank
        .samples
        .iter()
        .map(|s| {
            let mut hash = Sha256::new();
            hash.update((s.loop_start.map_or(u64::MAX, |n| n as u64)).to_le_bytes());
            for block in s.frames.chunks(1024) {
                let bytes: Vec<_> = block.iter().flat_map(|n| n.to_le_bytes()).collect();
                hash.update(bytes);
            }
            hash.finalize()
        })
        .collect();
    let mut ids = BTreeMap::new();
    for (program, p) in bank.programs.iter().enumerate() {
        if let Some(p) = p {
            for (tone, t) in p.tones.iter().enumerate() {
                if let Some(s) = samples.get(t.sample) {
                    let mut hash = Sha256::new();
                    hash.update(s);
                    hash.update([t.center, t.fine]);
                    for n in t.adsr {
                        hash.update(n.to_le_bytes());
                    }
                    ids.insert(
                        (program * 16 + tone) as i16,
                        format!("sample:{:x}", hash.finalize()),
                    );
                }
            }
        }
    }
    let mut library = library.lock().unwrap();
    library.banks.retain(|(p, _)| p.strong_count() > 0);
    library.banks.push((Arc::downgrade(bank), ids));
}

pub fn prepare_stream(library: &Shared, clip: &Arc<Clip>) {
    if library
        .lock()
        .unwrap()
        .streams
        .iter()
        .any(|(p, _)| p.ptr_eq(&Arc::downgrade(clip)))
    {
        return;
    }
    let id = stream_id(clip);
    let mut library = library.lock().unwrap();
    library.streams.retain(|(p, _)| p.strong_count() > 0);
    library.streams.push((Arc::downgrade(clip), id));
}

pub fn stream_id(clip: &Clip) -> String {
    let mut hash = Sha256::new();
    hash.update(clip.rate.to_le_bytes());
    for block in clip.frames.chunks(1024) {
        let bytes: Vec<_> = block
            .iter()
            .flatten()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        hash.update(bytes);
    }
    format!("stream:{:x}", hash.finalize())
}

/// Browser transcodes retain the identity of the original decoded disc recording.
pub fn register_stream(library: &Shared, clip: &Arc<Clip>, id: &str) -> bool {
    if !id.starts_with("stream:") || !valid_id(id) {
        return false;
    }
    let mut library = library.lock().unwrap();
    library
        .streams
        .retain(|(p, _)| p.strong_count() > 0 && !p.ptr_eq(&Arc::downgrade(clip)));
    library.streams.push((Arc::downgrade(clip), id.into()));
    true
}

pub(super) fn voice(
    library: &Shared,
    bank: &Arc<Bank>,
    id: i16,
    note: u8,
    context: Option<Context>,
    campaign: Option<(&Arc<Bank>, i16)>,
) -> Option<Replacement> {
    prepare_bank(library, bank);
    if let Some((bank, _)) = campaign {
        prepare_bank(library, bank);
    }
    let mut library = library.lock().unwrap();
    let key = library
        .banks
        .iter()
        .find(|(p, _)| p.ptr_eq(&Arc::downgrade(bank)))?
        .1
        .get(&id)?
        .clone();
    let campaign_key = campaign.and_then(|(bank, id)| {
        library
            .banks
            .iter()
            .find(|(p, _)| p.ptr_eq(&Arc::downgrade(bank)))?
            .1
            .get(&id)
            .cloned()
    });
    library.record(
        key.clone(),
        format!("Bank sound {:03X}", id as u16),
        Original::Voice {
            bank: bank.clone(),
            id,
            note,
        },
    );
    if let Some(context) = context {
        let scoped = contextual_id(context, &key);
        library.record(
            scoped.clone(),
            format!("{} · sound {:03X}", context.label(), id as u16),
            Original::Voice {
                bank: bank.clone(),
                id,
                note,
            },
        );
    }
    if let Some(campaign_key) = campaign_key {
        if let Some(context) = context
            && let Some(replacement) = library.choose(&contextual_id(context, &campaign_key))
        {
            return Some(replacement);
        }
        if let Some(replacement) = library.choose(&campaign_key) {
            return Some(replacement);
        }
    }
    if let Some(context) = context
        && let Some(replacement) = library.choose(&contextual_id(context, &key))
    {
        return Some(replacement);
    }
    library.choose(&key)
}

pub(super) fn stream(library: &Shared, clip: &Arc<Clip>, name: &str) -> Option<Replacement> {
    stream_inner(library, clip, name, true)
}

pub(super) fn effect_stream(library: &Shared, clip: &Arc<Clip>, name: &str) -> Option<Replacement> {
    stream_source(library, clip, name, true, false)
}

pub(super) fn observe_stream(library: &Shared, clip: &Arc<Clip>, name: &str) {
    prepare_stream(library, clip);
    let mut library = library.lock().unwrap();
    if let Some((_, key)) = library
        .streams
        .iter()
        .find(|(p, _)| p.ptr_eq(&Arc::downgrade(clip)))
    {
        let key = key.clone();
        library.record(key, name.into(), Original::Stream(clip.clone()));
    }
}

pub(super) fn stream_inner(
    library: &Shared,
    clip: &Arc<Clip>,
    name: &str,
    record: bool,
) -> Option<Replacement> {
    stream_source(library, clip, name, record, true)
}

fn stream_source(
    library: &Shared,
    clip: &Arc<Clip>,
    name: &str,
    record: bool,
    music: bool,
) -> Option<Replacement> {
    prepare_stream(library, clip);
    let mut library = library.lock().unwrap();
    let key = library
        .streams
        .iter()
        .find(|(p, _)| p.ptr_eq(&Arc::downgrade(clip)))?
        .1
        .clone();
    if record {
        library.record(
            key.clone(),
            name.into(),
            if music {
                Original::Stream(clip.clone())
            } else {
                Original::Effect(clip.clone())
            },
        );
    }
    library.choose(&key)
}

pub(super) fn generated(
    library: &Shared,
    id: &str,
    name: &str,
    original: Original,
    record: bool,
) -> Option<Replacement> {
    let mut library = library.lock().unwrap();
    if record {
        library.record(id.into(), name.into(), original);
    }
    library.choose(id)
}

#[cfg(test)]
mod tests;

//! Extraction and preload requests share the game's archive queue. Each
//! call to ready advances at most one step, including cache hits.
use super::Audio;
use crate::{
    files::{self, Container, Files},
    host::{Memory, op},
    pool::Pool,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, Weak},
};
use tenchu_assets::audio::stream::Clip;
use tenchu_assets::{ReadAt, Result, darkness::sounds::Sample};

pub(super) const STAGE: usize = 3;
const SCENE: usize = 4;
const PLAYER: usize = 5;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Banks {
    slots: [Option<Bank>; 5],
    #[serde(skip)]
    voices: [Option<Arc<VoiceBank>>; 2],
    player: usize,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct VoiceBank {
    id: usize,
    clips: [Vec<Arc<Clip>>; 2],
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Step {
    Extract,
    Preload,
    Open,
    Samples,
    Map,
    Ready,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Bank {
    path: String,
    cache: String,
    japanese: bool,
    step: Step,
    #[serde(skip)]
    data: Arc<Samples>,
    resident: u32,
    map: u32,
    mapping: Vec<u16>,
    #[serde(skip)]
    recordings: RefCell<HashMap<usize, (Weak<Clip>, String)>>,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Samples {
    pub rows: Vec<Sample>,
    pub resident: Vec<u8>,
    pub stream: Arc<Vec<u8>>,
}

#[derive(serde::Deserialize)]
pub(crate) struct BankData {
    voices: [Option<Arc<VoiceBank>>; 2],
    samples: [Option<Arc<Samples>>; 5],
}
impl Audio {
    pub(crate) fn capture_banks<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        for voice in &self.banks.voices {
            out.value(&voice.is_some())?;
            if let Some(data) = voice {
                out.shared_arc(data, true)?;
            }
        }
        for slot in &self.banks.slots {
            out.value(&slot.is_some())?;
            if let Some(bank) = slot {
                out.shared_arc(&bank.data, true)?;
            }
        }
        Ok(())
    }
    pub(crate) fn restore_banks(&mut self, data: BankData) {
        self.banks.voices = data.voices;
        for (slot, samples) in self.banks.slots.iter_mut().zip(data.samples) {
            if let (Some(bank), Some(samples)) = (slot, samples) {
                bank.data = samples;
            }
        }
    }
}
fn player_index(character: u32) -> usize {
    match character {
        0..=2 => character as usize,
        86 => 12,
        87 => 11,
        90 => 10,
        92 => 7,
        93 => 6,
        94 => 8,
        96 => 13,
        98 | 99 => 4,
        100 => 15,
        102 => 5,
        95 | 103 => 14,
        91 => 9,
        101 => 3,
        104 => 16,
        105 => 17,
        _ => 0,
    }
}

impl Bank {
    fn new(files: &Files<impl ReadAt>, group: usize, name: &str, language: u32) -> Result<Self> {
        let (folder, japanese) = match (group, language) {
            (0, _) => ("English", false),
            (SCENE, 6) => ("English2", false),
            (_, 1 | 3..=6) => ("English", false),
            _ => ("Japan", true),
        };
        let path = format!("{folder}\\{name}");
        let dest = format!(
            "z:\\{}\\{name}.mls",
            if group == 0 { "Common" } else { folder }
        );
        let step = if files.cached(&files::path(&dest)?).is_ok() {
            Step::Preload
        } else {
            Step::Extract
        };
        Ok(Self {
            path,
            cache: dest,
            japanese,
            step,
            data: Default::default(),
            resident: 0,
            map: 0,
            mapping: Vec::new(),
            recordings: Default::default(),
        })
    }

    fn poll(
        &mut self,
        group: usize,
        files: &mut Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
    ) -> Result<u32> {
        let source = if self.japanese {
            Container::Music
        } else {
            Container::Voices
        };
        match self.step {
            Step::Extract => {
                if files.extract(
                    ram,
                    pool,
                    source,
                    &format!("{}.mls", self.path),
                    &self.cache,
                )? {
                    self.step = Step::Preload;
                }
                Ok(0)
            }
            Step::Preload | Step::Map => {
                let ext = if matches!(self.step, Step::Map) {
                    "ext"
                } else {
                    "mlp"
                };
                if let Some((data, len)) =
                    files.poll_entry(ram, pool, source, &format!("{}.{ext}", self.path))?
                {
                    return self.loaded(ram, data, len);
                }
                Ok(0)
            }
            Step::Open => {
                Arc::make_mut(&mut self.data).stream =
                    files.shared(&files::path(&self.cache)?)?.clone();
                self.step = Step::Samples;
                Ok(0)
            }
            Step::Samples => {
                Arc::make_mut(&mut self.data).rows =
                    Sample::bank(&self.data.resident, self.data.stream.len())?;
                self.step = if group == STAGE {
                    Step::Map
                } else {
                    Step::Ready
                };
                Ok(0)
            }
            Step::Ready => Ok(1),
        }
    }

    // BS18's frame events reference the stage group for the gunshot and
    // cocking sound. A story stage may omit one or both from its EXT map.
    fn tajima(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        let missing: Vec<_> = [3124u16, 3129]
            .into_iter()
            .filter(|id| {
                self.mapping
                    .get(usize::from(*id - 3001))
                    .is_none_or(|&cue| cue % 1000 == 0)
            })
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let bank = files.sounds.stage(0, 10, 0)?;
        for effect in tenchu_assets::darkness::sounds::stage_effects(
            files.disc(),
            bank,
            self.japanese,
            &missing,
        )? {
            let data = Arc::make_mut(&mut self.data);
            if data.rows.len() >= 999 {
                return Err("RFD stage sound table is full".into());
            }
            let start = data.resident.len();
            data.resident.extend_from_slice(&effect.pcm);
            data.rows.push(Sample {
                rate: effect.rate,
                resident: start..data.resident.len(),
                stream: 0..0,
            });
            let index = usize::from(effect.id - 3001);
            if self.mapping.len() <= index {
                self.mapping.resize(index + 1, 0);
            }
            self.mapping[index] = 3000 + data.rows.len() as u16;
        }
        Ok(())
    }

    fn loaded(&mut self, ram: &Memory<'_>, address: u32, len: u32) -> Result<u32> {
        match self.step {
            Step::Preload => {
                self.resident = address;
                Arc::make_mut(&mut self.data).resident =
                    ram.bytes(address, len as usize)?.into_owned();
                self.step = Step::Open;
            }
            Step::Map => {
                self.map = address;
                self.mapping = ram
                    .bytes(address, len as usize)?
                    .chunks_exact(2)
                    .map(|v| u16::from_le_bytes([v[0], v[1]]))
                    .collect();
                self.step = Step::Ready;
                return Ok(1);
            }
            _ => return Err("Unexpected RFD sound bank read".into()),
        }
        Ok(0)
    }
}

impl Banks {
    pub(super) fn voice(&self, group: usize, index: usize) -> Option<Arc<Clip>> {
        let selected = self.voices.get(group.checked_sub(1)?)?.as_ref()?;
        let japanese = self.slots[group].as_ref()?.japanese;
        selected.clips[usize::from(japanese)]
            .get(index)
            .filter(|clip| !clip.frames.is_empty())
            .cloned()
    }

    pub fn sample(&self, id: u16) -> Option<(usize, usize, &Sample)> {
        let group = usize::from(id / 1000);
        let bank = self.slots.get(group)?.as_ref()?;
        let mut index = usize::from(id % 1000).checked_sub(1)?;
        if group == STAGE {
            index = usize::from(*bank.mapping.get(index)? % 1000).checked_sub(1)?;
        }
        Some((group, index, bank.data.rows.get(index)?))
    }

    pub fn recording(&self, group: usize, index: usize) -> Option<(Arc<Clip>, String)> {
        let bank = self.slots.get(group)?.as_ref()?;
        let mut cache = bank.recordings.borrow_mut();
        if let Some((clip, key)) = cache.get(&index)
            && let Some(clip) = clip.upgrade()
        {
            return Some((clip, key.clone()));
        }
        let data = &bank.data;
        let clip = Arc::new(
            data.rows
                .get(index)?
                .clip(&data.resident, &data.stream)
                .ok()?,
        );
        let key = tenchu_audio::library::stream_id(&clip);
        cache.insert(index, (Arc::downgrade(&clip), key.clone()));
        Some((clip, key))
    }

    pub fn data(&self, group: usize) -> &Samples {
        &self.slots[group].as_ref().unwrap().data
    }

    fn pending(&mut self, index: u32) -> Result<(usize, &mut Bank)> {
        let index = if index as usize == PLAYER {
            self.player
        } else {
            index as usize
        };
        self.slots
            .get_mut(index)
            .and_then(Option::as_mut)
            .map(|v| (index, v))
            .ok_or_else(|| format!("No RFD sound bank {index}"))
    }
}

impl Audio {
    fn close_bank(
        &mut self,
        group: usize,
        reopen: bool,
        pool: &mut Pool,
        files: &Files<impl ReadAt>,
    ) -> Result<()> {
        self.effects.stop_bank(group, self.milliseconds());
        if let Some(bank) = &mut self.banks.slots[group]
            && bank.map != 0
        {
            pool.release(bank.map);
            bank.map = 0;
            bank.mapping.clear();
        }
        while self.effects.uses(group) {
            if !reopen {
                return Ok(());
            }
            // A synchronous reopen services retiring effects even without
            // another game tick. Device time advances before mixer service.
            self.advance(files, false)?;
            self.service(files)?;
        }
        if let Some(bank) = self.banks.slots[group].take()
            && bank.resident != 0
        {
            pool.release(bank.resident);
        }
        Ok(())
    }

    pub fn bank_command(
        &mut self,
        pool: &mut Pool,
        files: &mut Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, language]: [u32; 4],
        tajima: bool,
    ) -> Result<u32> {
        let (group, name) = match op {
            op::CommonBank => (0, "Common"),
            op::StageBank => (
                STAGE,
                files.sounds.stage(b as usize, a as usize, c as usize)?,
            ),
            op::SceneBank => (
                SCENE,
                files.sounds.scene(c as usize, b as usize, a as usize)?,
            ),
            op::PlayerBank => {
                let now = self.milliseconds();
                self.effects.stop_bank(1, now);
                self.effects.stop_bank(2, now);
                self.banks.player = if b == 1 { 2 } else { 1 };
                (self.banks.player, files.sounds.player(player_index(a)))
            }
            op::PollBank => {
                let (group, bank) = self.banks.pending(a)?;
                let ready = bank.poll(group, files, ram, pool)?;
                if ready != 0 && group == STAGE && tajima {
                    bank.tajima(files)?;
                }
                return Ok(ready);
            }
            op::ClearBanks => {
                files.clear_banks();
                return Ok(0);
            }
            op::CloseBank => {
                self.close_bank(a as usize, false, pool, files)?;
                return Ok(0);
            }
            _ => unreachable!(),
        };
        self.close_bank(group, true, pool, files)?;
        self.banks.slots[group] = Some(Bank::new(files, group, name, language)?);
        Ok(0)
    }
}

impl<S: ReadAt> crate::Game<S> {
    /// Select another player's cue table for the next voice. The original
    /// channel still owns its duration, position, gain and stop conditions.
    pub fn set_player_voice(&mut self, player: usize, id: usize) -> Result<()> {
        let dest = self
            .host
            .audio
            .banks
            .voices
            .get_mut(player)
            .ok_or("Invalid RFD voice player")?;
        if id == 0 {
            *dest = None;
        } else if dest.as_ref().is_none_or(|bank| bank.id != id) {
            let load = |japanese| -> Result<_> {
                let clips =
                    tenchu_assets::darkness::sounds::load(self.host.files.disc(), id, japanese)?;
                Ok(clips.into_iter().map(Arc::new).collect())
            };
            *dest = Some(Arc::new(VoiceBank {
                id,
                clips: [load(false)?, load(true)?],
            }));
        }
        Ok(())
    }

    /// Decode a marker independently of mixer slots and the mission clock.
    pub fn sound_clip(&self, id: u16) -> Result<tenchu_assets::audio::stream::Clip> {
        let banks = &self.host.audio.banks;
        let (group, _, sample) = banks
            .sample(id)
            .ok_or_else(|| format!("Sound {id} is unavailable in this scene."))?;
        let data = banks.data(group);
        sample.clip(&data.resident, &data.stream)
    }
}

//! EE voice allocation and command batching. The IOP drains a second ring
//! on its hard timer, independently of the EE frame and of PCM buffer size.
use std::sync::Arc;

use super::{Assets, Bank, Random, ReadAt, Result, custom::Choices};
use tenchu_assets::{
    audio::{adpcm::Sample, stream::Clip},
    kurenai::audio::{Parameter, Sounds},
};
use tenchu_audio::library::{Library, Original, Shared, kurenai};

const PITCH: u16 = 941;
const FULL: [u16; 2] = [0x3fff; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Command {
    #[default]
    Empty,
    Master([u16; 2]),
    Gain(u8, [u16; 2]),
    Play(u8, u16, [u16; 2], u16),
    Off(u16),
    Stop(u8),
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Queue<const N: usize> {
    read: usize,
    write: usize,
    #[serde(with = "serde_big_array::BigArray")]
    entries: [Command; N],
}

impl<const N: usize> Default for Queue<N> {
    fn default() -> Self {
        Self {
            read: 0,
            write: 0,
            entries: [Command::Empty; N],
        }
    }
}

impl<const N: usize> Queue<N> {
    fn push(&mut self, command: Command) {
        self.entries[self.write] = command;
        self.write = (self.write + 1) % N;
    }

    fn pop(&mut self) -> Option<Command> {
        if self.read == self.write {
            return None;
        }
        let next = self.entries[self.read];
        self.read = (self.read + 1) % N;
        Some(next)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Effects {
    #[serde(skip)]
    parameters: Vec<Parameter>,
    #[serde(skip)]
    pub(super) custom: [Option<Arc<Clip>>; 2],
    #[serde(skip)]
    pub(super) library: Option<Shared>,
    #[serde(skip)]
    pub(super) generation: Option<u64>,
    clash_voices: u32,
    #[serde(skip)]
    common: Sounds,
    #[serde(skip)]
    alternate_voices: [Option<Sounds>; 2],
    #[serde(skip)]
    player: Sounds,
    player_bank: Option<Bank>,
    player_number: u8,
    #[serde(skip)]
    partner: Sounds,
    partner_bank: Option<Bank>,
    #[serde(skip)]
    other: Sounds,
    other_bank: Option<Bank>,
    next: u8,
    controls: [i8; 24],
    used: u32,
    previous: u32,
    ee: Queue<64>,
    iop: Queue<32>,
    timer: u8,
    voices: [Voice; 24],
    cue: Voice,
    master: [u16; 2],
    pub stereo: bool,
}

impl super::Audio {
    /// Local playback only. The two player banks share the eleven voice
    /// slots, including the variants chosen by the original action.
    pub fn set_player_voices(
        &mut self,
        assets: &Assets<impl ReadAt>,
        choices: [tenchu_assets::kurenai::player::Hero; 2],
    ) -> Result<()> {
        for (index, choice) in choices.into_iter().enumerate() {
            let bank = &mut self.effects.alternate_voices[index];
            if choice as usize == index {
                *bank = None;
            } else if bank.is_none() {
                *bank = Some(assets.sound_bank(Bank::Player(choice as u8))?);
            }
        }
        Ok(())
    }

    /// Current IOP master level for optional effects mixed outside the PS2 voice pool.
    pub fn effects_level(&self) -> f32 {
        let [l, r] = self
            .effects
            .master
            .map(|gain| scale(0x4000, gain).unsigned_abs());
        l.max(r) as f32 / 16384.
    }

    /// One pass through the resident SE sample, outside both voice rings.
    pub fn ambient_clip(&self, sound: u16) -> Result<Clip> {
        let fx = &self.effects;
        let sample = if super::spatial::ITEM_SOUNDS.contains(&sound) {
            fx.common
                .samples
                .get(usize::from(sound - 1))
                .ok_or_else(|| format!("Sound {sound} is absent from the common bank."))?
        } else {
            if !matches!(fx.other_bank, Some(Bank::Stage { .. })) {
                return Err("The stage sound bank is not resident.".into());
            }
            fx.mapped(sound)
                .filter(|id| (3001..4000).contains(id))
                .and_then(|id| fx.other.samples.get(usize::from(id - 3001)))
                .ok_or_else(|| format!("Sound {sound} is absent from the current stage bank."))?
        };
        Ok(Clip {
            rate: (super::SAMPLE_RATE * u32::from(PITCH) + 2048) >> 12,
            frames: sample.frames.iter().map(|&s| [s; 2]).collect(),
        })
    }
}

impl Effects {
    pub fn load(assets: &Assets<impl ReadAt>) -> Result<Self> {
        Ok(Self::new(
            assets.sound_parameters()?,
            assets.sound_bank(Bank::Common)?,
        ))
    }

    fn new(parameters: Vec<Parameter>, common: Sounds) -> Self {
        Self {
            parameters,
            custom: Default::default(),
            library: None,
            generation: None,
            clash_voices: 0,
            common,
            alternate_voices: Default::default(),
            player: Sounds::default(),
            player_bank: None,
            player_number: 0,
            partner: Sounds::default(),
            partner_bank: None,
            other: Sounds::default(),
            other_bank: None,
            next: 1,
            controls: [0; 24],
            used: 0,
            previous: 0,
            ee: Queue::default(),
            iop: Queue::default(),
            timer: 0,
            voices: std::array::from_fn(|_| Voice::default()),
            cue: Voice::default(),
            master: FULL,
            stereo: false,
        }
    }

    pub fn install(&mut self, assets: &Assets<impl ReadAt>, bank: Bank) -> Result<()> {
        let data = assets.sound_bank(bank)?;
        match bank {
            Bank::Common => self.common = data,
            Bank::Player(player) => {
                self.player_number = u8::from(player == 1);
                self.player_bank = Some(bank);
                self.player = data;
            }
            Bank::Stage { .. } | Bank::Cutscene { .. } => {
                self.stop_effect(0);
                self.ee = Queue::default();
                self.other_bank = Some(bank);
                self.other = data;
            }
        }
        Ok(())
    }

    pub(super) fn install_partner(
        &mut self,
        assets: &Assets<impl ReadAt>,
        player: Option<u8>,
    ) -> Result<()> {
        let bank = player.map(Bank::Player);
        if self.partner_bank != bank {
            self.partner = bank
                .map(|key| assets.sound_bank(key))
                .transpose()?
                .unwrap_or_default();
            self.partner_bank = bank;
        }
        Ok(())
    }

    // SCP_SEGetVoiceStat uses the last reply before requesting the next one.
    pub fn poll(&mut self) {
        self.used = self.previous;
        self.previous = 0;
        for (i, ctrl) in self.controls.iter_mut().enumerate() {
            if *ctrl > 0 {
                *ctrl -= 1;
            }
            if *ctrl != 0 {
                self.used |= 1 << i;
            }
            if self.voices[i].sample.is_some() {
                self.previous |= 1 << i;
            }
        }
    }

    pub fn in_use(&self, voice: u8) -> bool {
        voice < 24 && self.used & (1 << voice) != 0
    }

    pub fn allocate(&mut self) -> Option<u8> {
        for _ in 1..=23 {
            if self.next > 23 {
                self.next = 1;
            }
            let voice = self.next;
            self.next += 1;
            if !self.in_use(voice) {
                // GetVoice clears the entire mask on success.
                self.used &= 1 << voice;
                self.clash_voices &= !(1 << voice);
                let ctrl = &mut self.controls[voice as usize];
                if *ctrl >= 0 {
                    *ctrl = 2;
                }
                return Some(voice);
            }
        }
        None
    }

    pub(super) fn mark_clash(&mut self, voice: u8) {
        self.clash_voices |= 1 << voice;
    }

    fn mapped(&self, sound: u16) -> Option<u16> {
        if (3001..4000).contains(&sound) {
            self.other
                .exchange
                .get(usize::from(sound - 3001))
                .copied()
                .filter(|&id| id != 0)
        } else {
            Some(sound)
        }
    }

    pub fn play(
        &mut self,
        sound: u16,
        voice: u8,
        mut gain: [u16; 2],
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        if voice >= 24 {
            return;
        }
        let mut pitch = if sound >= 4000 { 2 * PITCH } else { PITCH };
        if sound <= 4000 {
            let index = match sound {
                3001.. => sound - 2840,
                2001.. => {
                    let Some(Bank::Player(number)) = self.partner_bank else {
                        return;
                    };
                    sound - 2000 + u16::from(number) * 30 + 100
                }
                1001.. => sound - 1000 + u16::from(self.player_number) * 30 + 100,
                _ => sound,
            };
            let Some(parameter) = self.parameters.get(usize::from(index)) else {
                return;
            };
            gain = gain.map(|v| v.min(parameter.volume));
            let change = i32::from(parameter.pitch_variation);
            if change != 0 {
                // A failed stage exchange still consumes the random draw.
                pitch =
                    pitch.wrapping_add((random.integer(change + change, timer()) - change) as u16);
            }
        }
        if let Some(id) = self.mapped(sound) {
            self.ee.push(Command::Play(voice, id & 0x7fff, gain, pitch));
        }
    }

    pub fn reserve(&mut self, voice: u8, reserved: bool) {
        if voice < 24 {
            self.controls[voice as usize] = if reserved { -1 } else { 0 };
        }
    }

    pub fn stop(&mut self, voice: u8) {
        if voice < 24 {
            self.reserve(voice, false);
            self.ee.push(Command::Stop(voice));
        }
    }

    pub fn release_temporary(&mut self, voice: u8) {
        if self.controls[voice as usize] > 0 {
            self.controls[voice as usize] = 0;
        }
    }

    pub fn stop_reserved(&mut self, voice: u8) {
        self.release_temporary(voice);
        self.ee.push(Command::Stop(voice));
    }

    pub fn off(&mut self, sound: u16) {
        if let Some(id) = self.mapped(sound) {
            self.ee.push(Command::Off(id & 0x7fff));
        }
    }

    pub fn gain(&mut self, voice: u8, volume: [u16; 2]) {
        if voice < 24 && self.controls[voice as usize] != 0 {
            self.ee.push(Command::Gain(voice, volume));
        }
    }

    pub fn master(&mut self, volume: [u16; 2]) {
        self.ee.push(Command::Master(volume));
    }

    pub(super) fn sync_master(&mut self, volume: u16) {
        if self.master != [volume; 2] {
            self.master([volume; 2]);
        }
    }

    pub fn pause(&mut self, id: u16, volume: u16) {
        self.cue.key(
            id,
            (Bank::Common, &self.common),
            id,
            [volume; 2],
            PITCH,
            self.library.as_ref().map(|s| (s, false)),
        );
    }

    pub fn transfer(&mut self) {
        for _ in 0..10 {
            let Some(command) = self.ee.pop() else { return };
            self.iop.push(command);
        }
        if self.ee.read != self.ee.write {
            // K2SE_CommandTrans places the sentinel on the zero-filled
            // eleventh command when ten entries did not drain the EE queue.
            self.iop.push(Command::Empty);
        }
    }

    fn stop_effect(&mut self, sound: u16) {
        for voice in &mut self.voices[1..] {
            if sound == 0 || voice.id == sound {
                voice.stop();
            }
        }
    }

    fn process(&mut self, command: Command) {
        match command {
            Command::Empty => {}
            Command::Master(gain) => self.master = gain,
            Command::Gain(voice, gain) => self.voices[voice as usize].gain = gain,
            Command::Stop(voice) => self.voices[voice as usize].stop(),
            Command::Play(_, 0, ..) => self.stop_effect(0),
            Command::Off(sound) => self.stop_effect(sound),
            Command::Play(voice, id, mut gain, pitch) => {
                let (bank, index) = match id {
                    4001.. => (
                        (self.other_bank.unwrap_or(Bank::Common), &self.other),
                        id - 4000,
                    ),
                    3001.. => (
                        (self.other_bank.unwrap_or(Bank::Common), &self.other),
                        id - 3000,
                    ),
                    2001.. => {
                        let Some(bank) = self.partner_bank else {
                            return;
                        };
                        ((bank, &self.partner), id - 2000)
                    }
                    1000.. => ((Bank::Player(self.player_number), &self.player), id - 1000),
                    _ => ((Bank::Common, &self.common), id),
                };
                if !self.stereo {
                    gain = [gain[0].max(gain[1]); 2];
                }
                self.voices[voice as usize].key(
                    id,
                    bank,
                    index,
                    gain,
                    pitch,
                    self.library
                        .as_ref()
                        .map(|s| (s, self.clash_voices & (1 << voice) != 0)),
                );
            }
        }
    }

    pub(super) fn refresh(&mut self, library: &mut Library) {
        for (i, voice) in self.voices.iter_mut().enumerate() {
            voice.select(library, self.clash_voices & (1 << i) != 0, false);
        }
        self.cue.select(library, false, false);
    }

    pub fn frame(&mut self, paused: bool) -> [i32; 2] {
        // 36.864 MHz / 256 / 16 = 9000 Hz, three interrupts per 16 frames.
        self.timer += 3;
        if self.timer >= 16 {
            self.timer -= 16;
            if let Some(command) = self.iop.pop() {
                self.process(command);
            }
        }
        let mut sum = [0; 2];
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let replacement = voice
                .shortcut(self.clash_voices & (1 << i) != 0)
                .and_then(|slot| self.custom[slot].as_deref());
            let alternate = match voice.source {
                Some((Bank::Player(hero @ 0..=1), cue)) => self.alternate_voices[hero as usize]
                    .as_ref()
                    .and_then(|bank| bank.samples.get(usize::from(cue.wrapping_sub(1))))
                    .map(Arc::as_ref),
                _ => None,
            };
            if let Some([left, right]) = voice.frame(replacement, alternate) {
                sum[0] += left;
                sum[1] += right;
            }
        }
        let cue = self.cue.frame(None, None).unwrap_or([0; 2]);
        if paused {
            return cue;
        }
        std::array::from_fn(|c| cue[c] + scale(sum[c].clamp(-32768, 32767), self.master[c]))
    }
}

// Voice and master gains use the signed low 15 bits. The surround branch
// deliberately produces negative gains represented as values above 0x3fff.
fn scale(value: i32, gain: u16) -> i32 {
    (value * i32::from((gain << 1) as i16)) >> 15
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Voice {
    id: u16,
    #[serde(skip)]
    sample: Option<Arc<Sample>>,
    #[serde(skip)]
    choices: Choices,
    source: Option<(Bank, u16)>,
    gain: [u16; 2],
    phase: u64,
    pitch: u16,
    age: usize,
}

impl Voice {
    fn key(
        &mut self,
        id: u16,
        (key, bank): (Bank, &Sounds),
        index: u16,
        gain: [u16; 2],
        pitch: u16,
        library: Option<(&Shared, bool)>,
    ) {
        self.id = id;
        let Some(sample) = bank.samples.get(usize::from(index.wrapping_sub(1))) else {
            return;
        };
        self.source = Some((key, index));
        self.sample = Some(Arc::clone(sample));
        self.gain = gain;
        self.phase = 0;
        self.pitch = pitch;
        self.age = 0;
        if let Some((library, clash)) = library {
            self.select(&mut library.lock().unwrap(), clash, true);
        }
    }

    fn shortcut(&self, clash: bool) -> Option<usize> {
        match self.id {
            38 if clash => Some(1),
            38 | 39 | 41 => Some(0),
            40 => Some(1),
            _ => None,
        }
    }

    fn select(&mut self, library: &mut Library, clash: bool, record: bool) {
        let (Some((bank, index)), Some(sample)) = (self.source, &self.sample) else {
            return;
        };
        let (key, label) = kurenai::effect(bank, index);
        if record {
            let rate = (super::SAMPLE_RATE * u32::from(self.pitch) + 2048) >> 12;
            library.record(
                key.clone(),
                label,
                Original::KurenaiSample(sample.clone(), rate),
            );
        }
        let shortcut = self
            .shortcut(clash)
            .map(|slot| [kurenai::BLOCK, kurenai::CLASH][slot]);
        self.choices = Choices::select(library, &key, None, shortcut, record);
    }

    fn stop(&mut self) {
        self.choices = Choices::default();
        self.id = 0;
        self.source = None;
        self.sample = None;
    }

    fn frame(
        &mut self,
        replacement: Option<&Clip>,
        alternate: Option<&Sample>,
    ) -> Option<[i32; 2]> {
        let sample = self.sample.as_ref()?;
        let length = sample.frames.len();
        let mut index = (self.phase >> 12) as usize;
        if index >= length {
            let Some(start) = sample.loop_start else {
                self.choices = Choices::default();
                self.source = None;
                self.sample = None;
                return None;
            };
            index = start + (index - length) % (length - start);
            self.phase = (index as u64) << 12 | (self.phase & 0xfff);
        }
        // Source length owns the voice and its phase. A shorter local
        // recording leaves silence until that channel is released.
        let repeat = sample.loop_start.is_some();
        let sample = alternate.unwrap_or(sample);
        let a = i32::from(sample.frames.get(index).copied().unwrap_or_default());
        let b = i32::from(
            sample
                .frames
                .get(index + 1)
                .copied()
                .or_else(|| sample.loop_start.map(|i| sample.frames[i]))
                .unwrap_or(a as i16),
        );
        let value = a + (((b - a) * (self.phase as i32 & 0xfff)) >> 12);
        let stereo = self
            .choices
            .sample(
                replacement,
                None,
                || self.phase.checked_div(u64::from(self.pitch)),
                repeat,
            )
            .map_or([value; 2], |pair| pair.map(i32::from));
        self.phase += u64::from(self.pitch);
        // All effect voices use ADSR1=0x000f, ADSR2=0x1fc0 (held sustain).
        let level = [14336, 28672, 32767, 16383][self.age];
        self.age = (self.age + 1).min(3);
        Some(std::array::from_fn(|c| {
            scale((stereo[c] * level) >> 15, self.gain[c])
        }))
    }
}

impl<const N: usize> Queue<N> {
    fn valid(&self) -> bool {
        self.read < N
            && self.write < N
            && self.entries.iter().all(|&command| match command {
                Command::Gain(v, _) | Command::Play(v, ..) | Command::Stop(v) => v < 24,
                _ => true,
            })
    }
}

impl Effects {
    fn bank(&self, bank: Bank) -> Option<&Sounds> {
        if bank == Bank::Common {
            Some(&self.common)
        } else if self.player_bank == Some(bank) {
            Some(&self.player)
        } else if self.partner_bank == Some(bank) {
            Some(&self.partner)
        } else if self.other_bank == Some(bank) {
            Some(&self.other)
        } else {
            None
        }
    }

    pub(super) fn reload(&mut self, assets: &Assets<impl ReadAt>, old: &Self) -> Result<()> {
        if !self.ee.valid()
            || !self.iop.valid()
            || self.timer >= 16
            || self.next > 24
            || self.clash_voices >> 24 != 0
            || [self.player_bank, self.partner_bank]
                .into_iter()
                .flatten()
                .any(|b| !matches!(b, Bank::Player(0..=1)))
            || self
                .other_bank
                .is_some_and(|b| !matches!(b, Bank::Stage { .. } | Bank::Cutscene { .. }))
        {
            return Err("Invalid Kurenai sound queue".into());
        }
        if let Some(bank) = self.player_bank.filter(|b| old.player_bank != Some(*b)) {
            self.player = assets.sound_bank(bank)?;
        }
        if let Some(bank) = self.partner_bank.filter(|b| old.partner_bank != Some(*b)) {
            self.partner = assets.sound_bank(bank)?;
        }
        if let Some(bank) = self.other_bank.filter(|b| old.other_bank != Some(*b)) {
            self.other = assets.sound_bank(bank)?;
        }
        // A player voice may finish after the player bank has changed.
        let mut retired: Vec<(Bank, Sounds)> = Vec::new();
        for i in 0..=self.voices.len() {
            let voice = self.voices.get(i).unwrap_or(&self.cue);
            if voice.age > 3 || voice.phase >> 12 > u64::from(u32::MAX) {
                return Err("Invalid Kurenai voice phase".into());
            }
            let Some((bank, index)) = voice.source else {
                continue;
            };
            let sounds = if let Some(sounds) = old.bank(bank).or_else(|| self.bank(bank)) {
                sounds
            } else {
                if !retired.iter().any(|(key, _)| *key == bank) {
                    retired.push((bank, assets.sound_bank(bank)?));
                }
                &retired.iter().find(|(key, _)| *key == bank).unwrap().1
            };
            let sample = sounds
                .samples
                .get(usize::from(index.wrapping_sub(1)))
                .cloned()
                .ok_or("Missing Kurenai checkpoint sample")?;
            self.voices.get_mut(i).unwrap_or(&mut self.cue).sample = Some(sample);
        }
        Ok(())
    }

    pub(super) fn reuse(&mut self, old: &mut Self) {
        self.alternate_voices = std::mem::take(&mut old.alternate_voices);
        self.custom = std::mem::take(&mut old.custom);
        self.library = old.library.take();
        self.parameters = std::mem::take(&mut old.parameters);
        self.common = std::mem::take(&mut old.common);
        if self.player_bank == old.player_bank {
            self.player = std::mem::take(&mut old.player);
        }
        if self.partner_bank == old.partner_bank {
            self.partner = std::mem::take(&mut old.partner);
        }
        if self.other_bank == old.other_bank {
            self.other = std::mem::take(&mut old.other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effects() -> Effects {
        Effects::new(
            vec![
                Parameter {
                    volume: 4000,
                    pitch_variation: 0
                };
                1536
            ],
            Sounds {
                samples: vec![Arc::new(Sample {
                    frames: vec![1000, -1000],
                    loop_start: Some(1),
                })],
                exchange: vec![],
            },
        )
    }

    #[test]
    fn allocation_clears_busy_bits_but_leaves_the_reservation() {
        let mut effects = effects();
        effects.reserve(2, true);
        effects.poll();
        assert!(effects.in_use(2));
        assert_eq!(effects.allocate(), Some(1));
        assert!(!effects.in_use(2));
        assert_eq!(effects.allocate(), Some(2));
        effects.poll();
        effects.poll();
        assert!(!effects.in_use(1));
        assert!(effects.in_use(2));
    }

    #[test]
    fn overflowed_ee_ring_and_eleven_record_transfer() {
        let mut effects = effects();
        for _ in 0..64 {
            effects.master(FULL);
        }
        effects.transfer();
        assert_eq!(effects.iop.pop(), None);
        for n in 0..11 {
            effects.off(n);
        }
        effects.transfer();
        for n in 0..10 {
            assert_eq!(effects.iop.pop(), Some(Command::Off(n)));
        }
        assert_eq!(effects.iop.pop(), Some(Command::Empty));
        effects.transfer();
        assert_eq!(effects.iop.pop(), Some(Command::Off(10)));
    }

    #[test]
    fn exchange_happens_after_pitch_and_parameter_selection() {
        let mut effects = effects();
        effects.parameters[161].pitch_variation = 50;
        let mut random = Random::default();
        let mut expected = random;
        expected.draw(12);
        effects.play(3001, 2, FULL, &mut random, &mut || 12);
        assert_eq!(random, expected);
        assert_eq!(effects.ee.pop(), None);
        effects.other.exchange.push(3004);
        let pitch = 941 + expected.integer(100, 83) - 50;
        effects.play(3001, 2, [3000, 7000], &mut random, &mut || 83);
        assert_eq!(
            effects.ee.pop(),
            Some(Command::Play(2, 3004, [3000, 4000], pitch as u16))
        );
        effects.play(4002, 3, FULL, &mut random, &mut || panic!());
        assert_eq!(effects.ee.pop(), Some(Command::Play(3, 4002, FULL, 1882)));
    }

    #[test]
    fn spatial_init_uses_request_poses_and_reverses_same_priority_pitch_draws() {
        use crate::audio::spatial::{Listener, Listeners, Spatial};
        use glam::{Mat4, Vec3};
        let mut effects = effects();
        effects.parameters[1].pitch_variation = 100;
        effects.parameters[2].pitch_variation = 45;
        let mut spatial = Spatial::default();
        spatial.request(&mut effects, 1, Vec3::NEG_X, Some(17), false);
        spatial.request(&mut effects, 2, Vec3::X, Some(18), true);
        spatial.stop_loop(18, 2);
        let listeners = Listeners {
            lead: Listener {
                position: Vec3::ZERO,
                view: Mat4::IDENTITY,
                surround: false,
            },
            partner: Some(Listener {
                position: Vec3::Z * 3000.,
                view: Mat4::IDENTITY,
                surround: false,
            }),
        };
        let mut random = Random::default();
        let mut expected = random;
        let second = 941 + expected.integer(90, 12) - 45;
        let first = 941 + expected.integer(200, 83) - 100;
        let mut timers = [12, 83].into_iter();
        let moved = |_| Some(Vec3::Z * 3000.);
        spatial.tick(&listeners, &moved, &mut effects, &mut random, &mut || {
            timers.next().unwrap()
        });
        assert_eq!(random, expected);
        assert_eq!(
            effects.ee.pop(),
            Some(Command::Play(2, 2, [0, 4000], second as u16))
        );
        assert_eq!(
            effects.ee.pop(),
            Some(Command::Play(1, 1, [4000, 0], first as u16))
        );
        assert_eq!(effects.ee.pop(), None);

        // ProLogicLoopInit ignores a stop posted before the task ran. Main
        // acts on it. The one-shot reaches the other player without
        // starting a second sample or making a new pitch request.
        effects.poll();
        spatial.tick(
            &listeners,
            &moved,
            &mut effects,
            &mut random,
            &mut || panic!(),
        );
        assert_eq!(effects.ee.pop(), Some(Command::Stop(2)));
        assert!(matches!(effects.ee.pop(), Some(Command::Gain(1, _))));
        assert_eq!(effects.ee.pop(), None);

        spatial.tick(
            &listeners,
            &|_| Some(Vec3::Z * 6000.),
            &mut effects,
            &mut random,
            &mut || panic!(),
        );
        assert_eq!(effects.ee.pop(), Some(Command::Stop(1)));
        assert_eq!(effects.ee.pop(), None);
    }

    #[test]
    fn partner_only_breakable_draws_pitch_once_for_the_shared_voice() {
        use crate::audio::spatial::{Listener, Listeners, Spatial};
        use glam::{Mat4, Vec3};
        let mut effects = effects();
        effects.parameters[47].pitch_variation = 40;
        let point = Vec3::X * 5000.;
        let listeners = Listeners {
            lead: Listener {
                position: Vec3::ZERO,
                view: Mat4::IDENTITY,
                surround: false,
            },
            partner: Some(Listener {
                position: point,
                view: Mat4::from_translation(-point - Vec3::X),
                surround: false,
            }),
        };
        let mut spatial = Spatial::default();
        spatial.request(&mut effects, 47, point, None, false);
        spatial.request(&mut effects, 62, point, None, false);
        let mut random = Random::default();
        let mut expected = random;
        let pitch = 941 + expected.integer(80, 123) - 40;
        spatial.tick(
            &listeners,
            &|_| None,
            &mut effects,
            &mut random,
            &mut || 123,
        );
        assert_eq!(random, expected);
        // The same spatial cue accompanies lesson and Survival departures.
        assert_eq!(effects.ee.pop(), Some(Command::Play(2, 62, [4000, 0], 941)));
        assert_eq!(
            effects.ee.pop(),
            Some(Command::Play(1, 47, [4000, 0], pitch as u16))
        );
        assert_eq!(effects.ee.pop(), None);
    }

    #[test]
    fn independent_timer_preserves_voice_zero_and_sample_loop() {
        let mut effects = effects();
        for voice in 0..=1 {
            effects.ee.push(Command::Play(voice, 1, FULL, PITCH));
        }
        effects.transfer();
        for _ in 0..5 {
            assert_eq!(effects.frame(false), [0; 2]);
        }
        assert!(effects.frame(false)[0] > 0);
        for _ in 0..64 {
            effects.frame(false);
        }
        let both = effects.frame(false)[0];
        effects.process(Command::Off(0));
        let one = effects.frame(false)[0];
        assert!(both < one && one < 0);
        effects.process(Command::Stop(0));
        assert_eq!(effects.frame(false), [0; 2]);
        assert_eq!(scale(1000, 0x6000), -500);
    }
}

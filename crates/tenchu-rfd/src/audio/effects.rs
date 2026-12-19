use super::{
    Voice,
    banks::Banks,
    effect::{Effect, Slot},
    playlist::attenuation,
};

const CHANNELS: usize = 48;
const VOICES: usize = 62;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Effects {
    pub voices: Vec<Effect>,
    #[serde(skip)]
    pub library: Option<tenchu_audio::library::Shared>,
    next: usize,
    pub level: i32,
    sequence: u64,
}

impl Effects {
    pub fn sequence(&mut self) -> u64 {
        self.sequence += 1;
        self.sequence
    }

    fn select(&mut self, channel: Option<u16>, now: u32) -> Option<usize> {
        let mut used = [false; CHANNELS];
        for sound in &mut self.voices {
            if let Some(slot) = sound.slot {
                if channel.is_some() && slot.channel == channel {
                    sound.stop(now);
                    return Some(slot.index);
                }
                used[slot.index] = true;
            }
        }
        let index = (0..CHANNELS)
            .map(|i| (i + self.next) % CHANNELS)
            .find(|&i| !used[i])?;
        // The search advances by one even if busy slots were skipped or
        // the fixed channel fails the range check below.
        self.next = (self.next + 1) % CHANNELS;
        if channel.is_some_and(|c| usize::from(c) >= CHANNELS) {
            return None;
        }
        Some(index)
    }

    fn start(
        &mut self,
        banks: &Banks,
        id: u16,
        channel: Option<u16>,
        repeat: bool,
        position: Option<[f32; 3]>,
        now: u32,
    ) -> Option<&mut Effect> {
        let index = self.select(channel, now)?;
        let (group, sample, header) = banks.sample(id)?;
        if self.voices.len() >= VOICES {
            return None;
        }
        let slot = Slot { index, id, channel };
        let voice = Voice {
            channels: 1,
            rate: header.rate,
            spatial: position.is_some(),
            position: position.unwrap_or_default(),
            minimum: 300.,
            maximum: 1000.,
            rolloff: 1.,
            ..Voice::default()
        };
        let mut effect = Effect::new(slot, group, sample, voice, repeat, self.sequence());
        effect.replacement =
            super::custom::Playback::effect(self.library.as_ref(), banks, id, group, sample);
        effect.mixer_level(self.level);
        self.voices.push(effect);
        self.voices.last_mut()
    }

    pub fn at(
        &mut self,
        banks: &Banks,
        id: u16,
        position: Option<[f32; 3]>,
        repeat: bool,
        now: u32,
    ) {
        self.start(banks, id, None, repeat, position, now);
    }

    pub fn stereo(
        &mut self,
        banks: &Banks,
        id: u16,
        channel: Option<u16>,
        repeat: bool,
        levels: [u16; 2],
        now: u32,
    ) {
        let [left, right] = levels.map(i32::from);
        let peak = left.max(right);
        if peak != 0
            && let Some(sound) = self.start(banks, id, channel, repeat, None, now)
        {
            let volume = if channel.is_some() { left } else { peak };
            sound.stereo(
                attenuation(volume as u32, 6400),
                (right - left) * 6400 / peak,
            );
        }
    }

    pub fn stop(&mut self, now: u32, mut select: impl FnMut(Slot) -> bool) -> bool {
        let mut stopped = false;
        for effect in &mut self.voices {
            if effect.slot.is_some_and(&mut select) {
                effect.stop(now);
                stopped = true;
            }
        }
        stopped
    }

    pub fn stop_bank(&mut self, group: usize, now: u32) {
        for effect in &mut self.voices {
            if effect.group == group && effect.slot.is_some() {
                effect.stop(now);
            }
        }
    }

    pub fn uses(&self, group: usize) -> bool {
        self.voices.iter().any(|e| e.group == group)
    }

    pub fn fade_scene(&mut self, now: u32, rate: u32, pal: bool) {
        let duration = 0x3fff / rate as i32 * 1000 / if pal { 50 } else { 60 };
        for effect in &mut self.voices {
            if effect.group == 4 && effect.slot.is_some() {
                effect.fade(now, duration);
            }
        }
    }

    pub fn volume(&mut self, value: u32) {
        self.level = attenuation(value, 5400);
        for sound in &mut self.voices {
            if sound.slot.is_some() {
                sound.mixer_level(self.level);
            }
        }
    }

    pub fn retire_ended(&mut self, now: u32) {
        for sound in &mut self.voices {
            if sound.slot.is_some() && !sound.playing {
                sound.stop(now);
            }
        }
    }

    pub fn service(&mut self, banks: &Banks, now: u32) {
        self.voices.retain_mut(|sound| {
            if sound.can_release() {
                return false;
            }
            sound.update(banks.data(sound.group), now);
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn busy_slots_and_invalid_channels_advance_the_search_by_one() {
        let mut effects = Effects::default();
        for index in 0..4 {
            let slot = Slot {
                channel: Some(index as u16),
                id: 2,
                index,
            };
            effects
                .voices
                .push(Effect::new(slot, 0, 1, Voice::default(), false, 1));
        }
        assert_eq!(effects.select(None, 0), Some(4));
        assert_eq!(effects.select(Some(48), 0), None);
        assert_eq!(effects.next, 2);
        assert_eq!(effects.select(Some(1), 0), Some(1));
        assert_eq!(effects.next, 2);
        assert_eq!(effects.voices.len(), 4);
        assert!(effects.voices[1].slot.is_none());
    }
}

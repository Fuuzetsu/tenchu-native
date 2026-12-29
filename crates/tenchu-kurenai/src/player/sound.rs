use super::{Player, Resources};
use crate::{character::Character, mission::Mission};

impl Mission {
    pub(super) fn voice_sound(
        &mut self,
        c: &Character,
        data: &Resources,
        voice: usize,
        variant: Option<usize>,
        timer: &mut impl FnMut() -> u16,
    ) -> Option<u16> {
        let variant = variant.unwrap_or_else(|| (self.random.draw(timer()) & 3) as usize);
        if self.in_cutscene {
            return None;
        }
        let voices = data.definition.voices.as_ref()?;
        if let Some(cooldown) = self.voice_cooldown.get_mut(voice) {
            if *cooldown > 0 {
                return None;
            }
            *cooldown = (self.random.integer(90, timer()) + 90) as i16;
        }
        if matches!(voice, 21 | 22) && c.action_flags2 & 0x400000 != 0 {
            return None;
        }
        let sound = *voices.get(voice)?.get(variant)?;
        (sound != u16::MAX).then_some(sound)
    }
}

impl Player {
    pub(super) fn voice(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        voice: usize,
        timer: &mut impl FnMut() -> u16,
    ) {
        if let Some(sound) = m.voice_sound(&self.actor, data, voice, None, timer) {
            self.sounds.push(sound);
        }
    }
}

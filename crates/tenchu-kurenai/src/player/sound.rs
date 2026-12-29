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
        let voices = data.character(c).voices.as_ref()?;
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
    pub(super) fn play_whistle(&self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        // All three JP callers pass zero for alternate (SetItemSeOn group 4).
        if !self.whistle_requested || m.items.sound_delay[4] != 0 {
            return;
        }
        let variant = m.random.integer(3, timer()) as usize;
        m.hit_events
            .push(self.actor.sound_event([70, 71, 72][variant]));
        m.items.sound_delay[4] = [40, 60, 100][variant];
        m.items.whistle = variant as u16 | 0x8000;
    }

    pub(crate) fn voice(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        voice: usize,
        timer: &mut impl FnMut() -> u16,
    ) {
        if let Some(sound) = m.voice_sound(&self.actor, data, voice, None, timer) {
            m.hit_events.push(self.actor.sound_event(sound));
        }
    }
}

impl Character {
    pub fn sound_event(&self, id: u16) -> crate::mission::HitEvent {
        crate::mission::HitEvent::Sound(self.id, id, self.position)
    }

    pub fn noise(&self, stage: &crate::Stage) -> u8 {
        let attribute = stage.attributes[self.ground_type as usize];
        if self.control_type != 0
            || self.action_flags & 0x242 != 0
            || !matches!(attribute, 10 | 13..=16)
            || matches!(
                self.motion,
                0x47 | 0x48 | 0x4a | 0x4c | 0x4e | 0xc9..=0xcb | 0xcd
            )
        {
            return 0;
        }
        if self.status & 0x20 != 0 { 1 } else { 3 }
    }
}

impl Mission {
    pub(super) fn ground_sound(
        &mut self,
        c: &mut Character,
        stage: &crate::Stage,
        sound: i32,
    ) -> tenchu_assets::Result<u16> {
        if matches!(sound, 2..=5) && c.behavior_state == 1 {
            c.footstep_count = c.footstep_count.wrapping_add(1);
        }
        if !matches!(sound, 0..=3 | 10) && c.noise(stage) & 2 != 0 {
            self.hit_events.push(crate::mission::HitEvent::Noise {
                position: c.stage_position,
                range_squared: 6250000.0,
                kind: 2,
                difficulty: 7,
            });
        }
        let id = *stage
            .foot_sounds
            .get(c.ground_type as usize)
            .and_then(|row| row.get(sound as usize))
            .ok_or("Invalid Kurenai ground sound")?;
        Ok(if id & 0x2000 != 0 { id & 0xff } else { id })
    }
}

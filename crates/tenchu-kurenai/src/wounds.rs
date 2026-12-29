//! Optional bleeding uses its own rolls and clock. Each hero retains the
//! original six-slot loadout even while the extra bandage is selected.
use crate::{
    character::Character,
    input::{Buttons, TRIANGLE},
    mission::Mission,
};
use tenchu_assets::Result;
use tenchu_core::game::bleeding::{Settings, State};

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wound {
    state: Option<State>,
    selected: bool,
    used: bool,
    half_tick: bool,
}

impl Wound {
    pub fn configure(&mut self, settings: Settings, seed: u32) {
        if !settings.enabled {
            *self = Self::default();
        } else {
            State::configure(&mut self.state, settings, seed);
        }
    }

    pub(crate) fn valid(&self) -> bool {
        self.state.as_ref().is_none_or(State::valid) && self.selected == self.selected()
    }

    pub fn state(&self) -> Option<&State> {
        self.state.as_ref()
    }

    pub fn input(&mut self, held: bool) {
        if let Some(s) = &mut self.state {
            s.input(held);
        }
    }

    fn enabled(&mut self) -> Result<&mut State> {
        self.state
            .as_mut()
            .ok_or_else(|| "Enable Player bleeding in a mission first.".into())
    }

    pub fn set_bandages(&mut self, count: u16) -> Result<()> {
        self.enabled()?.bandages = count.min(99);
        if count == 0 {
            self.selected = false;
        }
        Ok(())
    }

    pub fn request_bandage(&mut self) -> Result<()> {
        let state = self.enabled()?;
        if !state.active {
            return Err("This hero is not bleeding.".into());
        }
        if state.bandages == 0 {
            return Err("No bandages left.".into());
        }
        state.request_bandage();
        Ok(())
    }

    pub(crate) fn heal(&mut self, medicine: bool) {
        if let Some(s) = &mut self.state
            && (!medicine || s.settings.medicine)
        {
            s.clear();
            self.half_tick = false;
        }
    }

    pub(crate) fn hit(&mut self, category: i16) {
        // Enemy and boss contacts, shuriken, darts and piercing projectiles.
        if matches!(category, 1000..=9999 | 0x2713 | 0x2717 | 0x276b | 0x2770)
            && let Some(s) = &mut self.state
        {
            if !s.active {
                self.half_tick = false;
            }
            s.hit();
        }
    }

    pub fn selected(&self) -> bool {
        self.selected && self.state.as_ref().is_some_and(|s| s.bandages != 0)
    }

    pub(crate) fn deselect(&mut self) {
        self.selected = false;
    }

    /// Cross the extra position between the first and last visible icons.
    /// The real cursor stays on the adjacent item until leaving this position.
    pub(crate) fn select(&mut self, index: &mut i8, count: i8, forward: bool) -> bool {
        if self.state.as_ref().is_none_or(|s| s.bandages == 0) {
            return false;
        }
        if count == 0 {
            self.selected = true;
            return true;
        }
        if self.selected {
            self.selected = false;
            *index = if forward { 0 } else { count - 1 };
            return true;
        }
        self.selected = *index == if forward { count - 1 } else { 0 };
        self.selected
    }

    fn advance(&mut self, buttons: &mut Buttons, allowed: bool) -> u16 {
        let Some(s) = &mut self.state else { return 0 };
        // Consume the entire six-field buffer even when the last bandage
        // is spent. Otherwise it also fires the newly exposed disc item.
        self.used &= buttons.buffered & TRIANGLE != 0 && buttons.pressed & TRIANGLE == 0;
        if self.selected && buttons.pressed & TRIANGLE != 0 {
            self.used = true;
            s.request_bandage();
        }
        if self.used || self.selected {
            buttons.disable(TRIANGLE);
        }
        s.treat(allowed);
        self.selected &= s.bandages != 0;
        if !s.active {
            return 0;
        }
        self.half_tick = !self.half_tick;
        if self.half_tick { 0 } else { s.advance() }
    }
}

impl Character {
    pub(crate) fn tick_wound(&mut self, m: &mut Mission, buttons: &mut Buttons) {
        if self.wound.state.is_none() {
            return;
        }
        if self.life < 1. {
            self.wound.heal(false);
            return;
        }
        if m.in_cutscene
            || m.game.paused
            || m.game.player_pauses != 0
            || m.game.cutscene_status & 1 != 0
        {
            return;
        }
        let allowed = matches!(self.action, 1..=3 | 8 | 9)
            && self.action_flags & 0x204 == 0
            && m.game.flags & 0x21 == 0;
        let loss = self.wound.advance(buttons, allowed);
        if loss != 0 && !m.practice.god_mode && self.life > 1. {
            self.previous_life = self.life;
            self.life = (self.life - f32::from(loss)).max(1.);
            m.player_life.previous = self.previous_life;
            m.player_life.current = self.life;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Opponent;

    fn hero() -> Character {
        let mut c = Character {
            id: 1,
            action: 1,
            life: 50.,
            maximum_life: 100.,
            ..Default::default()
        };
        c.wound.configure(
            Settings {
                enabled: true,
                chance: 100,
                bandages: 1,
                seconds: 2,
                damage: 3,
                ..Default::default()
            },
            10,
        );
        c
    }

    #[test]
    fn wounds_follow_actor_fields_and_leave_retail_randomness_alone() {
        let mut c = hero();
        let mut m = Mission::new(0, 1);
        m.game.flags = 0;
        let mut rolls = 0;
        for (category, active) in [(10005, false), (10003, true)] {
            let projectile = Opponent {
                id: 2,
                category,
                owner: Some(8),
                ..Default::default()
            };
            assert!(!m.lose_life(&mut c, 10., Some(&projectile), 0, &mut || {
                rolls += 1;
                0
            }));
            assert_eq!(c.wound.state().unwrap().active, active);
        }
        assert_eq!(rolls, 2);
        let hp = c.life;
        for i in 0..119 {
            m.in_cutscene = i % 2 == 0;
            c.tick_wound(&mut m, &mut Buttons::default());
            assert_eq!(c.life, hp);
        }
        m.in_cutscene = false;
        c.tick_wound(&mut m, &mut Buttons::default());
        assert_eq!(
            (c.life, m.player_life.current, m.player_life.previous),
            (hp - 3., hp - 3., hp)
        );
        c.life = 2.;
        for _ in 0..60 {
            c.tick_wound(&mut m, &mut Buttons::default());
        }
        assert_eq!(c.life, 1.);
        assert!(!c.wound.state().unwrap().active);
    }

    #[test]
    fn last_bandage_absorbs_buffer_and_requires_a_new_press() {
        let mut c = hero();
        let mut m = Mission::new(0, 1);
        m.game.flags = 0;
        c.wound.hit(1000);
        let mut cursor = 0;
        assert!(c.wound.select(&mut cursor, 2, false));
        let pressed = Buttons {
            held: TRIANGLE,
            pressed: TRIANGLE,
            buffered: TRIANGLE,
        };
        c.action = 0x19;
        let mut attempt = pressed;
        c.tick_wound(&mut m, &mut attempt);
        assert!(c.wound.state().unwrap().active);
        c.action = 1;
        let mut buttons = pressed;
        c.tick_wound(&mut m, &mut buttons);
        assert!(!c.wound.selected());
        let state = c.wound.state().unwrap();
        assert!(!state.active);
        assert_eq!((state.bandages, buttons.buffered), (0, 0));
        for _ in 0..5 {
            buttons.buffered = TRIANGLE;
            c.tick_wound(&mut m, &mut buttons);
            assert_eq!(buttons.buffered, 0);
        }
        buttons = pressed;
        c.tick_wound(&mut m, &mut buttons);
        assert_eq!(buttons.pressed, TRIANGLE);
    }
}

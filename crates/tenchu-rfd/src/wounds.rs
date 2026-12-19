//! Optional player bleeding. Time is kept in the same 30 Hz units as
//! Gaisen and Tenchu 2. Xbox health is fractional and has its own HUD.
use crate::{Game, actors::actor_damage_category, host::Memory};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};
use tenchu_core::game::bleeding::{Settings, State};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Wound {
    // Direction used to enter the extra position between the first and last slots.
    cursor: i8,
    consumed_use: bool,
    state: Option<State>,
    elapsed: u8,
}

impl Wound {
    pub(crate) fn selected(&self) -> bool {
        self.cursor != 0 && self.state.as_ref().is_some_and(|s| s.bandages != 0)
    }

    pub(crate) fn select(&mut self, index: i8, size: i8, direction: i8) -> bool {
        if self.cursor != 0 {
            let consume = self.selected() && (self.cursor != direction || size == 1);
            self.cursor = 0;
            return consume;
        }
        if index >= 0
            && direction != 0
            && self.state.as_ref().is_some_and(|s| s.bandages != 0)
            && ((direction > 0 && index == size - 1) || (direction < 0 && index == 0))
        {
            self.cursor = direction;
            return true;
        }
        false
    }

    pub(crate) fn request_selected(&mut self) -> bool {
        if self.consumed_use {
            return true;
        }
        if self.selected()
            && let Some(s) = &mut self.state
        {
            s.request_bandage();
            // The recent-button window extends beyond the tick on which
            // treatment can exhaust the stack and reveal the next item.
            self.consumed_use = true;
            return true;
        }
        false
    }

    pub(crate) fn configure(&mut self, settings: Settings, seed: u32) {
        State::configure(&mut self.state, settings, seed);
        if self.state.is_none() {
            self.consumed_use = false;
            self.cursor = 0;
            self.elapsed = 0;
        }
    }

    pub(crate) fn start(&mut self, settings: Settings, seed: u32) {
        *self = Self::default();
        self.configure(settings, seed);
    }

    pub(crate) fn heal(&mut self, potion: bool) {
        if let Some(state) = &mut self.state
            && (!potion || state.settings.medicine)
        {
            state.clear();
            self.elapsed = 0;
        }
    }

    pub(crate) fn hit(&mut self, category: i16) {
        if let Some(state) = &mut self.state
            && (actor_damage_category(category)
                || matches!(category, 10001 | 10005..=10007 | 10055))
        {
            if !state.active {
                self.elapsed = 0;
            }
            state.hit();
        }
    }

    pub(crate) fn advance(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        meters: [u32; 3],
        pal: bool,
        god: bool,
    ) -> Result<()> {
        let Some(state) = &mut self.state else {
            return Ok(());
        };
        let hp = ram.read::<f32>(actor + 72)?;
        if hp < 1. {
            self.heal(false);
            return Ok(());
        }
        if self.consumed_use {
            let [recent, pressed] = ram.read::<[u32; 2]>(actor + 828)?;
            self.consumed_use = recent & !pressed & u32::from(crate::Pad::Y) != 0;
        }
        // Idle, running, crouch walking or crouch idle. Other low action
        // indices include joint stealth animations in two-player play.
        let allowed = matches!(ram.read::<u32>(actor + 808)?, 0 | 5 | 12 | 16)
            && ram.read::<u32>(actor + 796)? & (0x2000 | 32) == 0
            && ram.read::<u32>(actor + 800)? & (0x8000 | 0x200) == 0;
        state.treat(allowed);
        if state.bandages == 0 {
            self.cursor = 0;
        }
        if !state.active {
            return Ok(());
        }
        self.elapsed += 30;
        let rate = if pal { 50 } else { 60 };
        if self.elapsed < rate {
            return Ok(());
        }
        self.elapsed -= rate;
        let loss = state.advance();
        if god || loss == 0 || hp <= 1. {
            return Ok(());
        }
        let remaining = (hp - f32::from(loss)).max(1.);
        let slot = 4 * u32::from(ram.read::<u8>(actor + 915)?);
        ram.write(actor + 84, bytes_of(&hp))?;
        ram.write(actor + 72, bytes_of(&remaining))?;
        ram.write(meters[1] + slot, bytes_of(&hp))?;
        ram.write(meters[2] + slot, bytes_of(&remaining))
    }
}

impl<S: ReadAt> Game<S> {
    pub fn bleeding(&self, player: usize) -> Option<&State> {
        self.host
            .tools
            .wounds
            .get(player)?
            .state
            .as_ref()
            .filter(|_| self.state.playing() && self.state.players[player].maximum > 0.)
    }

    pub fn bandage_selected(&self, player: usize) -> bool {
        self.host
            .tools
            .wounds
            .get(player)
            .is_some_and(Wound::selected)
    }

    pub fn bandage_input(&mut self, player: usize, held: bool) {
        if let Some(wound) = self.host.tools.wounds.get_mut(player)
            && let Some(state) = &mut wound.state
        {
            state.input(held);
        }
    }

    pub fn set_bandages(&mut self, count: u16) -> Result<()> {
        let state = self.player_wound()?;
        state.bandages = count.min(99);
        if count == 0 {
            self.host.tools.wounds[0].cursor = 0;
        }
        Ok(())
    }
    pub fn use_bandage(&mut self) -> Result<()> {
        let state = self.player_wound()?;
        if !state.active {
            return Err("No bleeding to treat.".into());
        }
        if state.bandages == 0 {
            return Err("No bandages left.".into());
        }
        state.request_bandage();
        Ok(())
    }
    fn player_wound(&mut self) -> Result<&mut State> {
        if !self.state.playing() {
            return Err("Start a mission and wait for gameplay.".into());
        }
        self.host.tools.wounds[0]
            .state
            .as_mut()
            .ok_or_else(|| "Enable Player bleeding first.".into())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn pal_timing_fractional_health_and_potion_rules() -> Result<()> {
        let mut data = [0u8; 1024];
        let mut ram = Memory(&mut data);
        ram.write(72, bytes_of(&4.75f32))?;
        let mut wound = Wound::default();
        let mut settings = Settings {
            enabled: true,
            chance: 100,
            seconds: 0,
            damage: 2,
            medicine: false,
            ..Default::default()
        };
        wound.start(settings, 10);
        for category in [-1, 10002, 10018, 13001] {
            wound.hit(category);
        }
        assert!(!wound.state.as_ref().unwrap().active);
        wound.hit(10001);
        wound.heal(true);
        for t in 1..=201 {
            wound.advance(&mut ram, 0, [0, 940, 944], true, t <= 50)?;
            let hp = match t {
                1..=99 => 4.75,
                100..=149 => 2.75,
                _ => 1.,
            };
            assert_eq!(ram.read::<f32>(72)?, hp);
            if t >= 100 {
                assert_eq!(ram.read::<f32>(944)?, hp);
            }
        }
        assert_eq!(ram.read::<f32>(940)?, 2.75);
        settings.medicine = true;
        wound.configure(settings, 10);
        wound.heal(true);
        assert!(!wound.state.as_ref().unwrap().active);
        Ok(())
    }
}

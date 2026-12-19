//! Opt-in controls work on the remapped stage buttons. Right thumb is
//! also the pinwheel detonator. Its item task can claim the press later
//! in the same tick, so commit that toggle after all tasks have run.
use super::*;
use tenchu_core::game::sheathing::Settings;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stance {
    stowed: bool,
    pending: bool,
    guard_window: u8,
}

impl Stance {
    pub(crate) fn stowed(&self) -> bool {
        self.stowed
    }
    pub(crate) fn hide_model(&self) -> bool {
        self.stowed ^ self.pending
    }

    pub(crate) fn finish(&mut self) {
        self.stowed ^= std::mem::take(&mut self.pending);
    }

    pub(crate) fn detonate(&mut self) {
        self.pending = false;
    }

    pub(crate) fn draw(&mut self) {
        *self = Self::default();
    }

    fn input(&mut self, settings: Settings, held: u32, pressed: u32, action: u32, pal: bool) {
        use crate::Pad;
        let guard = u32::from(Pad::B);
        if pressed & u32::from(Pad::X) != 0 {
            if !settings.unarmed || !matches!(action, 0 | 1 | 5 | 12 | 16 | 57 | 58 | 60) {
                self.draw();
            }
            return;
        }
        if !matches!(action, 0 | 1 | 5 | 12 | 16) {
            self.guard_window = 0;
            return;
        }
        if pressed & u32::from(Pad::RIGHT_THUMB) != 0 {
            self.pending = true;
            self.guard_window = 0;
        } else if settings.double_guard
            && matches!(action, 0 | 1 | 5)
            && held == guard
            && pressed & guard != 0
        {
            if self.guard_window == 0 {
                self.guard_window = if pal { 8 } else { 10 };
            } else {
                self.stowed = !self.stowed;
                self.guard_window = 0;
            }
        } else if !settings.double_guard || held & !guard != 0 || matches!(action, 12 | 16) {
            self.guard_window = 0;
        } else {
            self.guard_window = self.guard_window.saturating_sub(1);
        }
    }

    pub(crate) fn damage(&mut self, settings: Settings, loss: f32, health: f32) -> f32 {
        if !self.stowed || loss <= 0. {
            return loss;
        }
        if !settings.stay_sheathed {
            self.draw();
        }
        if settings.one_hit {
            health
        } else {
            loss * (f32::from(settings.damage) * 0.01)
        }
    }
}

impl Tools {
    pub(crate) fn stow_input(
        &mut self,
        ram: &Memory<'_>,
        actor: u32,
        pal: bool,
        unarmed: bool,
    ) -> Result<()> {
        let player = usize::from(ram.read::<u8>(actor + 915)?);
        let Some(stance) = self.stances.get_mut(player) else {
            return Ok(());
        };
        if ram.read::<f32>(actor + 72)? < 1. {
            stance.draw();
        } else if ram.read::<u32>(actor + 796)? & 0x2000 == 0 {
            let pressed = ram.read::<u32>(actor + 832)?;
            let action = ram.read::<u32>(actor + 808)?;
            if self.tweaks.guard_draw
                && stance.stowed
                && pressed & u32::from(crate::Pad::B) != 0
                && matches!(action, 0 | 1 | 5 | 12 | 16)
            {
                stance.draw();
                return Ok(());
            }
            let mut settings = self.tweaks.sheathing;
            settings.unarmed &= unarmed && crate::actors::target::character(ram, actor)? <= 2;
            stance.input(settings, ram.read(actor + 824)?, pressed, action, pal);
        } else {
            stance.guard_window = 0;
        }
        Ok(())
    }

    pub(crate) fn sight_range(&self, range: f32, player: u32) -> f32 {
        let base = self.tweaks.sight_range(range);
        if self
            .stances
            .get(player as usize)
            .is_some_and(Stance::stowed)
        {
            base * (f32::from(self.tweaks.sheathing.visibility) * 0.01)
        } else {
            base
        }
    }

    pub(crate) fn stride_percent(&self, ram: &Memory<'_>, actor: u32) -> Result<u16> {
        if self.tweaks.sheathing.enabled
            && self
                .stances
                .get(usize::from(ram.read::<u8>(actor + 915)?))
                .is_some_and(Stance::stowed)
        {
            Ok(self.tweaks.sheathing.speed)
        } else {
            Ok(100)
        }
    }
}

impl<S: ReadAt> Game<S> {
    pub fn weapon_stowed(&self, player: usize) -> bool {
        self.host
            .tools
            .stances
            .get(player)
            .is_some_and(Stance::stowed)
    }
}

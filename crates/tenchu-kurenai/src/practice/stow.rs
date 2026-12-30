//! Optional offline weapon controls, sampled on each hero's logical pad.
//! The sticky bomb task gets first use of R3, after both actors have run.
use super::Mission;
use crate::{
    character::Character,
    input::{CIRCLE, R3, SQUARE},
    player::Player,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Sheathing {
    pub controls: tenchu_core::game::sheathing::Settings,
    pub guard_draw: bool,
    pub unarmed_guard: bool,
}

impl Default for Sheathing {
    fn default() -> Self {
        Self {
            controls: Default::default(),
            guard_draw: false,
            unarmed_guard: true,
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stance {
    drawn: Option<bool>,
    guard_window: u8,
    pending: bool,
}

impl Stance {
    fn toggle(&mut self, p: &Player) {
        let equipped = p.weapons.primary.visible || p.actor.status & 0x100 != 0;
        self.drawn = Some(!self.drawn.unwrap_or(equipped));
    }
}

impl Mission {
    pub fn weapon_display(&self, id: usize) -> Option<bool> {
        if self.practice.actions.sheathing.controls.enabled && !self.in_cutscene {
            self.stances.get(id)?.drawn
        } else {
            None
        }
    }

    pub fn weapon_stowed(&self, id: usize) -> bool {
        self.weapon_display(id) == Some(false)
    }

    pub(crate) fn unarmed_attack(&self, id: usize) -> bool {
        self.practice.actions.sheathing.controls.unarmed && self.weapon_stowed(id)
    }

    pub fn weapon_override(&self, player: &Player) -> Option<bool> {
        if player.unarmed_combo() && !self.in_cutscene {
            Some(false)
        } else {
            self.weapon_display(player.actor.id)
        }
    }

    fn keep_rin_stowed(&self, c: &Character) -> bool {
        self.practice.actions.sheathing.controls.stay_unarmed
            && c.definition == 0
            && c.status & 0x80 == 0
            && self.weapon_stowed(c.id)
    }

    pub(crate) fn stow_input(&mut self, player: &Player) {
        let c = &player.actor;
        let buttons = player.input.buttons;
        let options = self.practice.actions.sheathing;
        // The actual stealth pair, including an F1 style override, is
        // selected later in the player task. Defer the draw until then.
        let attack = buttons.pressed & SQUARE != 0 && !self.unarmed_attack(c.id);
        let defer = attack && self.keep_rin_stowed(c);
        let Some(stance) = self.stances.get_mut(c.id) else {
            return;
        };
        if !options.controls.enabled || c.life < 1. || self.in_cutscene || attack && !defer {
            *stance = Stance::default();
            return;
        }
        stance.pending = false;
        if defer || !matches!(c.action, 0..=3 | 8 | 9) {
            stance.guard_window = 0;
            return;
        }
        if options.guard_draw && stance.drawn == Some(false) && buttons.pressed & CIRCLE != 0 {
            stance.drawn = Some(true);
            stance.guard_window = 0;
        } else if buttons.pressed & R3 != 0 {
            stance.pending = true;
            stance.guard_window = 0;
        } else if !options.controls.double_guard || c.action > 3 || buttons.held & !CIRCLE != 0 {
            stance.guard_window = 0;
        } else if buttons.pressed & CIRCLE != 0 {
            if stance.guard_window == 0 {
                stance.guard_window = 10;
            } else {
                stance.toggle(player);
                stance.guard_window = 0;
            }
        } else {
            stance.guard_window = stance.guard_window.saturating_sub(1);
        }
    }

    pub(crate) fn finish_stow(&mut self, player: &Player) {
        let c = &player.actor;
        let unarmed = self.unarmed_attack(c.id);
        let deferred = self.keep_rin_stowed(c);
        // Pl00 single-target motions 156, 162 and 164 never draw a blade.
        let keep =
            c.action == 0x33 && unarmed || deferred && matches!(c.action, 0x4b | 0x53 | 0x55);
        let draw = deferred && !unarmed && player.input.buttons.pressed & SQUARE != 0;
        let Some(stance) = self.stances.get_mut(c.id) else {
            return;
        };
        // A buffered attack can start without a new press on this field.
        if c.life < 1.
            || self.in_cutscene
            || !keep
                && (draw
                    || matches!(
                        c.action,
                        0x32..=0x37 | 0x3d | 0x42 | 0x44 | 0x46 | 0x4a..=0x5a | 0x61 | 0x68
                    ))
        {
            *stance = Stance::default();
        } else if std::mem::take(&mut stance.pending) && player.input.buttons.pressed & R3 != 0 {
            stance.toggle(player);
        }
    }

    pub(crate) fn stowed_stride(&self, id: usize, speed: f32) -> f32 {
        if self.weapon_stowed(id) {
            speed * (f32::from(self.practice.actions.sheathing.controls.speed) * 0.01)
        } else {
            speed
        }
    }

    pub(crate) fn stowed_damage(&mut self, c: &Character, loss: f32) -> f32 {
        if loss <= 0. || !self.weapon_stowed(c.id) {
            return loss;
        }
        let settings = self.practice.actions.sheathing.controls;
        if !settings.stay_sheathed {
            self.stances[c.id] = Stance::default();
        }
        if settings.one_hit {
            c.life
        } else {
            loss * (f32::from(settings.damage) * 0.01)
        }
    }
}

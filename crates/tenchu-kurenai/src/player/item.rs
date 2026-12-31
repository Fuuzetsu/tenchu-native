mod claws;
mod hook;
mod magic;
pub use hook::Grapple;
mod place;
mod pull;
mod scatter;
mod sight;
mod tether;
mod throw;
mod weapons;
use super::{Control, Player, Resources};
use crate::{Stage, math::wrap};
use crate::{
    input::TRIANGLE,
    mission::{HitEvent, Mission},
};
use tenchu_assets::Result;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ItemUse {
    pub code: i16,
    pub(super) bow: bool,
    pub held: Option<usize>,
    pub(super) paralysis_kunai: Option<usize>,
    pub side: u8,
    frames: i16,
    kick: glam::Vec3,
    pub motion: i32,
    pub saved_motion: i32,
    pub saved_step: i16,
    pub grapple: Grapple,
    pub(super) aim: f32,
    pub(super) turn_progress: f32,
    pub(super) turn_speed: f32,
    turn_disabled: bool,
    blend: i16,
}

impl Player {
    pub(super) fn try_item(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        if self.input.buttons.buffered & TRIANGLE == 0 {
            return Ok(false);
        }
        let c = &mut self.actor;
        let state = c.action_flags as u32
            | if c.status & 8 != 0 {
                0x100
            } else if c.status & 0x20 != 0 {
                0x80000
            } else if c.status & 0x10 != 0 {
                0x20000000
            } else {
                0
            };
        let Some(code) = c
            .inventory
            .player_use(&data.items, u64::from(state), |_| -1)?
        else {
            return Ok(false);
        };
        let selected = self.select_item(code);
        // The whistle returns false, allowing a stealth roll later in this action.
        self.play_whistle(m, timer);
        Ok(selected)
    }

    pub(super) fn set_item_code(&mut self, code: i16) {
        self.item.code = code;
        // itemCode reuses jumpType. All item IDs have a nonzero low
        // byte outside the jump profiles, including the pre-roll item.
        self.move_mode = code as u8;
    }

    pub(super) fn select_item(&mut self, code: i16) -> bool {
        let c = &mut self.actor;
        match code {
            0x2710..=0x2716
            | 0x2718..=0x271a
            | 0x271c
            | 0x271f..=0x2724
            | 0x272f..=0x2731
            | 0x2736..=0x2738
            | 0x273a
            | 0x2742
            | 0x2744..=0x2746
            | 0x2748
            | 0x2749
            | 0x274b
            | 0x274d
            | 0x274f
            | 0x2750
            | 0x2761..=0x2763
            | 0x2765..=0x2767
            | 0x276b => (),
            0x2739 => {
                self.whistle_requested = true;
                return false;
            }
            0x2760 => {
                c.status |= 0x100;
                return false;
            }
            _ => return false,
        }
        self.item.blend = if c.action_flags & 0xa == 2 {
            c.action_flags &= !2;
            10
        } else {
            0
        };
        if c.action_flags & 0x40000 != 0 {
            self.item.side = 3;
        } else if c.action_flags & 0xa0000008 == 0 {
            self.item.side = 0;
        }
        self.set_item_code(code);
        self.actor.think(6);
        self.actor.change_action(0x61);
        true
    }

    pub(super) fn kill_held(&mut self, m: &mut Mission) {
        if let Some(id) = self.item.held.take()
            && let Ok(Some(item)) = m.items.action_item(self.actor.id, Some(id))
        {
            item.body.flags |= 8;
        }
    }

    // The run/swim alignment and paired-combo flag share +0x15f2 with
    // itemTurnSide. Either facing write replaces even a disabled turn (-1).
    pub(super) fn set_facing_aligned(&mut self, aligned: bool) {
        self.aligned = aligned;
        self.item.turn_disabled = false;
    }

    fn aim_turn(&mut self, angle: f32) {
        self.actor.time = 0;
        let item = &mut self.item;
        item.aim = wrap(angle - self.actor.rotation.y);
        item.turn_progress = 0.;
        let right = item.aim >= 0.;
        item.turn_speed = if right { 0.34906584 } else { -0.34906584 };
        self.set_facing_aligned(right);
    }

    fn item_turn(&mut self) {
        let item = &mut self.item;
        // itemTurnComplete is actionTime, reset by ChangeProcess. The
        // ordinary bow can shoot without replacing the previous turn.
        if item.turn_disabled || self.actor.time != 0 {
            return;
        }
        item.turn_progress += item.turn_speed;
        if (!self.aligned && item.turn_progress <= item.aim)
            || (self.aligned && item.turn_progress >= item.aim)
        {
            self.actor.time = 1;
            item.turn_speed += item.aim - item.turn_progress;
        }
        let step = item.turn_speed;
        self.turn(step);
        self.item.turn_speed *= 0.8;
    }

    pub(super) fn use_item(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            if self.actor.control_type == 0 && !matches!(self.item.code, 0x2710 | 0x273a | 0x274e) {
                m.score.no_items = false;
            }
            self.actor.action_flags2 |= 8;
        }
        match self.item.code {
            0x2761..=0x2763 | 0x2766 | 0x2767 => self.switch_weapon(data, m),
            0x273a => self.iron_spikes(data, m),
            0x2748 => self.rope_snare(data, stage, control.view, m),
            0x2749 => self.bamboo_gun(data, control.view, m),
            0x274e => self.claws(data, m),
            0x2714 => self.caltrops(data, m),
            0x2730 | 0x2731 | 0x2738 => self.magic(data, m, timer),
            0x2742 => self.spread_throw(data, control, m),
            0x2713 | 0x2716 | 0x271a | 0x272f | 0x276b | 0x2746 | 0x274d | 0x2765 => {
                self.sight_item(data, control, m)
            }
            0x2715 | 0x2719 | 0x271c | 0x2720 | 0x2721 | 0x2723 | 0x2737 | 0x274b => {
                self.throw_item(data, control, m)
            }
            0x2718 | 0x271f | 0x2722 | 0x2736 | 0x2745 => self.place_item(data, m),
            0x2710 => self.hook_action(data, stage, control.view, m),
            0x2711 | 0x2712 | 0x2724 | 0x2744 | 0x274f | 0x2750 => self.recovery_item(data, m),
            code => Err(format!("Unimplemented Kurenai item {code:#x}")),
        }
    }

    fn consume(&mut self, data: &Resources, m: &mut Mission, id: usize) -> Result<()> {
        let code = self.item.code;
        let solid = matches!(code, 0x274f | 0x2750);
        if let Some(item) = m.items.action_item(self.actor.id, Some(id))? {
            item.body.flags |= if solid { 8 } else { 0x10000 };
        }
        if solid {
            self.item.held = None;
        }
        let c = &mut self.actor;
        match code {
            0x2724 => {
                m.status_effect(c, 0x61);
                m.end_poison(c);
            }
            0x2712 | 0x2744 => {
                let (power, other, effect) = if code == 0x2712 {
                    (4, 2, 0x5a)
                } else {
                    (2, 4, 0x5c)
                };
                if c.status & power == 0 {
                    m.status_effect(c, if c.status & other != 0 { 0x5e } else { effect });
                    c.status |= power;
                }
                c.power_time = 900;
                if code == 0x2744 {
                    c.previous_life = c.life;
                    c.life = 1.0;
                }
            }
            _ => {
                m.status_effect(c, 0x59);
                let amount = match code {
                    0x274f => 30.0,
                    0x2750 => 50.0,
                    _ => data.character(c).life,
                };
                c.previous_life = c.life;
                c.life = (c.life + amount).min(c.maximum_life);
                c.wound.heal(true);
            }
        }
        if !matches!(code, 0x2724 | 0x2712) {
            if c.control_type == 0 {
                m.player_life.current = c.life;
                m.player_life.previous = c.previous_life;
            } else {
                m.hit_events.push(HitEvent::enemy_life(c));
            }
        }
        m.hit_events.push(c.sound_event(0x3b));
        Ok(())
    }

    fn recovery_item(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.action_flags = 0x8000000;
            self.change_motion(data, 0x75, self.item.blend)?;
            self.item.held = Some(m.items.held(&self.actor, &data.items, self.item.code, 7)?);
            self.actor.step = 1;
            return Ok(());
        }
        // Later events in this mask can fire on the same tick as earlier ones.
        let event = self.motion_event;
        if self.actor.step == 1 && event & 2 != 0 {
            if let Some(item) = m.items.action_item(self.actor.id, self.item.held)? {
                item.body.flags &= !0x8000;
            }
            self.actor.step = 2;
        }
        if self.actor.step <= 2 && event & 8 != 0 {
            m.hit_events.push(self.actor.sound_event(0x3c));
            self.actor.step = 3;
        }
        if self.actor.step <= 3 && event & 1 != 0 {
            if let Some(id) = self.item.held {
                self.consume(data, m, id)?;
            }
            self.actor.action_flags &= !0x8000000;
            self.actor.step = 4;
        }
        if self.actor.step <= 4 && event & 4 != 0 {
            if let Some(id) = self.item.held.take() {
                if let Some(item) = m.items.action_item(self.actor.id, Some(id))? {
                    item.release(&self.model);
                }
                m.hit_events.push(self.actor.sound_event(0x31));
            }
            self.actor.step = 5;
        }
        if self.motion_end() {
            self.return_neutral(data, 0x17)?;
        }
        Ok(())
    }
}

mod boss;
mod bs04;
use super::{Control, Player, Resources};
use crate::mission::Mission;
use crate::{
    input::{CROSS, SQUARE},
    math::wrap,
    player::jump::FallEnd,
};
use std::f32::consts::PI;
use tenchu_assets::{
    Result,
    kurenai::player::{ComboMotion, Hero},
};

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
enum Cancel {
    #[default]
    None,
    Chain(usize),
    Directional(usize, i32),
    Step,
    Action(usize),
}

// Normal and Lance use the former boolean's postcard tags. Latch the
// selection for the whole chain, even across a mid-combo F1 change.
#[derive(Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Style {
    #[default]
    Normal,
    Lance,
    Fists,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Combo {
    current: usize,
    step: u8,
    cancel: Cancel,
    style: Style,
    second: bool,
    pub(super) variant: usize,
}

impl Player {
    pub fn unarmed_combo(&self) -> bool {
        self.actor.action == 0x33 && self.actor.step != 0 && self.attack.combo.style == Style::Fists
    }

    fn attack_branch(&self, control: Control) -> bool {
        if self.input.level <= 1 {
            return false;
        }
        let relative = wrap((self.actor.rotation.y - control.view.yaw) - PI);
        wrap((PI - self.previous_stick) - relative).abs() > 0.75 * PI
    }

    fn combo_branch(&mut self, hero: Hero, control: Control, end: f32) {
        let key = self.input.buttons.buffered & SQUARE != 0;
        let i = self.attack.combo.current;
        let branch = self.attack_branch(control);
        let unlocked = self.actor.abilities & 1 != 0;
        let cancel = if self.attack.combo.style == Style::Fists {
            if i >= 2 {
                return;
            }
            if self.input.level > 0 && self.input.buttons.held & CROSS != 0 {
                Cancel::Step
            } else if key {
                Cancel::Chain(i + 1)
            } else {
                return;
            }
        } else if self.attack.combo.style == Style::Lance {
            if i != 0 || !key {
                return;
            }
            Cancel::Chain(1)
        } else if hero == Hero::Ayame && matches!(i, 4 | 6) {
            return;
        } else if hero == Hero::Ayame && i == 5 {
            if !key || self.model.frame <= end * 0.3 {
                return;
            }
            Cancel::Action(0x34)
        } else if self.matched_commands & 3 != 0 {
            Cancel::Action(0x35)
        } else if (i <= 1 || (i == 2 && hero == Hero::Ayame))
            && self.input.level > 0
            && self.input.buttons.held & CROSS != 0
        {
            Cancel::Step
        } else if key {
            match (hero, i) {
                (_, 0) => Cancel::Chain(1),
                (Hero::Rin, 1) if branch => {
                    self.attack.hit_step = 0;
                    Cancel::Chain(4)
                }
                (Hero::Ayame, 1) if branch => Cancel::Chain(5),
                (_, 1) => Cancel::Chain(2),
                (Hero::Rin, 2) if branch => Cancel::Chain(3),
                (Hero::Ayame, 2) => Cancel::Chain(if branch { 6 } else { 3 }),
                (Hero::Rin, 4) if unlocked => Cancel::Action(0x3d),
                (Hero::Ayame, 3) if unlocked && branch => Cancel::Chain(4),
                _ => return,
            }
        } else {
            return;
        };
        if let Cancel::Chain(index) = cancel {
            self.attack.combo.variant = index;
            self.actor.flags |= 0x20000;
        }
        self.attack.combo.cancel = cancel;
    }

    fn enemy_branch(&mut self, end: f32) {
        if matches!(self.actor.definition, 2 | 5) {
            self.boss_branch();
            return;
        }
        let c = &self.actor;
        let combo = &mut self.attack.combo;
        let i = combo.current;
        let pressed = self.input.buttons.pressed & SQUARE != 0;
        let back = self.input.buttons.held & 0x4000 != 0;
        let next = match (c.definition, c.action, i) {
            (30 | 56, 0x35, 0) => 1,
            (30 | 56, 0x35, _) => return,
            _ if !pressed => return,
            (_, _, 0) => 1,
            (17 | 18 | 21 | 36, _, _) | (35, 0x34, _) => return,
            (24 | 27 | 30 | 56, _, 1) if back => 3,
            (27, _, 3) if self.model.frame > 0.3 * end => {
                combo.cancel = Cancel::Action(0x34);
                return;
            }
            (35, _, 1) if !back => {
                combo.cancel = Cancel::Action(0x37);
                return;
            }
            (_, _, 1) => 2,
            (10 | 31 | 35 | 57, _, 2) => 3,
            _ => return,
        };
        combo.variant = if c.definition == 10 && next == 3 {
            2
        } else {
            next
        };
        combo.cancel = Cancel::Chain(next);
        self.actor.flags |= 0x20000;
    }

    fn combo_motion(&self, data: &Resources) -> ComboMotion {
        if self.attack.combo.style == Style::Fists {
            return data.fists[self.attack.combo.current].0;
        }
        let table = if self.actor.selector.is_some() {
            &data.character(&self.actor).enemy_chains[usize::from(self.attack.combo.second)]
        } else if self.attack.combo.style == Style::Lance {
            &data.definition.lance
        } else {
            &data.definition.combo
        };
        table[self.attack.combo.current]
    }

    fn select_combo(&mut self, data: &Resources, motion: i32, blend: i16) -> Result<()> {
        if self.attack.combo.style != Style::Fists {
            return self.change_motion(data, motion, blend);
        }
        let entry = data.fists[self.attack.combo.current].1;
        self.select_entry(
            data,
            motion,
            blend,
            self.actor.action_flags & 0x44 == 4,
            entry,
        )?;
        // Use the source clip's sole even if equipped with a lance.
        self.actor.action_flags2 |= 0x20000000;
        Ok(())
    }

    fn combo_start(&mut self, data: &Resources, control: Control, m: &Mission) -> Result<()> {
        let style = if self.actor.selector.is_some() {
            Style::Normal
        } else if self.actor.action == 0x33 && m.unarmed_attack(self.actor.id) {
            Style::Fists
        } else if matches!(self.weapons.primary.kind, 19 | 25) {
            Style::Lance
        } else {
            Style::Normal
        };
        let current = if matches!(self.actor.definition, 0 | 1 | 8 | 11 | 13 | 14)
            && style == Style::Normal
            && self.attack_branch(control)
        {
            if matches!(self.actor.definition, 0 | 8) {
                5
            } else {
                7
            }
        } else {
            0
        };
        self.attack.combo = Combo {
            current,
            variant: current,
            style,
            second: self.actor.action == 0x34
                || self.actor.definition == 6 && self.actor.guard.mode != 5,
            ..Default::default()
        };
        self.attack.hits = [None; 3];
        self.actor.think(4);
        let motion = self.combo_motion(data);
        self.select_combo(data, motion.id, 0)?;
        self.actor.action_flags = 0x10;
        self.actor.action_flags2 |= 8;
        self.model.hold(true);
        self.camera_action = 0;
        self.actor.flags |= 0x30000;
        self.attack.angle = 0.0;
        self.item.turn_progress = 0.0;
        self.attack.hit_phase = 0;
        self.actor.step = 1;
        Ok(())
    }

    fn combo_window(
        &mut self,
        data: &Resources,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let end = f32::from(data.resolve(self.selected_motion)?.end);
        if self.actor.definition == 6 {
            self.bs04_branch(m, timer);
        } else if matches!(self.actor.definition, 0 | 8) {
            self.combo_branch(Hero::Rin, control, end);
        } else if matches!(self.actor.definition, 1 | 11 | 13 | 14) {
            self.combo_branch(Hero::Ayame, control, end);
        } else {
            self.enemy_branch(end);
        }
        if self.actor.action_flags & 4 == 0 && self.model.index >= self.combo_motion(data).cancel {
            self.actor.flags &= !0x20000;
            match self.attack.combo.cancel {
                Cancel::Chain(index) | Cancel::Directional(index, _) => {
                    self.attack.combo.current = index;
                    let next = self.combo_motion(data);
                    let motion = if let Cancel::Directional(_, motion) = self.attack.combo.cancel {
                        motion
                    } else {
                        next.id
                    };
                    self.select_combo(data, motion, next.blend)?;
                    self.actor.strike.slots = [None; 2];
                    self.weapons.flags &= !6;
                    self.attack.combo.step = 0;
                }
                Cancel::Step => {
                    self.end_fixed_fall();
                    self.actor.change_action(0xb);
                    return Ok(true);
                }
                Cancel::None => (),
                Cancel::Action(action) => {
                    if data.character(&self.actor).actions[action] {
                        self.actor.change_action(action as i32);
                    }
                    return Ok(true);
                }
            }
        }
        if self.model.index >= self.combo_motion(data).end {
            self.attack.combo.step = 3;
        }
        Ok(false)
    }

    pub(in crate::player) fn combo(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.combo_start(data, control, m)?;
            self.attack_search(&m.combat);
            self.start_fixed_fall(10.0, 0.2);
        } else {
            if self.attack.combo.step == 0 {
                self.attack.combo.cancel = Cancel::None;
                self.attack.combo.step = 1;
            }
            if self.attack.combo.step == 1 {
                self.actor.flags |= 0x20000;
                if self.model.index >= 6 {
                    self.attack.combo.step = 2;
                }
            }
            if self.attack.combo.step >= 2 {
                if self.attack.combo.step == 2 && self.combo_window(data, control, m, timer)? {
                    return Ok(());
                }
                match self.fixed_fall() {
                    FallEnd::Ground => {
                        self.end_fixed_fall();
                        self.actor.action_flags &= !0x10;
                        self.model.hold(false);
                        return self.return_neutral(data, 4);
                    }
                    FallEnd::Air => {
                        self.actor.change_action(0x19);
                        return Ok(());
                    }
                    FallEnd::Playing => (),
                }
            }
        }
        let combo = &self.attack.combo;
        let forward = match data.definition.hero {
            Hero::Rin => combo.current <= 2,
            Hero::Ayame => combo.current <= 3,
        };
        if m.practice.attack_assist && self.actor.control_type == 0 && forward {
            self.assist_swing(stage, &m.combat, combo.step == 0);
        } else {
            self.retarget(&m.combat);
            self.aim_attack();
        }
        match self.attack.hit_phase {
            0 if self.actor.strike.active() => self.attack.hit_phase = 1,
            1 if !self.actor.strike.active() => self.attack.hit_phase = 3,
            _ => (),
        }
        if self.attack.hit_phase < 3 {
            self.offset_prohibition = self.offset_prohibition.max(2);
        }
        Ok(())
    }
}

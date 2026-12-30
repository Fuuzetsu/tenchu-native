//! Ground attacks, attack targeting and character-specific combo branches.
use super::{Control, Player, Resources, jump::FallEnd};
use crate::{
    combat::Combat,
    input::{SQUARE, TRIANGLE},
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{Result, kurenai::player::Hero};

mod combo;
mod decision;
mod special;
mod target;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Attack {
    combo: combo::Combo,
    pub target: Option<usize>,
    pub angle: f32,
    pub(in crate::player) hit_step: i8,
    pub(in crate::player) hit_flags: i16,
    hit_target: Option<usize>,
    pub(in crate::player) cancel_step: i8,
    cancel_target: Option<usize>,
    hit_phase: usize,
    hits: [Option<usize>; 3],
    arcana_wait: f32,
    pub item_aim: Option<f32>,
    pub(in crate::player) bs02_far: bool,
    pub(in crate::player) step_attack: i32,
}

impl Player {
    pub(super) fn melee(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &self.actor;
        let lance = matches!(self.weapons.primary.kind, 19 | 25);
        if c.action == 0x33 || (c.action == 0x36 && lance) {
            return self.combo(data, stage, control, m, timer);
        }
        let combat = &m.combat;
        let action = c.action;
        if c.step == 0 {
            let (motion, blend) = match action {
                0x34 => (94, 0),
                0x35 => {
                    self.attack.hits = [None; 3];
                    self.attack.hit_phase = 0;
                    self.attack.item_aim = None;
                    (93, 0)
                }
                0x36 => {
                    self.actor.action_flags = 2;
                    if control.port == 0 {
                        self.attack_search(combat);
                    }
                    (105, 0)
                }
                0x37 => {
                    let crouching = c.action_flags & 2 != 0;
                    self.actor.action_flags &= !2;
                    (92, if crouching { 9 } else { 0 })
                }
                _ => unreachable!(),
            };
            return self.start_attack(data, motion, blend);
        }

        let grounded = c.action_flags & 4 == 0;
        match action {
            0x34 if grounded && !lance && self.matched_commands & 3 != 0 => {
                let start = if data.definition.hero == Hero::Rin {
                    30
                } else {
                    27
                };
                if (start..start + 13).contains(&self.model.index) {
                    self.actor.change_action(0x35);
                    return Ok(());
                }
            }
            0x35 if grounded && self.actor.abilities & 0x200 != 0 => {
                if self.turn_attack(combat) {
                    return Ok(());
                }
            }
            0x36 => {
                if self.hit_cancel(combat)
                    && self.motion_event < 0
                    && grounded
                    && self.input.buttons.pressed & SQUARE != 0
                {
                    self.actor.change_action(0x33);
                    return Ok(());
                }
                self.aim_attack();
            }
            _ => (),
        }
        let transition = match action {
            0x35 => 9,
            0x36 => 11,
            _ => 10,
        };
        self.finish_attack(data, transition)
    }

    pub(in crate::player) fn fixed_attack(
        &mut self,
        data: &Resources,
        motion: i32,
        blend: i16,
        transition: usize,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.start_attack(data, motion, blend)
        } else {
            self.finish_attack(data, transition)
        }
    }

    fn start_attack(&mut self, data: &Resources, motion: i32, blend: i16) -> Result<()> {
        // Player_Attack_ParamSet writes attackMotion over the prior step's jumpType.
        self.move_mode = motion as u8;
        self.actor.think(9);
        self.actor.flags |= 0x30000;
        self.actor.action_flags |= 0x10;
        self.actor.action_flags2 |= 8;
        self.change_motion(data, motion, blend)?;
        self.start_fixed_fall(10.0, 0.2);
        self.attack.cancel_step = 0;
        self.actor.step = 1;
        Ok(())
    }

    fn finish_attack(&mut self, data: &Resources, transition: usize) -> Result<()> {
        match self.fixed_fall() {
            FallEnd::Ground => {
                self.end_fixed_fall();
                self.actor.action_flags &= !0x10;
                if self.actor.action_flags & 2 != 0 && self.actor.control_type == 0 {
                    self.actor.change_action(8);
                    self.change_motion(data, 106, 0)?;
                } else {
                    self.return_neutral(data, transition)?;
                }
            }
            FallEnd::Air => self.actor.change_action(0x19),
            FallEnd::Playing => (),
        }
        Ok(())
    }

    fn turn_attack(&mut self, combat: &Combat) -> bool {
        let attack = &mut self.attack;
        if self.model.index < 33 {
            if self.input.buttons.buffered & TRIANGLE != 0 {
                attack.cancel_step = 1;
            }
            if let Some(hit) = combat
                .target(self.actor.strike.hit_object)
                .filter(|t| t.human())
            {
                if hit.definition == 49 {
                    return true;
                }
                if attack.hit_phase < 3 {
                    // Each unequal slot appends a hit. One target can fill all three.
                    for index in 0..3 {
                        if attack.hits[index] != Some(hit.id) {
                            attack.hits[attack.hit_phase] = Some(hit.id);
                            attack.hit_phase += 1;
                        }
                    }
                }
            }
        } else if attack.cancel_step != 0 {
            for slot in attack.hits.iter_mut().rev() {
                if let Some(target) = combat.target(*slot).filter(|t| t.action_flags & 0x800 != 0) {
                    let v = target.stage_position - self.actor.stage_position;
                    if crate::math::between(v.x, v.z, self.actor.rotation.y).abs() <= FRAC_PI_2 {
                        attack.item_aim = Some(crate::math::between(v.x, v.z, 0.0));
                        return self.select_item(0x273a);
                    } else {
                        *slot = None;
                    }
                }
            }
        }
        false
    }
}

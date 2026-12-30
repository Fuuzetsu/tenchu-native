use super::{Enemy, Roster, chase::horizontal, navigation::forward};
use crate::{
    math::{normalized, wrap},
    mission::Mission,
    player::Actor,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3};
use tenchu_assets::Result;

fn projected_aim(eye: Vec3, target: Vec3, body: Vec3) -> Vec3 {
    normalized(target - eye) * (body - eye).length() + eye
}

impl crate::character::Character {
    pub(crate) fn bowgun_turn(&self, source: Vec3, facing: f32) -> Option<f32> {
        let d = self.stage_position - source;
        let projected = source + horizontal(d).sqrt() * forward(facing);
        if horizontal(self.stage_position - projected) >= 22500. {
            return None;
        }
        let relative = wrap(wrap(crate::math::atan2(d.x, d.z)) - facing);
        let yaw = wrap(facing + if relative < 0. { -FRAC_PI_2 } else { FRAC_PI_2 });
        Some(wrap(yaw - self.rotation.y))
    }
}

impl Enemy {
    pub(super) fn evade_aim(
        &mut self,
        roster: &Roster,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &mut self.unit.actor;
        let Some(target) = roster.actor(c.target, player) else {
            return Ok(false);
        };
        if c.behavior_step == 31 || target.actor.action_flags & 0x20000 == 0 {
            return Ok(false);
        }
        let body = self.unit.model.bone_position(1);
        let delta = body - projected_aim(m.items.eye, m.items.camera_target, body);
        if c.target_distance <= 200.
            || c.target_distance >= 1200.
            || delta.length_squared() >= 10000.
        {
            return Ok(false);
        }
        let side = normalized(delta).dot(-forward(FRAC_PI_2 + c.rotation.y));
        let buttons = if side < 0. { 0x2002 } else { 0x8002 };
        let chance = [10, 30, 100]
            .get(m.difficulty as usize)
            .ok_or("Invalid Kurenai evasion level")?;
        let quick = m.practice.quick_shuriken_dodge
            && target.actor.id == player.actor.id
            && target.item.code == 10003
            && !m.in_cutscene
            && m.game.cutscene_status & 4 == 0;
        if matches!(c.definition,3..=8|10|11|13|14|22..=27)
            && (m.random.integer(100, timer()) <= *chance || quick)
        {
            self.state.buttons = buttons | 0x40;
        } else {
            self.state.buttons = buttons;
            self.state.movement_buttons = buttons;
            c.behavior_step = 31;
            self.state.behavior_time = 50;
            c.item_evasion_cooldown = m.random.integer(20, timer()) + 100;
        }
        Ok(true)
    }

    pub(super) fn communication(
        &mut self,
        roster: &Roster,
        data: &super::Resources,
        player: &Actor,
        other: Option<&super::OtherHero<'_>>,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        self.state.buttons = 0;
        let c = &self.unit.actor;
        // Only the straight shots need the sender's transform. The
        // overhead warning can arrive after the archer has retired.
        let sender = m.master.communication_sender;
        if sender.is_none() || sender == Some(c.id) {
            return false;
        }
        let scene = c.guard.mode == 1 && m.game.cutscene_status & 4 != 0;
        match m.master.communication {
            1 | 2 | 4 | 5 if c.definition == 6 => {
                let Some(sender) = roster.actor(sender, player) else {
                    return false;
                };
                let sender = &sender.actor;
                let Some(turn) = c.bowgun_turn(sender.stage_position, sender.rotation.y) else {
                    return false;
                };
                self.state.buttons = if (0.0..2. * FRAC_PI_3).contains(&turn) {
                    0x8088
                } else if (-2. * FRAC_PI_3..0.).contains(&turn) {
                    0x4088
                } else {
                    0x1088
                };
                self.unit.actor.communication_move = 0;
            }
            3 | 6
                if c.definition == 6
                    && horizontal(
                        c.stage_position
                            - m.bowgun_warning_position()
                                .unwrap_or(player.actor.stage_position),
                    ) < 62500. =>
            {
                self.state.buttons = 0x1088;
                self.unit.actor.communication_move = 1;
            }
            11 if c.definition == 6 || scene => (),
            12 | 13 if c.definition == 7 => {
                let roll = m.random.integer(100, timer());
                let (start, end) = if c.target_distance < 500. {
                    (80, 90)
                } else if c.target_distance < 1000. {
                    (40, 70)
                } else {
                    (15, 30)
                };
                self.state.buttons = if roll > start && roll <= end {
                    0x84
                } else {
                    0x4080
                };
            }
            14 if c.definition == 7 => self.state.buttons = 0x8080,
            15 if scene => {
                let Some(target) = roster.actor(c.target, player) else {
                    return false;
                };
                // The source has one player. In co-op the projectile can
                // come from the hero BS00 isn't pursuing. Check the throw
                // against that hero's view without changing his AI target.
                let (shooter, eye, aim, distance) = if let Some(other) =
                    other.filter(|o| Some(o.player.actor.id) == sender)
                {
                    if m.combat.players[1].is_none() {
                        return false;
                    }
                    let Some(sight) = self.sight(data, m, other.player, super::SightStance::Player)
                    else {
                        return false;
                    };
                    (
                        &*other.player,
                        other.eye,
                        other.camera_target,
                        sight.distance,
                    )
                } else {
                    (
                        target,
                        m.items.eye,
                        m.items.camera_target,
                        c.target_distance,
                    )
                };
                let body = self.unit.model.bone_position(1);
                let p = if shooter.actor.action_flags & 0x20000 != 0 {
                    projected_aim(eye, aim, body)
                } else {
                    let origin = shooter.model.bone_position(1);
                    origin + forward(shooter.actor.rotation.y) * (body - origin).length()
                };
                if distance <= 50. || distance >= 1200. || (body - p).length_squared() >= 10000. {
                    return false;
                }
                self.state.buttons = 0x2088;
            }
            _ => return false,
        }
        true
    }
}

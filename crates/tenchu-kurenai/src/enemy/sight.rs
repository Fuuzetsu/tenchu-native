use super::{Enemy, Roster};
use crate::{
    Stage,
    character::Character,
    collision::enemy_eyes,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

fn overlaps(angle: f32, radius: f32, limit: f32) -> bool {
    let lower = angle - radius;
    let upper = angle + radius;
    lower.abs() < limit || upper.abs() < limit || (lower < limit && limit < upper)
}

fn posture(range: f32, action: u64, behavior: u16) -> f32 {
    let mut range = if action & 0x40180 != 0 || (action & 0x80000000000 != 0 && behavior < 8) {
        0.0
    } else if action & 0x100000000000 != 0 {
        range * 0.33333334
    } else if action & 10 != 0 {
        range * 0.6666667
    } else if action & 0x40 != 0 {
        if action & 0x10000000000000 != 0 {
            0.0
        } else {
            range * 0.8
        }
    } else {
        range
    };
    if action & 4 != 0 {
        range *= 0.8;
    }
    range
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SightStance {
    Player,
    Stand,
    Sneak,
}

pub struct Sight {
    pub eye: Vec3,
    pub facing: f32,
    pub horizontal: f32,
    pub vertical: f32,
    pub range: f32,
    pub distance: f32,
    pub hidden: bool,
    pub target: Option<Vec3>,
}

impl Sight {
    pub fn sees(&self, stage: &Stage) -> bool {
        self.target
            .is_some_and(|target| enemy_eyes(stage, self.eye, target - self.eye, !0x10, 0x4010))
    }
}

impl Enemy {
    pub fn check_tailing(&mut self, m: &mut Mission, player: &Character) {
        let c = &mut self.unit.actor;
        if c.guard.mode != 45 || m.game.judgment != 1 {
            return;
        }
        if m.enemy_control & 0x40 == 0 {
            if (c.stage_position - player.stage_position).length_squared() < 1440000. {
                c.status_time = 0;
            } else if c.status_time > 300 {
                m.game.special_end = true;
            } else {
                c.status_time += 1;
            }
        }
        if c.life < c.maximum_life {
            if c.poison_flags & 3 != 0 {
                m.end_poison(c);
            }
            m.game.special_end = true;
        }
    }

    pub fn sees_player(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &Mission,
        player: &Actor,
    ) -> bool {
        let Some(sight) = self.sight(data, m, player, SightStance::Player) else {
            return false;
        };
        let c = &mut self.unit.actor;
        c.target_distance = sight.distance;
        c.flags &= !0x8000000;
        if sight.hidden {
            c.flags |= 0x8000000;
        }
        sight.sees(stage)
    }

    /// Stand and Sneak override just the target action bits for inspection.
    pub fn sight(
        &self,
        data: &Resources,
        m: &Mission,
        player: &Actor,
        stance: SightStance,
    ) -> Option<Sight> {
        let c = &self.unit.actor;
        if m.game.fade.opaque() || c.action_flags & 0x2000000000000 != 0 {
            return None;
        }
        let def = data.character(c);
        let t = &player.actor;
        let alert = m.master.precaution;
        // The previous sighting belongs to _TargetSelect's actor. During
        // battle, _TargetViewCheck skips the angle tests for either hero.
        let locked = alert == 17 || (c.flags & 0x80000000 != 0 && c.target == Some(t.id));
        let eye = c.stage_position + Vec3::Y * (0.9 * c.height);
        let target_height = ((if alert < 8 { 0.3 } else { 0.5 }) * t.height).abs();
        let d = t.stage_position - Vec3::Y * target_height - c.stage_position;
        let distance = d.length();
        let action = match stance {
            SightStance::Player => t.action_flags,
            SightStance::Stand => 0,
            SightStance::Sneak => 2,
        };
        let mut range = def.sight_range;
        let (mut scale, vertical, mut horizontal) = if alert == 17 || c.behavior_state >= 14 {
            if action & 0x100000000000 != 0 {
                range *= 0.33333334;
                (1.0, 1.0, 1.0)
            } else {
                (1.1, 2.0, 1.2)
            }
        } else {
            range = posture(range, action, c.behavior_state);
            (1.0, 1.0, 1.0)
        };
        if m.difficulty == 0 {
            scale *= 0.8;
        }
        if (c.flags | t.flags) & 0x200 != 0 {
            range *= 0.3;
            scale *= 0.3;
            horizontal *= 0.3;
        }
        let hidden = t.alive_check() != 1
            || !c.companion() && m.ignore_player()
            || (m.game.cutscene_status & 4 == 0
                && match t.invisibility() {
                    0 => false,
                    1 => def.category != 5100,
                    _ => true,
                });
        if m.practice.sight_percent != 100 && !c.companion() {
            range *= f32::from(m.practice.sight_percent) / 100.;
        }
        if !c.companion() && m.weapon_stowed(t.id) {
            range *= f32::from(m.practice.actions.sheathing.controls.visibility) * 0.01;
        }
        let mut sight = Sight {
            eye,
            facing: PI + self.unit.model.rotation.y,
            horizontal: if locked || c.behavior_state >= 14 {
                PI
            } else {
                def.horizontal_sight * horizontal
            },
            vertical: if locked {
                FRAC_PI_2
            } else {
                def.vertical_sight * vertical
            },
            range: range * scale,
            distance,
            hidden,
            target: None,
        };
        if hidden || distance >= sight.range {
            return Some(sight);
        }
        if !locked {
            let yaw = wrap(crate::math::atan2(d.x, d.z) - sight.facing);
            let radius = wrap(crate::math::atan2(t.radius, distance));
            if c.behavior_state < 14 && !overlaps(yaw, radius, sight.horizontal) {
                return Some(sight);
            }
            let pitch = wrap(crate::math::atan2(d.y, (d.x * d.x + d.z * d.z).sqrt()));
            if !overlaps(
                pitch,
                wrap(crate::math::atan2(target_height, distance)),
                sight.vertical,
            ) {
                return Some(sight);
            }
        }
        let target = if t.action_flags & 0x20000000 != 0 {
            t.position - Vec3::Y * 50.0
        } else {
            let bone = if t.action_flags & 0x40 == 0 {
                9
            } else if alert == 1 {
                1
            } else if c.behavior_state >= 14 {
                if c.stage_position.y < t.stage_position.y - 150.0 {
                    11
                } else {
                    1
                }
            } else {
                9
            };
            player.model.bone_position(bone)
        };
        sight.target = Some(target);
        Some(sight)
    }

    pub fn nearest(&mut self, roster: &Roster, stage: &Stage, player: &Actor, range: f32) -> usize {
        let c = &mut self.unit.actor;
        let mut selected = None;
        c.target_distance = 3.40282e38;
        for i in 0..roster.slot_count() {
            let Some(other) = roster.get(i) else {
                continue;
            };
            let t = &other.unit.actor;
            if t.id == c.id || t.life < 1.0 || t.flags & 0x4000 != 0 || t.category == 100 {
                continue;
            }
            let distance = (c.stage_position - t.stage_position).length();
            if distance >= c.target_distance {
                continue;
            }
            // The source compares a linear distance against the squared range.
            if !matches!(t.behavior_state, 17 | 7)
                && (distance > range * range
                    || !enemy_eyes(
                        stage,
                        c.stage_position,
                        other.unit.model.bone_position(9) - c.stage_position,
                        !0x10,
                        0x4010,
                    ))
            {
                continue;
            }
            selected = Some(t.id);
            c.target_distance = distance;
        }
        selected.unwrap_or_else(|| {
            c.target_distance = self.state.player_distance;
            player.actor.id
        })
    }

    pub fn select_target(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        player: &Actor,
    ) {
        let c = &mut self.unit.actor;
        if c.companion() && c.flags & 0x80000000 != 0 && roster.actor(c.target, player).is_none() {
            // The target retired between Semimaru's 16-field scans.
            // Keep the no-enemy branch until the next scheduled search.
            c.target = Some(player.actor.id);
            c.target_distance = self.state.player_distance;
            c.flags &= !0x80000000;
        }
        if !c.companion()
            && (c.action_flags & 0x4000000c020 != 0 || (m.ignore_player() && !c.chase_exempt))
        {
            c.flags &= !0x80000000;
            m.guard_view(c, None);
            return;
        }
        if (!c.companion() && m.enemy_control & 1 != 0)
            || m.total_count.wrapping_add(self.state.placement as u32) & 15 != 0
        {
            return;
        }
        let visible = if c.chase_exempt {
            let id = self.nearest(roster, stage, player, 800.);
            self.unit.actor.target = Some(id);
            id != player.actor.id
        } else {
            c.target = Some(player.actor.id);
            self.sees_player(data, stage, m, player)
        };
        m.guard_view(&self.unit.actor, visible.then_some(player.actor.id));
        if visible {
            self.unit.actor.flags |= 0x80000000;
        } else {
            self.unit.actor.flags &= !0x80000000;
        }
    }

    pub(crate) fn look_at_target(&mut self, roster: &Roster, m: &Mission, player: &Actor) {
        let c = &self.unit.actor;
        if c.behavior_state == 0 || c.flags & 0x400 == 0 {
            return;
        }
        let mut yaw = 0.0;
        let mut pitch = 0.0;
        if c.behavior_state == 17
            && (c.flags & 0x80000000 != 0 || !matches!(m.master.stop, 0 | 3))
            && c.action_flags & 0x7e00 == 0
            && let Some(t) = roster.actor(c.target, player)
        {
            let d = c.position - t.actor.position;
            let angle = wrap(wrap(crate::math::atan2(d.x, d.z)) - c.rotation.y);
            if angle.abs() < FRAC_PI_2 {
                yaw = angle.clamp(-0.87266463, 0.87266463);
                pitch = crate::math::atan2(d.y, (d.x * d.x + d.z * d.z).sqrt())
                    .clamp(-std::f32::consts::FRAC_PI_6, 0.43633232);
            }
        }
        let bone = &mut self.unit.model.bone10;
        bone.x += 0.08 * wrap(-yaw - bone.x);
        bone.y += 0.08 * wrap(pitch - bone.y);
    }
}

impl Roster {
    pub fn actor<'a>(&'a self, id: Option<usize>, player: &'a Actor) -> Option<&'a Actor> {
        if id == Some(player.actor.id) {
            return Some(player);
        }
        if let Some(e) = self.semimaru.as_deref()
            && Some(e.unit.actor.id) == id
        {
            return Some(&e.unit);
        }
        Some(&self.get(id?.checked_sub(0x100)?)?.unit)
    }
}

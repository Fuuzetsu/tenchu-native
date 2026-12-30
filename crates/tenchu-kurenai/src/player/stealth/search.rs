//! The first qualifying character in the hit list wins, including the second search.
use super::{Player, Resources};
use crate::{
    Stage,
    collision::{Query, Search},
    combat::{Opponent, Pose},
    ground::Ground,
    math::{sin_cos, wrap},
    mission::{GameMode, HitEvent, Mission, grab_blocked},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StealthTarget {
    pub id: usize,
    pub technique: u8,
    pub floor: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SecondTarget {
    pub id: usize,
    pub player_motion: i32,
    pub first_motion: i32,
    pub second_motion: i32,
}

fn candidates(
    m: &Mission,
    player: usize,
    exclude: u64,
) -> impl Iterator<Item = (&Opponent, &Pose)> {
    m.combat.targets_for(player).filter_map(move |t| {
        if t.life < 1.
            || !(1000..5100).contains(&t.category)
            || t.action_flags & exclude != 0
            || t.flags & 0x8000 != 0
            || t.stealth_category(m.mode == GameMode::Survival) != 1
        {
            return None;
        }
        Some((t, m.combat.poses.get(&t.id)?))
    })
}

fn in_reach(delta: Vec3) -> bool {
    delta.x * delta.x + delta.z * delta.z <= 30625.
}

impl Player {
    fn aerial_blocked(
        &self,
        stage: &Stage,
        data: &Resources,
        t: &Opponent,
        pose: &Pose,
        mode: u8,
    ) -> bool {
        let c = &self.actor;
        let mut query = Query {
            mask: 0x840000,
            exclude: 0,
            player: false,
        };
        let test = Search::Nearest { radius: c.radius };
        let origin = self.model.bone_position(1);
        let mut end = pose.bones[1].w_axis.truncate();
        let bottom = data.character(c).bottom;
        if mode == 2 {
            query.mask |= 0x20000;
        } else if c.stage_position.y > t.stage_position.y - 60. {
            end.y += bottom * 0.9;
        } else {
            let half = pose.body_bottom * 0.5;
            let from = t.stage_position + Vec3::Y * half;
            if query
                .search(&stage.groups, from, Vec3::Y * (half + bottom * 0.5), test)
                .line
                .is_some()
            {
                return true;
            }
            query.mask |= 0x20000;
        }
        query
            .search(&stage.groups, origin, end - origin, test)
            .line
            .is_some()
    }

    pub fn stealth_target(
        &self,
        data: &Resources,
        stage: &Stage,
        m: &Mission,
    ) -> Option<StealthTarget> {
        let c = &self.actor;
        if !m.stealth.enabled || m.master.precaution == 17 || c.status & 0x80 != 0 {
            return None;
        }
        let mut floor = c.stage_position.y;
        let mut landing = false;
        for (t, pose) in candidates(m, c.id, 0x1000001e224) {
            let d = c.stage_position - t.stage_position;
            let airborne = c.action_flags & 4 != 0;
            if !(if airborne {
                (-250. ..60.).contains(&d.y)
            } else {
                d.y.abs() < 60.
            }) || !in_reach(d)
                || wrap(crate::math::atan2(-d.x, -d.z) - (PI + c.rotation.y)).abs() >= FRAC_PI_2
            {
                continue;
            }
            let technique = if airborne {
                let distance = 5. + (t.radius + c.radius);
                let (sin, cos) = sin_cos(wrap(crate::math::atan2(d.x, d.z)));
                let origin = t.stage_position + Vec3::new(distance * sin, -10., distance * cos);
                let probe = Query {
                    mask: 0x20000,
                    exclude: 0,
                    player: true,
                };
                // The landing flag survives a wall rejection, while the floor is overwritten.
                if let Some(hit) = probe
                    .search(&stage.groups, origin, Vec3::Y * 15., Search::Line)
                    .line
                {
                    floor = hit.position.y;
                    landing = true;
                } else {
                    floor = Ground::new(stage).height(origin).y;
                    if (floor - t.stage_position.y).abs() < 10. {
                        landing = true;
                    }
                }
                let mode = if !landing {
                    4
                } else if matches!(data.character(c).model, 5..=8) {
                    3
                } else {
                    2
                };
                if self.aerial_blocked(stage, data, t, pose, mode) {
                    continue;
                }
                if landing { 5 } else { 6 }
            } else if d.y.abs() < 10. {
                if grab_blocked(
                    stage,
                    c.stage_position,
                    c.radius,
                    pose.bones[1].w_axis.truncate(),
                ) {
                    continue;
                }
                let angle = wrap(crate::math::atan2(d.x, d.z) - (PI + t.yaw));
                if angle.abs() < FRAC_PI_3 {
                    1
                } else if angle.abs() > PI * (2. / 3.) {
                    4
                } else if angle < 0. {
                    2
                } else {
                    3
                }
            } else {
                if self.aerial_blocked(stage, data, t, pose, 4) {
                    continue;
                }
                6
            };
            return Some(StealthTarget {
                id: t.id,
                technique,
                floor,
            });
        }
        None
    }

    /// An animation override applies only after the native second
    /// target search. Jump and uneven-ground contacts already have a
    /// prescribed landing, so keep the pair selected by the game.
    pub(super) fn single_style(
        &self,
        data: &Resources,
        stage: &Stage,
        m: &Mission,
        first: StealthTarget,
    ) -> u8 {
        use crate::practice::StealthStyle::*;
        if first.technique > 4 {
            return first.technique;
        }
        let (technique, mode) = match m.practice.actions.stealth_style {
            Approach => return first.technique,
            Front => return 1,
            Left => return 2,
            Right => return 3,
            Back => return 4,
            FromAbove => (
                5,
                if matches!(data.character(&self.actor).model, 5..=8) {
                    3
                } else {
                    2
                },
            ),
            Uneven => (6, 4),
        };
        if let Some(target) = m.combat.target(Some(first.id))
            && let Some(pose) = m.combat.poses.get(&first.id)
            && !self.aerial_blocked(stage, data, target, pose, mode)
        {
            technique
        } else {
            first.technique
        }
    }

    pub fn second_stealth_target(
        &self,
        stage: &Stage,
        m: &Mission,
        first: StealthTarget,
    ) -> Option<SecondTarget> {
        if first.technique == 6 {
            return None;
        }
        let c = &self.actor;
        let mut position = c.stage_position;
        position.y = first.floor;
        let d = c.stage_position - m.combat.object(Some(first.id))?.stage_position;
        let facing = wrap(crate::math::atan2(d.x, d.z));
        for (t, pose) in candidates(m, self.actor.id, 0x1000000e224) {
            let d = position - t.stage_position;
            if t.id == first.id
                || d.y.abs() >= 10.
                || !in_reach(d)
                || grab_blocked(
                    stage,
                    c.stage_position,
                    c.radius,
                    pose.bones[1].w_axis.truncate(),
                )
            {
                continue;
            }
            let angle = wrap(wrap(crate::math::atan2(d.x, d.z)) - facing);
            let first_motion = if first.technique == 5 { 0xaf } else { 0xa7 };
            let player_motion = first_motion
                + if angle.abs() > 2.0943952 {
                    1
                } else if angle < 0. {
                    3
                } else {
                    5
                };
            return Some(SecondTarget {
                id: t.id,
                first_motion,
                player_motion,
                second_motion: player_motion + 1,
            });
        }
        None
    }
}

impl Mission {
    /// Particle 267 advances the bonus timer even when the HUD is hidden.
    pub fn tick_stealth_indicator(
        &mut self,
        player: &Player,
        data: &Resources,
        stage: &Stage,
        visible: bool,
    ) {
        if player.stealth_target(data, stage, self).is_some() {
            self.stealth.opacity = 1.;
            self.stealth.timer = self.stealth.timer.wrapping_add(1);
            if self.stealth.timer == 1 {
                self.hit_events.push(HitEvent::SimpleEffect(51));
            }
        } else {
            self.stealth.timer = 0;
            self.stealth.opacity = if self.stealth.opacity > 0.01 {
                self.stealth.opacity * 0.9
            } else {
                0.
            };
        }
        if !visible {
            self.stealth.opacity = 0.;
        }
    }
}

//! Local practice calls use the shared reinforcement rules. Only the
//! original patrol has a profile, so recruits cannot call another group.
use super::{Enemy, Players, REINFORCEMENT_LIMIT, Roster};
use crate::{
    Stage,
    character::Character,
    collision::{Query, Search, enemy_eyes},
    game::Screen,
    ground::Ground,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
    world::placement_floor,
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::Start};
use tenchu_core::{
    ai::{Recruitment, profiles::Combat},
    roster::ReinforcementCall,
};

const CALL_DISTANCE: f32 = 1650.;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Call {
    state: Recruitment,
    combat: bool,
    witness: bool,
}

fn watching(m: &Mission) -> bool {
    m.practice.keep_active && m.practice.reinforcement_call.witnessed_kills
}

fn available(m: &Mission) -> bool {
    m.practice.reinforcement_call.count != 0
        && !m.practice.stealth
        && (m.practice.behavior.enabled || watching(m))
        && m.game.screen == Screen::Playing
        && !m.game.continuing
        && !m.in_cutscene
        && m.game.cutscene_status & 1 == 0
        && !m.game.event_active
        && m.game.flags & 5 == 0
}

impl Enemy {
    pub(super) fn request_help(&mut self, witness: bool) {
        if let Some(p) = self.state.profile.as_mut()
            && p.call.state == Recruitment::Available
        {
            p.call.state = Recruitment::Requested;
            p.call.witness = witness;
            self.state.escape_step = 0;
        }
    }

    fn active_call(&self, m: &Mission) -> bool {
        self.state.profile.as_ref().is_some_and(|p| {
            p.call.state == Recruitment::Requested
                && if p.call.witness {
                    watching(m)
                } else {
                    matches!(self.role(m), Some((Combat::Coward, _)))
                }
        })
    }

    pub(super) fn seeking_help(&self, m: &Mission) -> bool {
        let c = &self.unit.actor;
        c.think == 0
            && matches!(c.action, 1..=7)
            && c.life >= 1.
            && c.flags & 0x10000 == 0
            && available(m)
            && self.active_call(m)
    }

    fn observes(&self, data: &Resources, stage: &Stage, body: &Actor, m: &Mission) -> Option<f32> {
        let c = &self.unit.actor;
        if c.life < 1.
            || self.state.sleep
            || self.state.retire_step.is_some()
            || c.flags & 0x10000 != 0
            || self.state.profile.as_ref()?.call.state != Recruitment::Available
        {
            return None;
        }
        let def = data.character(c);
        let eye = self.unit.model.bone_position(9);
        let root = body.model.bone_position(1);
        let d = root - eye;
        let distance = d.length_squared();
        let range = def.sight_range * f32::from(m.practice.sight_percent) / 100.;
        if distance >= range * range
            || wrap(crate::math::atan2(-d.x, -d.z) - c.rotation.y).abs() > def.horizontal_sight
            || crate::math::atan2(d.y, d.x.hypot(d.z)).abs() > def.vertical_sight
            || !enemy_eyes(stage, eye, d, !0x10, 0x10)
        {
            return None;
        }
        Some(distance)
    }
}

fn hidden(stage: &Stage, player: &Character, base: Vec3, height: f32) -> bool {
    let eye = player.stage_position + Vec3::Y * (0.9 * player.height);
    base.distance_squared(player.stage_position) > CALL_DISTANCE * CALL_DISTANCE
        && [0.1, 0.5, 0.95].into_iter().all(|fraction| {
            !enemy_eyes(
                stage,
                eye,
                base + Vec3::Y * (height * fraction) - eye,
                !0x10,
                0x4010,
            )
        })
}

impl Roster {
    fn room(&self, players: Players, m: &Mission) -> usize {
        let limit = m.practice.reinforcement_limit;
        let max = if limit == 0 {
            REINFORCEMENT_LIMIT
        } else {
            limit.min(REINFORCEMENT_LIMIT)
        };
        let available = usize::from(max).saturating_sub(self.active_count());
        self.placement_slots(players, m).take(available).count()
    }

    fn cover(
        &self,
        stage: &Stage,
        players: Players,
        guard: &Character,
        point: Vec3,
    ) -> Option<Vec3> {
        let base = placement_floor(stage, point)?;
        if (base.y - guard.stage_position.y).abs() > 60.
            || stage
                .pitfall(base.into())
                .is_some_and(|pit| base.y > pit.limit)
        {
            return None;
        }
        let height = Ground::new(stage).height(base);
        if height.y - base.y < 30.
            && height
                .attribute
                .is_none_or(|a| stage.attributes[a as u8 as usize] == 15)
        {
            return None;
        }
        let radius = guard.radius;
        let from = base - Vec3::Y * radius;
        let walls = Query {
            mask: 0x840000,
            exclude: 0,
            player: false,
        }
        .search(
            &stage.groups,
            from,
            Vec3::Y * (guard.height + 2. * radius),
            Search::Nearest { radius },
        );
        if walls.line.is_some()
            || walls.near.is_some()
            || self.running().any(|other| {
                let c = &other.unit.actor;
                let d = c.stage_position - base;
                d.y.abs() < guard.height.abs()
                    && d.x * d.x + d.z * d.z < (radius + c.radius).powi(2)
            })
            || !players
                .into_iter()
                .flatten()
                .all(|hero| hidden(stage, &hero.actor, base, guard.height))
        {
            return None;
        }
        Some(base)
    }

    fn recruit(
        &mut self,
        slot: usize,
        data: &Resources,
        stage: &Stage,
        players: Players,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let guard = self.get(slot).unwrap();
        let c = &guard.unit.actor;
        if !matches!(c.action, 1..=7) || guard.state.sleep || c.flags & 0x10000 != 0 {
            return Ok(());
        }
        let origin = c.stage_position;
        let placement = guard.state.placement;
        let target = players
            .into_iter()
            .flatten()
            .min_by(|a, b| {
                origin
                    .distance_squared(a.actor.stage_position)
                    .total_cmp(&origin.distance_squared(b.actor.stage_position))
            })
            .unwrap();
        let d = origin - target.actor.stage_position;
        if d.length_squared() <= CALL_DISTANCE * CALL_DISTANCE {
            return Ok(());
        }
        let heading = crate::math::atan2(d.x, d.z);
        let (sin, cos) = crate::math::sin_cos(heading);
        let side = Vec3::new(cos, 0., -sin);
        let back = Vec3::new(sin, 0., cos);
        let spacing = 2. * c.radius + 20.;
        let mut remaining = 0;
        for row in 0..=5 {
            for col in [0, 1, -1, 2, -2, 3, -3] {
                if row == 0 && col == 0 {
                    continue;
                }
                let point = origin + (back * row as f32 + side * col as f32) * spacing;
                let guard = self.get(slot).unwrap();
                let Some(base) = self.cover(stage, players, &guard.unit.actor, point) else {
                    continue;
                };
                if remaining == 0 {
                    let settings = m.practice.reinforcement_call;
                    let maximum = settings.count.min(ReinforcementCall::MAX_COUNT);
                    let count = if settings.random && maximum > 1 {
                        1 + m.random.integer(i32::from(maximum), timer()) as u16
                    } else {
                        maximum
                    };
                    remaining = usize::from(count).min(self.room(players, m));
                    if remaining == 0 {
                        return Ok(());
                    }
                }
                let id = self.place(
                    (
                        placement,
                        Start {
                            position: base.into(),
                            yaw: heading,
                        },
                    ),
                    data,
                    stage,
                    players,
                    m,
                    timer,
                )?;
                let recruit = self.by_id_mut(id).unwrap();
                recruit.state.goal = target.actor.stage_position;
                recruit.unit.actor.target = Some(target.actor.id);
                recruit.unit.actor.flags |= 0x100;
                recruit.state.target_memory = 120;
                recruit.notify(data, m, 14, 5)?;
                self.get_mut(slot)
                    .unwrap()
                    .state
                    .profile
                    .as_mut()
                    .unwrap()
                    .call
                    .state = Recruitment::Called;
                remaining -= 1;
                if remaining == 0 {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    pub(super) fn update_calls(
        &mut self,
        data: &Resources,
        stage: &Stage,
        players: Players,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.event_active || m.game.player_pauses != 0 || self.kill_requested {
            return Ok(());
        }
        let tracking =
            m.practice.reinforcement_call.count > 0 && (m.practice.behavior.enabled || watching(m));
        if !tracking && !self.tracking_calls {
            return Ok(());
        }
        self.tracking_calls = tracking;
        let allowed = available(m)
            && self.room(players, m) > 0
            && players.into_iter().flatten().all(|p| p.actor.life >= 1.);
        let mut deaths = Vec::new();
        let mut calls = Vec::new();
        for i in 0..self.slot_count() {
            let Some(e) = self.get_mut(i) else { continue };
            let calling = allowed && e.active_call(m);
            let Some(p) = e.state.profile.as_mut() else {
                continue;
            };
            let c = &e.unit.actor;
            let alive = c.life >= 1. && e.state.retire_step.is_none();
            if allowed
                && watching(m)
                && p.call.combat
                && !alive
                && e.state.retire_step.is_none()
                && !matches!(c.action, 0x4b..=0x5a)
                && c.action_flags & 0x4000 == 0
            {
                deaths.push(i);
            }
            p.call.combat = tracking && alive && c.behavior_state == 17 && watching(m);
            if !alive
                || c.behavior_state <= 1 && m.master.precaution <= 1
                || p.call.state == Recruitment::Requested && !calling
            {
                p.call.state = Recruitment::Available;
            } else if calling {
                calls.push(i);
            } else if p.call.state == Recruitment::Called {
                self.tracking_calls = true;
            }
        }
        for i in deaths {
            let body = &self.get(i).unwrap().unit;
            let witness = self
                .running()
                .filter_map(|e| Some((e.observes(data, stage, body, m)?, e.unit.actor.id)))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, id)) = witness {
                let guard = self.by_id_mut(id).unwrap();
                guard.request_help(true);
                if guard.unit.actor.behavior_state < 8 {
                    guard.notify(data, m, 9, 1)?;
                }
            }
        }
        for slot in calls {
            if self.room(players, m) == 0 {
                break;
            }
            self.recruit(slot, data, stage, players, m, timer)?;
        }
        Ok(())
    }
}

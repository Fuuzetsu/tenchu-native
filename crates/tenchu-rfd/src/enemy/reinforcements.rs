//! Optional reinforcement calls. Only an original placement has a profile.
//! Recruits enter through the same spawn and model wait as event actors.
use super::{
    encounters::Guards,
    sight::{Observation, SightResult},
};
use crate::{ACTOR_SLOTS, Actor, Game, Player, collision::path::Query, host::Memory};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};
use tenchu_core::{
    ai::{Recruitment, profiles::Combat},
    roster::ReinforcementCall,
};

const CALL_DISTANCE: f32 = 1650.;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Call {
    state: Recruitment,
    alive: bool,
    alerted: bool,
    witness: bool,
}

impl Call {
    fn observe(&mut self, actor: Actor, alert: i32) -> bool {
        let alive = actor.health > 0.;
        let fell = self.alive
            && !alive
            && self.alerted
            && !matches!(actor.action, 24 | 39 | 41 | 43 | 45 | 47 | 49);
        self.alive = alive;
        self.alerted = actor.alert == 8;
        if !alive || (actor.alert <= 1 && alert <= 1) {
            self.state = Recruitment::Available;
        }
        fell
    }

    fn request(&mut self, witness: bool) {
        if self.state == Recruitment::Available {
            self.witness = witness;
            self.state = Recruitment::Requested;
        }
    }
}

impl Guards {
    pub(super) fn request_help(&mut self, slot: u16) {
        if let Some(p) = self.profile_mut(slot) {
            p.call.request(false);
        }
    }

    pub(super) fn seeking_cover(&self, ram: &Memory<'_>, actor: u32) -> Result<bool> {
        let slot = ram.read::<u16>(actor + 1220)?;
        Ok(self
            .profile(slot)
            .is_some_and(|p| p.call.state == Recruitment::Requested)
            && ram.read::<u32>(actor + 796)? & 0x2000 == 0
            && ram.read::<u32>(actor + 1268)? != 0
            && ram.read::<f32>(actor + 72)? > 0.)
    }
}

fn eye(position: [f32; 3], height: f32) -> Vec3 {
    Vec3::from(position) + Vec3::Y * height * 0.9
}

fn room(actors: i32, limit: u16) -> u16 {
    let cap = i32::from(if limit == 0 {
        ACTOR_SLOTS
    } else {
        limit.min(ACTOR_SLOTS)
    });
    (cap - actors).max(0) as u16
}

impl<S: ReadAt> Game<S> {
    fn witness(&self, body: Actor) -> Option<u16> {
        let root = Vec3::from(body.position) + Vec3::Y * body.height * 0.8;
        let mut best = None;
        for &guard in self.actors() {
            let slot = guard.slot as u16;
            if body.slot == guard.slot
                || guard.health <= 0.
                || guard.combat & 0x10000 != 0
                || guard.flags & 0x2000 != 0
                || !self
                    .host
                    .tools
                    .guards
                    .profile(slot)
                    .is_some_and(|p| p.matches(guard.id) && p.call.state == Recruitment::Available)
            {
                continue;
            }
            // A new sighting of the victim requires facing them even when
            // the guard already knows where the player is.
            let sight = Observation {
                position: guard.position,
                joint: root.to_array(),
                height: guard.height,
                yaw: guard.heading,
                range: guard.sight,
                horizontal: guard.horizontal_fov,
                vertical: guard.vertical_fov,
                combat: guard.combat,
                target_combat: body.combat,
                category: guard.category as u32,
                defeat: 1,
                ..Default::default()
            }
            .test();
            if sight.result != SightResult::Visible
                || best.is_some_and(|(d, _)| d <= sight.distance)
            {
                continue;
            }
            if self.host.collision.clear_path(
                &self.host.terrain,
                Vec3::from(sight.eye),
                root,
                Query::Actor,
            ) {
                best = Some((sight.distance, slot));
            }
        }
        best.map(|(_, slot)| slot)
    }

    fn hidden(&self, player: &Player, base: Vec3, height: f32) -> bool {
        let view = eye(player.position, player.height);
        [0.1, 0.5, 0.95].into_iter().all(|part| {
            !self.host.collision.clear_path(
                &self.host.terrain,
                view,
                base + Vec3::Y * height * part,
                Query::Object,
            )
        })
    }

    fn cover(&mut self, guard: Actor, point: Vec3) -> Option<Vec3> {
        let radius = guard.radius.max(1.);
        let terrain = &self.host.terrain;
        let base = self
            .host
            .collision
            .guard_position(terrain, point, radius, guard.height)?;
        if terrain
            .water_at(
                self.state.stage as u32,
                base,
                &self.host.files.regions.shallows,
            )
            .0
            > 0
        {
            return None;
        }
        for actor in self.actors() {
            let separation = Vec3::from(actor.position) - base;
            if separation.y.abs() < guard.height.abs()
                && separation.x * separation.x + separation.z * separation.z
                    < (radius + actor.radius).powi(2)
            {
                return None;
            }
        }
        for player in &self.state.players {
            if player.maximum > 0.
                && (base.distance(Vec3::from(player.position)) <= CALL_DISTANCE
                    || !self.hidden(player, base, guard.height))
            {
                return None;
            }
        }
        Some(base)
    }

    fn call_help(&mut self, guard: Actor, settings: ReinforcementCall, limit: u16) -> Result<()> {
        if !matches!(guard.action, 0..=10)
            || guard.combat & 0x10000 != 0
            || guard.flags & 0x2000 != 0
        {
            return Ok(());
        }
        let origin = Vec3::from(guard.position);
        let mut target = Vec3::from(self.state.players[0].position);
        for player in &self.state.players {
            if player.maximum > 0.
                && origin.distance_squared(Vec3::from(player.position))
                    < origin.distance_squared(target)
            {
                target = Vec3::from(player.position);
            }
        }
        if origin.distance(target) <= CALL_DISTANCE {
            return Ok(());
        }
        let mut count = 0;
        let spacing = 2. * guard.radius + 20.;
        let heading = (origin.x - target.x).atan2(origin.z - target.z);
        let (sin, cos) = heading.sin_cos();
        let side = Vec3::new(cos, 0., -sin);
        let back = Vec3::new(sin, 0., cos);
        let mut placed = 0;
        // Search behind the caller, keeping clear of the patrol and each recruit.
        for row in 0..=5 {
            for column in [0, 1, -1, 2, -2, 3, -3] {
                if row == 0 && column == 0 {
                    continue;
                }
                let candidate = origin + (back * row as f32 + side * column as f32) * spacing;
                let Some(base) = self.cover(guard, candidate) else {
                    continue;
                };
                if count == 0 {
                    let maximum = settings.count.min(ReinforcementCall::MAX_COUNT);
                    count = if settings.random && maximum > 1 {
                        1 + self.host.rng.next() as u16 % maximum
                    } else {
                        maximum
                    };
                    count = count.min(room(self.state.actors, limit));
                    if count == 0 {
                        return Ok(());
                    }
                }
                let slot = self.spawn_actor(guard.slot, base.to_array(), heading)?;
                self.host
                    .tools
                    .arrivals
                    .insert(slot as u16, target.to_array());
                placed += 1;
                if let Some(profile) = self.host.tools.guards.profile_mut(guard.slot as u16) {
                    profile.call.state = Recruitment::Called;
                }
                if placed == count {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    pub(crate) fn update_calls(&mut self) -> Result<()> {
        let tweaks = self.host.tools.tweaks;
        let settings = tweaks.reinforcement_call;
        let watching = tweaks.keep_active && settings.witnessed_kills;
        let playing = self.state.playing()
            && self.state.mission_flags & 9 == 0
            && self.state.players[0].health > 0.
            && !tweaks.stealth;
        let available = playing
            && settings.count > 0
            && room(self.state.actors, tweaks.reinforcement_limit) > 0;

        let mut deaths = Vec::new();
        let mut pending = Vec::new();
        for &actor in &self.host.tools.actors {
            let slot = actor.slot as u16;
            let Some(profile) = self.host.tools.guards.profile_mut(slot) else {
                continue;
            };
            if !profile.matches(actor.id) {
                continue;
            }
            if profile.call.observe(actor, self.state.alert) && available && watching {
                deaths.push(actor);
            }
            if profile.call.state == Recruitment::Requested {
                let allowed = if profile.call.witness {
                    watching
                } else {
                    profile
                        .role(slot, tweaks.behavior)
                        .is_some_and(|role| role.combat == Combat::Coward)
                };
                if !available || !allowed {
                    profile.call.state = Recruitment::Available;
                } else {
                    pending.push(actor);
                }
            }
        }
        for victim in deaths {
            if let Some(slot) = self.witness(victim)
                && let Some(profile) = self.host.tools.guards.profile_mut(slot)
            {
                profile.call.request(true);
            }
        }
        for actor in pending {
            if room(self.state.actors, tweaks.reinforcement_limit) == 0 {
                break;
            }
            self.call_help(actor, settings, tweaks.reinforcement_limit)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn the_same_alert_cannot_rearm_a_caller_or_replay_a_death() {
        let mut actor = Actor {
            health: 35.,
            alert: 8,
            ..Actor::zeroed()
        };
        let mut call = Call {
            state: Recruitment::Called,
            ..Default::default()
        };
        call.observe(actor, 8);
        actor.alert = 0;
        call.observe(actor, 8);
        assert_eq!(call.state, Recruitment::Called);
        call.observe(actor, 1);
        assert_eq!(call.state, Recruitment::Available);
        for action in [39, 41, 43, 45, 47, 49, 23] {
            call.observe(Actor { alert: 8, ..actor }, 8);
            let dead = Actor {
                action,
                health: 0.,
                ..actor
            };
            assert_eq!(call.observe(dead, 8), action == 23);
            assert!(!call.observe(dead, 8));
        }
        assert_eq!(room(127, 0), 1);
        assert_eq!(room(128, u16::MAX), 0);
    }
}

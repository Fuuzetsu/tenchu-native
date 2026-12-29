use super::{Character, Corrections, Ground, Query, Search, Vec2, Vec3, normalized, xz_squared};
use crate::{
    Stage,
    combat::{Opponent, Pose},
    mission::{ActorResponse, Mission},
};

fn many(stage: &Stage, origin: Vec3, radius: f32, movement: Vec3) -> crate::collision::Hits {
    Query {
        player: false,
        ..super::super::ledge::WALL
    }
    .search(
        &stage.groups,
        origin,
        movement,
        Search::Many {
            radius,
            capacity: 16,
        },
    )
}

fn ground_hit(ground: &Ground, origin: Vec3, movement: Vec3) -> Option<Vec3> {
    if movement.x == 0. && movement.z == 0. {
        return None;
    }
    ground.steep_ahead(origin, normalized(movement), xz_squared(movement).sqrt())
}

impl Character {
    pub(crate) fn pair_with(&mut self, source: usize, target: usize) {
        self.offset_partner = Some(if self.id == source { target } else { source });
        self.offset_action = self.action;
        self.damage.source = Some(source);
        self.damage.target = Some(target);
        self.action_flags2 |= 0x100000;
    }

    pub(crate) fn begin_pair(&mut self, m: &mut Mission, target: usize) {
        self.end_pair(m, false);
        self.link_pair(m, self.id, target);
    }

    pub(crate) fn link_pair(&mut self, m: &mut Mission, source: usize, target: usize) {
        self.pair_with(source, target);
        let other = if self.id == source { target } else { source };
        if let Some(t) = m.combat.partner_mut(other) {
            t.offset_action = t.action;
            t.action_flags2 |= 0x100000;
        }
        m.actor_response(other, ActorResponse::Pair { source, target });
    }

    pub(crate) fn end_pair(&mut self, m: &mut Mission, reset_camera: bool) {
        if let Some(other) = self.offset_partner.take() {
            m.actor_response(other, ActorResponse::Unpair { reset_camera });
        }
    }

    pub(in crate::character) fn paired_move(
        &mut self,
        stage: &Stage,
        ground: &Ground,
        translation: Vec3,
        m: &mut Mission,
        camera: &mut u16,
    ) -> bool {
        let Some(id) = self.offset_partner else {
            return false;
        };
        let (Some(other), Some(pose)) = (m.combat.partner(id), m.combat.poses.get(&id)) else {
            self.end_pair(m, false);
            return false;
        };
        if self.action != self.offset_action
            || other.action != other.offset_action
            || (pose.translation.y - translation.y).abs() > 60.
        {
            self.end_pair(m, false);
            return false;
        }
        self.action_flags2 &= !0x2000;
        if self.action_flags & 0x40000000 != 0 {
            if self.control_type == 0 {
                return false;
            }
            self.stage_position = other.position;
            return true;
        }
        self.stage_position += self.movement;
        let shift = self.pair_push(stage, ground, translation.y - 60., other, pose);
        self.movement = Vec3::ZERO;
        self.stage_position += shift;
        if self.pair_obstructed(stage, ground) {
            self.stage_position = self.previous_stage_position;
            *camera = 0;
            self.end_pair(m, true);
        } else if shift != Vec3::ZERO {
            m.actor_response(id, ActorResponse::Shift(shift));
        }
        true
    }

    fn pair_push(
        &mut self,
        stage: &Stage,
        ground: &Ground,
        height: f32,
        other: &Opponent,
        pose: &Pose,
    ) -> Vec3 {
        let separation = xz_squared(self.stage_position - other.stage_position).sqrt();
        let span = (pose.world_bounds[0] - pose.world_bounds[1]).abs();
        let half_width = 0.5 * span.x.max(span.z);
        let radius = 0.5 * (half_width + (separation + self.radius));
        let midpoint = |p: Vec3| ((p + other.stage_position) * 0.5).with_y(height);
        let prev = midpoint(self.previous_stage_position);
        let mut center = midpoint(self.stage_position);
        let movement = center - prev;
        let sweep = normalized(movement) * (movement.length() + radius);
        let hits = many(stage, prev, radius, sweep);
        let mut push = Corrections::default();
        if let Some(hit) = hits.line {
            // Only the direct face uses the distance between the two actors.
            push.add(hit.normal(&stage.groups) * (separation - hit.distance));
        }
        for hit in hits.contacts {
            if hit.distance < radius {
                push.add(hit.normal(&stage.groups) * (radius - hit.distance));
            }
        }
        let mut retreat = Vec2::ZERO;
        if (sweep.x != 0. || sweep.z != 0.) && ground_hit(ground, prev, movement).is_some() {
            center = prev;
            retreat = -Vec2::new(movement.x, movement.z);
        }
        let terrain = ground.round_corrections(center, radius, &mut self.wall_normal);
        if terrain.any() {
            push.min = push.min.min(terrain.min + retreat.min(Vec2::ZERO));
            push.max = push.max.max(terrain.max + retreat.max(Vec2::ZERO));
        }
        let delta = push.result();
        Vec3::new(delta.x, 0., delta.y)
    }

    fn pair_obstructed(&mut self, stage: &Stage, ground: &Ground) -> bool {
        let delta = self.stage_position - self.previous_stage_position;
        let reach = xz_squared(delta).sqrt() + self.radius;
        let movement = normalized(delta) * reach;
        let center = self.previous_stage_position - Vec3::Y * 60.;
        let hits = many(stage, center, self.radius, movement);
        let terrain = ground.round_corrections(center, self.radius, &mut self.wall_normal);
        hits.line.is_some_and(|hit| reach - hit.distance > 20.)
            || hits.contacts.iter().any(|hit| hit.distance < 20.)
            || ground_hit(ground, center, movement)
                .is_some_and(|hit| xz_squared(center - hit).sqrt() <= 20.)
            || terrain.any()
                && self.radius - terrain.min.abs().max(terrain.max).max_element() <= 20.
    }
}

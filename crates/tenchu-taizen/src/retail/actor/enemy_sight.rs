use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn findVisibleItem(&self, point: i32, actor: i32) -> i32 {
        let locals = self.locals(16);
        let items = locals.at(0);
        let mut item: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut found: i32 = 0;
        let mut best: f32 = 0.0f32;
        self.put_i32(items, 0);
        found = 0;
        best = 1000.0f32 * 1000.0f32;
        if self.i8(actor + field::Actor_ignoreItems) != 0 {
            return found;
        }
        count = self.findNearbyItems(items, actor, 800.0f32 * 800.0f32);
        i = 0;
        'cycle1: while i < count {
            item = self.i32({
                let place = items;
                let prior_value = self.i32(place);
                self.put_i32(place, prior_value.wrapping_add(4));
                prior_value
            });
            if (((((self.f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_y,
            ) - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                < 150.0f32)
                && (self.f32((item + field::HeldObject_hit) + field::Hitbox_distanceSquared)
                    < best))
                && (self.withinSightAngle(actor, item, 80.0f32 * 0.01745329238474369f32) != 0))
                && (self.canSeeActor(actor, item) != 0)
            {
                self.storeVector(
                    point,
                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                );
                best = self.f32((item + field::HeldObject_hit) + field::Hitbox_distanceSquared);
                found = 1;
            }
            i = i.wrapping_add(1);
        }
        found
    }
    pub(crate) fn findVisibleFallenActor(&self, point: i32, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut nearest: i32 = 0;
        let mut range: f32 = self
            .f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sightRange)
            * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sightRange);
        let mut i: i32 = 0;
        'cycle1: while i < 64 {
            other = self.i32((data::roster + field::ActorRoster_actors) + i * 4);
            if !(other != 0) || ((self.u32(other + field::Actor_flags) & 0x4000) != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.i32(other + field::Actor_motion) == 228)
                || (self.i32(other + field::Actor_motion) == 229))
                && (((self.f32((actor + field::Actor_position) + field::Vec4_y)
                    - self.f32((other + field::Actor_position) + field::Vec4_y))
                    as f32)
                    .abs()
                    < 300.0f32)
            {
                distance = self.distanceSquaredXYZ(
                    actor + field::Actor_position,
                    other + field::Actor_position,
                );
                if ((range > distance)
                    && (self.withinSightAngle(actor, other, 80.0f32 * 0.01745329238474369f32) != 0))
                    && (self.canSeeActor(actor, other) != 0)
                {
                    self.storeVector(point, other + field::Actor_position);
                    range = distance;
                    nearest = other;
                }
            }
            i = i.wrapping_add(1);
        }
        nearest
    }
    pub(crate) fn findVisibleAlly(&self, point: i32, actor: i32) -> i32 {
        let locals = self.locals(32);
        let mut nearest: i32 = 0;
        let targets = locals.at(0);
        let distances = locals.at(16);
        let mut selected: i32 = 0;
        let mut found: i32 = 0;
        let mut other: i32 = 0;
        let mut eligible: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut range: f32 = 0.0f32;
        nearest = 0;
        self.put_i32(targets, 0);
        found = 0;
        range = self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sightRange)
            * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sightRange);
        count = self.findNearbyTargets(targets, distances, actor, range);
        selected = 0;
        i = 0;
        'cycle1: while i < count {
            eligible = 0;
            other = self.i32({
                let place = targets;
                let prior_value = self.i32(place);
                self.put_i32(place, prior_value.wrapping_add(4));
                prior_value
            });
            if !((self.u32(actor + field::Actor_seenActors)
                & (1 as u32).wrapping_shl(
                    ((self.u16(other + field::Actor_instanceId) as i32) & 31) as u32,
                ))
                != 0)
            {
                if self.isCivilianId(self.i16(actor + field::Actor_id)) != 0 {
                    if self.isCivilianId(self.i16(other + field::Actor_id)) != 0 {
                        eligible = 1;
                    } else {
                        {
                            let place = actor + field::Actor_seenActors;
                            self.put_u32(
                                place,
                                self.u32(place)
                                    | (1 as u32).wrapping_shl(
                                        ((self.u16(other + field::Actor_instanceId) as i32) & 31)
                                            as u32,
                                    ),
                            );
                        };
                    }
                } else if !(self.isCivilianId(self.i16(other + field::Actor_id)) != 0) {
                    eligible = 1;
                } else {
                    {
                        let place = actor + field::Actor_seenActors;
                        self.put_u32(
                            place,
                            self.u32(place)
                                | (1 as u32).wrapping_shl(
                                    ((self.u16(other + field::Actor_instanceId) as i32) & 31)
                                        as u32,
                                ),
                        );
                    };
                }
                if ((((eligible != 0)
                    && (((self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                        - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                        as f32)
                        .abs() < 100.0f32))
                    && (self.f32(self.i32(distances)) < range))
                    && (self.withinSightAngle(actor, other, 1.5707963705062866f32) != 0))
                    && (self.canSeeActor(actor, other) != 0)
                {
                    self.storeVector(point, (other + 80) + field::Actor_collisionCenter);
                    selected = (self.u16(other + field::Actor_instanceId) as i32) & 31;
                    range = self.f32(self.i32(distances));
                    found = 1;
                    nearest = other;
                }
            }
            {
                let place = distances;
                let prior_value = self.i32(place);
                self.put_i32(place, prior_value.wrapping_add(4));
            };
            i = i.wrapping_add(1);
        }
        if found != 0 {
            {
                let place = actor + field::Actor_seenActors;
                self.put_u32(
                    place,
                    self.u32(place) | (1 as u32).wrapping_shl(selected as u32),
                );
            };
        }
        nearest
    }
    pub(crate) fn withinSightAngle(&self, observer: i32, target: i32, limit: f32) -> i32 {
        let mut yaw: f32 = 0.0f32;
        let mut visible: i32 = 0;
        if !(target != 0) {
            return visible;
        }
        yaw = self.yawBetween(
            (target + 80) + field::Actor_collisionCenter,
            (observer + 80) + field::Actor_collisionCenter,
        );
        if ((yaw - self.wrapAngle(self.f32((observer + field::Actor_rotation) + field::Vec4_y)))
            as f32)
            .abs()
            < limit
        {
            visible = 1;
        }
        visible
    }
}

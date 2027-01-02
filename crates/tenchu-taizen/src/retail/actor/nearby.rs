use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn registerNearbyItem(&self, object: i32) -> i32 {
        if self.i32(data::nearbyItemCount) >= 30 {
            return -1;
        }
        if self.registerHitbox(object + field::HeldObject_hit) == 1 {
            self.put_i32(
                data::nearbyItems + self.i32(data::nearbyItemCount) * 4,
                object,
            );
            self.put_i32(
                data::nearbyItemCount,
                self.i32(data::nearbyItemCount).wrapping_add(1),
            );
        }
        -1
    }
    pub(crate) fn unregisterNearbyItem(&self, object: i32) {
        let mut j: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 30 {
            if self.i32(data::nearbyItems + i * 4) == object {
                self.put_i32(data::nearbyItems + i * 4, 0);
                self.put_i32(
                    data::nearbyItemCount,
                    self.i32(data::nearbyItemCount).wrapping_sub(1),
                );
                j = i;
                'cycle2: while j < (30 - 1) {
                    self.put_i32(
                        data::nearbyItems + j * 4,
                        self.i32(data::nearbyItems + (j + 1) * 4),
                    );
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        self.unregisterHitbox(object + field::HeldObject_hit);
    }
    pub(crate) fn findNearbyItems(&self, out: i32, actor: i32, rangeSquared: f32) -> i32 {
        let mut object: i32 = 0;
        let mut i: i32 = 0;
        let mut d: f32 = 0.0f32;
        let mut count: i32 = 0;
        if !(self.i32(data::nearbyItemCount) != 0) {
            return 0;
        }
        i = 0;
        'cycle1: while i < self.i32(data::nearbyItemCount) {
            object = self.i32(data::nearbyItems + i * 4);
            d = self.distanceSquaredXYZ(
                ((object + field::HeldObject_hit) + 80) + field::Hitbox_position,
                (actor + 80) + field::Actor_collisionCenter,
            );
            if d <= rangeSquared {
                self.put_i32(data::itemMatches + count * 4, object);
                self.put_f32(
                    (object + field::HeldObject_hit) + field::Hitbox_distanceSquared,
                    d,
                );
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(out, data::itemMatches);
        count
    }
    pub(crate) fn resetNearbyItems(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::nearbyItemCount, 0);
        i = 0;
        'cycle1: while i < 30 {
            self.put_i32(data::nearbyItems + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn registerNearbyTarget(&self, actor: i32) -> i32 {
        if self.i32(data::nearbyTargetCount) >= 64 {
            return -1;
        }
        self.put_i32(
            data::nearbyTargets + self.i32(data::nearbyTargetCount) * 4,
            actor,
        );
        self.put_i32(
            data::nearbyTargetCount,
            self.i32(data::nearbyTargetCount).wrapping_add(1),
        );
        0
    }
    pub(crate) fn unregisterNearbyTarget(&self, actor: i32) {
        let mut j: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 64 {
            if self.i32(data::nearbyTargets + i * 4) == actor {
                self.put_i32(data::nearbyTargets + i * 4, 0);
                self.put_i32(
                    data::nearbyTargetCount,
                    self.i32(data::nearbyTargetCount).wrapping_sub(1),
                );
                j = i;
                'cycle2: while j < (64 - 1) {
                    self.put_i32(
                        data::nearbyTargets + j * 4,
                        self.i32(data::nearbyTargets + (j + 1) * 4),
                    );
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn findNearbyTargets(
        &self,
        out: i32,
        distances: i32,
        origin: i32,
        rangeSquared: f32,
    ) -> i32 {
        let mut actor: i32 = 0;
        let mut i: i32 = 0;
        let mut d: f32 = 0.0f32;
        let mut count: i32 = 0;
        if !(self.i32(data::nearbyTargetCount) != 0) {
            return 0;
        }
        i = 0;
        'cycle1: while i < self.i32(data::nearbyTargetCount) {
            actor = self.i32(data::nearbyTargets + i * 4);
            d = self.distanceSquaredXYZ(
                (actor + 80) + field::Actor_collisionCenter,
                (origin + 80) + field::Actor_collisionCenter,
            );
            if d <= rangeSquared {
                self.put_i32(data::targetMatches + count * 4, actor);
                self.put_f32(data::targetDistances + count * 4, d);
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(out, data::targetMatches);
        self.put_i32(distances, data::targetDistances);
        count
    }
    pub(crate) fn resetNearbyTargets(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::nearbyTargetCount, 0);
        i = 0;
        'cycle1: while i < 64 {
            self.put_i32(data::nearbyTargets + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
}

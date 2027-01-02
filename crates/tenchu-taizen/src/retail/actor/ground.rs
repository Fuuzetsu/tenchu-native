use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn probeLandingHeight(&self, actor: i32, height: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let start = locals.at(256);
        let mut canLand: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(start);
        self.put_f32(
            height,
            self.terrainHeight(actor + field::Actor_position, 0, 0x20000, 0),
        );
        self.getActorPosition(actor, start);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 50.0f32);
        };
        self.zeroVector(delta);
        self.put_f32(
            delta + field::Vec4_y,
            self.f32(height) - self.f32((actor + field::Actor_position) + field::Vec4_y),
        );
        if self.f32(delta + field::Vec4_y) > 200.0f32 {
            self.put_f32(delta + field::Vec4_y, 200.0f32);
        } else {
            canLand = 1
        }
        if self.traceTerrain(start, delta, hit, 0x20000, 0, 1) != 0 {
            self.put_f32(
                height,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            canLand = 1;
        }
        canLand
    }
    pub(crate) fn findGroundHeight(&self, position: i32) -> f32 {
        let locals = self.locals(256);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let mut height: f32 = 0.0f32;
        self.defaultVector(delta);
        height = self.terrainHeight(position, 0, 0x20000, 0);
        {
            let place = position + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 50.0f32);
        };
        self.zeroVector(delta);
        self.put_f32(
            delta + field::Vec4_y,
            height - self.f32(position + field::Vec4_y),
        );
        if self.traceTerrain(position, delta, hit, 0x20000, 0, 1) != 0 {
            height = self.f32((hit + field::TerrainHit_point) + field::Vec4_y);
        }
        height
    }
    pub(crate) fn clearSight(&self, start: i32, delta: i32, mask: u32, flags: i32) -> i32 {
        let locals = self.locals(288);
        let end = locals.at(0);
        let direction = locals.at(16);
        let step = locals.at(32);
        let hit = locals.at(48);
        let mut offset: i32 = 0;
        let mut unit: i32 = 0;
        self.defaultVector(end);
        self.defaultVector(direction);
        self.defaultVector(step);
        unit = direction;
        self.normalizeXYZ(unit, delta);
        self.squareRoot(self.lengthSquaredXYZ(delta));
        offset = step;
        self.scaleXYZ(offset, 200.0f32, direction);
        self.addVector(end, start, step);
        if self.traceLastTerrain(start, delta, hit, mask, flags) != 0 {
            return 0;
        }
        1
    }
    pub(crate) fn inItemCone(
        &self,
        actor: i32,
        item: i32,
        rangeSquared: f32,
        mut halfAngle: f32,
    ) -> i32 {
        let locals = self.locals(32);
        let point = locals.at(0);
        let origin = locals.at(16);
        let mut distance: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut p: i32 = 0;
        self.defaultVector(point);
        self.defaultVector(origin);
        if !(actor != 0) {
            return 0;
        }
        if actor == item {
            return 0;
        }
        if self.isCombatantId(self.i16(actor + field::Actor_id)) != 0 {
            self.jointPosition(point, actor + field::Actor_model, 1);
        } else {
            return 0;
        }
        height = self.f32(point + field::Vec4_y)
            - self.f32(
                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position) + field::Vec4_y,
            );
        if (height < -200.0f32) || (height > 50.0f32) {
            return 0;
        }
        distance = self.distanceSquaredXZ(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            point,
        );
        if distance > rangeSquared {
            return 0;
        }
        yaw = self.bearing(
            self.f32(point + field::Vec4_x)
                - self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_x,
                ),
            self.f32(point + field::Vec4_z)
                - self.f32(
                    (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                        + field::Vec4_z,
                ),
        );
        yaw = self.wrapAngle(
            3.1415927410125732f32
                + (yaw
                    - self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    )),
        );
        if (yaw as f32).abs() > 1.5707963705062866f32 {
            return 0;
        }
        if (yaw as f32).abs() > halfAngle {
            if yaw < 0.0f32 {
                halfAngle = -halfAngle;
            }
            halfAngle = self.wrapAngle(
                self.f32(((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y)
                    + halfAngle,
            );
            p = origin;
            self.storeVector(
                p,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            distance = self.squareRoot(distance);
            {
                let place = origin + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place) - (distance * self.angleSin(halfAngle)),
                );
            };
            {
                let place = origin + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place) - (distance * self.angleCos(halfAngle)),
                );
            };
            distance = self.distanceSquaredXZ(origin, point);
            if distance > ((45 * 45) as f32) {
                return 0;
            }
        }
        p = origin;
        self.storeVector(
            p,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        {
            let place = origin + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 25.0f32);
        };
        p = point;
        self.subtractVector(p, p, origin);
        if !(self.clearSight(origin, point, (!0x4000) as u32, 0x4000) != 0) {
            return 0;
        }
        1
    }
    pub(crate) fn adjustWallJumpHeight(&self, actor: i32, height: f32) -> i32 {
        let locals = self.locals(1088);
        let mut correction: f32 = 0.0f32;
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let start = locals.at(288);
        let contacts = locals.at(304);
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        let mut p: i32 = 0;
        let mut offset: f32 = 0.0f32;
        correction = 0.0f32;
        self.put_i32(count, 0);
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(start);
        p = start;
        self.storeVector(p, actor + field::Actor_position);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(
                delta + field::Vec4_z,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(delta + field::Vec4_y, height);
        if self.traceTerrainContacts(
            start,
            40.0f32,
            delta,
            hit,
            0x840000,
            0,
            contacts + field::WallContacts_hits,
            16,
            count,
            1,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                correction = -height - self.f32(hit + field::TerrainHit_distance);
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::WallContacts_hits) + i * 48;
                self.copyTerrainFace(
                    hit + field::TerrainHit_otherFace,
                    self.i32(contact + field::Contact_triangle),
                );
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if (self.f32(normal + field::Vec4_y) > 0.8999999761581421f32)
                    && (self.distanceSquaredXZ(contact + field::Contact_point, start)
                        < ((30 * 30) as f32))
                {
                    offset = self.f32(normal + field::Vec4_y)
                        * (-height - self.f32(contact + field::Contact_distance));
                    if correction > offset {
                        correction = offset;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + correction);
        };
        1
    }
    pub(crate) fn findRevivalPosition(&self, actor: i32, distance: f32) -> i32 {
        let locals = self.locals(1152);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let vertical = locals.at(272);
        let start = locals.at(288);
        let normal = locals.at(304);
        let push = locals.at(320);
        let spare = locals.at(336);
        let contacts = locals.at(352);
        let mut result: i32 = 0;
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        let mut depth: f32 = 0.0f32;
        let mut offset: f32 = 0.0f32;
        let mut p: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(vertical);
        self.defaultVector(start);
        self.defaultVector(normal);
        self.defaultVector(push);
        self.defaultVector(spare);
        self.zeroVector(push);
        self.put_f32(
            (actor + 80) + field::Actor_radius,
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius),
        );
        p = start;
        self.storeVector(p, actor + field::Actor_revivalAnchor);
        self.put_f32(
            delta + field::Vec4_x,
            distance * self.angleSin(self.f32(actor + field::Actor_aimYaw)),
        );
        self.put_f32(
            delta + field::Vec4_z,
            distance * self.angleCos(self.f32(actor + field::Actor_aimYaw)),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        p = start;
        self.accumulateVector(p, delta);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 120.0f32);
        };
        self.put_f32(
            vertical + field::Vec4_x,
            self.put_f32(
                vertical + field::Vec4_z,
                self.put_f32(vertical + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(vertical + field::Vec4_y, 240.0f32);
        self.put_f32(
            (actor + field::Actor_revivalPoint) + field::Vec4_y,
            self.f32((actor + field::Actor_revivalAnchor) + field::Vec4_y),
        );
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            vertical,
            hit,
            0x860080,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x840080)
                    != 0
                {
                    return 0;
                }
                self.put_f32(
                    (actor + field::Actor_revivalPoint) + field::Vec4_y,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                );
            }
            result = 0;
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    )
                {
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(contact + field::Contact_triangle),
                    );
                    if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                        & 0x840000)
                        != 0
                    {
                        depth = self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                        ) - self.f32(contact + field::Contact_distance);
                        self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                        offset = self.f32(normal + field::Vec4_x) * depth;
                        if self.f32(push + field::Vec4_x) > offset {
                            self.put_f32(push + field::Vec4_x, offset);
                        } else if self.f32(push + field::Vec4_y) < offset {
                            self.put_f32(push + field::Vec4_y, offset);
                        }
                        offset = self.f32(normal + field::Vec4_z) * depth;
                        if self.f32(push + field::Vec4_z) > offset {
                            self.put_f32(push + field::Vec4_z, offset);
                        } else if self.f32(push + field::Vec4_w) < offset {
                            self.put_f32(push + field::Vec4_w, offset);
                        }
                        result = result.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        if (result != 0)
            && (((self.f32(push + field::Vec4_x) != 0.0f32)
                && (self.f32(push + field::Vec4_y) != 0.0f32))
                || ((self.f32(push + field::Vec4_z) != 0.0f32)
                    && (self.f32(push + field::Vec4_w) != 0.0f32)))
        {
            return 0;
        }
        self.zeroVector(actor + field::Actor_displacement);
        p = start;
        self.storeVector(p, actor + field::Actor_revivalAnchor);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        {
            let place = delta + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32((actor + field::Actor_displacement) + field::Vec4_x)
                        + (self.f32(push + field::Vec4_x) + self.f32(push + field::Vec4_y))),
            );
        };
        {
            let place = delta + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32((actor + field::Actor_displacement) + field::Vec4_z)
                        + (self.f32(push + field::Vec4_z) + self.f32(push + field::Vec4_w))),
            );
        };
        self.put_f32(
            delta + field::Vec4_y,
            (self.f32((actor + field::Actor_revivalPoint) + field::Vec4_y) - 180.0f32)
                - self.f32(start + field::Vec4_y),
        );
        self.put_f32(
            (actor + field::Actor_revivalPoint) + field::Vec4_x,
            self.f32(start + field::Vec4_x) + self.f32(delta + field::Vec4_x),
        );
        self.put_f32(
            (actor + field::Actor_revivalPoint) + field::Vec4_z,
            self.f32(start + field::Vec4_z) + self.f32(delta + field::Vec4_z),
        );
        if (self.traceTerrainWithNormal(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x860000,
            0,
            0,
        ) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            return 0;
        }
        self.squareRoot(self.lengthSquaredXYZ(delta));
        p = push;
        self.normalizeXYZ(p, delta);
        p = start;
        self.storeVector(p, actor + field::Actor_position);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 180.0f32);
        };
        self.put_f32(
            delta + field::Vec4_y,
            (self.f32((actor + field::Actor_revivalPoint) + field::Vec4_y) - 60.0f32)
                - self.f32(start + field::Vec4_y),
        );
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_revivalPoint) + field::Vec4_x)
                - self.f32(start + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_revivalPoint) + field::Vec4_z)
                - self.f32(start + field::Vec4_z),
        );
        result = 1;
        if (self.traceTerrainWithNormal(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x860000,
            0,
            0,
        ) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            result = 0;
        }
        result
    }
}

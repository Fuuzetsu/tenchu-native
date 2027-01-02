use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn wallCellReached(
        &self,
        origin: i32,
        position: i32,
        facing: i32,
        reach: f32,
        step: i32,
    ) -> i32 {
        let mut out: i32 = 0;
        let mut length: f32 = 0.0f32;
        let mut size: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.defaultVector(step);
        out = position;
        self.storeVector(out, origin);
        length = (2.0f32 * reach) / self.f32(data::terrainCellSize);
        size = self.f32(data::terrainCellSize);
        out = step;
        self.scaleXYZ(out, size, facing);
        count = length as i32;
        i = 0;
        'cycle1: while i <= count {
            if self.terrainHeight(position, 0, 0x20000, 0) <= self.f32(position + field::Vec4_y) {
                return 1;
            }
            out = position;
            self.accumulateVector(out, step);
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn tryWallHug(&self, actor: i32, landing: i32, mut yaw: f32) -> i32 {
        let locals = self.locals(1280);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let otherNormal = locals.at(288);
        let first = locals.at(304);
        let second = locals.at(320);
        let facing = locals.at(336);
        let top = locals.at(352);
        let probe = locals.at(368);
        let start = locals.at(384);
        let firstRay = locals.at(400);
        let firstStep = locals.at(416);
        let secondRay = locals.at(432);
        let secondStep = locals.at(448);
        let contacts = locals.at(464);
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut moveYaw: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut candidate: i32 = 0;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut direction: i32 = 0;
        let mut wall: i32 = 0;
        let mut dst: i32 = 0;
        let mut src: i32 = 0;
        let mut dst2: i32 = 0;
        let mut src2: i32 = 0;
        let mut found: i32 = 0;
        let mut moving: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(otherNormal);
        self.defaultVector(first);
        self.defaultVector(second);
        self.defaultVector(facing);
        self.defaultVector(top);
        self.defaultVector(probe);
        self.defaultVector(start);
        if !(self.isPlayer(actor) != 0) {
            return 0;
        }
        if self.wallHugRestriction(actor) == 2 {
            return 0;
        }
        if (self.i16(actor + field::Actor_stick) as i32) > 1 {
            moving = 1;
            moveYaw = self.f32(actor + field::Actor_moveYaw);
        } else {
            moveYaw = self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y))
        }
        distance = self.f32((actor + 80) + field::Actor_radius)
            * (if moving != 0 {
                1.600000023841858f32
            } else {
                1.2999999523162842f32
            });
        self.put_f32(delta + field::Vec4_x, distance * -self.angleSin(moveYaw));
        self.put_f32(delta + field::Vec4_z, distance * -self.angleCos(moveYaw));
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        out = start;
        self.storeVector(out, actor + field::Actor_position);
        {
            let place = start + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + (if self.isProfile30(actor) != 0 {
                        -220.0f32
                    } else {
                        -180.0f32
                    }),
            );
        };
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::MovementContacts_hits,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000)
                    != 0
                {
                    return 0;
                }
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                if self.absoluteFloat(self.f32(normal + field::Vec4_y)) > 0.30000001192092896f32 {
                    return 0;
                }
                if landing != 0 {
                    angle = self.bearing(
                        -self.f32(normal + field::Vec4_x),
                        -self.f32(normal + field::Vec4_z),
                    );
                    if self.absoluteFloat(self.wrapAngle(moveYaw - angle))
                        < (80.0f32 * 0.01745329238474369f32)
                    {
                        return 0;
                    }
                }
                self.put_f32(normal + field::Vec4_y, 0.0f32);
                self.normalizeInPlace(normal);
                found = 1;
            } else {
                i = 0;
                'cycle1: while i < self.i32(count) {
                    candidate = (contacts + field::MovementContacts_hits) + i * 48;
                    if self.f32(candidate + field::Contact_distance)
                        < self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                        )
                    {
                        self.copyTerrainFace(
                            hit + field::TerrainHit_otherFace,
                            self.i32(candidate + field::Contact_triangle),
                        );
                        if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                            & 0x100000)
                            != 0
                        {
                            return 0;
                        }
                        if moving != 0 {
                            x = self.f32((candidate + field::Contact_point) + field::Vec4_x)
                                - self.f32(start + field::Vec4_x);
                            z = self.f32((candidate + field::Contact_point) + field::Vec4_z)
                                - self.f32(start + field::Vec4_z);
                            if (0.0f32 == x) && (0.0f32 == z) {
                                return 0;
                            }
                            if self.absoluteFloat(
                                self.wrapAngle(
                                    (self.bearing(x, z) - moveYaw) - 3.1415927410125732f32,
                                ),
                            ) > (3.1415927410125732f32 / 4.0f32)
                            {
                                return 0;
                            }
                        }
                        self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                        if self.absoluteFloat(self.f32(normal + field::Vec4_y))
                            > 0.30000001192092896f32
                        {
                            i = i.wrapping_add(1);
                            continue 'cycle1;
                        }
                        if landing != 0 {
                            angle = self.bearing(
                                -self.f32(normal + field::Vec4_x),
                                -self.f32(normal + field::Vec4_z),
                            );
                            if self.absoluteFloat(self.wrapAngle(moveYaw - angle))
                                < (80.0f32 * 0.01745329238474369f32)
                            {
                                i = i.wrapping_add(1);
                                continue 'cycle1;
                            }
                        }
                        self.put_f32(normal + field::Vec4_y, 0.0f32);
                        self.normalizeInPlace(normal);
                        found = 1;
                        break 'cycle1;
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if !(found != 0) {
            return 0;
        }
        angle = self.bearing(
            self.f32(normal + field::Vec4_x),
            self.f32(normal + field::Vec4_z),
        );
        angle = self.wrapAngle(1.5707963705062866f32 + angle);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
                * (0.8600000143051147f32 * self.angleSin(angle)),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
                * (0.8600000143051147f32 * self.angleCos(angle)),
        );
        self.put_f32(
            start + field::Vec4_x,
            self.f32(start + field::Vec4_x) + self.f32(delta + field::Vec4_x),
        );
        self.put_f32(
            start + field::Vec4_z,
            self.f32(start + field::Vec4_z) + self.f32(delta + field::Vec4_z),
        );
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_position) + field::Vec4_y) - 60.0f32,
        );
        direction = facing;
        wall = normal;
        self.scaleXYZ(direction, -1.0f32, wall);
        self.put_f32(facing + field::Vec4_y, 0.0f32);
        self.normalizeInPlace(facing);
        contact = 0;
        self.defaultVector(firstRay);
        dst = firstRay;
        src = facing;
        self.scaleXYZ(dst, distance, src);
        if (self.traceTerrain(start, firstRay, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if normal != 0 {
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                first + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                first + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                first + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 2 {
            if contact != 1 {
                return 0;
            }
            out = top;
            self.storeVector(out, start);
            self.put_f32(
                top + field::Vec4_y,
                self.f32((actor + field::Actor_position) + field::Vec4_y)
                    + (if self.isProfile30(actor) != 0 {
                        -220.0f32
                    } else {
                        -180.0f32
                    }),
            );
            if !(self.wallCellReached(top, probe, facing, distance, firstStep) != 0) {
                return 0;
            }
        }
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) - (2.0f32 * self.f32(delta + field::Vec4_x)),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place) - (2.0f32 * self.f32(delta + field::Vec4_z)),
            );
        };
        contact = 0;
        self.defaultVector(secondRay);
        dst2 = secondRay;
        src2 = facing;
        self.scaleXYZ(dst2, distance, src2);
        if (self.traceTerrain(start, secondRay, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if otherNormal != 0 {
                self.getFaceNormal(otherNormal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                second + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                second + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                second + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 2 {
            if contact != 1 {
                return 0;
            }
            out = top;
            self.storeVector(out, (actor + 80) + field::Actor_collisionCenter);
            self.put_f32(
                top + field::Vec4_y,
                self.f32((actor + field::Actor_position) + field::Vec4_y)
                    + (if self.isProfile30(actor) != 0 {
                        -220.0f32
                    } else {
                        -180.0f32
                    }),
            );
            if !(self.wallCellReached(top, probe, facing, distance, secondStep) != 0) {
                return 0;
            }
        } else if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000)
            != 0
        {
            return 0;
        }
        angle = self.bearing(
            self.f32(normal + field::Vec4_x),
            self.f32(normal + field::Vec4_z),
        );
        yaw = self.wrapAngle(
            angle
                - self.bearing(
                    self.f32(otherNormal + field::Vec4_x),
                    self.f32(otherNormal + field::Vec4_z),
                ),
        );
        if self.absoluteFloat(yaw) > (48.0f32 * 0.01745329238474369f32) {
            return 0;
        }
        self.put_f32(
            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x,
            (self.f32(first + field::Vec4_x) + self.f32(second + field::Vec4_x)) / 2.0f32,
        );
        self.put_f32(
            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z,
            (self.f32(first + field::Vec4_z) + self.f32(second + field::Vec4_z)) / 2.0f32,
        );
        yaw = self.bearing(
            self.f32(second + field::Vec4_x) - self.f32(first + field::Vec4_x),
            self.f32(second + field::Vec4_z) - self.f32(first + field::Vec4_z),
        );
        angle = self.wrapAngle(
            self.bearing(
                self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                    - self.f32((actor + field::Actor_position) + field::Vec4_x),
                self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                    - self.f32((actor + field::Actor_position) + field::Vec4_z),
            ) - yaw,
        );
        yaw = if angle < 0.0f32 {
            self.wrapAngle(yaw - 1.5707963705062866f32)
        } else {
            self.wrapAngle(1.5707963705062866f32 + yaw)
        };
        {
            let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ) * self.angleSin(yaw)),
            );
        };
        {
            let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ) * self.angleCos(yaw)),
            );
        };
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_x,
            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32((actor + field::Actor_position) + field::Vec4_x),
        );
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_z,
            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32((actor + field::Actor_position) + field::Vec4_z),
        );
        self.put_f32(actor + field::Actor_wallContactYaw, yaw);
        self.put_f32(actor + field::Actor_wallTargetYaw, yaw);
        self.put_u8(actor + field::Actor_reserved24D5, 0);
        self.setActorAction(actor, 28);
        1
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn followWallProfile30(&self, actor: i32) -> i32 {
        let locals = self.locals(448);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let leading = locals.at(256);
        let trailing = locals.at(272);
        let start = locals.at(288);
        let frontNormal = locals.at(304);
        let backNormal = locals.at(320);
        let facing = locals.at(336);
        let travel = locals.at(352);
        let mut angle: f32 = 0.0f32;
        let mut step: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut blocked: i32 = 0;
        let mut contact: i32 = 0;
        let mut out: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let ray = locals.at(368);
        let mut dst: i32 = 0;
        let mut src: i32 = 0;
        let ray2 = locals.at(384);
        let mut dst2: i32 = 0;
        let mut src2: i32 = 0;
        let ray3 = locals.at(400);
        let mut dst3: i32 = 0;
        let mut src3: i32 = 0;
        let ray4 = locals.at(416);
        let mut dst4: i32 = 0;
        let mut src4: i32 = 0;
        let mut dst5: i32 = 0;
        let mut src5: i32 = 0;
        let mut radius: f32 = 0.0f32;
        let mut offset: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let ray5 = locals.at(432);
        let mut dst6: i32 = 0;
        let mut src6: i32 = 0;
        distance = 0.0f32;
        blocked = 0;
        self.defaultVector(delta);
        self.defaultVector(leading);
        self.defaultVector(trailing);
        self.defaultVector(start);
        self.defaultVector(frontNormal);
        self.defaultVector(backNormal);
        self.defaultVector(facing);
        self.defaultVector(travel);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        out = travel;
        self.normalizeXYZ(out, delta);
        if (0.0f32 == self.f32(travel + field::Vec4_x))
            && (0.0f32 == self.f32(travel + field::Vec4_z))
        {
            return 0;
        }
        self.put_f32(
            travel + field::Vec4_x,
            -self.angleSin(self.f32(actor + field::Actor_wallMoveYaw)),
        );
        self.put_f32(
            travel + field::Vec4_z,
            -self.angleCos(self.f32(actor + field::Actor_wallMoveYaw)),
        );
        step = 50.0f32
            + self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        contact = 0;
        self.defaultVector(ray);
        dst = ray;
        src = travel;
        self.scaleXYZ(dst, 40.0f32 + step, src);
        if (self.traceTerrain(start, ray, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if 0 != 0 {
                self.getFaceNormal(0, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 1 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 0 {
            if (distance < (5.0f32 + step)) && (contact != 1) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                return 3;
            }
            blocked = 1;
        }
        self.put_f32(
            delta + field::Vec4_x,
            0.8600000143051147f32 * (self.f32(travel + field::Vec4_x) * step),
        );
        self.put_f32(
            delta + field::Vec4_z,
            0.8600000143051147f32 * (self.f32(travel + field::Vec4_z) * step),
        );
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(delta + field::Vec4_x)
                        + self.f32((actor + field::Actor_displacement) + field::Vec4_x)),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(delta + field::Vec4_z)
                        + self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
            );
        };
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_y)
                + (if self.isProfile30(actor) != 0 {
                    -220.0f32
                } else {
                    -180.0f32
                }),
        );
        self.put_f32(
            facing + field::Vec4_x,
            self.angleSin(self.wrapAngle(
                3.1415927410125732f32 + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            )),
        );
        self.put_f32(
            facing + field::Vec4_z,
            self.angleCos(self.wrapAngle(
                3.1415927410125732f32 + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            )),
        );
        self.put_f32(
            facing + field::Vec4_y,
            self.put_f32(facing + field::Vec4_w, 0.0f32),
        );
        distance = 50.0f32
            + self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
        contact = 0;
        self.defaultVector(ray2);
        dst2 = ray2;
        src2 = facing;
        self.scaleXYZ(dst2, distance, src2);
        if (self.traceTerrain(start, ray2, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if 0 != 0 {
                self.getFaceNormal(0, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 1 {
            if !(contact != 0) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000) != 0
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                if self.i16(actor + field::Actor_wallSteps) != 0 {
                    self.put_i8(actor + field::Actor_wallBlocked, 10);
                    return 0;
                }
                return 3;
            }
        }
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 60.0f32,
        );
        distance = 1.2000000476837158f32 * self.f32((actor + 80) + field::Actor_radius);
        contact = 0;
        self.defaultVector(ray3);
        dst3 = ray3;
        src3 = facing;
        self.scaleXYZ(dst3, distance, src3);
        if (self.traceTerrain(start, ray3, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if frontNormal != 0 {
                self.getFaceNormal(frontNormal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 1 {
            if !(contact != 0) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000) != 0
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                return 3;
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
        self.defaultVector(ray4);
        dst4 = ray4;
        src4 = facing;
        self.scaleXYZ(dst4, distance, src4);
        if (self.traceTerrain(start, ray4, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if backNormal != 0 {
                self.getFaceNormal(backNormal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                trailing + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                trailing + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                trailing + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if !(contact != 0) {
            dst5 = backNormal;
            src5 = facing;
            self.scaleXYZ(dst5, -1.0f32, src5);
            radius = self.f32((actor + 80) + field::Actor_radius);
            offset = trailing;
            self.scaleXYZ(offset, radius, backNormal);
            self.subtractVector(trailing, start, trailing);
        }
        angle = self.bearing(
            self.f32(frontNormal + field::Vec4_x),
            self.f32(frontNormal + field::Vec4_z),
        );
        distance = self.wrapAngle(
            angle
                - self.bearing(
                    self.f32(backNormal + field::Vec4_x),
                    self.f32(backNormal + field::Vec4_z),
                ),
        );
        if self.absoluteFloat(distance) > (48.0f32 * 0.01745329238474369f32) {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            if self.i16(actor + field::Actor_wallSteps) != 0 {
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            return 3;
        }
        yaw = self.bearing(
            self.f32(trailing + field::Vec4_x) - self.f32(leading + field::Vec4_x),
            self.f32(trailing + field::Vec4_z) - self.f32(leading + field::Vec4_z),
        );
        angle = self.wrapAngle(
            (3.1415927410125732f32
                + self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ))
                - yaw,
        );
        yaw = if angle < 0.0f32 {
            self.wrapAngle(yaw - 1.5707963705062866f32)
        } else {
            self.wrapAngle(1.5707963705062866f32 + yaw)
        };
        if self.absoluteFloat(self.wrapAngle(
            (yaw - 3.1415927410125732f32)
                - self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
        )) > (60.0f32 * 0.01745329238474369f32)
        {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            if self.i16(actor + field::Actor_wallSteps) != 0 {
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            return 3;
        }
        self.put_f32(actor + field::Actor_wallContactYaw, yaw);
        self.put_f32(
            actor + field::Actor_wallContactYaw,
            self.wrapAngle(3.1415927410125732f32 + yaw),
        );
        self.put_f32(
            actor + field::Actor_wallTargetYaw,
            self.f32(actor + field::Actor_wallContactYaw),
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.f32(actor + field::Actor_wallContactYaw),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.put_f32(
            leading + field::Vec4_x,
            (self.f32(leading + field::Vec4_x) + self.f32(trailing + field::Vec4_x)) / 2.0f32,
        );
        self.put_f32(
            leading + field::Vec4_z,
            (self.f32(leading + field::Vec4_z) + self.f32(trailing + field::Vec4_z)) / 2.0f32,
        );
        {
            let place = leading + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ) * self.angleSin(yaw)),
            );
        };
        {
            let place = leading + field::Vec4_z;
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
            self.f32(leading + field::Vec4_x)
                - self.f32((actor + field::Actor_previousPosition) + field::Vec4_x),
        );
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_z,
            self.f32(leading + field::Vec4_z)
                - self.f32((actor + field::Actor_previousPosition) + field::Vec4_z),
        );
        if self.dotXYZ(travel, actor + field::Actor_displacement) < 0.0f32 {
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_x,
                2.0f32 * self.f32(travel + field::Vec4_x),
            );
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_z,
                2.0f32 * self.f32(travel + field::Vec4_z),
            );
        } else if (1.100000023841858f32 * step)
            < (self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
                + self.squareRoot(
                    (self.f32((actor + field::Actor_displacement) + field::Vec4_x)
                        * self.f32((actor + field::Actor_displacement) + field::Vec4_x))
                        + (self.f32((actor + field::Actor_displacement) + field::Vec4_z)
                            * self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
                ))
        {
            self.normalizeInPlace(actor + field::Actor_displacement);
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        * (step
                            - self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_bodyRadius,
                            )),
                );
            };
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        * (step
                            - self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_bodyRadius,
                            )),
                );
            };
        }
        if !(blocked != 0) {
            step = step + 40.0f32;
            self.put_f32(
                start + field::Vec4_x,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + (self.f32(travel + field::Vec4_x) * step),
            );
            self.put_f32(
                start + field::Vec4_z,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + (self.f32(travel + field::Vec4_z) * step),
            );
            reach = 2.5f32
                * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
            contact = 0;
            self.defaultVector(ray5);
            dst6 = ray5;
            src6 = facing;
            self.scaleXYZ(dst6, reach, src6);
            if (self.traceTerrain(start, ray5, hit, 0x840000, 0, 0) != 0)
                && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
            {
                if 0 != 0 {
                    self.getFaceNormal(0, hit + field::TerrainHit_face);
                }
                self.put_f32(
                    leading + field::Vec4_x,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
                );
                self.put_f32(
                    leading + field::Vec4_y,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                );
                self.put_f32(
                    leading + field::Vec4_z,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
                );
                if 0 != 0 {
                    distance = self.f32(hit + field::TerrainHit_distance);
                }
                contact = 2;
            }
            self.put_i8(actor + field::Actor_wallTurned, contact as i8);
            if self.i8(actor + field::Actor_wallTurned) != 0 {
                self.put_i16(actor + field::Actor_wallSteps, 0);
            } else if (self.i16(actor + field::Actor_wallSteps) as i32) < 100 {
                self.put_i16(
                    actor + field::Actor_wallSteps,
                    self.i16(actor + field::Actor_wallSteps).wrapping_add(1),
                );
            }
        }
        self.put_i8(actor + field::Actor_wallBlocked, 0);
        0
    }
    pub(crate) fn followWall(&self, actor: i32) -> i32 {
        let locals = self.locals(448);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let leading = locals.at(256);
        let trailing = locals.at(272);
        let start = locals.at(288);
        let frontNormal = locals.at(304);
        let backNormal = locals.at(320);
        let facing = locals.at(336);
        let travel = locals.at(352);
        let mut angle: f32 = 0.0f32;
        let mut step: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut blocked: i32 = 0;
        let mut contact: i32 = 0;
        let mut out: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let ray = locals.at(368);
        let mut dst: i32 = 0;
        let mut src: i32 = 0;
        let ray2 = locals.at(384);
        let mut dst2: i32 = 0;
        let mut src2: i32 = 0;
        let ray3 = locals.at(400);
        let mut dst3: i32 = 0;
        let mut src3: i32 = 0;
        let ray4 = locals.at(416);
        let mut dst4: i32 = 0;
        let mut src4: i32 = 0;
        let mut dst5: i32 = 0;
        let mut src5: i32 = 0;
        let mut radius: f32 = 0.0f32;
        let mut offset: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let ray5 = locals.at(432);
        let mut dst6: i32 = 0;
        let mut src6: i32 = 0;
        distance = 0.0f32;
        blocked = 0;
        self.defaultVector(delta);
        self.defaultVector(leading);
        self.defaultVector(trailing);
        self.defaultVector(start);
        self.defaultVector(frontNormal);
        self.defaultVector(backNormal);
        self.defaultVector(facing);
        self.defaultVector(travel);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        out = travel;
        self.normalizeXYZ(out, delta);
        if (0.0f32 == self.f32(travel + field::Vec4_x))
            && (0.0f32 == self.f32(travel + field::Vec4_z))
        {
            return 0;
        }
        self.put_f32(
            travel + field::Vec4_x,
            -self.angleSin(self.f32(actor + field::Actor_wallMoveYaw)),
        );
        self.put_f32(
            travel + field::Vec4_z,
            -self.angleCos(self.f32(actor + field::Actor_wallMoveYaw)),
        );
        step = 50.0f32
            + self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        contact = 0;
        self.defaultVector(ray);
        dst = ray;
        src = travel;
        self.scaleXYZ(dst, 40.0f32 + step, src);
        if (self.traceTerrain(start, ray, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if 0 != 0 {
                self.getFaceNormal(0, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 1 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 0 {
            if (distance < (5.0f32 + step)) && (contact != 1) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                return 3;
            }
            blocked = 1;
        }
        self.put_f32(
            delta + field::Vec4_x,
            0.8600000143051147f32 * (self.f32(travel + field::Vec4_x) * step),
        );
        self.put_f32(
            delta + field::Vec4_z,
            0.8600000143051147f32 * (self.f32(travel + field::Vec4_z) * step),
        );
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(delta + field::Vec4_x)
                        + self.f32((actor + field::Actor_displacement) + field::Vec4_x)),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (self.f32(delta + field::Vec4_z)
                        + self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
            );
        };
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_y)
                + (if self.isProfile30(actor) != 0 {
                    -220.0f32
                } else {
                    -180.0f32
                }),
        );
        self.put_f32(
            facing + field::Vec4_x,
            self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            facing + field::Vec4_z,
            self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            facing + field::Vec4_y,
            self.put_f32(facing + field::Vec4_w, 0.0f32),
        );
        distance = 50.0f32
            + self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
        contact = 0;
        self.defaultVector(ray2);
        dst2 = ray2;
        src2 = facing;
        self.scaleXYZ(dst2, distance, src2);
        if (self.traceTerrain(start, ray2, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if 0 != 0 {
                self.getFaceNormal(0, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 1 {
            if !(contact != 0) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000) != 0
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                if self.i16(actor + field::Actor_wallSteps) != 0 {
                    self.put_i8(actor + field::Actor_wallBlocked, 10);
                    return 0;
                }
                return 3;
            }
        }
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 60.0f32,
        );
        distance = 1.2000000476837158f32 * self.f32((actor + 80) + field::Actor_radius);
        contact = 0;
        self.defaultVector(ray3);
        dst3 = ray3;
        src3 = facing;
        self.scaleXYZ(dst3, distance, src3);
        if (self.traceTerrain(start, ray3, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if frontNormal != 0 {
                self.getFaceNormal(frontNormal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                leading + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                leading + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                leading + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if contact != 1 {
            if !(contact != 0) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000) != 0
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                return 3;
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
        self.defaultVector(ray4);
        dst4 = ray4;
        src4 = facing;
        self.scaleXYZ(dst4, distance, src4);
        if (self.traceTerrain(start, ray4, hit, 0x840000, 0, 0) != 0)
            && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
        {
            if backNormal != 0 {
                self.getFaceNormal(backNormal, hit + field::TerrainHit_face);
            }
            self.put_f32(
                trailing + field::Vec4_x,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
            );
            self.put_f32(
                trailing + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            self.put_f32(
                trailing + field::Vec4_z,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
            );
            if 0 != 0 {
                distance = self.f32(hit + field::TerrainHit_distance);
            }
            contact = 2;
        }
        if !(contact != 0) {
            dst5 = backNormal;
            src5 = facing;
            self.scaleXYZ(dst5, -1.0f32, src5);
            radius = self.f32((actor + 80) + field::Actor_radius);
            offset = trailing;
            self.scaleXYZ(offset, radius, backNormal);
            self.subtractVector(trailing, start, trailing);
        }
        angle = self.bearing(
            self.f32(frontNormal + field::Vec4_x),
            self.f32(frontNormal + field::Vec4_z),
        );
        distance = self.wrapAngle(
            angle
                - self.bearing(
                    self.f32(backNormal + field::Vec4_x),
                    self.f32(backNormal + field::Vec4_z),
                ),
        );
        if self.absoluteFloat(distance) > (48.0f32 * 0.01745329238474369f32) {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            if self.i16(actor + field::Actor_wallSteps) != 0 {
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            return 3;
        }
        yaw = self.bearing(
            self.f32(trailing + field::Vec4_x) - self.f32(leading + field::Vec4_x),
            self.f32(trailing + field::Vec4_z) - self.f32(leading + field::Vec4_z),
        );
        angle = self.wrapAngle(
            self.f32(((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y)
                - yaw,
        );
        yaw = if angle < 0.0f32 {
            self.wrapAngle(yaw - 1.5707963705062866f32)
        } else {
            self.wrapAngle(1.5707963705062866f32 + yaw)
        };
        if self.absoluteFloat(self.wrapAngle(
            yaw
                - self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
        )) > (60.0f32 * 0.01745329238474369f32)
        {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            if self.i16(actor + field::Actor_wallSteps) != 0 {
                self.put_i8(actor + field::Actor_wallBlocked, 10);
                return 0;
            }
            return 3;
        }
        self.put_f32(actor + field::Actor_wallContactYaw, yaw);
        self.put_f32(
            actor + field::Actor_wallTargetYaw,
            self.f32(actor + field::Actor_wallContactYaw),
        );
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.f32(actor + field::Actor_wallContactYaw),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.put_f32(
            leading + field::Vec4_x,
            (self.f32(leading + field::Vec4_x) + self.f32(trailing + field::Vec4_x)) / 2.0f32,
        );
        self.put_f32(
            leading + field::Vec4_z,
            (self.f32(leading + field::Vec4_z) + self.f32(trailing + field::Vec4_z)) / 2.0f32,
        );
        {
            let place = leading + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ) * self.angleSin(self.f32(actor + field::Actor_wallContactYaw))),
            );
        };
        {
            let place = leading + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ) * self.angleCos(self.f32(actor + field::Actor_wallContactYaw))),
            );
        };
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_x,
            self.f32(leading + field::Vec4_x)
                - self.f32((actor + field::Actor_previousPosition) + field::Vec4_x),
        );
        self.put_f32(
            (actor + field::Actor_displacement) + field::Vec4_z,
            self.f32(leading + field::Vec4_z)
                - self.f32((actor + field::Actor_previousPosition) + field::Vec4_z),
        );
        if self.dotXYZ(travel, actor + field::Actor_displacement) < 0.0f32 {
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_x,
                2.0f32 * self.f32(travel + field::Vec4_x),
            );
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_z,
                2.0f32 * self.f32(travel + field::Vec4_z),
            );
        } else if (1.100000023841858f32 * step)
            < (self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
                + self.squareRoot(
                    (self.f32((actor + field::Actor_displacement) + field::Vec4_x)
                        * self.f32((actor + field::Actor_displacement) + field::Vec4_x))
                        + (self.f32((actor + field::Actor_displacement) + field::Vec4_z)
                            * self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
                ))
        {
            self.normalizeInPlace(actor + field::Actor_displacement);
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        * (step
                            - self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_bodyRadius,
                            )),
                );
            };
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        * (step
                            - self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_bodyRadius,
                            )),
                );
            };
        }
        if !(blocked != 0) {
            step = step + 40.0f32;
            self.put_f32(
                start + field::Vec4_x,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + (self.f32(travel + field::Vec4_x) * step),
            );
            self.put_f32(
                start + field::Vec4_z,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + (self.f32(travel + field::Vec4_z) * step),
            );
            reach = 2.5f32
                * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
            contact = 0;
            self.defaultVector(ray5);
            dst6 = ray5;
            src6 = facing;
            self.scaleXYZ(dst6, reach, src6);
            if (self.traceTerrain(start, ray5, hit, 0x840000, 0, 0) != 0)
                && !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 4) != 0)
            {
                if 0 != 0 {
                    self.getFaceNormal(0, hit + field::TerrainHit_face);
                }
                self.put_f32(
                    leading + field::Vec4_x,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
                );
                self.put_f32(
                    leading + field::Vec4_y,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                );
                self.put_f32(
                    leading + field::Vec4_z,
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
                );
                if 0 != 0 {
                    distance = self.f32(hit + field::TerrainHit_distance);
                }
                contact = 2;
            }
            self.put_i8(actor + field::Actor_wallTurned, contact as i8);
            if self.i8(actor + field::Actor_wallTurned) != 0 {
                self.put_i16(actor + field::Actor_wallSteps, 0);
            } else if (self.i16(actor + field::Actor_wallSteps) as i32) < 100 {
                self.put_i16(
                    actor + field::Actor_wallSteps,
                    self.i16(actor + field::Actor_wallSteps).wrapping_add(1),
                );
            }
        }
        self.put_i8(actor + field::Actor_wallBlocked, 0);
        0
    }
}

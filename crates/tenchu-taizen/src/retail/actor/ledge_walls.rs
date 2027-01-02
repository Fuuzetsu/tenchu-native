use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn climbHeightAdjustment(&self, actor: i32) -> f32 {
        let adjustment: f32 = 0.0f32;
        adjustment
    }
    pub(crate) fn resolveLedgeWalls(&self, actor: i32, position: i32) -> i32 {
        let locals = self.locals(1152);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let side = locals.at(288);
        let start = locals.at(304);
        let forward = locals.at(320);
        let first = locals.at(336);
        let firstNormal = locals.at(352);
        let secondNormal = locals.at(368);
        let contacts = locals.at(384);
        let mut reach: f32 = 0.0f32;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut distanceSquared: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut sideAngle: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut right: i32 = 0;
        let mut out: i32 = 0;
        let mut ray: i32 = 0;
        let mut direction: i32 = 0;
        let mut contact: i32 = 0;
        let mut offset: f32 = 0.0f32;
        let mut inset: f32 = 0.0f32;
        let mut lift: f32 = 0.0f32;
        let mut depth: f32 = 0.0f32;
        let mut scale: f32 = 0.0f32;
        let mut tangent: f32 = 0.0f32;
        let mut collisions: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(side);
        self.defaultVector(start);
        self.defaultVector(forward);
        self.defaultVector(first);
        self.defaultVector(firstNormal);
        self.defaultVector(secondNormal);
        if (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            && (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_z))
        {
            return 0;
        }
        {
            let place = actor + field::Actor_ledgeFlags;
            self.put_u16(place, ((self.u16(place) as i32) | 32) as u16);
        };
        minX = {
            minZ = {
                maxX = {
                    maxZ = 0.0f32;
                    maxZ
                };
                maxX
            };
            minZ
        };
        self.zeroVector(actor + field::Actor_wallNormal);
        if self.i32(actor + field::Actor_motion) == 96 {
            sideAngle = self.wrapAngle(
                self.f32((actor + field::Actor_rotation) + field::Vec4_y) - 1.5707963705062866f32,
            );
            self.put_f32(side + field::Vec4_x, self.angleSin(sideAngle));
            self.put_f32(side + field::Vec4_z, self.angleCos(sideAngle));
            right = 0;
        } else {
            sideAngle = self.wrapAngle(
                1.5707963705062866f32 + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
            self.put_f32(side + field::Vec4_x, self.angleSin(sideAngle));
            self.put_f32(side + field::Vec4_z, self.angleCos(sideAngle));
            right = 1;
        }
        self.put_f32(
            side + field::Vec4_y,
            self.put_f32(side + field::Vec4_w, 0.0f32),
        );
        reach = self.f32((actor + 80) + field::Actor_radius)
            + self.squareRoot(
                (self.f32((actor + field::Actor_displacement) + field::Vec4_x)
                    * self.f32((actor + field::Actor_displacement) + field::Vec4_x))
                    + (self.f32((actor + field::Actor_displacement) + field::Vec4_z)
                        * self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
            );
        ray = delta;
        direction = side;
        self.scaleXYZ(ray, -reach, direction);
        self.storeVector(start, position);
        self.put_f32(
            start + field::Vec4_y,
            (140.0f32 + self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                - self.climbHeightAdjustment(actor),
        );
        self.put_f32(
            delta + field::Vec4_y,
            -(170.0f32 - self.climbHeightAdjustment(actor)),
        );
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                if self.f32(normal + field::Vec4_y) < 0.6000000238418579f32 {
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                    return 0;
                }
                yaw = self.bearing(
                    self.f32(normal + field::Vec4_x),
                    self.f32(normal + field::Vec4_z),
                );
                if self.absoluteFloat(
                    self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) - yaw),
                ) > (3.1415927410125732f32 / 4.0f32)
                {
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                    return 0;
                }
            }
            reach = reach * reach;
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = contacts + i * 48;
                self.copyTerrainFace(
                    hit + field::TerrainHit_otherFace,
                    self.i32(contact + field::Contact_triangle),
                );
                distanceSquared = self.distanceSquaredXZ(start, contact + field::Contact_point);
                if distanceSquared < reach {
                    self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                    if self.f32(normal + field::Vec4_y) < 0.6000000238418579f32 {
                        yaw = self.bearing(
                            self.f32(normal + field::Vec4_x),
                            self.f32(normal + field::Vec4_z),
                        );
                        if self.absoluteFloat(self.wrapAngle(
                            (self.bearing(
                                self.f32((actor + field::Actor_displacement) + field::Vec4_x),
                                self.f32((actor + field::Actor_displacement) + field::Vec4_z),
                            ) - yaw)
                                - 3.1415927410125732f32,
                        )) < (3.1415927410125732f32 / 4.0f32)
                        {
                            self.put_f32(
                                (actor + field::Actor_displacement) + field::Vec4_x,
                                0.0f32,
                            );
                            self.put_f32(
                                (actor + field::Actor_displacement) + field::Vec4_z,
                                0.0f32,
                            );
                            return 0;
                        }
                    }
                    offset = self.f32((actor + 80) + field::Actor_radius)
                        - self.squareRoot(distanceSquared);
                    push = self.f32(normal + field::Vec4_x) * offset;
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * offset;
                    if minZ > push {
                        minZ = push;
                    } else if maxZ < push {
                        maxZ = push;
                    }
                    self.addWallNormal(actor, normal);
                    collisions = collisions.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        if collisions != 0 {
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_x;
                self.put_f32(place, self.f32(place) + (minX + maxX));
            };
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_z;
                self.put_f32(place, self.f32(place) + (minZ + maxZ));
            };
        }
        self.put_f32(
            forward + field::Vec4_x,
            -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            forward + field::Vec4_z,
            -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            forward + field::Vec4_y,
            self.put_f32(forward + field::Vec4_w, 0.0f32),
        );
        lift = 40.0f32;
        depth = 90.0f32;
        scale = 1.0f32;
        out = start;
        self.addVector(
            out,
            (actor + field::Actor_model) + field::ActorModel_position,
            actor + field::Actor_displacement,
        );
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - self.climbHeightAdjustment(actor));
        };
        inset = if ((self.u16(actor + field::Actor_ledgeFlags) as i32) & 128) != 0 {
            12.5f32
        } else {
            25.0f32
        };
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (scale * (self.f32(forward + field::Vec4_x) * inset)),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place) + (scale * (self.f32(forward + field::Vec4_z) * inset)),
            );
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - lift);
        };
        self.put_f32(
            delta + field::Vec4_x,
            7.0f32 * self.f32(forward + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            7.0f32 * self.f32(forward + field::Vec4_z),
        );
        self.put_f32(delta + field::Vec4_y, depth);
        self.put_f32(delta + field::Vec4_w, 0.0f32);
        if self.traceTerrain(start, delta, hit, 0x20000, 0, 1) != 0 {
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x10000) != 0 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                self.put_f32(
                    (actor + field::Actor_wallNormal) + field::Vec4_x,
                    self.f32(side + field::Vec4_x),
                );
                self.put_f32(
                    (actor + field::Actor_wallNormal) + field::Vec4_z,
                    self.f32(side + field::Vec4_z),
                );
                return 3;
            }
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) | 64) as u16);
            };
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_y,
                if self.u8(actor + field::Actor_ledgeSide) != 0 {
                    0.0f32
                } else {
                    self.f32((hit + field::TerrainHit_point) + field::Vec4_y)
                        - self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_y,
                        )
                },
            );
            if (self.simpleLedgeFace(hit + field::TerrainHit_face) != 0)
                || (((self.u16(actor + field::Actor_ledgeFlags) as i32) & 256) != 0)
            {
                reach = 80.0f32 + self.f32((actor + 80) + field::Actor_radius);
                self.put_f32(
                    delta + field::Vec4_x,
                    self.f32(forward + field::Vec4_x) * reach,
                );
                self.put_f32(
                    delta + field::Vec4_z,
                    self.f32(forward + field::Vec4_z) * reach,
                );
                self.put_f32(
                    delta + field::Vec4_y,
                    self.put_f32(delta + field::Vec4_w, 0.0f32),
                );
                self.put_f32(
                    start + field::Vec4_x,
                    (self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_x,
                    ) + (0.800000011920929f32
                        * (self.f32(side + field::Vec4_x)
                            * self.f32((actor + 80) + field::Actor_radius))))
                        - (40.0f32 * self.f32(forward + field::Vec4_x)),
                );
                self.put_f32(
                    start + field::Vec4_z,
                    (self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_z,
                    ) + (0.800000011920929f32
                        * (self.f32(side + field::Vec4_z)
                            * self.f32((actor + 80) + field::Actor_radius))))
                        - (40.0f32 * self.f32(forward + field::Vec4_z)),
                );
                self.put_f32(
                    start + field::Vec4_y,
                    30.0f32
                        + self.f32(
                            ((actor + field::Actor_model) + field::ActorModel_position)
                                + field::Vec4_y,
                        ),
                );
                if self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0 {
                    self.getFaceNormal(firstNormal, hit + field::TerrainHit_face);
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
                    self.put_f32(first + field::Vec4_w, 0.0f32);
                    {
                        let place = start + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (0.800000011920929f32
                                    * ((2.0f32 * -self.f32(side + field::Vec4_x))
                                        * self.f32((actor + 80) + field::Actor_radius))),
                        );
                    };
                    {
                        let place = start + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (0.800000011920929f32
                                    * ((2.0f32 * -self.f32(side + field::Vec4_z))
                                        * self.f32((actor + 80) + field::Actor_radius))),
                        );
                    };
                    if self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0 {
                        self.getFaceNormal(secondNormal, hit + field::TerrainHit_face);
                        tangent = self.bearing(
                            self.f32((hit + field::TerrainHit_point) + field::Vec4_x)
                                - self.f32(first + field::Vec4_x),
                            self.f32((hit + field::TerrainHit_point) + field::Vec4_z)
                                - self.f32(first + field::Vec4_z),
                        );
                        self.put_f32(
                            actor + field::Actor_ledgeYaw,
                            if right == 0 {
                                self.wrapAngle(tangent - 1.5707963705062866f32)
                            } else {
                                self.wrapAngle(1.5707963705062866f32 + tangent)
                            },
                        );
                    }
                }
            }
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !512) as u16);
            };
        } else {
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) | 512) as u16);
            };
        }
        {
            let place = actor + field::Actor_ledgeFlags;
            self.put_u16(place, ((self.u16(place) as i32) & !256) as u16);
        };
        0
    }
}

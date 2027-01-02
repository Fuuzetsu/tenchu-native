use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveAirborneWalls(&self, actor: i32, position: i32) -> i32 {
        let locals = self.locals(1152);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let direction = locals.at(288);
        let end = locals.at(304);
        let start = locals.at(320);
        let origin = locals.at(336);
        let contacts = locals.at(352);
        let mut reach: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minY: f32 = 0.0f32;
        let mut maxY: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut lift: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut close: i32 = 0;
        let mut unit: i32 = 0;
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut out3: i32 = 0;
        let mut contact: i32 = 0;
        let mut out4: i32 = 0;
        let mut point: i32 = 0;
        let mut contact2: i32 = 0;
        let mut result: i32 = 0;
        let mut collisions: i32 = 0;
        let mut walls: i32 = 0;
        let mut ceilings: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(direction);
        self.defaultVector(end);
        self.defaultVector(start);
        self.defaultVector(origin);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x4000000000);
        };
        self.zeroVector(actor + field::Actor_wallNormal);
        self.put_f32(
            actor + field::Actor_ceilingContactY,
            self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                    + field::Vec4_y,
            ),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        self.put_f32(
            delta + field::Vec4_x,
            1.5f32 * self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            1.5f32 * self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        if (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            && (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_z))
        {
            reach = self.f32((actor + 80) + field::Actor_radius);
            if reach
                > self
                    .f32((actor + field::Actor_displacement) + field::Vec4_y)
                    .abs()
            {
                reach = self
                    .f32((actor + field::Actor_displacement) + field::Vec4_y)
                    .abs();
            }
            self.put_f32(
                direction + field::Vec4_x,
                -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(
                direction + field::Vec4_z,
                -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(
                direction + field::Vec4_y,
                self.put_f32(direction + field::Vec4_w, 0.0f32),
            );
        } else {
            reach = self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
            if reach
                > self
                    .f32((actor + field::Actor_displacement) + field::Vec4_y)
                    .abs()
            {
                reach = self
                    .f32((actor + field::Actor_displacement) + field::Vec4_y)
                    .abs();
            }
            reach = reach + self.f32((actor + 80) + field::Actor_radius);
            unit = direction;
            self.normalizeXYZ(unit, delta);
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32 {
            minX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
            maxX = 0.0f32;
        } else {
            minX = 0.0f32;
            maxX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) < 0.0f32 {
            minY = self.f32((actor + field::Actor_displacement) + field::Vec4_y);
            maxY = 0.0f32;
        } else {
            minY = 0.0f32;
            maxY = self.f32((actor + field::Actor_displacement) + field::Vec4_y);
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32 {
            minZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
            maxZ = 0.0f32;
        } else {
            minZ = 0.0f32;
            maxZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
        }
        out = delta;
        self.scaleXYZ(out, reach, direction);
        self.put_f32(delta + field::Vec4_w, 0.0f32);
        self.storeVector(start, position);
        height = if (self.u64(actor + field::Actor_actionFlags) & 128) != 0 {
            50.0f32
        } else {
            30.0f32
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + ((self.f32((actor + 80) + field::Actor_radius)
                        - self
                            .absoluteFloat(self.f32((actor + 80) + field::Actor_collisionOffset)))
                        - height),
            );
        };
        out2 = delta;
        self.scaleXYZ(out2, reach, direction);
        self.put_f32(delta + field::Vec4_y, -20.0f32);
        lift = if self.f32((actor + 80) + field::Actor_radius) > 60.0f32 {
            self.f32((actor + 80) + field::Actor_radius)
        } else {
            60.0f32
        };
        limit = 1.0f32 + (self.f32(position + field::Vec4_y) - lift);
        if self.f32(start + field::Vec4_y) < limit {
            {
                let place = delta + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place) + (self.f32(start + field::Vec4_y) - limit),
                );
            };
            self.put_f32(start + field::Vec4_y, limit);
        }
        self.put_f32(
            origin + field::Vec4_x,
            self.f32(start + field::Vec4_x)
                - (0.5f32 * (self.f32(direction + field::Vec4_x) * reach)),
        );
        self.put_f32(
            origin + field::Vec4_z,
            self.f32(start + field::Vec4_z)
                - (0.5f32 * (self.f32(direction + field::Vec4_z) * reach)),
        );
        self.put_f32(origin + field::Vec4_y, self.f32(start + field::Vec4_y));
        self.put_f32(origin + field::Vec4_w, 0.0f32);
        if self.traceTerrainContacts(
            origin,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            1,
        ) != 0
        {
            out3 = end;
            self.addVector(out3, start, actor + field::Actor_displacement);
            if self.i16(hit + field::TerrainHit_count) != 0 {
                if self.f32(hit + field::TerrainHit_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    close = 1;
                } else {
                    distance = self
                        .squareRoot(self.distanceSquaredXYZ(hit + field::TerrainHit_point, end));
                    if distance >= self.f32((actor + 80) + field::Actor_radius) {
                        close = 0;
                    } else {
                        close = 1
                    }
                }
                if close != 0 {
                    self.getFaceNormal(normal, hit + field::TerrainHit_face);
                    if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 32)
                        != 0
                    {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 4096);
                        };
                    }
                    if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x8000)
                        != 0
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x20000);
                        };
                    }
                    if self.f32(normal + field::Vec4_y) > 0.699999988079071f32 {
                        self.put_f32(
                            actor + field::Actor_ceilingContactY,
                            self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
                        );
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x10000);
                        };
                        ceilings = ceilings.wrapping_add(1);
                    } else {
                        self.addWallNormal(actor, normal);
                        walls = walls.wrapping_add(1);
                    }
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(hit + field::TerrainHit_distance);
                    push = self.f32(normal + field::Vec4_x) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_x;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_y) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minY > push {
                        minY = push;
                    } else if maxY < push {
                        maxY = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_z;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minZ > push {
                        minZ = push;
                    } else if maxZ < push {
                        maxZ = push;
                    }
                    collisions = collisions.wrapping_add(1);
                }
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
                } else {
                    distance = self
                        .squareRoot(self.distanceSquaredXYZ(contact + field::Contact_point, end));
                    if distance >= self.f32((actor + 80) + field::Actor_radius) {
                        i = i.wrapping_add(1);
                        continue 'cycle1;
                    }
                    distance = self.f32((actor + 80) + field::Actor_radius) - distance;
                }
                self.copyTerrainFace(
                    hit + field::TerrainHit_otherFace,
                    self.i32(contact + field::Contact_triangle),
                );
                if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags) & 32)
                    != 0
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                }
                if (self.u32((hit + field::TerrainHit_otherFace) + field::TerrainFace_tags)
                    & 0x8000)
                    != 0
                {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
                }
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if self.f32(normal + field::Vec4_y) > 0.699999988079071f32 {
                    self.put_f32(
                        actor + field::Actor_ceilingContactY,
                        self.f32((contact + field::Contact_point) + field::Vec4_y),
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x10000);
                    };
                    ceilings = ceilings.wrapping_add(1);
                } else {
                    self.addWallNormal(actor, normal);
                    walls = walls.wrapping_add(1);
                }
                push = self.f32(normal + field::Vec4_x) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_x;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minX > push {
                    minX = push;
                } else if maxX < push {
                    maxX = push;
                }
                push = self.f32(normal + field::Vec4_y) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_y;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minY > push {
                    minY = push;
                } else if maxY < push {
                    maxY = push;
                }
                push = self.f32(normal + field::Vec4_z) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_z;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minZ > push {
                    minZ = push;
                } else if maxZ < push {
                    maxZ = push;
                }
                collisions = collisions.wrapping_add(1);
                i = i.wrapping_add(1);
            }
        }
        self.storeVector(start, position);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - lift);
        };
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(
                delta + field::Vec4_z,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(
            delta + field::Vec4_y,
            lift + self.f32((actor + field::Actor_displacement) + field::Vec4_y),
        );
        if self.f32(delta + field::Vec4_y) < reach {
            self.put_f32(delta + field::Vec4_y, reach);
        }
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            actor + field::Actor_ground,
            0x860000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            1,
        ) != 0
        {
            out4 = end;
            self.addVector(out4, start, actor + field::Actor_displacement);
            if self.i16((actor + field::Actor_ground) + field::TerrainHit_count) != 0 {
                if (self.u32(
                    ((actor + field::Actor_ground) + field::TerrainHit_face)
                        + field::TerrainFace_tags,
                ) & 32)
                    != 0
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                }
                if self.f32((actor + field::Actor_ground) + field::TerrainHit_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32((actor + field::Actor_ground) + field::TerrainHit_distance);
                    close = 1;
                } else {
                    distance = self.squareRoot(self.distanceSquaredXYZ(
                        (actor + field::Actor_ground) + field::TerrainHit_point,
                        end,
                    ));
                    if distance >= self.f32((actor + 80) + field::Actor_radius) {
                        close = 0;
                    } else {
                        distance = self.f32((actor + 80) + field::Actor_radius) - distance;
                        close = 1;
                    }
                }
                if close != 0 {
                    if (self.u32(
                        ((actor + field::Actor_ground) + field::TerrainHit_face)
                            + field::TerrainFace_tags,
                    ) & 32)
                        != 0
                    {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 4096);
                        };
                    }
                    if (self.u32(
                        ((actor + field::Actor_ground) + field::TerrainHit_face)
                            + field::TerrainFace_tags,
                    ) & 0x8000)
                        != 0
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x20000);
                        };
                    }
                    self.getFaceNormal(
                        normal,
                        (actor + field::Actor_ground) + field::TerrainHit_face,
                    );
                    push = self.f32(normal + field::Vec4_x) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_x;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_y) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minY > push {
                        minY = push;
                    } else if maxY < push {
                        maxY = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * distance;
                    if 1 != 0 {
                        {
                            let place = end + field::Vec4_z;
                            self.put_f32(place, self.f32(place) + push);
                        };
                    }
                    if minZ > push {
                        minZ = push;
                    } else if maxZ < push {
                        maxZ = push;
                    }
                    self.addWallNormal(actor, normal);
                    if (self.u32(
                        ((actor + field::Actor_ground) + field::TerrainHit_face)
                            + field::TerrainFace_tags,
                    ) & 0x20000)
                        != 0
                    {
                        point = actor + field::Actor_airborneGroundPoint;
                        self.storeVector(
                            point,
                            (actor + field::Actor_ground) + field::TerrainHit_point,
                        );
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x8000000000);
                        };
                        self.put_u8(
                            actor + field::Actor_terrainIndex,
                            (self
                                .u32(
                                    ((actor + field::Actor_ground) + field::TerrainHit_face)
                                        + field::TerrainFace_tags,
                                )
                                .wrapping_shr(8)
                                & 7) as u8,
                        );
                    }
                    collisions = collisions.wrapping_add(1);
                }
            }
            i = 0;
            'cycle2: while i < self.i32(count) {
                contact2 = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact2 + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact2 + field::Contact_distance);
                } else {
                    distance = self
                        .squareRoot(self.distanceSquaredXYZ(contact2 + field::Contact_point, end));
                    if distance >= self.f32((actor + 80) + field::Actor_radius) {
                        i = i.wrapping_add(1);
                        continue 'cycle2;
                    }
                    distance = self.f32((actor + 80) + field::Actor_radius) - distance;
                }
                self.copyTerrainFace(
                    (actor + field::Actor_ground) + field::TerrainHit_otherFace,
                    self.i32(contact2 + field::Contact_triangle),
                );
                if (self.u32(
                    ((actor + field::Actor_ground) + field::TerrainHit_otherFace)
                        + field::TerrainFace_tags,
                ) & 32)
                    != 0
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                }
                if (self.u32(
                    ((actor + field::Actor_ground) + field::TerrainHit_otherFace)
                        + field::TerrainFace_tags,
                ) & 0x8000)
                    != 0
                {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 0x20000);
                    };
                }
                self.getFaceNormal(
                    normal,
                    (actor + field::Actor_ground) + field::TerrainHit_otherFace,
                );
                self.addWallNormal(actor, normal);
                if (self.u32(
                    ((actor + field::Actor_ground) + field::TerrainHit_otherFace)
                        + field::TerrainFace_tags,
                ) & 0x840000)
                    != 0
                {
                    walls = walls.wrapping_add(1);
                }
                push = self.f32(normal + field::Vec4_x) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_x;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minX > push {
                    minX = push;
                } else if maxX < push {
                    maxX = push;
                }
                push = self.f32(normal + field::Vec4_y) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_y;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minY > push {
                    minY = push;
                } else if maxY < push {
                    maxY = push;
                }
                push = self.f32(normal + field::Vec4_z) * distance;
                if 0 != 0 {
                    {
                        let place = end + field::Vec4_z;
                        self.put_f32(place, self.f32(place) + push);
                    };
                }
                if minZ > push {
                    minZ = push;
                } else if maxZ < push {
                    maxZ = push;
                }
                self.addWallNormal(actor, normal);
                collisions = collisions.wrapping_add(1);
                i = i.wrapping_add(1);
            }
        }
        if collisions != 0 {
            result = 16;
            if walls != 0 {
                result = result | 3;
            }
            if ceilings != 0 {
                result = result | 4;
            }
            if (minX < -0.0f32) && (maxX > 0.0f32) {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_x,
                    0.5f32 * (minX + maxX),
                );
            } else {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_x,
                    minX + maxX,
                );
            }
            if (minZ < -0.0f32) && (maxZ > 0.0f32) {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_z,
                    0.5f32 * (minZ + maxZ),
                );
            } else {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_z,
                    minZ + maxZ,
                );
            }
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_y,
                minY + maxY,
            );
            return result;
        }
        0
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveEnemyWalls(&self, actor: i32, position: i32) -> i32 {
        let locals = self.locals(1152);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let direction = locals.at(288);
        let end = locals.at(304);
        let start = locals.at(320);
        let contacts = locals.at(336);
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut moving: i32 = 0;
        let mut unit: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut contact: i32 = 0;
        let mut collisions: i32 = 0;
        let mut highCorners: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(direction);
        self.defaultVector(start);
        self.zeroVector(actor + field::Actor_wallNormal);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        if (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            && (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_z))
        {
            distance = self.f32((actor + 80) + field::Actor_radius);
            self.put_f32(
                direction + field::Vec4_x,
                -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(
                direction + field::Vec4_z,
                -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            moving = 0;
        } else {
            distance = self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
            moving = !(distance < 4.0f32) as i32;
            distance = distance + self.f32((actor + 80) + field::Actor_radius);
            unit = direction;
            self.normalizeXYZ(unit, delta);
        }
        reach = if (self.u64(actor + field::Actor_actionFlags) & 0x30e410) != 0 {
            0.0f32
        } else {
            50.0f32
        };
        reach = reach + distance;
        out = delta;
        self.scaleXYZ(out, reach, direction);
        if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32 {
            minX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
            maxX = 0.0f32;
        } else {
            minX = 0.0f32;
            maxX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32 {
            minZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
            maxZ = 0.0f32;
        } else {
            minZ = 0.0f32;
            maxZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
        }
        self.storeVector(start, position);
        if self.i32(actor + field::Actor_motion) == 98 {
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_position) + field::Vec4_y) - 60.0f32,
            );
        } else {
            {
                let place = start + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (60.0f32 + self.f32((actor + field::Actor_displacement) + field::Vec4_y)),
                );
            };
        }
        self.put_f32(start + field::Vec4_w, 1.0f32);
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
            out2 = end;
            self.addVector(out2, start, actor + field::Actor_displacement);
            if self.i16(hit + field::TerrainHit_count) != 0 {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 16);
                };
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 32) != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                } else {
                    if (self.f32(position + field::Vec4_y)
                        - self.f32(
                            ((hit + field::TerrainHit_face) + field::TerrainFace_a) + field::Vec4_y,
                        ))
                        > 340.0f32
                    {
                        highCorners = highCorners.wrapping_add(1);
                    }
                    if (self.f32(position + field::Vec4_y)
                        - self.f32(
                            ((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y,
                        ))
                        > 340.0f32
                    {
                        highCorners = highCorners.wrapping_add(1);
                    }
                    if (self.f32(position + field::Vec4_y)
                        - self.f32(
                            ((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y,
                        ))
                        > 340.0f32
                    {
                        highCorners = highCorners.wrapping_add(1);
                    }
                    if highCorners >= 2 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 4096);
                        };
                    }
                }
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                self.addWallNormal(actor, normal);
                if distance >= self.f32(hit + field::TerrainHit_distance) {
                    distance = distance - self.f32(hit + field::TerrainHit_distance);
                    push = self.f32(normal + field::Vec4_x) * distance;
                    {
                        let place = end + field::Vec4_x;
                        self.put_f32(place, self.f32(place) + push);
                    };
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * distance;
                    {
                        let place = end + field::Vec4_z;
                        self.put_f32(place, self.f32(place) + push);
                    };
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
                contact = (contacts + field::MovementContacts_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
                } else {
                    if !(moving != 0) {
                        i = i.wrapping_add(1);
                        continue 'cycle1;
                    }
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
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if self.absoluteFloat(self.f32(normal + field::Vec4_y)) < 0.8999999761581421f32 {
                    push = self.f32(normal + field::Vec4_x) * distance;
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * distance;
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
            return 3;
        }
        0
    }
    pub(crate) fn resolvePlayerWalls(&self, actor: i32, position: i32) -> i32 {
        let locals = self.locals(1152);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let direction = locals.at(288);
        let end = locals.at(304);
        let start = locals.at(320);
        let contacts = locals.at(336);
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut moving: i32 = 0;
        let mut unit: i32 = 0;
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut contact: i32 = 0;
        let mut collisions: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(direction);
        self.defaultVector(end);
        self.defaultVector(start);
        self.zeroVector(actor + field::Actor_wallNormal);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        if (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            && (0.0f32 == self.f32((actor + field::Actor_displacement) + field::Vec4_z))
        {
            distance = self.f32((actor + 80) + field::Actor_radius);
            self.put_f32(
                direction + field::Vec4_x,
                -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            self.put_f32(
                direction + field::Vec4_z,
                -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
            moving = 0;
        } else {
            distance = self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
            moving = !(distance < 4.0f32) as i32;
            distance = distance + self.f32((actor + 80) + field::Actor_radius);
            unit = direction;
            self.normalizeXYZ(unit, delta);
        }
        out = delta;
        self.scaleXYZ(out, distance, direction);
        if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32 {
            minX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
            maxX = 0.0f32;
        } else {
            minX = 0.0f32;
            maxX = self.f32((actor + field::Actor_displacement) + field::Vec4_x);
        }
        if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32 {
            minZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
            maxZ = 0.0f32;
        } else {
            minZ = 0.0f32;
            maxZ = self.f32((actor + field::Actor_displacement) + field::Vec4_z);
        }
        self.storeVector(start, position);
        if self.i32(actor + field::Actor_motion) == 98 {
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_position) + field::Vec4_y) - 60.0f32,
            );
        } else {
            {
                let place = start + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (60.0f32 + self.f32((actor + field::Actor_displacement) + field::Vec4_y)),
                );
            };
        }
        self.put_f32(start + field::Vec4_w, 1.0f32);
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
            out2 = end;
            self.addVector(out2, start, actor + field::Actor_displacement);
            if self.i16(hit + field::TerrainHit_count) != 0 {
                distance = distance - self.f32(hit + field::TerrainHit_distance);
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 32) != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                }
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                self.addWallNormal(actor, normal);
                push = self.f32(normal + field::Vec4_x) * distance;
                if minX > push {
                    minX = push;
                } else if maxX < push {
                    maxX = push;
                }
                push = self.f32(normal + field::Vec4_z) * distance;
                if minZ > push {
                    minZ = push;
                } else if maxZ < push {
                    maxZ = push;
                }
                collisions = collisions.wrapping_add(1);
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::MovementContacts_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
                } else {
                    if !(moving != 0) {
                        i = i.wrapping_add(1);
                        continue 'cycle1;
                    }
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
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if self.absoluteFloat(self.f32(normal + field::Vec4_y)) < 0.8999999761581421f32 {
                    push = self.f32(normal + field::Vec4_x) * distance;
                    if minX > push {
                        minX = push;
                    } else if maxX < push {
                        maxX = push;
                    }
                    push = self.f32(normal + field::Vec4_z) * distance;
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
            return 3;
        }
        0
    }
}

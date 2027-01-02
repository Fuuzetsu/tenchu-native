use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveSwimMovement(&self, actor: i32) -> i32 {
        let locals = self.locals(1088);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let start = locals.at(288);
        let contacts = locals.at(304);
        let mut i: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut contact: i32 = 0;
        let mut surface: i8 = 0;
        let mut collisions: i32 = 0;
        let mut result: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(start);
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        out = start;
        self.accumulateVector(out, actor + field::Actor_displacement);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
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
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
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
        reach = self.f32((actor + 80) + field::Actor_radius)
            + self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
        out = delta;
        self.normalizeXYZ(out, delta);
        self.scaleVectorXYZ(delta, reach);
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::WallContacts_hits,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                distance = self.f32((actor + 80) + field::Actor_radius)
                    - self.f32(hit + field::TerrainHit_distance);
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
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
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::WallContacts_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(contact + field::Contact_triangle),
                    );
                    self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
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
                    result = 3;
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
            result = result | 4;
        }
        if self.i32(actor + field::Actor_motion) != 195 {
            self.put_f32(delta + field::Vec4_x, 0.0f32);
            self.put_f32(delta + field::Vec4_y, 120.0f32);
            self.put_f32(delta + field::Vec4_z, 0.0f32);
            self.put_f32(
                normal + field::Vec4_x,
                self.f32((actor + field::Actor_displacement) + field::Vec4_x),
            );
            self.put_f32(
                normal + field::Vec4_y,
                self.put_f32(normal + field::Vec4_w, 0.0f32),
            );
            self.put_f32(
                normal + field::Vec4_z,
                self.f32((actor + field::Actor_displacement) + field::Vec4_z),
            );
            out = normal;
            self.scaleVectorXYZ(out, 8.0f32);
            self.put_f32(
                start + field::Vec4_x,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + self.f32(normal + field::Vec4_x),
            );
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 60.0f32,
            );
            self.put_f32(
                start + field::Vec4_z,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + self.f32(normal + field::Vec4_z),
            );
            if self.traceTerrain(start, delta, hit, 0x20000, 0, 1) != 0 {
                surface = (self
                    .u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                    .wrapping_shr(8)
                    & 7) as i8;
                if (self.terrainType(surface as u8) as i32) != 15 {
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                    result = result | 3;
                    return result;
                }
            }
        }
        result
    }
    pub(crate) fn resolveCrouchMovement(&self, actor: i32) -> i32 {
        let locals = self.locals(1088);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let normal = locals.at(272);
        let start = locals.at(288);
        let contacts = locals.at(304);
        let mut i: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut contact: i32 = 0;
        let mut collisions: i32 = 0;
        let mut result: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(start);
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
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
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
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
        reach = self.f32((actor + 80) + field::Actor_radius)
            + self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
        out = delta;
        self.normalizeXYZ(out, delta);
        self.scaleVectorXYZ(delta, reach);
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::WallContacts_hits,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                distance = self.f32((actor + 80) + field::Actor_radius)
                    - self.f32(hit + field::TerrainHit_distance);
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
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
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::WallContacts_hits) + i * 48;
                if self.f32(contact + field::Contact_distance)
                    < self.f32((actor + 80) + field::Actor_radius)
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(contact + field::Contact_triangle),
                    );
                    self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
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
                    result = 3;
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
            result = result | 3;
        }
        self.put_f32(delta + field::Vec4_x, 0.0f32);
        self.put_f32(delta + field::Vec4_y, 150.0f32);
        self.put_f32(delta + field::Vec4_z, 0.0f32);
        if 0.0f32 != self.f32((actor + field::Actor_displacement) + field::Vec4_x) {
            self.put_f32(
                start + field::Vec4_x,
                (self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + self.f32((actor + field::Actor_displacement) + field::Vec4_x))
                    + (if self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32 {
                        10.0f32
                    } else {
                        -10.0f32
                    }),
            );
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 90.0f32,
            );
            if !(self.traceTerrain(start, delta, hit, 0x20000, 0, 1) != 0)
                && (self.hasSteepDrop(start) != 0)
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                result = result | 1;
            }
        }
        if 0.0f32 != self.f32((actor + field::Actor_displacement) + field::Vec4_z) {
            self.put_f32(
                start + field::Vec4_x,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_x),
            );
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 90.0f32,
            );
            self.put_f32(
                start + field::Vec4_z,
                (self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + self.f32((actor + field::Actor_displacement) + field::Vec4_z))
                    + (if self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32 {
                        10.0f32
                    } else {
                        -10.0f32
                    }),
            );
            if !(self.traceTerrain(start, delta, hit, 0x20000, 0, 1) != 0)
                && (self.hasSteepDrop(start) != 0)
            {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                result = result | 2;
            }
        }
        result
    }
}

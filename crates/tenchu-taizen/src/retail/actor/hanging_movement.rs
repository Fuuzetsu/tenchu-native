use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveHangMovement(&self, actor: i32) -> i32 {
        let locals = self.locals(1088);
        let count = locals.at(0);
        let hit = locals.at(16);
        let start = locals.at(256);
        let delta = locals.at(272);
        let normal = locals.at(288);
        let move_ = locals.at(304);
        let contacts = locals.at(320);
        let mut i: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut push: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut contact: i32 = 0;
        let mut collisions: i32 = 0;
        let mut result: i32 = 0;
        let mut minX: f32 = {
            minZ = {
                maxX = {
                    maxZ = 0.0f32;
                    maxZ
                };
                maxX
            };
            minZ
        };
        self.defaultVector(start);
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(move_);
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + self.f32((actor + field::Actor_displacement) + field::Vec4_x),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place) + self.f32((actor + field::Actor_displacement) + field::Vec4_z),
            );
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.absoluteFloat(self.f32((actor + 80) + field::Actor_collisionOffset))
                        - 15.0f32),
            );
        };
        out = move_;
        self.storeVector(out, actor + field::Actor_displacement);
        out = actor + field::Actor_displacement;
        self.storeVector(out, move_);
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
        out = start;
        self.storeVector(out, actor + field::Actor_previousPosition);
        {
            let place = start + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    - (self.absoluteFloat(self.f32((actor + 80) + field::Actor_collisionOffset))
                        - 15.0f32),
            );
        };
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
                distance = self.f32((actor + 80) + field::Actor_radius)
                    - self.f32(hit + field::TerrainHit_distance);
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                if self.f32(normal + field::Vec4_y) < 0.4000000059604645f32 {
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
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = contacts + i * 48;
                self.copyTerrainFace(
                    hit + field::TerrainHit_otherFace,
                    self.i32(contact + field::Contact_triangle),
                );
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if (self.f32(normal + field::Vec4_y) < 0.4000000059604645f32)
                    && (self.f32(contact + field::Contact_distance)
                        < self.f32((actor + 80) + field::Actor_radius))
                {
                    distance = self.f32((actor + 80) + field::Actor_radius)
                        - self.f32(contact + field::Contact_distance);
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
                    collisions = collisions.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        if collisions != 0 {
            if (minX < -0.0f32) && (maxX > 0.0f32) {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) + (0.5f32 * (minX + maxX)));
                };
            } else {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_x;
                    self.put_f32(place, self.f32(place) + (minX + maxX));
                };
            }
            if (minZ < -0.0f32) && (maxZ > 0.0f32) {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) + (0.5f32 * (minZ + maxZ)));
                };
                result = result | 0x10000;
            } else {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_z;
                    self.put_f32(place, self.f32(place) + (minZ + maxZ));
                };
            }
        }
        self.put_f32(delta + field::Vec4_x, 0.0f32);
        self.put_f32(
            delta + field::Vec4_y,
            2.0f32
                * -(self.absoluteFloat(self.f32((actor + 80) + field::Actor_collisionOffset))
                    - 15.0f32),
        );
        self.put_f32(delta + field::Vec4_z, 0.0f32);
        if 0.0f32 != self.f32((actor + field::Actor_displacement) + field::Vec4_x) {
            self.put_f32(
                start + field::Vec4_x,
                (self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + self.f32((actor + field::Actor_displacement) + field::Vec4_x))
                    + (if self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32 {
                        50.0f32
                    } else {
                        -50.0f32
                    }),
            );
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 15.0f32,
            );
            if !(self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0) {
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
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 15.0f32,
            );
            self.put_f32(
                start + field::Vec4_z,
                (self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + self.f32((actor + field::Actor_displacement) + field::Vec4_z))
                    + (if self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32 {
                        50.0f32
                    } else {
                        -50.0f32
                    }),
            );
            if !(self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0) {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
                result = result | 2;
            }
        }
        self.put_f32(
            start + field::Vec4_x,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                + self.f32((actor + field::Actor_displacement) + field::Vec4_x),
        );
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_y) - 15.0f32,
        );
        self.put_f32(
            start + field::Vec4_z,
            self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                + self.f32((actor + field::Actor_displacement) + field::Vec4_z),
        );
        if self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0 {
            self.put_f32(
                (actor + field::Actor_displacement) + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y)
                    - self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                    ),
            );
        }
        result
    }
}

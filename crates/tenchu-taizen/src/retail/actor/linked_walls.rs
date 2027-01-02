use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveLinkedWalls(&self, actor: i32) {
        let locals = self.locals(1216);
        let count = locals.at(0);
        let hit = locals.at(16);
        let center = locals.at(256);
        let previous = locals.at(272);
        let delta = locals.at(288);
        let normal = locals.at(304);
        let range = locals.at(320);
        let end = locals.at(336);
        let unit = locals.at(352);
        let start = locals.at(368);
        let probe = locals.at(384);
        let offset = locals.at(400);
        let contacts = locals.at(416);
        let mut distance: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut travel: f32 = 0.0f32;
        let mut collisions: i32 = 0;
        let mut i: i32 = 0;
        let mut partner: i32 = 0;
        let mut out: i32 = 0;
        let mut halfWidth: f32 = 0.0f32;
        let mut dst: i32 = 0;
        let mut direction: i32 = 0;
        let mut contact: i32 = 0;
        let mut point: i32 = 0;
        let mut contact2: i32 = 0;
        let mut point2: i32 = 0;
        let mut contact3: i32 = 0;
        let mut point3: i32 = 0;
        let mut height: f32 = 0.0f32;
        let mut point4: i32 = 0;
        let mut height2: f32 = 0.0f32;
        self.put_i32(count, 0);
        self.defaultVector(center);
        self.defaultVector(previous);
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(end);
        self.defaultVector(unit);
        self.defaultVector(start);
        partner = self.i32(actor + field::Actor_partner);
        y = self.f32(((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y)
            - 60.0f32;
        out = actor + field::Actor_position;
        self.accumulateVector(out, actor + field::Actor_displacement);
        self.zeroVector(delta);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32((actor + field::Actor_position) + field::Vec4_x)
                - self.f32((partner + field::Actor_position) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32((actor + field::Actor_position) + field::Vec4_z)
                - self.f32((partner + field::Actor_position) + field::Vec4_z),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        distance = self.squareRoot(self.distanceSquaredXZ(
            partner + field::Actor_position,
            actor + field::Actor_position,
        ));
        self.normalizeInPlace(delta);
        x = ((self.f32(
            (((partner + field::Actor_model) + field::ActorModel_worldBounds) + 0) + field::Vec4_x,
        ) - self.f32(
            (((partner + field::Actor_model) + field::ActorModel_worldBounds) + 16) + field::Vec4_x,
        )) as f32)
            .abs();
        z = ((self.f32(
            (((partner + field::Actor_model) + field::ActorModel_worldBounds) + 0) + field::Vec4_z,
        ) - self.f32(
            (((partner + field::Actor_model) + field::ActorModel_worldBounds) + 16) + field::Vec4_z,
        )) as f32)
            .abs();
        x = if x > z { x } else { z };
        halfWidth = 0.5f32 * x;
        radius = 0.5f32 * (halfWidth + (distance + self.f32((actor + 80) + field::Actor_radius)));
        self.put_f32(
            center + field::Vec4_x,
            0.5f32
                * (self.f32((actor + field::Actor_position) + field::Vec4_x)
                    + self.f32((partner + field::Actor_position) + field::Vec4_x)),
        );
        self.put_f32(
            center + field::Vec4_z,
            0.5f32
                * (self.f32((actor + field::Actor_position) + field::Vec4_z)
                    + self.f32((partner + field::Actor_position) + field::Vec4_z)),
        );
        self.put_f32(center + field::Vec4_y, y);
        self.put_f32(center + field::Vec4_w, 1.0f32);
        self.put_f32(
            previous + field::Vec4_x,
            0.5f32
                * (self.f32((actor + field::Actor_previousPosition) + field::Vec4_x)
                    + self.f32((partner + field::Actor_position) + field::Vec4_x)),
        );
        self.put_f32(
            previous + field::Vec4_z,
            0.5f32
                * (self.f32((actor + field::Actor_previousPosition) + field::Vec4_z)
                    + self.f32((partner + field::Actor_position) + field::Vec4_z)),
        );
        self.put_f32(previous + field::Vec4_y, y);
        self.put_f32(previous + field::Vec4_w, 1.0f32);
        self.subtractVector(delta, center, previous);
        travel = self.squareRoot(self.lengthSquaredXYZ(delta));
        out = unit;
        self.normalizeXYZ(out, delta);
        dst = delta;
        direction = unit;
        self.scaleXYZ(dst, travel + radius, direction);
        collisions = 0;
        x = {
            z = 0.0f32;
            z
        };
        self.zeroVector(range);
        if self.traceTerrainContacts(
            previous,
            radius,
            delta,
            hit,
            0x840000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                self.getFaceNormal(normal, hit + field::TerrainHit_face);
                z = distance - self.f32(hit + field::TerrainHit_distance);
                x = self.f32(normal + field::Vec4_x) * z;
                if self.f32(range + field::Vec4_x) > x {
                    self.put_f32(range + field::Vec4_x, x);
                } else if self.f32(range + field::Vec4_y) < x {
                    self.put_f32(range + field::Vec4_y, x);
                }
                x = self.f32(normal + field::Vec4_z) * z;
                if self.f32(range + field::Vec4_z) > x {
                    self.put_f32(range + field::Vec4_z, x);
                } else if self.f32(range + field::Vec4_w) < x {
                    self.put_f32(range + field::Vec4_w, x);
                }
                collisions = collisions.wrapping_add(1);
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact + field::Contact_distance) < radius {
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(contact + field::Contact_triangle),
                    );
                    self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                    z = radius - self.f32(contact + field::Contact_distance);
                    x = self.f32(normal + field::Vec4_x) * z;
                    if self.f32(range + field::Vec4_x) > x {
                        self.put_f32(range + field::Vec4_x, x);
                    } else if self.f32(range + field::Vec4_y) < x {
                        self.put_f32(range + field::Vec4_y, x);
                    }
                    x = self.f32(normal + field::Vec4_z) * z;
                    if self.f32(range + field::Vec4_z) > x {
                        self.put_f32(range + field::Vec4_z, x);
                    } else if self.f32(range + field::Vec4_w) < x {
                        self.put_f32(range + field::Vec4_w, x);
                    }
                    collisions = collisions.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        if collisions != 0 {
            if (0.0f32 != self.f32(range + field::Vec4_x))
                && (0.0f32 != self.f32(range + field::Vec4_y))
            {
                x = 0.5f32 * (self.f32(range + field::Vec4_x) + self.f32(range + field::Vec4_y));
            } else {
                x = self.f32(range + field::Vec4_x) + self.f32(range + field::Vec4_y)
            }
            if (0.0f32 != self.f32(range + field::Vec4_z))
                && (0.0f32 != self.f32(range + field::Vec4_w))
            {
                z = 0.5f32 * (self.f32(range + field::Vec4_z) + self.f32(range + field::Vec4_w));
            } else {
                z = self.f32(range + field::Vec4_z) + self.f32(range + field::Vec4_w)
            }
        }
        {
            let place = (actor + field::Actor_position) + field::Vec4_x;
            self.put_f32(place, self.f32(place) + x);
        };
        {
            let place = (actor + field::Actor_position) + field::Vec4_z;
            self.put_f32(place, self.f32(place) + z);
        };
        self.subtractVector(
            delta,
            actor + field::Actor_position,
            actor + field::Actor_previousPosition,
        );
        distance = self.squareRoot(
            (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
        );
        distance = distance + self.f32((actor + 80) + field::Actor_radius);
        out = normal;
        self.normalizeXYZ(out, delta);
        out = delta;
        self.scaleXYZ(out, distance, normal);
        collisions = 0;
        self.zeroVector(range);
        point = center;
        self.storeVector(point, actor + field::Actor_previousPosition);
        {
            let place = center + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        if self.traceTerrainContacts(
            center,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            0,
        ) != 0
        {
            if (self.i16(hit + field::TerrainHit_count) != 0)
                && ((distance - self.f32(hit + field::TerrainHit_distance)) > 55.0f32)
            {
                collisions = collisions.wrapping_add(1);
            }
            i = 0;
            'cycle2: while i < self.i32(count) {
                contact2 = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact2 + field::Contact_distance) < 55.0f32 {
                    collisions = collisions.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        point2 = center;
        self.storeVector(point2, partner + field::Actor_position);
        {
            let place = center + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 60.0f32);
        };
        if self.traceTerrainContacts(
            center,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts + field::ContactWorkspace_hits,
            16,
            count,
            0,
        ) != 0
        {
            if (self.i16(hit + field::TerrainHit_count) != 0)
                && ((distance - self.f32(hit + field::TerrainHit_distance)) > 55.0f32)
            {
                collisions = collisions.wrapping_add(1);
            }
            i = 0;
            'cycle3: while i < self.i32(count) {
                contact3 = (contacts + field::ContactWorkspace_hits) + i * 48;
                if self.f32(contact3 + field::Contact_distance) < 55.0f32 {
                    collisions = collisions.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
        self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
        if collisions != 0 {
            out = actor + field::Actor_position;
            self.storeVector(out, actor + field::Actor_previousPosition);
            self.put_i16(actor + field::Actor_stance, 0);
            self.put_i16(partner + field::Actor_stance, 0);
            self.unlinkActors(actor);
            self.unlinkActors(partner);
        } else {
            {
                let place = (partner + field::Actor_position) + field::Vec4_x;
                self.put_f32(place, self.f32(place) + x);
            };
            {
                let place = (partner + field::Actor_position) + field::Vec4_z;
                self.put_f32(place, self.f32(place) + z);
            };
            {
                let place = ((partner + 80) + field::Actor_collisionCenter) + field::Vec4_x;
                self.put_f32(place, self.f32(place) + x);
            };
            {
                let place = ((partner + 80) + field::Actor_collisionCenter) + field::Vec4_z;
                self.put_f32(place, self.f32(place) + z);
            };
            {
                let place =
                    ((partner + field::Actor_model) + field::ActorModel_position) + field::Vec4_x;
                self.put_f32(place, self.f32(place) + x);
            };
            {
                let place =
                    ((partner + field::Actor_model) + field::ActorModel_position) + field::Vec4_z;
                self.put_f32(place, self.f32(place) + z);
            };
        }
        point3 = probe;
        self.storeVector(point3, actor + field::Actor_position);
        point3 = probe;
        self.accumulateVector(point3, actor + field::Actor_displacement);
        {
            let place = probe + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 5.0f32);
        };
        if self.terrainHeight(probe, 0, 0x20000, 0) >= 3000.0f32 {
            self.subtractVector(offset, probe, center);
            self.normalizeInPlace(offset);
            {
                let place = (actor + field::Actor_position) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (0.5f32
                            * (self.f32(offset + field::Vec4_x)
                                * self.f32((actor + 80) + field::Actor_radius))),
                );
            };
            {
                let place = (actor + field::Actor_position) + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (0.5f32
                            * (self.f32(offset + field::Vec4_z)
                                * self.f32((actor + 80) + field::Actor_radius))),
                );
            };
            point3 = probe;
            self.storeVector(point3, actor + field::Actor_position);
            {
                let place = probe + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 5.0f32);
            };
            height = self.ceilingHeight(probe, 0, 0x40000, 0);
            if height > -9995.0f32 {
                self.put_f32(probe + field::Vec4_y, 5.0f32 + height);
            } else {
                {
                    let place = probe + field::Vec4_y;
                    self.put_f32(place, self.f32(place) - 200.0f32);
                };
            }
            height = self.terrainHeight(probe, 0, 0x20000, 0);
            if self.f32((actor + field::Actor_position) + field::Vec4_y) > height {
                self.put_f32(probe + field::Vec4_y, height);
            } else {
                self.put_f32(
                    probe + field::Vec4_y,
                    self.f32((actor + field::Actor_position) + field::Vec4_y),
                );
            }
            self.put_f32(
                (actor + field::Actor_position) + field::Vec4_y,
                self.f32(probe + field::Vec4_y),
            );
        }
        point4 = probe;
        self.storeVector(point4, partner + field::Actor_position);
        point4 = probe;
        self.accumulateVector(point4, partner + field::Actor_displacement);
        {
            let place = probe + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 5.0f32);
        };
        if self.terrainHeight(probe, 0, 0x20000, 0) >= 3000.0f32 {
            self.subtractVector(offset, probe, center);
            self.normalizeInPlace(offset);
            {
                let place = (partner + field::Actor_position) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (0.5f32
                            * (self.f32(offset + field::Vec4_x)
                                * self.f32((partner + 80) + field::Actor_radius))),
                );
            };
            {
                let place = (partner + field::Actor_position) + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (0.5f32
                            * (self.f32(offset + field::Vec4_z)
                                * self.f32((partner + 80) + field::Actor_radius))),
                );
            };
            point4 = probe;
            self.storeVector(point4, partner + field::Actor_position);
            {
                let place = probe + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 5.0f32);
            };
            height2 = self.ceilingHeight(probe, 0, 0x40000, 0);
            if height2 > -9995.0f32 {
                self.put_f32(probe + field::Vec4_y, 5.0f32 + height2);
            } else {
                {
                    let place = probe + field::Vec4_y;
                    self.put_f32(place, self.f32(place) - 200.0f32);
                };
            }
            height2 = self.terrainHeight(probe, 0, 0x20000, 0);
            if self.f32((partner + field::Actor_position) + field::Vec4_y) > height2 {
                self.put_f32(probe + field::Vec4_y, height2);
            } else {
                self.put_f32(
                    probe + field::Vec4_y,
                    self.f32((partner + field::Actor_position) + field::Vec4_y),
                );
            }
            self.put_f32(
                (partner + field::Actor_position) + field::Vec4_y,
                self.f32(probe + field::Vec4_y),
            );
        }
    }
}

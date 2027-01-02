use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkClimbCeiling(&self, actor: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let probe = locals.at(240);
        let origin = locals.at(256);
        let mut point: i32 = 0;
        self.defaultVector(probe);
        self.defaultVector(origin);
        point = origin;
        self.storeVector(point, actor + field::Actor_position);
        self.put_f32(
            origin + field::Vec4_y,
            self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - (0.699999988079071f32
                    * (if self.isProfile30(actor) != 0 {
                        -220.0f32
                    } else {
                        -180.0f32
                    })),
        );
        self.put_f32(
            probe + field::Vec4_x,
            self.put_f32(probe + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            probe + field::Vec4_y,
            -(0.30000001192092896f32
                * (if self.isProfile30(actor) != 0 {
                    -220.0f32
                } else {
                    -180.0f32
                })),
        );
        self.put_f32(probe + field::Vec4_w, 0.0f32);
        if (self.traceTerrain(origin, probe, hit, 0x20000, 0, 1) != 0)
            && (self.f32((hit + field::TerrainHit_point) + field::Vec4_y)
                < (self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                    - (if self.isProfile30(actor) != 0 {
                        -220.0f32
                    } else {
                        -180.0f32
                    })))
        {
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !4) as u16);
            };
            self.setActorAction(actor, 27);
            return 0;
        }
        1
    }
    pub(crate) fn checkClimbClearance(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let start = locals.at(16);
        self.defaultVector(delta);
        self.defaultVector(start);
        if !(((self.u16(actor + field::Actor_ledgeFlags) as i32) & 512) != 0) {
            return self.checkClimbCeiling(actor);
        } else {
            {
                let place = actor + field::Actor_ledgeFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !4) as u16);
            };
            self.setActorAction(actor, 27);
            return 0;
        }
        0
    }
    pub(crate) fn checkAirborneLedge(&self, actor: i32) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let start = locals.at(16);
        let mut offset: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        self.defaultVector(delta);
        self.defaultVector(start);
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            return;
        }
        if ((self.i16(actor + field::Actor_id) as i32) >= 5100)
            && ((self.i16(actor + field::Actor_id) as i32) < 9000)
        {
            return;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 1216) != 0 {
            return;
        }
        if !((self.u64(actor + field::Actor_statusFlags) & 144) != 0) {
            yaw = self.f32((actor + field::Actor_rotation) + field::Vec4_y);
            x = -self.angleSin(yaw);
            z = -self.angleCos(yaw);
            self.put_f32(
                start + field::Vec4_x,
                self.f32((actor + field::Actor_position) + field::Vec4_x) + (10.0f32 * x),
            );
            self.put_f32(
                start + field::Vec4_z,
                self.f32((actor + field::Actor_position) + field::Vec4_z) + (10.0f32 * z),
            );
            self.put_f32(delta + field::Vec4_x, 100.0f32 * x);
            self.put_f32(delta + field::Vec4_z, 100.0f32 * z);
            self.put_f32(delta + field::Vec4_y, 80.0f32);
            offset = 30.0f32;
            if self.isPlayer(actor) != 0 {
                if self.isProfile30(actor) != 0 {
                    self.put_f32(
                        start + field::Vec4_y,
                        (self.f32((actor + field::Actor_position) + field::Vec4_y)
                            - self.absoluteFloat(220.0f32))
                            - offset,
                    );
                } else {
                    self.put_f32(
                        start + field::Vec4_y,
                        (self.f32((actor + field::Actor_position) + field::Vec4_y)
                            - self.absoluteFloat(
                                self.f32((actor + 80) + field::Actor_collisionOffset),
                            ))
                            - offset,
                    );
                }
            } else {
                self.put_f32(
                    start + field::Vec4_y,
                    self.f32((actor + field::Actor_position) + field::Vec4_y) - 210.0f32,
                );
            }
            self.put_f32(start + field::Vec4_w, 1.0f32);
            self.checkLedge(actor, delta, start);
            return;
        }
    }
    pub(crate) fn catchGrappleLedge(&self, actor: i32, height: f32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let start = locals.at(16);
        let mut offset: f32 = 0.0f32;
        let mut back: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        self.defaultVector(delta);
        self.defaultVector(start);
        offset = 60.0f32;
        self.jointPosition(start, actor + field::Actor_model, 4);
        if self.f32(start + field::Vec4_y) > height {
            self.put_f32(start + field::Vec4_y, height - offset);
        } else {
            {
                let place = start + field::Vec4_y;
                self.put_f32(place, self.f32(place) - offset);
            };
        }
        back = 40.0f32;
        reach = 120.0f32;
        {
            let place = start + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    + (back
                        * self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    + (back
                        * self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        self.put_f32(
            delta + field::Vec4_x,
            reach * -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            delta + field::Vec4_z,
            reach * -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(delta + field::Vec4_y, (30.0f64 + (offset as f64)) as f32);
        self.put_f32(delta + field::Vec4_w, 1.0f32);
        if !(self.checkLedge(actor, delta, start) != 0) {
            return 0;
        }
        1
    }
    pub(crate) fn adjustLedgeClimb(&self, actor: i32) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let start = locals.at(16);
        let mut height: f32 = 0.0f32;
        let mut landed: i32 = 0;
        let mut correction: f32 = 0.0f32;
        self.defaultVector(delta);
        self.defaultVector(start);
        self.jointPosition(start, actor + field::Actor_model, 1);
        self.jointPosition(delta, actor + field::Actor_model, 23);
        self.put_f32(start + field::Vec4_x, self.f32(delta + field::Vec4_x));
        self.put_f32(start + field::Vec4_z, self.f32(delta + field::Vec4_z));
        height = self.f32(delta + field::Vec4_y) - self.f32(start + field::Vec4_y);
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(
                delta + field::Vec4_z,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(delta + field::Vec4_y, 10.0f32 + height);
        if self.traceTerrain(start, delta, actor + field::Actor_ground, 0x20000, 0, 1) != 0 {
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 32)
                != 0
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 4096);
                };
            }
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 128)
                != 0
            {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x4000);
                };
            } else {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x4000);
                };
            }
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 0x20000)
                != 0
            {
                if self.f32((actor + field::Actor_ground) + field::TerrainHit_distance) < height {
                    correction = self
                        .f32((actor + field::Actor_ground) + field::TerrainHit_distance)
                        - height;
                }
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
                landed = 1;
            }
        }
        if landed != 0 {
            if correction < -2.0f32 {
                correction = -2.0f32;
            }
            {
                let place = (actor + field::Actor_displacement) + field::Vec4_y;
                self.put_f32(place, self.f32(place) + correction);
            };
        }
    }
    pub(crate) fn tryGrappleLanding(&self, actor: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let start = locals.at(240);
        let delta = locals.at(256);
        let mut point: i32 = 0;
        self.defaultVector(start);
        self.defaultVector(delta);
        if !((self.u32(actor + field::Actor_abilities) & 1024) != 0) {
            return 0;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0) {
            return 0;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 1024) != 0 {
            return 0;
        }
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(
                delta + field::Vec4_z,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(delta + field::Vec4_y, -60.0f32);
        point = start;
        self.storeVector(point, (actor + 80) + field::Actor_collisionCenter);
        self.put_f32(
            start + field::Vec4_y,
            30.0f32 + self.f32(actor + field::Actor_ceilingContactY),
        );
        if !(self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0) {
            return 0;
        }
        if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x100000) != 0 {
            return 0;
        }
        if !((self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x80000) != 0) {
            return 0;
        }
        self.getFaceNormal(delta, hit + field::TerrainHit_face);
        if self.f32(delta + field::Vec4_y) < 0.800000011920929f32 {
            return 0;
        }
        self.setActorAction(actor, 102);
        self.put_f32(
            (actor + field::Actor_grappleGoal) + field::Vec4_x,
            self.f32((hit + field::TerrainHit_point) + field::Vec4_x),
        );
        self.put_f32(
            (actor + field::Actor_grappleGoal) + field::Vec4_y,
            self.put_f32(
                (actor + field::Actor_landingPoint) + field::Vec4_y,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            ),
        );
        self.put_f32(
            (actor + field::Actor_grappleGoal) + field::Vec4_z,
            self.f32((hit + field::TerrainHit_point) + field::Vec4_z),
        );
        self.put_f32((actor + field::Actor_grappleGoal) + field::Vec4_w, 1.0f32);
        1
    }
    pub(crate) fn checkLanding(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let start = locals.at(16);
        let mut contact: i32 = 0;
        let mut landed: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(start);
        if (self.u64(actor + field::Actor_actionFlags) & 64) != 0 {
            return 0;
        }
        if ((self.u64(actor + field::Actor_statusFlags) & 256) != 0)
            && ((self.u64(actor + field::Actor_statusFlags) & 0x10000) != 0)
        {
            contact = 1;
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 16);
            };
        }
        if self.tryGrappleLanding(actor) != 0 {
            return 1;
        }
        if contact == 1 {
            if self.i32(actor + field::Actor_action) == 100 {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !16);
                };
                if self.catchGrappleLedge(
                    actor,
                    self.f32((actor + field::Actor_position) + field::Vec4_y),
                ) != 0
                {
                    return 2;
                }
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
            }
            self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 2048);
            };
            self.playMotion(actor, 69, 0);
            self.setActorAction(actor, 25);
            self.updateSceneBounds(actor + field::Actor_model);
            landed = 1;
        }
        landed
    }
    pub(crate) fn recordLanding(&self, actor: i32) -> f32 {
        let mut landing: i32 = 0;
        if (self.u32(
            ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
        ) & 128)
            != 0
        {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 0x4000);
            };
        } else {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x4000);
            };
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 128);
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
        landing = actor + field::Actor_landingPoint;
        self.storeVector(
            landing,
            (actor + field::Actor_ground) + field::TerrainHit_point,
        );
        self.f32(((actor + field::Actor_ground) + field::TerrainHit_point) + field::Vec4_y)
            - self.f32((actor + field::Actor_position) + field::Vec4_y)
    }
    pub(crate) fn checkFallBounds(&self, actor: i32) -> i32 {
        let locals = self.locals(48);
        let delta = locals.at(0);
        let start = locals.at(16);
        let other = locals.at(32);
        let mut lift: f32 = 0.0f32;
        let mut point: i32 = 0;
        let mut correction: f32 = 0.0f32;
        let mut landed: i32 = 0;
        let mut extra: f32 = 0.0f32;
        let mut trace: i32 = 1;
        self.defaultVector(delta);
        self.defaultVector(start);
        self.defaultVector(other);
        point = start;
        self.storeVector(point, actor + field::Actor_position);
        lift = 60.0f32;
        if self.f32(start + field::Vec4_y)
            > self.f32((actor + field::Actor_previousPosition) + field::Vec4_y)
        {
            extra = self.f32(start + field::Vec4_y)
                - self.f32((actor + field::Actor_previousPosition) + field::Vec4_y);
            self.put_f32(
                start + field::Vec4_y,
                self.f32((actor + field::Actor_previousPosition) + field::Vec4_y),
            );
        }
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - lift);
        };
        self.put_f32(
            delta + field::Vec4_y,
            extra + (self.f32((actor + field::Actor_displacement) + field::Vec4_y) + lift),
        );
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(delta + field::Vec4_z, 0.0f32),
        );
        self.put_f32(
            delta + field::Vec4_w,
            self.put_f32(other + field::Vec4_w, 0.0f32),
        );
        if (self.u64(actor + field::Actor_statusFlags) & 0x4000000000) != 0 {
            if (self.u64(actor + field::Actor_statusFlags) & 0x8000000000) != 0 {
                correction = self.recordLanding(actor);
                landed = 1;
            }
            trace = 1;
        }
        if ((trace != 0)
            && (self.traceTerrainWithNormal(
                start,
                self.f32((actor + 80) + field::Actor_radius),
                delta,
                actor + field::Actor_ground,
                0x20000,
                0,
                1,
            ) != 0))
            && (self.i16((actor + field::Actor_ground) + field::TerrainHit_count) != 0)
        {
            correction = self.recordLanding(actor);
            landed = 1;
        }
        if landed != 0 {
            {
                let place = (actor + field::Actor_position) + field::Vec4_y;
                self.put_f32(place, self.f32(place) + correction);
            };
            {
                let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y;
                self.put_f32(place, self.f32(place) + correction);
            };
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_y, 0.0f32);
            return 1;
        }
        if self.f32((actor + field::Actor_position) + field::Vec4_y) >= 3000.0f32 {
            if self.isPlayer(actor) != 0 {
                self.resetPlayerAtSpawn(self.i16(actor + field::Actor_slot) as i32);
            } else {
                self.resetEnemyAtSpawn(self.u16(actor + field::Actor_instanceId) as i32);
            }
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_y, 0.0f32);
        }
        0
    }
}

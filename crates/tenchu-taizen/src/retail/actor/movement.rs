use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn applyMovementCorrection(&self, actor: i32) {
        let mut step: f32 = 0.0f32;
        let mut step2: f32 = 0.0f32;
        if !((self.u64(actor + field::Actor_statusFlags) & 8192) != 0) {
            return;
        }
        if self.f32(actor + field::Actor_correctionX) > 0.0f32 {
            step = if self.f32(actor + field::Actor_correctionX)
                > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }) {
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }
            } else {
                self.f32(actor + field::Actor_correctionX)
            };
            if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, step);
                {
                    let place = actor + field::Actor_correctionX;
                    self.put_f32(place, self.f32(place) - step);
                };
            } else if self.f32(actor + field::Actor_correctionX)
                > self.f32((actor + field::Actor_displacement) + field::Vec4_x)
            {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_x,
                    self.f32(actor + field::Actor_correctionX),
                );
            }
        } else if self.f32(actor + field::Actor_correctionX) < 0.0f32 {
            step = if self.f32(actor + field::Actor_correctionX)
                < -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }) {
                -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                })
            } else {
                self.f32(actor + field::Actor_correctionX)
            };
            if self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, step);
                {
                    let place = actor + field::Actor_correctionX;
                    self.put_f32(place, self.f32(place) - step);
                };
            } else if self.f32(actor + field::Actor_correctionX)
                < self.f32((actor + field::Actor_displacement) + field::Vec4_x)
            {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_x,
                    self.f32(actor + field::Actor_correctionX),
                );
            }
        }
        if self.f32(actor + field::Actor_correctionZ) > 0.0f32 {
            step2 = if self.f32(actor + field::Actor_correctionZ)
                > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }) {
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }
            } else {
                self.f32(actor + field::Actor_correctionZ)
            };
            if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, step2);
                {
                    let place = actor + field::Actor_correctionZ;
                    self.put_f32(place, self.f32(place) - step2);
                };
            } else if self.f32(actor + field::Actor_correctionZ)
                > self.f32((actor + field::Actor_displacement) + field::Vec4_z)
            {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_z,
                    self.f32(actor + field::Actor_correctionZ),
                );
            }
        } else if self.f32(actor + field::Actor_correctionZ) < 0.0f32 {
            step2 = if self.f32(actor + field::Actor_correctionZ)
                < -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                }) {
                -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    12.0f32
                } else {
                    10.0f32
                })
            } else {
                self.f32(actor + field::Actor_correctionZ)
            };
            if self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, step2);
                {
                    let place = actor + field::Actor_correctionZ;
                    self.put_f32(place, self.f32(place) - step2);
                };
            } else if self.f32(actor + field::Actor_correctionZ)
                < self.f32((actor + field::Actor_displacement) + field::Vec4_z)
            {
                self.put_f32(
                    (actor + field::Actor_displacement) + field::Vec4_z,
                    self.f32(actor + field::Actor_correctionZ),
                );
            }
        }
        if (self.f32(actor + field::Actor_correctionX) == 0.0f32)
            && (self.f32(actor + field::Actor_correctionZ) == 0.0f32)
        {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !8192);
            };
        }
    }
    pub(crate) fn resolveWallContacts(&self, actor: i32, start: i32) -> i32 {
        let mut result: i32 = 0;
        if ((self.u64(actor + field::Actor_actionFlags) & 64) != 0)
            && (((self.u16(actor + field::Actor_ledgeFlags) as i32) & 4) != 0)
        {
            result = self.resolveLedgeWalls(actor, start);
        } else if (((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 64) != 0))
            && ((self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_variant)
                as i32)
                != 5100)
        {
            result = self.resolveAirborneWalls(actor, start);
        } else if self.isPlayer(actor) != 0 {
            result = self.resolvePlayerWalls(actor, start);
        } else {
            result = self.resolveEnemyWalls(actor, start)
        }
        result
    }
    pub(crate) fn resolveVerticalMovement(&self, actor: i32) {
        if (self.u64(actor + field::Actor_actionFlags) & 0x80000000) != 0 {
            return;
        }
        if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
            if self.isPlayer(actor) != 0 {
                self.placePlayerOnTerrain(actor);
            } else {
                self.placeEnemyOnTerrain(actor);
            }
            return;
        } else if (self.u64(actor + field::Actor_actionFlags) & 64) != 0 {
            if self.i32(actor + field::Actor_motion) == 98 {
                self.adjustLedgeClimb(actor);
            } else if ((self.u16(actor + field::Actor_ledgeFlags) as i32) & 4) != 0 {
                self.checkClimbClearance(actor);
            }
            return;
        } else {
            if (self.u64(actor + field::Actor_statusFlags) & 64) != 0 {
                if self.checkFallBounds(actor) != 0 {
                    return;
                }
            } else if self.checkLanding(actor) != 0 {
                return;
            }
            self.checkAirborneLedge(actor);
        }
    }
    pub(crate) fn resolveLinkedMovement(&self, actor: i32) -> i32 {
        let mut partner: i32 = 0;
        let mut start: i32 = 0;
        if !(self.i32(actor + field::Actor_partner) != 0) {
            return 0;
        }
        partner = self.i32(actor + field::Actor_partner);
        if ((self.i32(actor + field::Actor_action) != self.i32(actor + field::Actor_linkedAction))
            || (self.i32(partner + field::Actor_action)
                != self.i32(partner + field::Actor_linkedAction)))
            || (self.absoluteFloat(
                self.f32(
                    ((partner + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                ) - self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                ),
            ) > 60.0f32)
        {
            self.unlinkActors(actor);
            return 0;
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !8192);
        };
        if (self.u64(actor + field::Actor_actionFlags) & 0x40000000) != 0 {
            if self.isPlayer(actor) != 0 {
                return 0;
            }
            start = (self.i32(actor + field::Actor_partner) + 80) + field::Actor_collisionCenter;
            self.storeVector(actor + field::Actor_position, start);
            return 1;
        }
        self.resolveLinkedWalls(actor);
        1
    }
    pub(crate) fn resolveActorMovement(&self, actor: i32) {
        let mut position: i32 = 0;
        let mut center: i32 = 0;
        let mut offset: i32 = 0;
        let mut center2: i32 = 0;
        let mut position2: i32 = 0;
        let mut offset2: i32 = 0;
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !1);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x21e000000000);
        };
        position = actor + field::Actor_position;
        center = (actor + 80) + field::Actor_collisionCenter;
        offset = actor + field::Actor_bodyOffset;
        self.addXYZ(position, center, offset);
        if !(self.resolveLinkedMovement(actor) != 0) {
            self.resolveTerrainMovement(actor);
        }
        self.resolveVerticalMovement(actor);
        center2 = (actor + 80) + field::Actor_collisionCenter;
        position2 = actor + field::Actor_position;
        offset2 = actor + field::Actor_bodyOffset;
        self.subtractXYZ(center2, position2, offset2);
        self.put_f32(
            ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_w,
            1.0f32,
        );
        self.put_f32((actor + field::Actor_position) + field::Vec4_w, 1.0f32);
    }
}

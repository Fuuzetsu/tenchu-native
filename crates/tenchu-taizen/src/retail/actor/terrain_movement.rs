use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn measureTravel(&self, move_: i32, position: i32, previous: i32) {
        let delta: i32 = move_;
        let end: i32 = position;
        let start: i32 = previous;
        self.put_f32(delta, self.f32(end) - self.f32(start));
        self.put_f32(delta + 8, self.f32(end + 8) - self.f32(start + 8));
    }
    pub(crate) fn resolveTerrainMovement(&self, actor: i32) {
        let locals = self.locals(32);
        let start = locals.at(0);
        let requested = locals.at(16);
        let mut limit: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut out3: i32 = 0;
        let mut contacts: i32 = 0;
        let mut offset: f32 = 0.0f32;
        self.defaultVector(start);
        self.defaultVector(requested);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x30400);
        };
        self.zeroVector(actor + field::Actor_wallNormal);
        out = actor + field::Actor_position;
        self.addXYZ(out, out, actor + field::Actor_displacement);
        self.measureTravel(
            actor + field::Actor_displacement,
            actor + field::Actor_position,
            actor + field::Actor_previousPosition,
        );
        if (self.totalDisplacement(actor + field::Actor_displacement) > 0.0f32)
            || ((self.u64(actor + field::Actor_statusFlags) & 8192) != 0)
        {
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) | 1);
            };
        } else {
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !1);
            };
            self.put_f32(
                (actor + field::Actor_landingPoint) + field::Vec4_y,
                self.f32((actor + field::Actor_position) + field::Vec4_y),
            );
            return;
        }
        out2 = requested;
        self.copyXYZ(out2, actor + field::Actor_displacement);
        self.applyMovementCorrection(actor);
        out3 = start;
        self.storeVector(out3, actor + field::Actor_previousPosition);
        limit = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            12.0f32
        } else {
            10.0f32
        };
        if (self.u64(actor + field::Actor_actionFlags) & 8) != 0 {
            if !(self.isProfile30(actor) != 0) {
                self.followWall(actor);
            } else {
                self.followWallProfile30(actor);
            }
        } else if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
            self.resolveSwimMovement(actor);
        } else if (self.u64(actor + field::Actor_actionFlags) & 0x80000000) != 0 {
            self.resolveHangMovement(actor);
        } else if (self.i32(actor + field::Actor_action) == 9) && (self.isPlayer(actor) != 0) {
            self.resolveCrouchMovement(actor);
        } else {
            contacts = self.resolveWallContacts(actor, start);
            if (contacts & 16) != 0 {
                limit = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    28.799999237060547f32
                } else {
                    24.0f32
                };
            }
        }
        if self.f32(requested + field::Vec4_y)
            != self.f32((actor + field::Actor_displacement) + field::Vec4_y)
        {
            offset = self.f32(requested + field::Vec4_y)
                - self.f32((actor + field::Actor_displacement) + field::Vec4_y);
            {
                let place = (actor + field::Actor_position) + field::Vec4_y;
                self.put_f32(place, self.f32(place) - offset);
            };
            {
                let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y;
                self.put_f32(place, self.f32(place) - offset);
            };
        }
        if self.f32(requested + field::Vec4_x)
            != self.f32((actor + field::Actor_displacement) + field::Vec4_x)
        {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 1024);
            };
            if ((self.f32(requested + field::Vec4_x) >= 0.0f32)
                && (self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32))
                || ((self.f32(requested + field::Vec4_x) <= 0.0f32)
                    && (self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32))
            {
                if self.f32((actor + field::Actor_displacement) + field::Vec4_x) > limit {
                    self.put_f32(
                        actor + field::Actor_correctionX,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_x) - limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < -limit {
                    self.put_f32(
                        actor + field::Actor_correctionX,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_x) + limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, -limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else {
                    self.put_f32(actor + field::Actor_correctionX, 0.0f32);
                }
            } else if self.absoluteFloat(self.f32(requested + field::Vec4_x))
                < self.absoluteFloat(self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            {
                if self.f32((actor + field::Actor_displacement) + field::Vec4_x) > limit {
                    self.put_f32(
                        actor + field::Actor_correctionX,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_x) - limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else if self.f32((actor + field::Actor_displacement) + field::Vec4_x) < -limit {
                    self.put_f32(
                        actor + field::Actor_correctionX,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_x) + limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, -limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else {
                    self.put_f32(actor + field::Actor_correctionX, 0.0f32);
                }
            }
            {
                let place = (actor + field::Actor_position) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (self.f32(requested + field::Vec4_x)
                            - self.f32((actor + field::Actor_displacement) + field::Vec4_x)),
                );
            };
        } else {
            self.put_f32(actor + field::Actor_correctionX, 0.0f32);
        }
        if self.f32(requested + field::Vec4_z)
            != self.f32((actor + field::Actor_displacement) + field::Vec4_z)
        {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 1024);
            };
            if ((self.f32(requested + field::Vec4_z) >= 0.0f32)
                && (self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32))
                || ((self.f32(requested + field::Vec4_z) <= 0.0f32)
                    && (self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32))
            {
                if self.f32((actor + field::Actor_displacement) + field::Vec4_z) > limit {
                    self.put_f32(
                        actor + field::Actor_correctionZ,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_z) - limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < -limit {
                    self.put_f32(
                        actor + field::Actor_correctionZ,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_z) + limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, -limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else {
                    self.put_f32(actor + field::Actor_correctionZ, 0.0f32);
                }
            } else if self.absoluteFloat(self.f32(requested + field::Vec4_z))
                < self.absoluteFloat(self.f32((actor + field::Actor_displacement) + field::Vec4_z))
            {
                if self.f32((actor + field::Actor_displacement) + field::Vec4_z) > limit {
                    self.put_f32(
                        actor + field::Actor_correctionZ,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_z) - limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else if self.f32((actor + field::Actor_displacement) + field::Vec4_z) < -limit {
                    self.put_f32(
                        actor + field::Actor_correctionZ,
                        self.f32((actor + field::Actor_displacement) + field::Vec4_z) + limit,
                    );
                    self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, -limit);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8192);
                    };
                } else {
                    self.put_f32(actor + field::Actor_correctionZ, 0.0f32);
                }
            }
            {
                let place = (actor + field::Actor_position) + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (self.f32(requested + field::Vec4_z)
                            - self.f32((actor + field::Actor_displacement) + field::Vec4_z)),
                );
            };
        } else {
            self.put_f32(actor + field::Actor_correctionZ, 0.0f32);
        }
    }
}

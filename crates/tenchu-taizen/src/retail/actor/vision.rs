use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn withinSightCone(
        &self,
        observer: i32,
        target: i32,
        heightScale: f32,
        distance: f32,
        ignoreYaw: i32,
        yawScale: f32,
        pitchScale: f32,
    ) -> i32 {
        let locals = self.locals(48);
        let mut visible: i32 = 0;
        let point = locals.at(0);
        let delta = locals.at(16);
        let squared = locals.at(32);
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        let mut height: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut pitch: f32 = 0.0f32;
        let mut spread: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut high: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        visible = 0;
        self.defaultVector(point);
        self.defaultVector(delta);
        self.defaultVector(squared);
        height =
            ((self.f32((target + 80) + field::Actor_collisionOffset) * heightScale) as f32).abs();
        p = point;
        self.storeVector(p, target + field::Actor_position);
        {
            let place = point + field::Vec4_y;
            self.put_f32(place, self.f32(place) - height);
        };
        self.put_f32(point + field::Vec4_w, 1.0f32);
        d = delta;
        p = point;
        self.subtractXYZ(d, p, observer + field::Actor_position);
        self.squareVector(squared, delta);
        yaw = self.relativeBearing(
            self.f32(delta + field::Vec4_x),
            self.f32(delta + field::Vec4_z),
            3.1415927410125732f32
                + self.f32((observer + field::Actor_collisionRotation) + field::Vec4_y),
        );
        spread = self.bearing(self.f32((target + 80) + field::Actor_radius), distance);
        low = yaw - spread;
        high = yaw + spread;
        limit = self.f32(self.i32(observer + field::Actor_profile) + field::ActorProfile_sightYaw)
            * yawScale;
        if ((((low as f32).abs() < limit) || ((high as f32).abs() < limit))
            || ((low < limit) && (limit < high)))
            || (ignoreYaw != 0)
        {
            visible = visible | 1;
            pitch = self.bearing(
                self.f32(delta + field::Vec4_y),
                self.squareRoot(
                    self.f32(squared + field::Vec4_x) + self.f32(squared + field::Vec4_z),
                ),
            );
            spread = self.bearing(height, distance);
            low = pitch - spread;
            high = pitch + spread;
            limit = self
                .f32(self.i32(observer + field::Actor_profile) + field::ActorProfile_sightPitch)
                * pitchScale;
            if (((low as f32).abs() < limit) || ((high as f32).abs() < limit))
                || ((low < limit) && (limit < high))
            {
                visible = visible | 2;
            }
        }
        (visible == 3) as i32
    }
    pub(crate) fn sightRay(&self, point: i32, eye: i32) {
        let ray: i32 = point;
        let from: i32 = eye;
        self.subtractVector(ray, ray, from);
        self.put_f32(point + field::Vec4_w, 0.0f32);
    }
    pub(crate) fn tracePlayerSight(
        &self,
        observer: i32,
        target: i32,
        eye: i32,
        direction: i32,
    ) -> i32 {
        let mut point: i32 = 0;
        let mut joint: i32 = 0;
        if (self.u64(target + field::Actor_actionFlags) & 0x20000000) != 0 {
            point = direction;
            self.storeVector(point, (target + 80) + field::Actor_collisionCenter);
            {
                let place = direction + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 50.0f32);
            };
        } else if (self.u64(target + field::Actor_actionFlags) & 64) != 0 {
            joint = 9;
            if (self.u16(observer + field::Actor_reaction) as i32) == 1 {
                joint = 1;
            } else if (self.u16(observer + field::Actor_reaction) as i32) >= 14 {
                if self.f32((observer + field::Actor_position) + field::Vec4_y)
                    < (self.f32((target + field::Actor_position) + field::Vec4_y) - 150.0f32)
                {
                    joint = 11;
                } else {
                    joint = 1
                }
            }
            self.jointPosition(direction, target + field::Actor_model, joint);
        } else {
            self.jointPosition(direction, target + field::Actor_model, 9);
        }
        self.sightRay(direction, eye);
        self.clearSight(eye, direction, 0xffffffef, 0x4010)
    }
    pub(crate) fn detectPlayer(
        &self,
        observer: i32,
        eye: i32,
        player: i32,
        target: i32,
        awareness: i32,
        difficultyScale: f32,
        heightScale: f32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut flags: u64 = 0;
        let mut result: i32 = 0;
        let direction = locals.at(0);
        let mut range: f32 = 0.0f32;
        let mut scale: f32 = 0.0f32;
        let mut pitchScale: f32 = 0.0f32;
        let mut yawScale: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        result = 0;
        self.defaultVector(direction);
        if (!(target != 0) || !(self.actorDeathState(target) != 0))
            || (self.actorMovementMode(target) != 0)
        {
            return 0;
        }
        range =
            self.f32(self.i32(observer + field::Actor_profile) + field::ActorProfile_sightRange);
        let sight_percent = self.orders(observer).sight.unwrap_or(self.practice.sight);
        if self.practice.hidden || sight_percent == 0 {
            return 0;
        }
        if sight_percent != 100 {
            range *= f32::from(sight_percent) / 100.;
        }
        flags = self.getActorActionFlags(target);
        {
            let place = observer + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x8000000) as u32));
        };
        if self.actorDeathState(player) != 1 {
            {
                let place = observer + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x8000000);
            };
            result = 1;
        } else if !(((self.u16(data::sceneFlags) as i32) & 4) != 0) {
            match self.actorMovementMode(target) {
                3 | 2 => {
                    {
                        let place = observer + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x8000000);
                    };
                    result = 1;
                }
                1 => {
                    if (self.u16(
                        self.i32(observer + field::Actor_profile) + field::ActorProfile_variant,
                    ) as i32)
                        != 5100
                    {
                        {
                            let place = observer + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x8000000);
                        };
                        result = 1;
                    }
                }
                _ => {}
            }
        }
        if result != 0 {
            return 0;
        }
        if (self.u16(observer + field::Actor_reaction) as i32) >= 14 {
            if (flags & 0x100000000000) != 0 {
                scale = {
                    pitchScale = {
                        yawScale = 1.0f32;
                        yawScale
                    };
                    pitchScale
                };
                range = range * (1.0f32 / 3.0f32);
            } else {
                scale = 1.100000023841858f32;
                pitchScale = 2.0f32;
                yawScale = 1.2000000476837158f32;
            }
        } else {
            scale = {
                pitchScale = {
                    yawScale = 1.0f32;
                    yawScale
                };
                pitchScale
            };
            if (flags & 128) != 0 {
                range = 0.0f32;
            } else if (flags & 256) != 0 {
                range = 0.0f32;
            } else if (flags & 0x40000) != 0 {
                range = 0.0f32;
            } else if ((flags & 0x80000000000) != 0)
                && ((self.u16(observer + field::Actor_reaction) as i32) < 8)
            {
                range = 0.0f32;
            } else if (flags & 0x100000000000) != 0 {
                range = range * (1.0f32 / 3.0f32);
            } else if (flags & 8) != 0 {
                range = range * (2.0f32 / 3.0f32);
            } else if (flags & 2) != 0 {
                range = range * (2.0f32 / 3.0f32);
            } else if (flags & 64) != 0 {
                if (flags & 0x10000000000000) != 0 {
                    range = 0.0f32;
                } else {
                    range = range * 0.800000011920929f32
                }
            }
            if (flags & 4) != 0 {
                range = range * 0.800000011920929f32;
            }
        }
        if range == 0.0f32 {
            return 0;
        }
        scale = scale * difficultyScale;
        if ((self.u32(target + field::Actor_flags) & 512) != 0)
            || ((self.u32(observer + field::Actor_flags) & 512) != 0)
        {
            range = range * 0.30000001192092896f32;
            scale = scale * 0.30000001192092896f32;
            yawScale = yawScale * 0.30000001192092896f32;
        }
        range = range * scale;
        distance = self.f32(awareness + field::PlayerAwareness_distance);
        if distance > range {
            return 0;
        }
        if !(self.withinSightCone(
            observer,
            target,
            heightScale,
            distance,
            0,
            yawScale,
            pitchScale,
        ) != 0)
        {
            return 0;
        }
        result = self.tracePlayerSight(observer, target, eye, direction);
        if result != 0 {
            self.put_i16(
                awareness + field::PlayerAwareness_alert,
                self.i32(data::sightAlert) as i16,
            );
            if (self.i16(awareness + field::PlayerAwareness_alert) as i32)
                == self.i32(data::sightAlert)
            {
                self.put_i16(
                    awareness + field::PlayerAwareness_suspicion,
                    self.i32(data::fullAlert) as i16,
                );
            }
            return 1;
        }
        0
    }
    pub(crate) fn scanForPlayers(&self, targetDistance: i32, observer: i32) -> i32 {
        let locals = self.locals(32);
        let mut player: i32 = 0;
        let mut target: i32 = 0;
        let mut scale: f32 = 0.0f32;
        let mut heightScale: f32 = 0.0f32;
        let mut awareness: i32 = 0;
        let mut seen: i32 = 0;
        let mut slot: u32 = 0;
        let direction = locals.at(0);
        let eye = locals.at(16);
        let mut origin: i32 = 0;
        scale = 1.0f32;
        seen = 0;
        self.defaultVector(direction);
        self.defaultVector(eye);
        if (self.u64(observer + field::Actor_actionFlags) & 0x2000000000000) != 0 {
            return 0;
        }
        origin = eye;
        self.storeVector(origin, observer + field::Actor_position);
        {
            let place = eye + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + (0.8999999761581421f32
                        * self.f32((observer + 80) + field::Actor_collisionOffset)),
            );
        };
        self.put_f32(eye + field::Vec4_w, 1.0f32);
        heightScale = if (self.u16(observer + field::Actor_reaction) as i32) < 8 {
            0.30000001192092896f32
        } else {
            0.5f32
        };
        if !(self.i16(data::difficulty) != 0) {
            scale = 0.800000011920929f32;
        }
        {
            slot = 0;
            awareness = observer + field::Actor_awareness;
        };
        'cycle1: while slot < self.u32(data::playerCount) {
            player = self.i32(data::players + (slot as i32) * 4);
            target = player;
            self.put_i16(awareness + field::PlayerAwareness_alert, 0);
            if self.detectPlayer(observer, eye, player, target, awareness, scale, heightScale) != 0
            {
                seen = 1;
            }
            if self.i32(player + field::Actor_alternateTarget) != 0 {
                target = self.i32(player + field::Actor_alternateTarget);
                if self.detectPlayer(observer, eye, player, target, awareness, scale, heightScale)
                    != 0
                {
                    seen = 1;
                }
            }
            {
                slot = slot.wrapping_add(1);
                {
                    let prior_value = awareness;
                    awareness = prior_value.wrapping_add(16);
                }
            };
        }
        seen
    }
    pub(crate) fn updatePlayerSight(&self, observer: i32) {
        let locals = self.locals(144);
        let mut target: i32 = 0;
        let mut awareness: i32 = 0;
        let mut visible: i32 = 0;
        let mut slot: u32 = 0;
        let rotation = locals.at(0);
        let eye = locals.at(16);
        let point = locals.at(32);
        let delta = locals.at(48);
        let squared = locals.at(64);
        let mut offset: i32 = 0;
        let mut out: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut range: f32 = 0.0f32;
        let mut scale: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut pitch: f32 = 0.0f32;
        let mut spread: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut high: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut view: i32 = 0;
        let turn = locals.at(80);
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        self.defaultVector(rotation);
        self.defaultVector(eye);
        self.defaultVector(point);
        self.defaultVector(delta);
        self.defaultVector(squared);
        if !(self.i32(data::playerSightMode) != 0) {
            view = self.i32(observer + field::Actor_view) + field::ActorView_rotation;
            self.storeVector(rotation, view);
            view = self.i32(observer + field::Actor_view) + field::ActorView_eye;
            self.storeVector(eye, view);
        } else if self.i32(data::playerSightMode) == 1 {
            out = rotation;
            self.storeVector(out, observer + field::Actor_rotation);
            out = eye;
            self.storeVector(out, observer + field::Actor_position);
            {
                let place = eye + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (0.8999999761581421f32
                            * self.f32((observer + 80) + field::Actor_collisionOffset)),
                );
            };
            self.put_f32(eye + field::Vec4_w, 1.0f32);
        } else if self.i32(data::playerSightMode) == 2 {
            out = rotation;
            self.storeVector(out, observer + field::Actor_rotation);
            offset = eye;
            self.addVector(
                offset,
                (data::cameraOffsets + 832) + field::CameraOffset_eye,
                data::cameraHeights + 0,
            );
            self.defaultMatrix(turn);
            self.rotateMatrixY(turn, turn, self.f32(rotation + field::Vec4_y));
            self.loadTransform(turn);
            self.transformInPlace(eye);
            out = eye;
            self.accumulateVector(out, observer + field::Actor_position);
        }
        range =
            self.f32(self.i32(observer + field::Actor_profile) + field::ActorProfile_sightRange);
        {
            awareness = observer + field::Actor_awareness;
            slot = 0;
        };
        'cycle1: while slot < self.u32(data::playerCount) {
            target = self.i32(data::players + (slot as i32) * 4);
            if observer == target {
                {
                    slot = slot.wrapping_add(1);
                    {
                        let prior_value = awareness;
                        awareness = prior_value.wrapping_add(16);
                    }
                };
                continue 'cycle1;
            }
            self.getActorActionFlags(target);
            scale = 1.0f32;
            visible = 0;
            height =
                ((0.5f32 * self.f32((target + 80) + field::Actor_collisionOffset)) as f32).abs();
            p = point;
            self.storeVector(p, target + field::Actor_position);
            {
                let place = point + field::Vec4_y;
                self.put_f32(place, self.f32(place) - height);
            };
            self.put_f32(point + field::Vec4_w, 1.0f32);
            distance = self.squareRoot(self.distanceSquaredXYZ(point, eye));
            if distance > range {
                self.put_i16(
                    awareness + field::PlayerAwareness_alert,
                    self.i16(awareness + field::PlayerAwareness_alert)
                        .wrapping_sub(1),
                );
            } else {
                visible = visible | 4;
                d = delta;
                p = point;
                self.subtractXYZ(d, p, eye);
                self.squareVector(squared, delta);
                if !(self.i32(data::playerSightMode) != 0) {
                    yaw = self.relativeBearing(
                        self.f32(delta + field::Vec4_x),
                        self.f32(delta + field::Vec4_z),
                        self.f32(rotation + field::Vec4_y),
                    );
                } else if self.i32(data::playerSightMode) == 1 {
                    yaw = self.relativeBearing(
                        self.f32(delta + field::Vec4_x),
                        self.f32(delta + field::Vec4_z),
                        3.1415927410125732f32 + self.f32(rotation + field::Vec4_y),
                    );
                } else if self.i32(data::playerSightMode) == 2 {
                    yaw = self.relativeBearing(
                        self.f32(delta + field::Vec4_x),
                        self.f32(delta + field::Vec4_z),
                        3.1415927410125732f32 + self.f32(rotation + field::Vec4_y),
                    );
                }
                spread = self.bearing(self.f32((target + 80) + field::Actor_radius), distance);
                low = yaw - spread;
                high = yaw + spread;
                limit = self
                    .f32(self.i32(observer + field::Actor_profile) + field::ActorProfile_sightYaw)
                    * scale;
                if (((low as f32).abs() < limit) || ((high as f32).abs() < limit))
                    || ((low < limit) && (limit < high))
                {
                    visible = visible | 1;
                    pitch = self.bearing(
                        self.f32(delta + field::Vec4_y),
                        self.squareRoot(
                            self.f32(squared + field::Vec4_x) + self.f32(squared + field::Vec4_z),
                        ),
                    );
                    spread = self.bearing(height, distance);
                    low = pitch - spread;
                    high = pitch + spread;
                    limit = self.f32(
                        self.i32(observer + field::Actor_profile) + field::ActorProfile_sightPitch,
                    ) * scale;
                    if (((low as f32).abs() < limit) || ((high as f32).abs() < limit))
                        || ((low < limit) && (limit < high))
                    {
                        visible = visible | 2;
                    }
                }
                if visible != 7 {
                    self.put_i16(
                        awareness + field::PlayerAwareness_alert,
                        self.i16(awareness + field::PlayerAwareness_alert)
                            .wrapping_sub(1),
                    );
                } else {
                    visible = self.tracePlayerSight(observer, target, eye, delta);
                    if visible != 0 {
                        self.put_i16(
                            awareness + field::PlayerAwareness_alert,
                            self.i16(awareness + field::PlayerAwareness_alert)
                                .wrapping_add(1),
                        );
                        if (self.i16(awareness + field::PlayerAwareness_alert) as i32)
                            == self.i32(data::sightAlert)
                        {
                            self.put_i16(
                                awareness + field::PlayerAwareness_suspicion,
                                (self.i32(data::fullAlert) + 1) as i16,
                            );
                        }
                    } else {
                        self.put_i16(
                            awareness + field::PlayerAwareness_alert,
                            self.i16(awareness + field::PlayerAwareness_alert)
                                .wrapping_sub(1),
                        );
                    }
                }
            }
            self.put_i16(
                awareness + field::PlayerAwareness_suspicion,
                self.i16(awareness + field::PlayerAwareness_suspicion)
                    .wrapping_sub(1),
            );
            self.put_i16(
                awareness + field::PlayerAwareness_suspicion,
                (if (self.i16(awareness + field::PlayerAwareness_suspicion) as i32) < 0 {
                    0
                } else if (self.i16(awareness + field::PlayerAwareness_suspicion) as i32)
                    > self.i32(data::fullAlert)
                {
                    self.i32(data::fullAlert)
                } else {
                    self.i16(awareness + field::PlayerAwareness_suspicion) as i32
                }) as i16,
            );
            self.put_i16(
                awareness + field::PlayerAwareness_alert,
                (if (self.i16(awareness + field::PlayerAwareness_alert) as i32) < 0 {
                    0
                } else if (self.i16(awareness + field::PlayerAwareness_alert) as i32)
                    > self.i32(data::sightAlert)
                {
                    self.i32(data::sightAlert)
                } else {
                    self.i16(awareness + field::PlayerAwareness_alert) as i32
                }) as i16,
            );
            {
                slot = slot.wrapping_add(1);
                {
                    let prior_value = awareness;
                    awareness = prior_value.wrapping_add(16);
                }
            };
        }
    }
}

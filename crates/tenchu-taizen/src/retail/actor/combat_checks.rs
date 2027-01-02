use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn facingOffset(&self, dx: f32, dz: f32, yaw: f32) -> f32 {
        let mut angle: f32 = 0.0f32;
        if dz < 0.0f32 {
            angle = ((dx / dz) as f32).atan();
        } else if dz > 0.0f32 {
            angle = 3.1415927410125732f32 + ((dx / dz) as f32).atan();
        } else {
            angle = if dx < -0.0f32 {
                1.5707963705062866f32
            } else {
                -1.5707963705062866f32
            }
        }
        self.addYaw(angle, -yaw)
    }
    pub(crate) fn turnTowardTarget(&self, actor: i32) {
        let mut desired: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut rate: f32 = 0.0f32;
        if self.i32(actor + field::Actor_target) != 0 {
            desired = self.yawBetween(
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                (actor + 80) + field::Actor_collisionCenter,
            );
            angle = desired - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
            if angle > 3.1415927410125732f32 {
                angle = angle - 6.2831854820251465f32;
            } else if angle < -3.1415927410125732f32 {
                angle = angle + 6.2831854820251465f32;
            }
            rate = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                0.20000000298023224f32 * 1.2000000476837158f32
            } else {
                0.20000000298023224f32
            };
            self.turnActor(actor, angle * rate);
        }
    }
    pub(crate) fn findComboTarget(&self, actor: i32) -> i32 {
        let mut target: i32 = 0;
        if self.isPlayer(actor) != 0 {
            target = self.selectComboTarget(
                actor,
                self.i32(data::actorList),
                self.i16(data::actorCount) as i32,
            );
        } else if self.i32(actor + field::Actor_target) != 0 {
            self.put_i32(actor + field::Actor_comboTarget, {
                target = self.i32(actor + field::Actor_target);
                target
            });
            self.put_f32(
                actor + field::Actor_comboTurn,
                self.facingOffset(
                    self.f32(
                        ((self.i32(actor + field::Actor_target) + 80)
                            + field::Actor_collisionCenter)
                            + field::Vec4_x,
                    ) - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32(
                        ((self.i32(actor + field::Actor_target) + 80)
                            + field::Actor_collisionCenter)
                            + field::Vec4_z,
                    ) - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                ),
            );
        }
        target
    }
    pub(crate) fn turnComboPositive(&self, actor: i32) {
        if {
            let place = actor + field::Actor_comboTurn;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        (48.0f32 * 0.008726646192371845f32) * 1.2000000476837158f32
                    } else {
                        48.0f32 * 0.008726646192371845f32
                    }),
            );
            changed
        } <= 0.0f32
        {
            return;
        }
        self.turnActor(
            actor,
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (48.0f32 * 0.008726646192371845f32) * 1.2000000476837158f32
            } else {
                48.0f32 * 0.008726646192371845f32
            },
        );
    }
    pub(crate) fn turnComboNegative(&self, actor: i32) {
        if {
            let place = actor + field::Actor_comboTurn;
            let changed = self.put_f32(
                place,
                self.f32(place)
                    + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        (48.0f32 * 0.008726646192371845f32) * 1.2000000476837158f32
                    } else {
                        48.0f32 * 0.008726646192371845f32
                    }),
            );
            changed
        } >= 0.0f32
        {
            return;
        }
        self.turnActor(
            actor,
            -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (48.0f32 * 0.008726646192371845f32) * 1.2000000476837158f32
            } else {
                48.0f32 * 0.008726646192371845f32
            }),
        );
    }
    pub(crate) fn inComboArc(&self, actor: i32, other: i32, angle: i32) -> i32 {
        let dx: f32 = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
            - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
        let dz: f32 = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
            - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
        self.put_f32(
            angle,
            self.facingOffset(
                dx,
                dz,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            ),
        );
        if self.f32(other + field::Actor_health) < 1.0f32 {
            return 0;
        }
        ((self.f32(angle) >= (-1.5f32 * 1.5707963705062866f32))
            && (self.f32(angle) <= (1.5f32 * 1.5707963705062866f32))) as i32
    }
    pub(crate) fn considerComboContact(&self, actor: i32, contact: i32) {
        let locals = self.locals(32);
        let mut currentValid: i32 = 0;
        let mut contactValid: i32 = 0;
        let currentAngle = locals.at(0);
        let contactAngle = locals.at(16);
        currentValid = 0;
        if self.i32(actor + field::Actor_comboTarget) != 0 {
            currentValid = self.inComboArc(
                actor,
                self.i32(actor + field::Actor_comboTarget),
                currentAngle,
            );
        }
        contactValid = self.inComboArc(actor, contact, contactAngle);
        if !(currentValid != 0) && !(contactValid != 0) {
            self.put_i32(actor + field::Actor_comboTarget, 0);
        } else if (currentValid != 0) && (contactValid != 0) {
            self.put_f32(actor + field::Actor_comboTurn, self.f32(currentAngle));
        } else if !(currentValid != 0) && (contactValid != 0) {
            self.put_i32(actor + field::Actor_comboTarget, contact);
            self.put_f32(actor + field::Actor_comboTurn, self.f32(contactAngle));
        } else {
            self.put_f32(actor + field::Actor_comboTurn, self.f32(currentAngle));
        }
    }
    pub(crate) fn updateComboTarget(&self, actor: i32) {
        let locals = self.locals(16);
        let mut contact: i32 = 0;
        let angle = locals.at(0);
        if self.isPlayer(actor) != 0 {
            if !((self.u64(actor + field::Actor_actionFlags) & 16) != 0) {
                return;
            }
            contact = self.i32(actor + field::Actor_lastContact);
            if !(contact != 0) {
                return;
            }
            if ((self.i16(contact + field::Actor_id) as i32) >= 1000)
                && ((self.i16(contact + field::Actor_id) as i32) <= 9999)
            {
                self.considerComboContact(actor, contact);
            }
        } else if self.i32(actor + field::Actor_target) != 0 {
            let mut choice1 = self.i32(actor + field::Actor_motion);
            'cases1: loop {
                match choice1 {
                    101 | 102 | 103 | 104 => {
                        if self.inComboArc(actor, self.i32(actor + field::Actor_target), angle) != 0
                        {
                            self.put_i32(
                                actor + field::Actor_comboTarget,
                                self.i32(actor + field::Actor_target),
                            );
                            self.put_f32(actor + field::Actor_comboTurn, self.f32(angle));
                        }
                        break 'cases1;
                    }
                    _ => {
                        if !(self.i32(actor + field::Actor_lastContact) != 0) {
                            break 'cases1;
                        }
                        choice1 = 101;
                        continue 'cases1;
                    }
                }
                break;
            }
        }
    }
    pub(crate) fn setupActorHit(&self, actor: i32, other: i32, mode: i32) {
        let mut position: i32 = 0;
        if !((mode & 1) != 0) {
            if (self.i16(other + field::Actor_id) as i32) == 0x271f {
                position = actor + field::Actor_hitPosition;
                self.storeVector(position, other + field::ImpactSource_impact);
            } else {
                position = actor + field::Actor_hitPosition;
                self.storeVector(position, (other + 80) + field::Actor_collisionCenter);
            }
            self.put_f32(
                actor + field::Actor_hitYaw,
                self.facingOffset(
                    self.f32((actor + field::Actor_hitPosition) + field::Vec4_x)
                        - self.f32((actor + field::Actor_position) + field::Vec4_x),
                    self.f32((actor + field::Actor_hitPosition) + field::Vec4_z)
                        - self.f32((actor + field::Actor_position) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                ),
            );
            self.put_f32(
                actor + field::Actor_hitYaw,
                self.wrapAngle(self.f32(actor + field::Actor_hitYaw)),
            );
            if (self.f32(actor + field::Actor_hitYaw) >= -1.5707963705062866f32)
                && (self.f32(actor + field::Actor_hitYaw) <= 1.5707963705062866f32)
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x40000000);
                };
            } else {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x40000000) as u32));
                };
            }
            self.put_u32(
                actor + field::Actor_receivedHitFlags,
                self.u32(other + field::Actor_hitFlags),
            );
            self.put_i16(
                actor + field::Actor_hitSourceId,
                self.i16(other + field::Actor_id),
            );
        }
        if (mode & 2) != 0 {
            self.put_i32(actor + field::Actor_attacker, actor);
            self.put_i32(actor + field::Actor_victim, other);
            self.put_i32(
                actor + field::Actor_hitOwner,
                self.i32(actor + field::Actor_attacker),
            );
        } else {
            self.put_i32(actor + field::Actor_attacker, other);
            self.put_i32(actor + field::Actor_victim, actor);
            self.put_i32(
                actor + field::Actor_hitOwner,
                if self.i32((other + 80) + field::Actor_owner) != 0 {
                    self.i32((other + 80) + field::Actor_owner)
                } else {
                    other
                },
            );
            if !(self.i32(actor + field::Actor_hitOwner) != 0) {
                self.put_i32(actor + field::Actor_hitOwner, other);
            }
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        if (((self.isLocalPlayer(actor) != 0) && (self.i32(actor + field::Actor_hitOwner) != 0))
            && ((self.i16(self.i32(actor + field::Actor_hitOwner) + field::Actor_id) as i32)
                >= 1000))
            && ((self.i16(self.i32(actor + field::Actor_hitOwner) + field::Actor_id) as i32)
                <= 9999)
        {
            self.put_f32(
                self.i32(actor + field::Actor_hitOwner) + field::Actor_previousHealth,
                self.f32(self.i32(actor + field::Actor_hitOwner) + field::Actor_health),
            );
            self.showActorDamage(self.i32(actor + field::Actor_hitOwner));
        }
    }
    pub(crate) fn updateLookAngles(&self, actor: i32, point: i32) {
        let locals = self.locals(16);
        let rotation = locals.at(0);
        let mut yaw: f32 = 0.0f32;
        self.defaultVector(rotation);
        if (((self.facingCurrentTarget(actor, 1.5707963705062866f32) != 0)
            && ((self.u16(actor + field::Actor_reaction) as i32) == 17))
            && (((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
                || ((self.i32(data::enemyEventCount) != 0)
                    && (self.i32(data::enemyEventCount) != 3))))
            && !((self.u64(actor + field::Actor_actionFlags) & 0x7e00) != 0)
        {
            yaw = self.yawBetween(point, (actor + 80) + field::Actor_collisionCenter);
            self.rotationBetween(rotation, point, (actor + 80) + field::Actor_collisionCenter);
        } else {
            yaw = self.f32((actor + field::Actor_rotation) + field::Vec4_y);
            self.put_f32(rotation + field::Vec4_x, 0.0f32);
        }
        yaw = yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
        if yaw > 3.1415927410125732f32 {
            yaw = yaw - 6.2831854820251465f32;
        } else if yaw < -3.1415927410125732f32 {
            yaw = yaw + 6.2831854820251465f32;
        }
        if yaw > (50.0f32 * 0.01745329238474369f32) {
            yaw = 50.0f32 * 0.01745329238474369f32;
        } else if yaw < (-50.0f32 * 0.01745329238474369f32) {
            yaw = -50.0f32 * 0.01745329238474369f32;
        }
        {
            let place = (actor + field::Actor_model) + field::ActorModel_lookYaw;
            self.put_f32(
                place,
                self.f32(place)
                    + (0.07999999821186066f32
                        * self.wrapAngle(
                            -yaw - self
                                .f32((actor + field::Actor_model) + field::ActorModel_lookYaw),
                        )),
            );
        };
        if self.f32(rotation + field::Vec4_x) > (25.0f32 * 0.01745329238474369f32) {
            self.put_f32(rotation + field::Vec4_x, 25.0f32 * 0.01745329238474369f32);
        } else if self.f32(rotation + field::Vec4_x) < (-30.0f32 * 0.01745329238474369f32) {
            self.put_f32(rotation + field::Vec4_x, -30.0f32 * 0.01745329238474369f32);
        }
        {
            let place = (actor + field::Actor_model) + field::ActorModel_lookPitch;
            self.put_f32(
                place,
                self.f32(place)
                    + (0.07999999821186066f32
                        * self.wrapAngle(
                            self.f32(rotation + field::Vec4_x)
                                - self.f32(
                                    (actor + field::Actor_model) + field::ActorModel_lookPitch,
                                ),
                        )),
            );
        };
    }
    pub(crate) fn facePosition(&self, actor: i32, point: i32, fraction: f32) -> i32 {
        let mut delta: f32 = self.yawBetween(point, (actor + 80) + field::Actor_collisionCenter)
            - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
        if delta > 3.1415927410125732f32 {
            delta = delta - 6.2831854820251465f32;
        } else if delta < -3.1415927410125732f32 {
            delta = delta + 6.2831854820251465f32;
        }
        self.turnActor(actor, delta * fraction);
        ((delta as f32).abs() <= (2.0f32 * 0.01745329238474369f32)) as i32
    }
    pub(crate) fn turnAwayFromPosition(&self, actor: i32, point: i32, limit: f32) {
        let angle: f32 = self.yawBetween((actor + 80) + field::Actor_collisionCenter, point);
        let mut delta: f32 = angle - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
        delta = self.wrapAngle(delta);
        if delta < 0.0f32 {
            if delta < -limit {
                delta = -limit;
            }
        } else if delta > limit {
            delta = limit;
        }
        self.turnActor(actor, delta);
    }
    pub(crate) fn turnInputForYaw(&self, actor: i32, mut yaw: f32) -> i32 {
        let mut input: i32 = 0;
        yaw = yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
        if yaw > 3.1415927410125732f32 {
            yaw = yaw - 6.2831854820251465f32;
        } else if yaw < -3.1415927410125732f32 {
            yaw = yaw + 6.2831854820251465f32;
        }
        if yaw < 0.0f32 {
            input = 128;
        } else if yaw > 0.0f32 {
            input = 32;
        }
        input
    }
    pub(crate) fn facingCurrentTarget(&self, actor: i32, limit: f32) -> i32 {
        let mut yaw: f32 = 0.0f32;
        let mut facing: i32 = 0;
        if !(self.i32(actor + field::Actor_target) != 0) {
            return facing;
        }
        yaw = self.yawBetween(
            (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
            (actor + 80) + field::Actor_collisionCenter,
        );
        if (self.wrapAngle(yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y)) as f32)
            .abs()
            < limit
        {
            facing = 1;
        }
        facing
    }
    pub(crate) fn trackTargetInArc(&self, actor: i32, limit: f32) {
        let mut angle: f32 = 0.0f32;
        let mut rate: f32 = 0.0f32;
        if self.i32(actor + field::Actor_target) != 0 {
            angle = self.yawBetween(
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                (actor + 80) + field::Actor_collisionCenter,
            );
            if ((angle - self.f32((actor + field::Actor_rotation) + field::Vec4_y)) as f32).abs()
                < limit
            {
                angle = angle - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
                if angle > 3.1415927410125732f32 {
                    angle = angle - 6.2831854820251465f32;
                } else if angle < -3.1415927410125732f32 {
                    angle = angle + 6.2831854820251465f32;
                }
                rate = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    0.20000000298023224f32 * 1.2000000476837158f32
                } else {
                    0.20000000298023224f32
                };
                self.turnActor(actor, angle * rate);
            }
        }
    }
    pub(crate) fn turnInPositionArc(&self, actor: i32, point: i32, arc: f32, limit: f32) {
        let mut angle: f32 = self.wrapAngle(self.yawBetween(point, actor + field::Actor_position));
        if ((angle - self.f32((actor + field::Actor_rotation) + field::Vec4_y)) as f32).abs() < arc
        {
            if angle < 0.0f32 {
                if angle < -limit {
                    angle = -limit;
                }
            } else if angle > limit {
                angle = limit;
            }
            self.turnActor(actor, angle);
        }
    }
    pub(crate) fn anyWeaponHit(&self, actor: i32) -> i32 {
        ((self.i8(((actor + field::Actor_weapon) + field::WeaponState_hitType) + 0) != 0)
            || (self.i8(((actor + field::Actor_weapon) + field::WeaponState_hitType) + 1) != 0))
            as i32
    }
    pub(crate) fn isCombatantId(&self, id: i16) -> i32 {
        if ((id as i32) >= 100) && ((id as i32) <= 9999) {
            return 1;
        }
        if ((id as i32) > 0) && ((id as i32) <= 5) {
            return 1;
        }
        0
    }
    pub(crate) fn checkFollowUpHit(&self, actor: i32) -> i32 {
        let mut choice1 = self.i8(actor + field::Actor_followUpStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i32(actor + field::Actor_followUpTarget, 0);
                    self.put_i8(
                        actor + field::Actor_followUpStep,
                        self.i8(actor + field::Actor_followUpStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.i32(actor + field::Actor_lastContact) != 0)
                        && (self.isCombatantId(
                            self.i16(self.i32(actor + field::Actor_lastContact) + field::Actor_id),
                        ) != 0)
                    {
                        self.put_i32(
                            actor + field::Actor_followUpTarget,
                            self.i32(actor + field::Actor_lastContact),
                        );
                        self.put_i8(
                            actor + field::Actor_followUpStep,
                            self.i8(actor + field::Actor_followUpStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if !(self.i32(actor + field::Actor_followUpTarget) != 0)
                        || !((self.u64(
                            self.i32(actor + field::Actor_followUpTarget)
                                + field::Actor_actionFlags,
                        ) & 1024)
                            != 0)
                    {
                        break 'cases1;
                    }
                    self.put_i8(
                        actor + field::Actor_followUpStep,
                        self.i8(actor + field::Actor_followUpStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    return 1;
                }
                _ => {}
            }
            break;
        }
        0
    }
    pub(crate) fn canCounterGrab(&self, other: i32) -> i32 {
        match self.i32(other + field::Actor_motion) {
            73 | 77 | 75 | 79 => {
                return 1;
            }
            117 => {}
            101 | 102 | 103 | 104 => {
                if ((self.i16(other + field::Actor_id) as i32) >= 9000)
                    && ((self.i16(other + field::Actor_id) as i32) <= 9999)
                {
                    return 1;
                }
            }
            _ => {}
        }
        0
    }
    pub(crate) fn tryGrabTargets(&self, actor: i32, targets: i32, count: i32) -> i32 {
        let mut other: i32 = 0;
        let mut attacker: i32 = 0;
        let mut victim: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut dy: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut distanceSquared: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut response: i32 = 0;
        let counterChance: f32 = 0.0f32;
        let reach: f32 = self.f32((actor + 80) + field::Actor_radius)
            + self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_grabReach);
        let approach: i32 = 1;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            other = self.i32(targets + i * 4);
            if (!(other != 0) || (other == actor))
                || !(self.isCombatantId(self.i16(other + field::Actor_id)) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            match self.u8(self.i32(other + field::Actor_profile) + field::ActorProfile_grabResponse)
                as i32
            {
                0 => {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                1 => {
                    if ((self.i32(other + field::Actor_action) as u32) < 5)
                        || (self.canCounterGrab(other) != 0)
                    {
                        response = 1;
                        {
                            let place = other + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x800000) as u32));
                        };
                    } else {
                        response = 0;
                        {
                            let place = other + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x800000);
                        };
                    }
                }
                2 => {
                    response = 0;
                    {
                        let place = other + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x800000);
                    };
                }
                _ => {}
            }
            if self.cannotBeGrabbed(other) != 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dy = self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32((other + field::Actor_position) + field::Vec4_y);
            if (dy < -20.0f32) || (dy > 20.0f32) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32((other + field::Actor_position) + field::Vec4_x)
                - self.f32((actor + field::Actor_position) + field::Vec4_x);
            dz = self.f32((other + field::Actor_position) + field::Vec4_z)
                - self.f32((actor + field::Actor_position) + field::Vec4_z);
            distanceSquared = (dx * dx) + (dz * dz);
            radius = reach + self.f32((other + 80) + field::Actor_radius);
            if distanceSquared > (radius * radius) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            angle = self.addYaw(
                self.f32(
                    ((other + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
                -self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
            );
            if !((angle <= (-120.0f32 * 0.01745329238474369f32))
                || (angle >= (120.0f32 * 0.01745329238474369f32)))
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            angle = self.facingOffset(
                dx,
                dz,
                self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
            );
            if !((angle >= (-60.0f32 * 0.01745329238474369f32))
                && (angle <= (60.0f32 * 0.01745329238474369f32)))
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.stealthPathBlocked(actor, other, approach) != 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.isPlayer(actor) != 0 {
                let mut choice3 = response;
                'cases3: loop {
                    match choice3 {
                        1 => {
                            if self.randomBelow(100) < (counterChance as i32) {
                                attacker = other;
                                victim = actor;
                                break 'cases3;
                            }
                            choice3 = 0;
                            continue 'cases3;
                        }
                        0 | 2 => {
                            attacker = actor;
                            victim = other;
                            break 'cases3;
                        }
                        _ => {}
                    }
                    break;
                }
            } else {
                attacker = actor;
                victim = other;
                self.put_f32(
                    actor + field::Actor_previousHealth,
                    self.f32(actor + field::Actor_health),
                );
                self.showActorDamage(actor);
            }
            if response == 2 {
                self.setActorMode(attacker, 6);
                self.put_i32(
                    attacker + field::Actor_updateAction,
                    self.i32(
                        self.i32(
                            self.i32(victim + field::Actor_profile) + field::ActorProfile_actions,
                        ) + 272,
                    ),
                );
                self.put_i32(attacker + field::Actor_action, 68);
                self.put_i16(attacker + field::Actor_actionStep, 0);
                self.put_i16(attacker + field::Actor_actionSubstep, 0);
                self.put_i32(
                    attacker + field::Actor_partnerMotions,
                    self.i32(victim + field::Actor_motions),
                );
                self.put_i32(attacker + field::Actor_attacker, attacker);
                self.put_i32(attacker + field::Actor_victim, victim);
                self.put_i32(attacker + field::Actor_hitOwner, attacker);
                self.put_u64(attacker + field::Actor_actionFlags, 8192);
                {
                    let place = attacker + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = attacker + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!1024) as u32));
                };
                self.put_f32(
                    (attacker + field::Actor_model) + field::ActorModel_lookYaw,
                    0.0f32,
                );
                self.put_f32(
                    (attacker + field::Actor_model) + field::ActorModel_lookPitch,
                    0.0f32,
                );
                {
                    let place = attacker + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x800020);
                };
                self.put_i8(attacker + field::Actor_combatState, 1);
                self.setActorMode(victim, 6);
                self.setActorAction(victim, 69);
                {
                    let place = victim + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = victim + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!1024) as u32));
                };
                self.put_f32(
                    (victim + field::Actor_model) + field::ActorModel_lookYaw,
                    0.0f32,
                );
                self.put_f32(
                    (victim + field::Actor_model) + field::ActorModel_lookPitch,
                    0.0f32,
                );
                self.put_u64(victim + field::Actor_actionFlags, 8192);
                {
                    let place = victim + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !32);
                };
                self.put_i32(victim + field::Actor_attacker, attacker);
                self.put_i32(victim + field::Actor_victim, victim);
                self.put_i32(victim + field::Actor_hitOwner, attacker);
                self.put_i8(victim + field::Actor_combatState, 0);
            } else {
                self.setActorMode(attacker, 6);
                self.setActorAction(attacker, 66);
                {
                    let place = attacker + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = attacker + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!1024) as u32));
                };
                self.put_f32(
                    (attacker + field::Actor_model) + field::ActorModel_lookYaw,
                    0.0f32,
                );
                self.put_f32(
                    (attacker + field::Actor_model) + field::ActorModel_lookPitch,
                    0.0f32,
                );
                self.put_u64(attacker + field::Actor_actionFlags, 8192);
                {
                    let place = attacker + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !32);
                };
                self.put_i8(attacker + field::Actor_combatState, 1);
                self.startGrabVictim(victim, attacker);
                self.put_i32(attacker + field::Actor_attacker, attacker);
                self.put_i32(attacker + field::Actor_victim, victim);
                self.put_i32(victim + field::Actor_attacker, attacker);
                self.put_i32(victim + field::Actor_victim, victim);
            }
            return 1;
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn startGrabVictim(&self, victim: i32, attacker: i32) {
        self.put_i32(
            victim + field::Actor_updateAction,
            self.i32(
                self.i32(self.i32(attacker + field::Actor_profile) + field::ActorProfile_actions)
                    + 268,
            ),
        );
        self.put_i32(victim + field::Actor_action, 67);
        self.put_i16(victim + field::Actor_actionStep, 0);
        self.put_i16(victim + field::Actor_actionSubstep, 0);
        self.put_i32(
            victim + field::Actor_partnerMotions,
            self.i32(attacker + field::Actor_motions),
        );
        self.put_i32(victim + field::Actor_attacker, attacker);
        self.put_i32(victim + field::Actor_hitOwner, attacker);
        self.put_u64(victim + field::Actor_actionFlags, 8192);
        {
            let place = victim + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = victim + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!1024) as u32));
        };
        self.put_f32(
            (victim + field::Actor_model) + field::ActorModel_lookYaw,
            0.0f32,
        );
        self.put_f32(
            (victim + field::Actor_model) + field::ActorModel_lookPitch,
            0.0f32,
        );
        {
            let place = victim + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x800020);
        };
        self.put_i8(victim + field::Actor_combatState, 0);
        self.setActorMode(victim, 6);
    }
    pub(crate) fn cannotBeGrabbed(&self, actor: i32) -> i32 {
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            return 1;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 0x1000085e364) != 0 {
            return 1;
        }
        if (self.isPlayer(actor) != 0)
            && ((self.u64(actor + field::Actor_actionFlags) & 0x100400) != 0)
        {
            return 1;
        }
        if self.anyWeaponHit(actor) != 0 {
            return 1;
        }
        if (self.i16(actor + field::Actor_attackTimer) as i32) > 0 {
            return 1;
        }
        if (self.u64(actor + field::Actor_statusFlags) & 0x8000000) != 0 {
            return 1;
        }
        if (self.u32(actor + field::Actor_flags) & 0x4000) != 0 {
            return 1;
        }
        if (self.u64(actor + field::Actor_statusFlags) & 0x800000) != 0 {
            return 1;
        }
        if ((self.u8(actor + field::Actor_damageFlags) as i32) & 64) != 0 {
            return 1;
        }
        0
    }
    pub(crate) fn checkWeaponClash(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut distanceSquared: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        let mut i: i32 = 0;
        if !(self.isPlayer(actor) != 0) {
            return 0;
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            return 0;
        }
        if !(self.i8(((actor + field::Actor_weapon) + field::WeaponState_hitType) + 0) != 0)
            && !(self.i8(((actor + field::Actor_weapon) + field::WeaponState_hitType) + 1) != 0)
        {
            return 0;
        }
        if !((self.u32(actor + field::Actor_hitFlags) & 0x100000) != 0) {
            return 0;
        }
        if !(((self.u8(actor + field::Actor_specialMoves) as i32) & 128) != 0) {
            return 0;
        }
        reach = 80.0f32 + self.f32((actor + 80) + field::Actor_radius);
        i = 0;
        'cycle1: while i < (self.i16(data::actorCount) as i32) {
            other = self.i32(self.i32(data::actorList) + i * 4);
            if !(other != 0) || (other == actor) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.i16(other + field::Actor_id) as i32) >= 10000)
                && ((self.i16(other + field::Actor_id) as i32) < 0x278e)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.f32(other + field::Actor_health) < 1.0f32 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !(self.i8(((other + field::Actor_weapon) + field::WeaponState_hitType) + 0) != 0)
                && !(self.i8(((other + field::Actor_weapon) + field::WeaponState_hitType) + 1) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u32(other + field::Actor_hitFlags) & 0x100000) != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !(((self.u8(other + field::Actor_specialMoves) as i32) & 128) != 0) {
                return 0;
            }
            if (self.u64(other + field::Actor_actionFlags) & 1028) != 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                > 3.0f32
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distanceSquared = (dx * dx) + (dz * dz);
            radius = reach + self.f32((other + 80) + field::Actor_radius);
            if distanceSquared > (radius * radius) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            angle = self.addYaw(
                self.f32((other + field::Actor_rotation) + field::Vec4_y),
                -self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
            if !((angle <= (-120.0f32 * 0.01745329238474369f32))
                || (angle >= (120.0f32 * 0.01745329238474369f32)))
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            angle = self.facingOffset(
                dx,
                dz,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            );
            if !((angle >= (-30.0f32 * 0.01745329238474369f32))
                && (angle <= (30.0f32 * 0.01745329238474369f32)))
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.randomBelow(100) <= 50 {
                if self.stealthPathBlocked(actor, other, 6) != 0 {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                self.setActorAction(actor, 74);
                self.put_i32(actor + field::Actor_attacker, actor);
                self.put_i32(actor + field::Actor_victim, other);
                self.setActorAction(other, 74);
                self.put_i32(other + field::Actor_attacker, actor);
                self.put_i32(other + field::Actor_victim, other);
                {
                    let place = other + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 64);
                };
                {
                    let place = other + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 512);
                };
                return 1;
            }
            {
                let place = other + field::Actor_hitFlags;
                self.put_u32(place, self.u32(place) & ((!0x100000) as u32));
            };
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn isCivilianId(&self, id: i16) -> i32 {
        if ((id as i32) >= 5100) && ((id as i32) <= 8999) {
            return 1;
        }
        if (id as i32) == 9600 {
            return 1;
        }
        0
    }
    pub(crate) fn tryCarryBody(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut i: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut dy: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut distanceSquared: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut reach: f32 = 0.0f32;
        if !(((self.u8(actor + field::Actor_specialMoves) as i32) & 1) != 0) {
            return 0;
        }
        reach = self.f32((actor + 80) + field::Actor_radius);
        i = 0;
        'cycle1: while i < self.i32(data::nearbyTargetCount) {
            other = self.i32(data::nearbyTargets + i * 4);
            if (!(other != 0) || !(self.isCombatantId(self.i16(other + field::Actor_id)) != 0))
                || (self.isCivilianId(self.i16(other + field::Actor_id)) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(other + field::Actor_statusFlags) & 0x40000000) != 0)
                || ((self.u64(other + field::Actor_actionFlags) & 0x20000000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dy = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y);
            if (dy < -20.0f32) || (dy > 20.0f32) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distanceSquared = (dx * dx) + (dz * dz);
            radius = reach + self.f32((other + 80) + field::Actor_radius);
            if distanceSquared > (radius * radius) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.stealthPathBlocked(actor, other, 1) != 0 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            self.setActorAction(actor, 64);
            self.put_i32(actor + field::Actor_victim, other);
            self.put_i32(actor + field::Actor_attacker, actor);
            self.put_i32(
                other + field::Actor_updateAction,
                self.i32(
                    self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                        + 260,
                ),
            );
            self.put_i32(other + field::Actor_action, 65);
            self.put_i16(other + field::Actor_actionStep, 0);
            self.put_i16(other + field::Actor_actionSubstep, 0);
            self.put_i32(
                other + field::Actor_partnerMotions,
                self.i32(actor + field::Actor_motions),
            );
            self.put_i32(other + field::Actor_victim, other);
            self.put_i32(other + field::Actor_attacker, actor);
            return 1;
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn selectComboTarget(&self, actor: i32, list: i32, count: i32) -> i32 {
        let mut other: i32 = 0;
        let mut i: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut range: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut nearest: f32 = 0.0f32;
        self.put_i32(actor + field::Actor_comboTarget, 0);
        reach = 240.0f32 + self.f32((actor + 80) + field::Actor_radius);
        i = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if ((other != 0)
                && ((((self.i16(other + field::Actor_id) as i32) >= 1)
                    && ((self.i16(other + field::Actor_id) as i32) < 6))
                    || (((self.i16(other + field::Actor_id) as i32) >= 1000)
                        && ((self.i16(other + field::Actor_id) as i32) <= 9600))))
                && (actor != other)
            {
                if self.absoluteFloat(
                    self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                        - self.f32((other + field::Actor_position) + field::Vec4_y),
                ) >= 300.0f32
                {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                if (self.u64(other + field::Actor_actionFlags) & 0x18020) != 0 {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                x = self.f32((other + field::Actor_position) + field::Vec4_x)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
                z = self.f32((other + field::Actor_position) + field::Vec4_z)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
                distance = (x * x) + (z * z);
                range = reach + self.f32((other + 80) + field::Actor_radius);
                if distance > (range * range) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                if (self.i32(actor + field::Actor_comboTarget) != 0) && (nearest <= distance) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                angle = self.facingOffset(
                    x,
                    z,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                if (angle >= (-3.1415927410125732f32 / 3.0f32))
                    && (angle <= (3.1415927410125732f32 / 3.0f32))
                {
                    self.put_i32(actor + field::Actor_comboTarget, other);
                    self.put_f32(actor + field::Actor_comboTurn, angle);
                    nearest = distance;
                }
            }
            i = i.wrapping_add(1);
        }
        self.i32(actor + field::Actor_comboTarget)
    }
    pub(crate) fn guardResponse(&self, actor: i32, source: i32) -> i32 {
        let mut angle: f32 = 0.0f32;
        if !(self.hasActorAction(actor, 29) != 0) {
            return 0;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 0x400000000000) != 0 {
            if (self.u64(actor + field::Actor_actionFlags) & 0x4000000000000) != 0 {
                if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                    return 15;
                }
                if ((self.i16(source + field::Actor_id) as i32) != 0x2788)
                    && ((self.i16(source + field::Actor_id) as i32) != 0x2714)
                {
                    return if (self.u32(source + field::Actor_hitFlags) & 0x4000000) != 0 {
                        14
                    } else {
                        13
                    };
                }
            } else {
                if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                    return 12;
                }
                if ((self.i16(source + field::Actor_id) as i32) != 0x2788)
                    && ((self.i16(source + field::Actor_id) as i32) != 0x2714)
                {
                    return if (self.u32(source + field::Actor_hitFlags) & 0x4000000) != 0 {
                        11
                    } else {
                        10
                    };
                }
            }
        }
        if ((self.u64(actor + field::Actor_actionFlags) & 0x400000000) != 0)
            && ((self.u32(source + field::Actor_hitFlags) & 0x4000000) != 0)
        {
            return 8;
        }
        if ((self.u64(actor + field::Actor_actionFlags) & 0x200000) != 0)
            && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0)
        {
            return 4;
        }
        if (((self.u64(actor + field::Actor_actionFlags) & 0x1000000000000) != 0)
            && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0))
            && (({
                angle = self.relativeBearing(
                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                angle
            } >= -1.5707963705062866f32)
                && (angle <= 1.5707963705062866f32))
        {
            return 4;
        }
        if (((self.u64(actor + field::Actor_actionFlags) & 0x800000000000) != 0)
            && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0))
            && (({
                angle = self.relativeBearing(
                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                angle
            } >= -1.5707963705062866f32)
                && (angle <= 1.5707963705062866f32))
        {
            return 6;
        }
        if ((self.u64(actor + field::Actor_actionFlags) & 0x100000) != 0)
            && !((self.u32(source + field::Actor_hitFlags) & 0x20000) != 0)
        {
            return 1;
        }
        if ((((self.u64(actor + field::Actor_actionFlags) & 0x100000000) != 0)
            && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0))
            && ((self.i16(source + field::Actor_id) as i32) != 5100))
            && (({
                angle = self.relativeBearing(
                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                angle
            } >= -1.5707963705062866f32)
                && (angle <= 1.5707963705062866f32))
        {
            return 5;
        }
        if ((((self.u64(actor + field::Actor_actionFlags) & 0x800000000) != 0)
            && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0))
            && ((self.i16(source + field::Actor_id) as i32) != 5100))
            && (({
                angle = self.relativeBearing(
                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                angle
            } >= -1.5707963705062866f32)
                && (angle <= 1.5707963705062866f32))
        {
            return 9;
        }
        if ((self.i32(actor + field::Actor_action) as u32) < 5) || (self.canCounterGrab(actor) != 0)
        {
            if (self.u32(source + field::Actor_hitFlags) & 0x20000) != 0 {
                if (((((self.u32(actor + field::Actor_abilities) & 8192) != 0)
                    && ((self.u32(source + field::Actor_hitFlags) & 0x4000000) != 0))
                    && ((self.u32(actor + field::Actor_inputFlags) & 1024) != 0))
                    && ((self.i8(actor + field::Actor_parryWindow) as i32) > 0))
                    && (({
                        angle = self.relativeBearing(
                            self.f32((actor + field::Actor_position) + field::Vec4_x)
                                - self.f32(
                                    ((source + 80) + field::Actor_collisionCenter) + field::Vec4_x,
                                ),
                            self.f32((actor + field::Actor_position) + field::Vec4_z)
                                - self.f32(
                                    ((source + 80) + field::Actor_collisionCenter) + field::Vec4_z,
                                ),
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        angle
                    } >= -1.5707963705062866f32)
                        && (angle <= 1.5707963705062866f32))
                {
                    return 8;
                }
                return 0;
            }
            if ({
                angle = self.relativeBearing(
                    self.f32((actor + field::Actor_position) + field::Vec4_x)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32((actor + field::Actor_position) + field::Vec4_z)
                        - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                );
                angle
            } >= -1.5707963705062866f32)
                && (angle <= 1.5707963705062866f32)
            {
                if !(self.isPlayer(actor) != 0) {
                    if self.rollEnemyGuard(actor) != 0 {
                        {
                            let place = actor + field::Actor_guardMeter;
                            self.put_i16(
                                place,
                                ((self.i16(place) as i32)
                                    - (self.i16(source + field::Actor_guardDamage) as i32))
                                    as i16,
                            );
                        };
                        if !((self.u32(source + field::Actor_hitFlags) & 0x10000) != 0)
                            && ((self.i16(actor + field::Actor_guardMeter) as i32) > 0)
                        {
                            return 1;
                        }
                        self.put_i16(
                            actor + field::Actor_guardMeter,
                            (self.i16(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_guardLimit,
                            ) as i32)
                                .wrapping_shl(3) as i16,
                        );
                        return 2;
                    }
                    return 0;
                }
                if (self.u32(actor + field::Actor_inputFlags) & 1024) != 0 {
                    {
                        let place = actor + field::Actor_guardMeter;
                        self.put_i16(
                            place,
                            ((self.i16(place) as i32)
                                - (self.i16(source + field::Actor_guardDamage) as i32))
                                as i16,
                        );
                    };
                    if ((self.u32(source + field::Actor_hitFlags) & 0x10000) != 0)
                        || ((self.i16(actor + field::Actor_guardMeter) as i32) <= 0)
                    {
                        self.put_i16(
                            actor + field::Actor_guardMeter,
                            (self.i16(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_guardLimit,
                            ) as i32)
                                .wrapping_shl(3) as i16,
                        );
                        return 2;
                    }
                    return if (((self.u32(actor + field::Actor_abilities) & 2048) != 0)
                        && ((self.i8(actor + field::Actor_parryWindow) as i32) > 0))
                        && (self.isCombatantId(self.i16(source + field::Actor_id)) != 0)
                    {
                        3
                    } else {
                        1
                    };
                }
                if ((self.u16(actor + field::Actor_modifiers) as i32) & 1) != 0 {
                    return (self.randomBelow(100) < 20) as i32;
                }
            }
        }
        0
    }
    pub(crate) fn recordUncreditedDeath(&self, actor: i32) {
        if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000) != 0) {
            if (self.i16(actor + field::Actor_id) as i32) == 100 {
                self.recordOtherCivilianDeath();
            } else if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 1) != 0) {
                self.recordOtherEnemyDeath();
            }
            self.put_i8(actor + field::Actor_resetAtSpawn, 4);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 0x8000);
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 0x100000000);
            };
        }
    }
    pub(crate) fn directKillMethod(&self, source: i32) -> i32 {
        match self.u32(source + field::Actor_hitFlags) & 63 {
            4 | 2 => {
                return 8;
            }
            _ => {
                return 6;
            }
        }
        0
    }
    pub(crate) fn applyHitDamage(
        &self,
        actor: i32,
        mut damage: f32,
        source: i32,
        flags: u32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut attacker: i32 = 0;
        let mut stealth: i32 = 0;
        let mut fatal: i32 = 0;
        let mut method: i32 = 0;
        let mut chance: i32 = 0;
        let mut kind: i32 = 0;
        let facing = locals.at(0);
        let direction = locals.at(16);
        let mut unit: i32 = 0;
        attacker = 0;
        stealth = 0;
        fatal = 0;
        method = 0;
        chance = 0;
        match self.i16(data::difficulty) as i32 {
            0 => {
                damage = damage
                    * (if self.isPlayer(actor) != 0 {
                        0.800000011920929f32
                    } else {
                        1.2999999523162842f32
                    });
            }
            2 => {
                damage = damage
                    * (if self.isPlayer(actor) != 0 {
                        1.2999999523162842f32
                    } else {
                        0.800000011920929f32
                    });
            }
            _ => {
                damage = damage
                    * (if self.isPlayer(actor) != 0 {
                        1.0f32
                    } else {
                        1.0f32
                    });
            }
        }
        if ((self.u8(actor + field::Actor_damageFlags) as i32) & 32) != 0 {
            damage = 0.0f32;
        }
        self.rememberDamageSource(actor, source);
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            self.put_f32(actor + field::Actor_health, 0.0f32);
            self.put_f32(actor + field::Actor_previousHealth, 0.0f32);
            return 1;
        }
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0)
            && ((self.i16(data::roster + field::ActorRoster_soundMode) as i32) <= 15)
        {
            stealth = self.killEligibility(actor);
        }
        if (flags & 32) != 0 {
            stealth = 0;
        }
        if source != 0 {
            if ((self.i16(source + field::Actor_id) as i32) >= 0x2760)
                && ((self.i16(source + field::Actor_id) as i32) <= 0x2763)
            {
                kind = 3;
            } else if ((self.i16(source + field::Actor_id) as i32) >= 10000)
                && ((self.i16(source + field::Actor_id) as i32) <= 0x2787)
            {
                kind = 1;
            } else if ((self.i16(source + field::Actor_id) as i32) >= 0x2788)
                && ((self.i16(source + field::Actor_id) as i32) <= 0x4e1f)
            {
                kind = 2;
            } else {
                kind = 0
            }
            match kind {
                1 => {
                    chance = 60;
                    attacker = self.i32((source + 80) + field::Actor_owner);
                    match self.i16(source + field::Actor_id) as i32 {
                        0x2748 => {
                            if stealth != 0 {
                                damage = 10000.0f32;
                                method = 7;
                            }
                        }
                        0x2717 => {
                            if stealth != 0 {
                                damage = 10000.0f32;
                                method = 9;
                                chance = 30;
                            }
                        }
                        0x2764 => method = 7,
                        0x2713 => {
                            if ((stealth != 0)
                                && (self.isCombatantId(self.i16(attacker + field::Actor_id)) != 0))
                                && ((self.u32(attacker + field::Actor_abilities) & 0x8000) != 0)
                            {
                                self.defaultVector(facing);
                                self.defaultVector(direction);
                                if (self.f32(
                                    ((source + 80) + field::Actor_collisionCenter) + field::Vec4_y,
                                ) - self.f32((actor + field::Actor_position) + field::Vec4_y))
                                    < (0.800000011920929f32
                                        * self.f32((actor + 80) + field::Actor_collisionOffset))
                                {
                                    self.put_f32(
                                        facing + field::Vec4_x,
                                        self.angleSin(
                                            self.f32(
                                                (actor + field::Actor_rotation) + field::Vec4_y,
                                            ),
                                        ),
                                    );
                                    self.put_f32(
                                        facing + field::Vec4_z,
                                        self.angleCos(
                                            self.f32(
                                                (actor + field::Actor_rotation) + field::Vec4_y,
                                            ),
                                        ),
                                    );
                                    self.put_f32(
                                        facing + field::Vec4_x,
                                        self.put_f32(facing + field::Vec4_w, 0.0f32),
                                    );
                                    unit = direction;
                                    self.normalizeXYZ(unit, source + field::HeldObject_velocity);
                                    if self.dotXYZ(direction, facing) < 0.0f32 {
                                        damage = 10000.0f32;
                                        chance = 100;
                                    }
                                }
                            }
                            method = 7;
                        }
                        _ => method = 7,
                    }
                }
                2 => {
                    chance = 60;
                    attacker = self.i32((source + 80) + field::Actor_owner);
                    method = 7;
                }
                _ => {
                    chance = 60;
                    if ((stealth != 0) && ((self.i16(source + field::Actor_id) as i32) > 0))
                        && ((self.i16(source + field::Actor_id) as i32) <= 5)
                    {
                        damage = 10000.0f32;
                    }
                    attacker = source;
                    method = self.directKillMethod(source);
                }
            }
        }
        if actor == self.i32(data::primaryPlayer) {
            if self.practice.invulnerable {
                damage = 0.;
            } else if self.practice.bonus != 0 && source != 0 && source != actor {
                damage *= 1. + f32::from(self.practice.bonus) / 100.;
            }
        }
        if !((self.u32(actor + field::Actor_flags) & 2) != 0) {
            self.put_f32(
                actor + field::Actor_previousHealth,
                self.f32(actor + field::Actor_health),
            );
            {
                let place = actor + field::Actor_health;
                self.put_f32(
                    place,
                    self.f32(place)
                        - (damage
                            * (0.699999988079071f32
                                + (0.30000001192092896f32 * self.randomFraction()))),
                );
            };
            if (((self.u8(actor + field::Actor_damageFlags) as i32) & 128) != 0)
                && (self.f32(actor + field::Actor_health) <= 1.0f32)
            {
                self.put_f32(actor + field::Actor_health, 1.0f32);
            }
            if self.isPlayer(actor) != 0 {
                self.recordDamageTaken(self.i16(actor + field::Actor_slot) as i32);
            } else if self.isPlayer(attacker) != 0 {
                self.recordHit(self.i16(attacker + field::Actor_slot) as i32);
            }
        } else {
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!2) as u32));
            };
        }
        if self.f32(actor + field::Actor_health) < 1.0f32 {
            if !(self.isPlayer(actor) != 0) {
                self.put_u16(actor + field::Actor_reaction, 1);
            } else {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x800000);
                };
            }
            self.put_f32(actor + field::Actor_health, 0.0f32);
            self.setActorMode(actor, 6);
            fatal = 1;
            if attacker != 0 {
                if (self.isPlayer(attacker) != 0) && (actor != self.i32(data::primaryPlayer)) {
                    if ((self.i16(actor + field::Actor_id) as i32) >= 100)
                        && ((self.i16(actor + field::Actor_id) as i32) <= 999)
                    {
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000) != 0) {
                            self.recordCivilianKill(self.i16(attacker + field::Actor_slot) as i32);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x100000000);
                            };
                        }
                    } else if stealth != 0 {
                        if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000) != 0) {
                            if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 1) != 0) {
                                self.recordStealthKill(
                                    self.i16(attacker + field::Actor_slot) as i32,
                                    method,
                                );
                            }
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 0x100000000);
                            };
                            if !(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0) {
                                self.put_i16(
                                    actor + field::Actor_killBonus,
                                    self.rollKillBonus(chance) as i16,
                                );
                            }
                        }
                        self.spawnZanEn(actor);
                    } else if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000) != 0) {
                        if ((self.u8(actor + field::Actor_scoreFlags) as i32) & 8) != 0 {
                            self.recordMarkedKill(self.i16(attacker + field::Actor_slot) as i32);
                        }
                        if !(((self.u8(actor + field::Actor_scoreFlags) as i32) & 1) != 0) {
                            self.recordNormalKill(self.i16(attacker + field::Actor_slot) as i32);
                        }
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x100000000);
                        };
                    }
                } else {
                    self.recordUncreditedDeath(actor);
                }
            } else {
                self.recordUncreditedDeath(actor);
            }
        }
        if self.isLocalPlayer(actor) != 0 {
            if self.actorAilments(actor) != 0 {
                self.put_u32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_flags,
                    32,
                );
            } else {
                {
                    let place = ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_flags;
                    self.put_u32(place, self.u32(place) | 16);
                };
            }
        }
        if self.isPlayer(actor) != 0 {
            if !((flags & 64) != 0) {
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_previousHealth,
                    self.f32(actor + field::Actor_previousHealth),
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_health,
                    self.f32(actor + field::Actor_health),
                );
            }
            self.put_i16(actor + field::Actor_disguiseTimer, 0);
        }
        fatal
    }
    pub(crate) fn enemyHitResponse(&self, actor: i32, source: i32) -> i32 {
        let mut type_: u32 = 0;
        let mut damage: f32 = 0.0f32;
        let mut result: i32 = 0;
        let mut x: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut range: i32 = 0;
        let mut skip: i32 = 0;
        let mut item: i32 = 0;
        if (self.i16(source + field::Actor_id) as i32) == 0x2788 {
            if ({
                let place = actor + field::Actor_hitCount;
                let prior_value = self.i8(place);
                self.put_i8(place, prior_value.wrapping_add(1));
                prior_value
            } as i32)
                >= 3
            {
                return -1;
            }
        } else {
            self.put_i8(actor + field::Actor_hitCount, 0);
        }
        if (self.u32(source + field::Actor_hitFlags) & 0x2000000) != 0 {
            if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                return -1;
            }
        } else if ((self.u32(source + field::Actor_hitFlags) & 0x1000000) != 0)
            && ((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
        {
            return -1;
        }
        if ((self.u32(source + field::Actor_hitFlags) & 0x800000) != 0)
            && ((self.u64(actor + field::Actor_actionFlags) & 2) != 0)
        {
            return -1;
        }
        type_ = self.u32(source + field::Actor_hitFlags) & 4032;
        damage = self.f32(source + field::Actor_attackPower);
        if (self.u32(source + field::Actor_hitFlags) & 0x10000000) != 0 {
            radius = 10.0f32 + self.f32((actor + 80) + field::Actor_radius);
            x = self.f32((actor + field::Actor_position) + field::Vec4_x)
                - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            z = self.f32((actor + field::Actor_position) + field::Vec4_z)
                - self.f32(((source + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distance = ((x * x) + (z * z)) - (radius * radius);
            if distance < 2500.0f32 {
                damage = self.f32(source + field::Actor_attackPower);
                range = 2;
            } else if distance < 10000.0f32 {
                damage = 0.6000000238418579f32 * self.f32(source + field::Actor_attackPower);
                range = 1;
            } else {
                damage = 0.4000000059604645f32 * self.f32(source + field::Actor_attackPower);
                range = 0;
            }
            if !(range != 0) {
                skip = (((self.isPlayer(actor) != 0)
                    || (self.f32(actor + field::Actor_health) < 1.0f32))
                    || ((self.u64(actor + field::Actor_actionFlags) & 4) != 0))
                    as i32;
                if !(skip != 0) {
                    type_ = 448;
                }
            }
        }
        if type_ == 1280 {
            self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
            self.attachTimedCharge(source, actor, 11);
            return -1;
        }
        if (self.u64(actor + field::Actor_actionFlags) & 0x10000) != 0 {
            if (self.u32(source + field::Actor_hitFlags) & 0x8000) != 0 {
                self.applyHitDamage(actor, damage, source, 0);
                return 3;
            }
            return -1;
        }
        match type_ {
            576 => {
                if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                    if self.f32(source + field::Actor_health) < 1.0f32 {
                        return -1;
                    }
                    return if self.stealthPathBlocked(source, actor, 1) != 0 {
                        -1
                    } else {
                        11
                    };
                }
            }
            640 => {
                if (self.u32(source + field::Actor_abilities) & 128) != 0 {
                    if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                        self.applyHitDamage(actor, damage, source, 64);
                        if (self.u64(actor + field::Actor_actionFlags) & 0x20000000000) != 0 {
                            return 29;
                        }
                        return if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                            4
                        } else {
                            28
                        };
                    }
                } else if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                    if self.f32(source + field::Actor_health) < 1.0f32 {
                        return -1;
                    }
                    return if self.stealthPathBlocked(source, actor, 1) != 0 {
                        -1
                    } else {
                        12
                    };
                }
            }
            704 => {
                if self.isCombatantId(
                    self.i16(self.i32((source + 80) + field::Actor_owner) + field::Actor_id),
                ) != 0
                {
                    return 13;
                }
            }
            768 => {
                if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                    if !(self.u16(self.i32(source + field::Actor_profile) + field::ActorProfile_id)
                        != 0)
                        && (self.i32(source + field::Actor_action) == 68)
                    {
                        return -1;
                    }
                    if self.stealthPathBlocked(source, actor, 1) != 0 {
                        return -1;
                    }
                    return 14;
                }
            }
            1216 => {
                if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                    && (self.isCombatantId(
                        self.i16(self.i32((source + 80) + field::Actor_owner) + field::Actor_id),
                    ) != 0)
                {
                    item = source;
                    if (self.u32(item + field::HeldObject_flags) & 0x4000) != 0 {
                        return -1;
                    }
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x4000);
                    };
                    return 30;
                }
            }
            _ => {}
        }
        if (self.u64(actor + field::Actor_actionFlags) & 4096) != 0 {
            match type_ {
                192 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 5;
                }
                64 | 256 | 128 => {}
                _ => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 9;
                }
            }
        } else if ((((((self.u64(actor + field::Actor_actionFlags) & 2048) != 0)
            && (type_ != 896))
            && (type_ != 832))
            && (type_ != 128))
            && (type_ != 256))
            && (type_ != 64)
        {
            self.applyHitDamage(actor, damage, source, 0);
            if self.u32(source + field::Actor_hitFlags) == 4289 {
                return 5;
            }
            return 6;
        }
        if type_ == 1024 {
            if (self.u64(actor + field::Actor_actionFlags) & 0x1000008020) != 0 {
                return -1;
            }
        } else if type_ == 1088 {
            if (self.u64(actor + field::Actor_actionFlags) & 0x1000408020) != 0 {
                return -1;
            }
            if !(self.canRepeatContactHit(actor, source) != 0) {
                return -1;
            }
        }
        result = (self.applyHitDamage(actor, damage, source, 0) != 0) as i32;
        if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
            self.put_i16(source + field::Actor_disguiseTimer, 0);
        }
        if !(result != 0) {
            match type_ {
                1024 => {
                    return 25;
                }
                960 => {
                    return 23;
                }
                512 => {
                    return 24;
                }
                320 => {
                    return if (self.u64(actor + field::Actor_actionFlags) & 0x408420) != 0 {
                        -1
                    } else {
                        17
                    };
                }
                448 => {
                    return 15;
                }
                1088 => {
                    return 26;
                }
                1344 => {
                    return 32;
                }
                384 => {
                    if !((self.u64(actor + field::Actor_actionFlags) & 0x8000000000) != 0) {
                        result = 27;
                    }
                }
                _ => {}
            }
        }
        match type_ {
            832 => {
                return 8;
            }
            256 => {
                return 10;
            }
            64 => {
                return 4;
            }
            896 => {
                return 31;
            }
            192 => {
                return 5;
            }
            128 => {
                return 18;
            }
            _ => {
                if (self.u64(actor + field::Actor_actionFlags) & 68) != 0 {
                    result = 4;
                }
            }
        }
        result
    }
    pub(crate) fn playerHitResponse(&self, actor: i32, source: i32) -> i32 {
        let locals = self.locals(32);
        let mut type_: u32 = 0;
        let mut damage: f32 = 0.0f32;
        let mut result: i32 = 0;
        let joint = locals.at(0);
        let delta = locals.at(16);
        let mut out: i32 = 0;
        let mut item: i32 = 0;
        let mut block_id = 164;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    return result;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    result = 4;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 68) != 0 {
                        2
                    } else {
                        1
                    };
                }
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    return 2;
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = if self.i32(actor + field::Actor_action) == 36 {
                        6
                    } else {
                        5
                    };
                }
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    return 32;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    return 26;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    return 25;
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    return 24;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    return 23;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    return if (self.u64(actor + field::Actor_actionFlags) & 0x408420) != 0 {
                        -1
                    } else {
                        17
                    };
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    return 18;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    return 5;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    return 31;
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    return 8;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    return 4;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    return 10;
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    result = 27;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id =
                        if !((self.u64(actor + field::Actor_actionFlags) & 0x8000000000) != 0) {
                            23
                        } else {
                            22
                        };
                }
                25 => {
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = match type_ {
                        1344 => 9,
                        1088 => 10,
                        1024 => 11,
                        512 => 12,
                        960 => 13,
                        320 => 14,
                        128 => 15,
                        192 => 16,
                        896 => 17,
                        832 => 18,
                        448 => 19,
                        64 => 20,
                        256 => 21,
                        384 => 25,
                        _ => 8,
                    };
                }
                27 => {
                    block_id = 26;
                    continue 'jump;
                }
                28 => block_id = if !(result != 0) { 27 } else { 4 },
                29 => {
                    result = self.applyHitDamage(actor, damage, source, 0);
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    return -1;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x1020008020) != 0 {
                        31
                    } else {
                        30
                    };
                }
                33 => {
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    block_id = 29;
                    continue 'jump;
                }
                35 => {
                    return -1;
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    block_id = if !(self.canRepeatContactHit(actor, source) != 0) {
                        35
                    } else {
                        34
                    };
                }
                37 => {
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    return -1;
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x1020408020) != 0 {
                        38
                    } else {
                        37
                    };
                }
                40 => {
                    block_id = 39;
                    continue 'jump;
                }
                41 => block_id = if type_ == 1088 { 40 } else { 29 },
                42 => block_id = if type_ == 1024 { 33 } else { 41 },
                43 => {
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 9;
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    block_id = if !((self.u32(source + field::Actor_hitFlags) & 448) != 0) {
                        45
                    } else {
                        44
                    };
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 5;
                    block_id = 47;
                    continue 'jump;
                }
                49 => block_id = if type_ == 192 { 48 } else { 47 },
                50 => {
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 6;
                    block_id = 43;
                    continue 'jump;
                }
                52 => {
                    block_id = if ((((((self.u64(actor + field::Actor_actionFlags) & 2048) != 0)
                        && (type_ != 896))
                        && (type_ != 832))
                        && (type_ != 128))
                        && (type_ != 256))
                        && (type_ != 64)
                    {
                        51
                    } else {
                        43
                    };
                }
                53 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 4096) != 0 {
                        50
                    } else {
                        52
                    };
                }
                54 => {
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    block_id = 54;
                    continue 'jump;
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x4000);
                    };
                    return 30;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    return -1;
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = if (self.u32(item + field::HeldObject_flags) & 0x4000) != 0 {
                        57
                    } else {
                        56
                    };
                }
                59 => {
                    item = source;
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id =
                        if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                            && (self.isCombatantId(self.i16(
                                self.i32((source + 80) + field::Actor_owner) + field::Actor_id,
                            )) != 0)
                        {
                            59
                        } else {
                            55
                        };
                }
                61 => {
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    return 14;
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    return -1;
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = if self.stealthPathBlocked(source, actor, 1) != 0 {
                        64
                    } else {
                        63
                    };
                }
                66 => {
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    return -1;
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    block_id = if !(self
                        .u16(self.i32(source + field::Actor_profile) + field::ActorProfile_id)
                        != 0)
                        && (self.i32(source + field::Actor_action) == 68)
                    {
                        67
                    } else {
                        66
                    };
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                        69
                    } else {
                        62
                    };
                }
                71 => {
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    block_id = 54;
                    continue 'jump;
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    return 13;
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    block_id = if self.isCombatantId(
                        self.i16(self.i32((source + 80) + field::Actor_owner) + field::Actor_id),
                    ) != 0
                    {
                        73
                    } else {
                        72
                    };
                }
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    block_id = 54;
                    continue 'jump;
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    return if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        4
                    } else {
                        28
                    };
                    block_id = 77;
                    continue 'jump;
                }
                79 => {
                    return 29;
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x20000000000) != 0
                    {
                        79
                    } else {
                        78
                    };
                }
                81 => {
                    self.applyHitDamage(actor, damage, source, 64);
                    block_id = 80;
                    continue 'jump;
                }
                82 => {
                    block_id = if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                        81
                    } else {
                        77
                    };
                }
                83 => {
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    return if self.stealthPathBlocked(source, actor, 1) != 0 {
                        -1
                    } else {
                        12
                    };
                    block_id = 76;
                    continue 'jump;
                }
                85 => {
                    return -1;
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    block_id = if self.f32(source + field::Actor_health) < 1.0f32 {
                        85
                    } else {
                        84
                    };
                }
                87 => {
                    block_id = 86;
                    continue 'jump;
                }
                88 => {
                    block_id = if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                        87
                    } else {
                        76
                    };
                }
                89 => {
                    block_id = if (self.u32(source + field::Actor_abilities) & 128) != 0 {
                        83
                    } else {
                        88
                    };
                }
                90 => {
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    block_id = 54;
                    continue 'jump;
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    return if self.stealthPathBlocked(source, actor, 1) != 0 {
                        -1
                    } else {
                        11
                    };
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    return -1;
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = if self.f32(source + field::Actor_health) < 1.0f32 {
                        93
                    } else {
                        92
                    };
                }
                95 => {
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    block_id = if self.isCombatantId(self.i16(source + field::Actor_id)) != 0 {
                        95
                    } else {
                        91
                    };
                }
                97 => {
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id = match type_ {
                        1216 => 61,
                        768 => 71,
                        704 => 75,
                        640 => 90,
                        576 => 97,
                        _ => 54,
                    };
                }
                99 => {
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    return -1;
                    block_id = 99;
                    continue 'jump;
                }
                101 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 3;
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = if (self.u32(source + field::Actor_hitFlags) & 0x8000) != 0 {
                        101
                    } else {
                        100
                    };
                }
                103 => {
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x10000) != 0 {
                        103
                    } else {
                        99
                    };
                }
                105 => {
                    block_id = 104;
                    continue 'jump;
                }
                106 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 19;
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x80000000) != 0 {
                        106
                    } else {
                        105
                    };
                }
                108 => {
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    self.applyHitDamage(actor, damage, source, 0);
                    return 20;
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    return -1;
                    block_id = 109;
                    continue 'jump;
                }
                111 => block_id = if type_ == 1024 { 110 } else { 109 },
                112 => {
                    block_id = 111;
                    continue 'jump;
                }
                113 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                        112
                    } else {
                        108
                    };
                }
                114 => {
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    return if self.applyHitDamage(actor, damage, source, 0) != 0 {
                        1
                    } else {
                        22
                    };
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 0x200000000) != 0 {
                        115
                    } else {
                        114
                    };
                }
                117 => {
                    block_id = 116;
                    continue 'jump;
                }
                118 => {
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    return 21;
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    block_id = 28;
                    continue 'jump;
                    block_id = 119;
                    continue 'jump;
                }
                121 => block_id = if result != 0 { 120 } else { 119 },
                122 => {
                    result = self.applyHitDamage(
                        actor,
                        self.f32(source + field::Actor_attackPower),
                        source,
                        0,
                    );
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    block_id = if (self.f32(source + field::Actor_attackPower) < 40.0f32)
                        && ((self.i16(actor + field::Actor_staggerResistance) as i32) > 0)
                    {
                        122
                    } else {
                        118
                    };
                }
                124 => {
                    {
                        let place = actor + field::Actor_staggerResistance;
                        self.put_i16(
                            place,
                            ((self.i16(place) as i32)
                                - (self.i16(source + field::Actor_guardDamage) as i32))
                                as i16,
                        );
                    };
                    block_id = 123;
                    continue 'jump;
                }
                125 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 0x8000000) != 0 {
                        124
                    } else {
                        117
                    };
                }
                126 => {
                    block_id = 125;
                    continue 'jump;
                }
                127 => {
                    self.rememberHit(actor, self.u16(source + field::Actor_hitSerial));
                    self.attachTimedCharge(source, actor, 11);
                    return -1;
                    block_id = 126;
                    continue 'jump;
                }
                128 => block_id = if type_ == 1280 { 127 } else { 126 },
                129 => {
                    block_id = 128;
                    continue 'jump;
                }
                130 => {
                    block_id = 129;
                    continue 'jump;
                }
                131 => {
                    return -1;
                    block_id = 130;
                    continue 'jump;
                }
                132 => block_id = if !(result != 0) { 131 } else { 130 },
                133 => {
                    self.defaultVector(joint);
                    self.defaultVector(delta);
                    self.jointPosition(joint, actor + field::Actor_model, 1);
                    out = delta;
                    self.storeVector(out, (source + 80) + field::Actor_collisionCenter);
                    {
                        let place = delta + field::Vec4_y;
                        self.put_f32(place, self.f32(place) - 25.0f32);
                    };
                    out = delta;
                    self.subtractVector(out, out, joint);
                    result = (self.clearSight(joint, delta, (!16) as u32, 16) != 0) as i32;
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    block_id = if (self.i16(source + field::Actor_id) as i32) == 0x271f {
                        133
                    } else {
                        129
                    };
                }
                135 => {
                    block_id = 134;
                    continue 'jump;
                }
                136 => {
                    damage = self.f32(source + field::Actor_attackPower);
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    damage = 0.5f32 * self.f32(source + field::Actor_attackPower);
                    block_id = 135;
                    continue 'jump;
                }
                138 => {
                    damage = 0.30000001192092896f32 * self.f32(source + field::Actor_attackPower);
                    block_id = 135;
                    continue 'jump;
                }
                139 => {
                    damage = 0.699999988079071f32 * self.f32(source + field::Actor_attackPower);
                    block_id = 135;
                    continue 'jump;
                }
                140 => {
                    block_id = if (self.i16(source + field::Actor_id) as i32) == 0x2713 {
                        138
                    } else {
                        139
                    };
                }
                141 => {
                    block_id = if self.u32(source + field::Actor_hitFlags) == 0x410b {
                        137
                    } else {
                        140
                    };
                }
                142 => {
                    block_id = if !(((self.u16(actor + field::Actor_modifiers) as i32) & 1) != 0) {
                        136
                    } else {
                        141
                    };
                }
                143 => {
                    type_ = self.u32(source + field::Actor_hitFlags) & 4032;
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    return -1;
                    block_id = 143;
                    continue 'jump;
                }
                145 => {
                    block_id = if ((self.u32(source + field::Actor_hitFlags) & 0x800000) != 0)
                        && ((self.u64(actor + field::Actor_actionFlags) & 2) != 0)
                    {
                        144
                    } else {
                        143
                    };
                }
                146 => {
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    block_id = 146;
                    continue 'jump;
                }
                148 => {
                    return -1;
                    block_id = 147;
                    continue 'jump;
                }
                149 => {
                    block_id = if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                        148
                    } else {
                        147
                    };
                }
                150 => {
                    block_id = 149;
                    continue 'jump;
                }
                151 => {
                    return -1;
                    block_id = 146;
                    continue 'jump;
                }
                152 => {
                    block_id = if ((self.u32(source + field::Actor_hitFlags) & 0x1000000) != 0)
                        && ((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                    {
                        151
                    } else {
                        146
                    };
                }
                153 => {
                    block_id = if (self.u32(source + field::Actor_hitFlags) & 0x2000000) != 0 {
                        150
                    } else {
                        152
                    };
                }
                154 => {
                    block_id = 153;
                    continue 'jump;
                }
                155 => {
                    return -1;
                    block_id = 154;
                    continue 'jump;
                }
                156 => {
                    block_id = if ((self.i16(source + field::Actor_id) as i32) == 0x2765)
                        && (((self.u16(actor + field::Actor_modifiers) as i32) & 1) != 0)
                    {
                        155
                    } else {
                        154
                    };
                }
                157 => {
                    block_id = 156;
                    continue 'jump;
                }
                158 => {
                    block_id = 157;
                    continue 'jump;
                }
                159 => {
                    return -1;
                    block_id = 158;
                    continue 'jump;
                }
                160 => {
                    block_id = if ({
                        let place = actor + field::Actor_hitCount;
                        let prior_value = self.i8(place);
                        self.put_i8(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        >= 3
                    {
                        159
                    } else {
                        158
                    };
                }
                161 => {
                    block_id = 160;
                    continue 'jump;
                }
                162 => {
                    self.put_i8(actor + field::Actor_hitCount, 0);
                    block_id = 157;
                    continue 'jump;
                }
                163 => {
                    block_id = if (self.i16(source + field::Actor_id) as i32) == 0x2788 {
                        161
                    } else {
                        162
                    };
                }
                164 => {
                    block_id = 163;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}

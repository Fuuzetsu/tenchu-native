use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn addYaw(&self, yaw: f32, angle: f32) -> f32 {
        self.wrapAngle(yaw + angle)
    }
    pub(crate) fn yawToPoint(&self, x: f32, z: f32, fromX: f32, fromZ: f32) -> f32 {
        let mut angle: f32 = 0.0f32;
        let dx: f32 = x - fromX;
        let dz: f32 = z - fromZ;
        if dz < 0.0f32 {
            angle = self.addYaw(((dx / dz) as f32).atan(), 0.0f32);
        } else if dz > 0.0f32 {
            angle = self.addYaw(((dx / dz) as f32).atan(), 3.1415927410125732f32);
        } else {
            angle = if dx < -0.0f32 {
                1.5707963705062866f32
            } else {
                -1.5707963705062866f32
            }
        }
        angle
    }
    pub(crate) fn lockYaw(&self, dx: f32, dz: f32) -> f32 {
        if dz < 0.0f32 {
            return self.addYaw(((dx / dz) as f32).atan(), 0.0f32);
        } else if dz > 0.0f32 {
            return self.addYaw(((dx / dz) as f32).atan(), 3.1415927410125732f32);
        } else {
            return if dx < -0.0f32 {
                1.5707963705062866f32
            } else {
                -1.5707963705062866f32
            };
        }
        0.0f32
    }
    pub(crate) fn testLockCandidate(
        &self,
        actor: i32,
        other: i32,
        distance: i32,
        rangeSquared: f32,
        height: f32,
    ) -> i32 {
        if !(other != 0) {
            return 0;
        }
        if actor == other {
            return 0;
        }
        if !((((self.i16(other + field::Actor_id) as i32) > 0)
            && ((self.i16(other + field::Actor_id) as i32) < 6))
            || (((self.i16(other + field::Actor_id) as i32) >= 1000)
                && ((self.i16(other + field::Actor_id) as i32) < 9601)))
        {
            return 0;
        }
        if !(other != 0) {
            return 0;
        }
        if (self.u64(other + field::Actor_statusFlags) & 0x1000000) != 0 {
            return 0;
        }
        if self.f32(other + field::Actor_health) < 1.0f32 {
            return 0;
        }
        if (self.u32(other + field::Actor_flags) & 0x4000) != 0 {
            return 0;
        }
        if ((self.u8(actor + field::Actor_faction) as i32)
            == (self.u8(other + field::Actor_faction) as i32))
            && (self.u8(actor + field::Actor_faction) != 0)
        {
            return 0;
        }
        self.put_f32(
            distance,
            self.f32((other + field::Actor_position) + field::Vec4_y)
                - self.f32((actor + field::Actor_position) + field::Vec4_y),
        );
        if self.f32(distance).abs() > height {
            return 0;
        }
        self.put_f32(
            distance,
            self.distanceSquaredXZ(actor + field::Actor_position, other + field::Actor_position),
        );
        if self.f32(distance) > rangeSquared {
            return 0;
        } else {
            return 1;
        }
        0
    }
    pub(crate) fn updateTargetLock(&self, actor: i32) {
        let locals = self.locals(48);
        let closest = locals.at(0);
        let best = locals.at(16);
        let mut candidate: i32 = 0;
        let distance = locals.at(32);
        let mut delta: f32 = 0.0f32;
        let mut i: i32 = 0;
        'cases1: {
            match self.i8(actor + field::Actor_lockMode) as i32 {
                0 => {
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        self.put_i32(actor + field::Actor_lockedTarget, 0);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        closest + 0,
                        self.put_i32(closest + 4, self.put_i32(closest + 8, 0)),
                    );
                    self.put_f32(
                        best + 0,
                        self.put_f32(best + 4, self.put_f32(best + 8, 600.0f32 * 600.0f32)),
                    );
                    if (self.u16(actor + field::Actor_detectionState) as i32) == 16 {
                        i = 0;
                        'cycle2: while i < (self.i16(data::actorCount) as i32) {
                            candidate = self.i32(self.i32(data::actorList) + i * 4);
                            if !(self.testLockCandidate(
                                actor,
                                candidate,
                                distance,
                                600.0f32 * 600.0f32,
                                300.0f32,
                            ) != 0)
                            {
                                i = i.wrapping_add(1);
                                continue 'cycle2;
                            }
                            delta = self.lockYaw(
                                self.f32((candidate + field::Actor_position) + field::Vec4_x)
                                    - self.f32((actor + field::Actor_position) + field::Vec4_x),
                                self.f32((candidate + field::Actor_position) + field::Vec4_z)
                                    - self.f32((actor + field::Actor_position) + field::Vec4_z),
                            );
                            delta = (self.wrapAngle(
                                delta - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ) as f32)
                                .abs();
                            if delta <= (3.1415927410125732f32 / 3.0f32) {
                                if self.f32(distance) < self.f32(best + 0) {
                                    self.put_f32(best + 0, self.f32(distance));
                                    self.put_i32(closest + 0, candidate);
                                }
                            } else if delta <= ((2.0f32 * 3.1415927410125732f32) / 3.0f32) {
                                if self.f32(distance) < self.f32(best + 4) {
                                    self.put_f32(best + 4, self.f32(distance));
                                    self.put_i32(closest + 4, candidate);
                                }
                            } else if self.f32(distance) < self.f32(best + 8) {
                                self.put_f32(best + 8, self.f32(distance));
                                self.put_i32(closest + 8, candidate);
                            }
                            i = i.wrapping_add(1);
                        }
                        if self.i32(closest + 0) != 0 {
                            self.put_i32(actor + field::Actor_lockedTarget, self.i32(closest + 0));
                        } else if self.i32(closest + 4) != 0 {
                            self.put_i32(actor + field::Actor_lockedTarget, self.i32(closest + 4));
                        } else {
                            self.put_i32(actor + field::Actor_lockedTarget, self.i32(closest + 8));
                        }
                    }
                    if self.i32(actor + field::Actor_lockedTarget) != 0 {
                        self.put_i8(
                            actor + field::Actor_lockMode,
                            self.i8(actor + field::Actor_lockMode).wrapping_add(1),
                        );
                    }
                }
                1 => {
                    self.put_i32(
                        ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_lockTarget,
                        self.i32(actor + field::Actor_lockedTarget),
                    );
                    if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
                        self.put_i32(actor + field::Actor_lockedTarget, 0);
                        self.put_i8(actor + field::Actor_lockMode, 0);
                        break 'cases1;
                    }
                    if !(self.testLockCandidate(
                        actor,
                        self.i32(actor + field::Actor_lockedTarget),
                        distance,
                        900.0f32 * 900.0f32,
                        300.0f32,
                    ) != 0)
                    {
                        self.put_i32(actor + field::Actor_lockedTarget, 0);
                        self.put_i8(actor + field::Actor_lockMode, 0);
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn lockCandidate(
        &self,
        actor: i32,
        other: i32,
        distance: i32,
        rangeSquared: f32,
        height: f32,
    ) -> i32 {
        self.testLockCandidate(actor, other, distance, rangeSquared, height)
    }
}

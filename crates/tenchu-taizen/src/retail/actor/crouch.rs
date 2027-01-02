use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn crouchIdle(&self, actor: i32) {
        let mut motion: i32 = 0;
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.stopFall(actor);
            self.put_i16(actor + field::Actor_stance, 3);
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
            self.put_u64(actor + field::Actor_actionFlags, 2);
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!8) as u64));
            };
            self.put_i16(
                actor + field::Actor_actionStep,
                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
            );
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 512) != 0) {
            self.blendToIdle(actor, 4, 4);
            return;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && (self.trySelectedItem(actor) != 0)
        {
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if !(self.tryStealthOrAction55(actor) != 0) && (self.hasActorAction(actor, 54) != 0) {
                self.setActorAction(actor, 54);
            }
            return;
        }
        if self.tryJumpSpecial(actor) != 0 {
            return;
        }
        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
            self.setActorAction(actor, 9);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            if ((self.i16(actor + field::Actor_stick) as i32) > 0)
                && ((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
            {
                self.setActorAction(actor, 15);
            } else {
                self.setActorAction(actor, 62);
            }
            return;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 0x4000) != 0)
            && (self.tryCarryBody(actor) != 0)
        {
            return;
        }
        if self.canUseCrouchSkill(actor) != 0 {
            self.setActorAction(actor, 59);
            return;
        }
        if self.alternateCrouchSkill(actor) != 0 {
            self.setActorAction(actor, 59);
            return;
        }
        if (self.isPlayer(actor) != 0)
            && !(self.turnToLock(actor, 24.0f32 * 0.01745329238474369f32) != 0)
        {
            self.cameraAiming(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
            );
            motion = 106;
            if self.i32(actor + field::Actor_motion) != motion {
                self.playMotion(actor, motion, 8);
            }
        }
    }
    pub(crate) fn crouchStrafe(&self, actor: i32) {
        if self.f32(actor + field::Actor_inputYaw) < 0.0f32 {
            self.put_i16(actor + field::Actor_moveMotion, 109);
            self.put_f32(
                actor + field::Actor_travelYaw,
                self.wrapAngle(
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                        - 1.5707963705062866f32,
                ),
            );
        } else {
            self.put_i16(actor + field::Actor_moveMotion, 110);
            self.put_f32(
                actor + field::Actor_travelYaw,
                self.wrapAngle(
                    1.5707963705062866f32
                        + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                ),
            );
        }
        self.put_i16(actor + field::Actor_stance, 3);
        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 24 {
            self.put_f32(
                actor + field::Actor_moveSpeed,
                (6.0f32 * 0.01745329238474369f32)
                    * (self.i32((actor + field::Actor_model) + field::ActorModel_frame) as f32),
            );
            self.put_i16(actor + field::Actor_moveMode, 0);
        } else {
            self.put_f32(actor + field::Actor_moveSpeed, 0.0f32);
            self.put_i16(actor + field::Actor_moveMode, 2);
        }
    }
    pub(crate) fn crouchJumpDirection(&self, actor: i32) -> i32 {
        let yaw: f32 = self.wrapAngle(
            self.f32(actor + field::Actor_moveYaw)
                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        if (yaw >= (-3.1415927410125732f32 / 4.0f32)) && (yaw <= (3.1415927410125732f32 / 4.0f32)) {
            return 15;
        }
        if (yaw > (3.1415927410125732f32 / 4.0f32))
            && (yaw <= ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
        {
            return 18;
        }
        if (yaw >= ((-3.0f32 * 3.1415927410125732f32) / 4.0f32))
            && (yaw < (-3.1415927410125732f32 / 4.0f32))
        {
            return 17;
        }
        16
    }
    pub(crate) fn crouchMove(&self, actor: i32) {
        let mut angle: f32 = 0.0f32;
        if !(self.i16(actor + field::Actor_stick) != 0) {
            self.playMotion(actor, 106, 4);
            self.setActorAction(actor, 8);
            return;
        }
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_u8(actor + field::Actor_reserved24D7, 0);
                    self.put_i16(actor + field::Actor_moveTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.turnToLock(actor, 6.0f32 * 0.01745329238474369f32);
                    angle = self
                        .wrapAngle(self.f32(actor + field::Actor_inputYaw) - 3.1415927410125732f32);
                    angle = (angle as f32).abs();
                    if angle < (30.0f32 * 0.01745329238474369f32) {
                        self.put_i16(actor + field::Actor_moveMotion, 107);
                        self.put_i16(actor + field::Actor_stance, 3);
                        self.put_f32(
                            actor + field::Actor_travelYaw,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        self.put_i16(actor + field::Actor_moveMode, 0);
                        self.put_f32(actor + field::Actor_moveSpeed, 2.200000047683716f32);
                    } else if angle < (110.0f32 * 0.01745329238474369f32) {
                        self.crouchStrafe(actor);
                    } else if angle < (150.0f32 * 0.01745329238474369f32) {
                        if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                            self.crouchStrafe(actor);
                        } else {
                            if self.f32(actor + field::Actor_inputYaw) < 0.0f32 {
                                self.put_f32(
                                    actor + field::Actor_travelYaw,
                                    -1.5f32 * 0.01745329238474369f32,
                                );
                            } else {
                                self.put_f32(
                                    actor + field::Actor_travelYaw,
                                    1.5f32 * 0.01745329238474369f32,
                                );
                            }
                            self.put_i16(actor + field::Actor_moveMotion, 108);
                            self.put_i16(actor + field::Actor_stance, 3);
                            self.put_i16(actor + field::Actor_moveMode, 1);
                        }
                    } else {
                        self.put_i16(actor + field::Actor_moveMotion, 108);
                        self.put_i16(actor + field::Actor_stance, 3);
                        self.put_f32(actor + field::Actor_moveSpeed, 1.5f32);
                        self.put_i16(actor + field::Actor_moveMode, 0);
                        self.put_f32(
                            actor + field::Actor_travelYaw,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                    - 3.1415927410125732f32,
                            ),
                        );
                    }
                    if (self.i16(actor + field::Actor_moveMode) as i32) == 0 {
                        self.moveActorForward(
                            actor,
                            self.f32(actor + field::Actor_travelYaw),
                            self.f32(actor + field::Actor_moveSpeed),
                        );
                    } else if (self.i16(actor + field::Actor_moveMode) as i32) == 1 {
                        self.turnActor(actor, self.f32(actor + field::Actor_travelYaw));
                    }
                    if self.i32(actor + field::Actor_motion)
                        != (self.i16(actor + field::Actor_moveMotion) as i32)
                    {
                        self.playMotion(actor, self.i16(actor + field::Actor_moveMotion) as i32, 8);
                        self.put_i16(actor + field::Actor_moveTimer, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.i32(actor + field::Actor_motion) != 108)
            && (self.tryWallHug(actor, 1, self.f32(actor + field::Actor_travelYaw)) != 0)
        {
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 512) != 0) {
            self.blendToIdle(actor, 4, 4);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.setActorAction(actor, self.crouchJumpDirection(actor));
            return;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && (self.trySelectedItem(actor) != 0)
        {
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if !(self.tryStealthOrAction55(actor) != 0) && (self.hasActorAction(actor, 54) != 0) {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & ((!2) as u64));
                };
                self.setActorAction(actor, 54);
            }
            return;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 8) != 0)
            && (self.tryCarryBody(actor) != 0)
        {
            return;
        }
        if self.canUseCrouchSkill(actor) != 0 {
            self.setActorAction(actor, 59);
            return;
        }
        if self.alternateCrouchSkill(actor) != 0 {
            self.setActorAction(actor, 59);
            return;
        }
        if self.tryJumpSpecial(actor) != 0 {
            return;
        }
    }
}

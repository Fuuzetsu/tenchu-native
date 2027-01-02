use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tryMoveAction(&self, actor: i32, strafing: i32) -> i32 {
        if self.checkGrabInput(actor) != 0 {
            return 1;
        }
        if self.tryGuardStance(actor) != 0 {
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
            if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                if !(self.tryStealthOrAction55(actor) != 0) && (self.hasActorAction(actor, 54) != 0)
                {
                    self.setActorAction(actor, 54);
                }
                return 1;
            }
            if !(self.tryWallHug(
                actor,
                0,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            ) != 0)
            {
                self.playMotion(actor, 106, 4);
                self.setActorAction(actor, 8);
            }
            return 1;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && (self.trySelectedItem(actor) != 0)
        {
            return 1;
        }
        if strafing != 0 {
            if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                if !(self.tryStealthOrAction55(actor) != 0) {
                    self.setActorAction(actor, 51);
                }
                return 1;
            }
            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                self.setActorAction(actor, 11);
                return 1;
            }
        } else {
            if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
                if !(self.tryStealthOrAction55(actor) != 0) {
                    if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
                        && ((self.i16(actor + field::Actor_stick) as i32) > 0)
                    {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                    }
                    self.setActorAction(actor, 51);
                }
                return 1;
            }
            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                    self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                }
                self.setActorAction(actor, 20);
                return 1;
            }
        }
        0
    }
    pub(crate) fn selectMoveMotion(&self, actor: i32) {
        let mut motion: i32 = 0;
        self.put_i16(
            actor + field::Actor_moveStick,
            self.i16(actor + field::Actor_stick),
        );
        match self.i16(actor + field::Actor_moveStick) as i32 {
            2 => {
                motion = 1;
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_runSpeed),
                );
                self.put_i16(actor + field::Actor_stance, 2);
            }
            _ => {
                motion = 3;
                self.put_f32(
                    actor + field::Actor_moveSpeed,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_walkSpeed,
                    ),
                );
                self.put_i16(actor + field::Actor_stance, 1);
            }
        }
        self.playMotion(actor, motion, 4);
    }
    pub(crate) fn playerMove(&self, actor: i32) {
        let limit: f32 =
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit);
        let scale: f32 = 1.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 0);
                    self.put_i16(
                        actor + field::Actor_moveStick,
                        self.put_i16(actor + field::Actor_speedChangeTimer, 100),
                    );
                    self.put_i16(actor + field::Actor_facingTravel, 0);
                    self.selectMoveMotion(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_f32(
                        actor + field::Actor_travelYaw,
                        self.f32(actor + field::Actor_moveYaw),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnForMovement(actor, limit, 1);
                    break 'cases1;
                }
                3 => {
                    if !(self.i16(actor + field::Actor_stick) != 0) {
                        self.returnToIdle(actor, 0);
                        return;
                    }
                    self.put_f32(
                        actor + field::Actor_travelYaw,
                        self.f32(actor + field::Actor_moveYaw),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if (self.i16(actor + field::Actor_moveStick) as i32)
                        == (self.i16(actor + field::Actor_stick) as i32)
                    {
                        self.put_i16(actor + field::Actor_speedChangeTimer, 0);
                    } else if ((self.i16(actor + field::Actor_stick) as i32) == 2)
                        || (({
                            let place = actor + field::Actor_speedChangeTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            > 6)
                    {
                        self.selectMoveMotion(actor);
                    }
                    self.turnForMovement(actor, limit, 0);
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        self.f32(actor + field::Actor_moveSpeed) * scale,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if self.tryMoveAction(actor, 0) != 0 {
            return;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
            self.setActorAction(actor, 2);
        }
    }
    pub(crate) fn playerStrafe(&self, actor: i32) {
        let mut scale: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut motion: i32 = 0;
        if !(self.i16(actor + field::Actor_stick) != 0) {
            self.returnToIdle(actor, 0);
            return;
        }
        scale = 1.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 0);
                    self.put_i32(actor + field::Actor_moveTarget, 0);
                    self.put_i16(actor + field::Actor_moveStick, 2);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(actor + field::Actor_lockedTarget) == 0 {
                        self.put_i32(
                            actor + field::Actor_moveTarget,
                            self.i32(actor + field::Actor_lockedTarget),
                        );
                    } else if self.i32(actor + field::Actor_lockedTarget)
                        != self.i32(actor + field::Actor_moveTarget)
                    {
                        self.playMotion(actor, 4, 4);
                        self.put_i32(
                            actor + field::Actor_moveTarget,
                            self.i32(actor + field::Actor_lockedTarget),
                        );
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    self.put_f32(
                        actor + field::Actor_travelYaw,
                        self.f32(actor + field::Actor_moveYaw),
                    );
                    angle = self.wrapAngle(
                        self.f32(actor + field::Actor_travelYaw)
                            - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    if ((-3.1415927410125732f32 / 4.0f32) < angle)
                        && (angle < (3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 3;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(
                            actor + field::Actor_moveSpeed,
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_walkSpeed,
                            ),
                        );
                    } else if ((3.1415927410125732f32 / 4.0f32) <= angle)
                        && (angle < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                    {
                        motion = 5;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(
                            actor + field::Actor_moveSpeed,
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_strafeSpeed,
                            ),
                        );
                    } else if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32) < angle)
                        && (angle <= (-3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 6;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(
                            actor + field::Actor_moveSpeed,
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_strafeSpeed,
                            ),
                        );
                    } else {
                        motion = 4;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(
                            actor + field::Actor_moveSpeed,
                            self.f32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_backSpeed,
                            ),
                        );
                    }
                    if self.i32(actor + field::Actor_motion) != motion {
                        self.playMotion(actor, motion, 4);
                    }
                    self.turnToLock(actor, 0.01745329238474369f32);
                    self.moveActorForward(
                        actor,
                        self.f32(actor + field::Actor_travelYaw),
                        self.f32(actor + field::Actor_moveSpeed) * scale,
                    );
                    break 'cases1;
                }
                2 => {
                    if self.turnToLock(actor, 24.0f32 * 0.01745329238474369f32) != 1 {
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if self.tryMoveAction(actor, 1) != 0 {
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
            self.setActorAction(actor, 3);
        }
    }
    pub(crate) fn playerIdle(&self, actor: i32) {
        let mut ready: i32 = 0;
        let mut motion: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.resetActorMovement(actor);
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    ready = !((self.u32((actor + field::Actor_model) + field::ActorModel_flags)
                        & 64)
                        != 0) as i32;
                    if !(ready != 0) {
                        return;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    if (self.cameraAiming(
                        self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ),
                    ) != 0)
                        || ((self.u32(data::controlMask)
                            & ((1 as i32)
                                .wrapping_shl((self.i16(actor + field::Actor_slot) as i32) as u32)
                                as u32))
                            != 0)
                    {
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                    } else if ({
                        let place = actor + field::Actor_actionSubstep;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        > 720
                    {
                        self.playMotion(actor, 14, 8);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if (self.motionEnded(actor) != 0)
                        || (self.cameraAiming(self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        )) != 0)
                    {
                        self.playMotion(actor, 0, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        self.put_i16(actor + field::Actor_actionSubstep, 0);
                    }
                    break 'cases1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    break 'cases1;
                }
            }
            break;
        }
        if self.checkGrabInput(actor) != 0 {
            return;
        }
        if self.tryGuardStance(actor) != 0 {
            return;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
            if !(self.tryWallHug(
                actor,
                0,
                self.f32(
                    ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                ),
            ) != 0)
            {
                self.playMotion(actor, 106, 4);
                self.setActorAction(actor, 8);
            }
            return;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && (self.trySelectedItem(actor) != 0)
        {
            return;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
            if ((self.i16(actor + field::Actor_stick) as i32) > 0)
                && !((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
            {
                if (self.u32(actor + field::Actor_inputFlags) & 2) != 0 {
                    self.setActorAction(actor, 11);
                    return;
                }
            } else if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                self.setActorAction(actor, 21);
                return;
            }
        } else if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            if (self.i16(actor + field::Actor_stick) != 0)
                && !((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
            {
                self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                self.setActorAction(actor, 20);
                return;
            }
            self.setActorAction(actor, 19);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if !(self.tryStealthOrAction55(actor) != 0) {
                if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0)
                    && ((self.i16(actor + field::Actor_stick) as i32) > 0)
                {
                    self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                }
                self.setActorAction(actor, 51);
            }
            return;
        }
        if ((self.i16(actor + field::Actor_stick) as i32) > 0)
            && !((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
        {
            if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                self.setActorAction(actor, 2);
            } else {
                self.setActorAction(actor, 3);
            }
            return;
        }
        if !(self.turnToLock(actor, 24.0f32 * 0.01745329238474369f32) != 0) {
            motion = if self.i32(actor + field::Actor_motion) == 14 {
                14
            } else {
                0
            };
            if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                self.cameraAiming(
                    self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
                );
            }
            if self.i32(actor + field::Actor_motion) != motion {
                self.playMotion(actor, motion, 8);
            }
        }
    }
}

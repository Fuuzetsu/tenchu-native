use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectSwimMotion(&self, actor: i32) {
        let mut motion: i32 = 0;
        self.put_i16(
            actor + field::Actor_moveStick,
            self.i16(actor + field::Actor_stick),
        );
        match self.i16(actor + field::Actor_moveStick) as i32 {
            2 => {
                motion = 195;
                self.put_f32(actor + field::Actor_moveSpeed, 5.0f32);
            }
            _ => {
                motion = 196;
                self.put_f32(actor + field::Actor_moveSpeed, 2.0f32);
            }
        }
        self.playMotion(actor, motion, 4);
    }
    pub(crate) fn swimForward(&self, actor: i32) {
        let limit: f32 =
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!192) as u64));
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000);
                    self.put_i16(
                        actor + field::Actor_moveStick,
                        self.put_i16(actor + field::Actor_speedChangeTimer, 100),
                    );
                    self.put_i16(actor + field::Actor_facingTravel, 0);
                    self.selectSwimMotion(actor);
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
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        self.setActorAction(actor, 95);
                        break 'cases1;
                    }
                    if !(self.i16(actor + field::Actor_stick) != 0)
                        || ((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
                    {
                        self.setActorAction(actor, 91);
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
                        self.selectSwimMotion(actor);
                    }
                    self.turnForMovement(actor, limit, 0);
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        self.f32(actor + field::Actor_moveSpeed),
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
            self.put_i32(actor + field::Actor_updateAction, data::swimLocked);
            self.put_i16(actor + field::Actor_actionStep, 0);
        }
    }
    pub(crate) fn swimLocked(&self, actor: i32) {
        let mut angle: f32 = 0.0f32;
        let mut motion: i32 = 0;
        if !(self.i16(actor + field::Actor_stick) != 0)
            || ((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
        {
            self.setActorAction(actor, 91);
            return;
        }
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000);
                    self.setActorMode(actor, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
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
                        self.playMotion(actor, 197, 4);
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
                        motion = 196;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(actor + field::Actor_moveSpeed, 2.0f32);
                    } else if ((3.1415927410125732f32 / 4.0f32) <= angle)
                        && (angle < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                    {
                        motion = 199;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(actor + field::Actor_moveSpeed, 2.0f32);
                    } else if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32) < angle)
                        && (angle <= (-3.1415927410125732f32 / 4.0f32))
                    {
                        motion = 198;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(actor + field::Actor_moveSpeed, 2.0f32);
                    } else {
                        motion = 197;
                        self.put_i16(actor + field::Actor_stance, 1);
                        self.put_f32(actor + field::Actor_moveSpeed, 2.0f32);
                    }
                    if self.i32(actor + field::Actor_motion) != motion {
                        self.playMotion(actor, motion, 4);
                    }
                    self.turnToLock(actor, 0.01745329238474369f32);
                    self.moveActorForward(
                        actor,
                        self.f32(actor + field::Actor_travelYaw),
                        self.f32(actor + field::Actor_moveSpeed),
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
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.setActorAction(actor, 95);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
            self.put_i32(actor + field::Actor_updateAction, data::swimForward);
            self.put_i16(actor + field::Actor_actionStep, 0);
        }
    }
    pub(crate) fn startSwimming(&self, actor: i32) {
        if !((self.u32(actor + field::Actor_inputFlags) & 4096) != 0) {
            self.put_i32(actor + field::Actor_updateAction, data::swimForward);
            self.put_i16(actor + field::Actor_actionStep, 0);
        } else {
            self.put_i32(actor + field::Actor_updateAction, data::swimLocked);
            self.put_i16(actor + field::Actor_actionStep, 0);
        }
        self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
    }
    pub(crate) fn diveTurn(&self) -> f32 {
        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
            (3.0f32 * 0.01745329238474369f32) * 1.2000000476837158f32
        } else {
            3.0f32 * 0.01745329238474369f32
        }
    }
    pub(crate) fn treadWater(&self, actor: i32) {
        let mut angle: f32 = 0.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x128000b0);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_i8(actor + field::Actor_hitCount, 0);
                    self.put_i16(actor + field::Actor_hitStepTimer, 0);
                    self.put_i16(actor + field::Actor_actionStep, 1);
                    if (self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0 {
                        self.playMotion(actor, 197, 4);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000);
                    break 'cases1;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 197, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0x20000000);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        self.setActorAction(actor, 95);
                        break 'cases1;
                    }
                    if ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
                        && (self.trySelectedItem(actor) != 0)
                    {
                        break 'cases1;
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        self.playMotion(actor, 200, 4);
                        self.createHeldObject(
                            actor,
                            0x2779,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        );
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        break 'cases1;
                    }
                    if ((self.i16(actor + field::Actor_stick) as i32) > 0)
                        && !((self.u32(actor + field::Actor_inputFlags) & 256) != 0)
                    {
                        self.put_i32(
                            actor + field::Actor_updateAction,
                            if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                                data::swimLocked
                            } else {
                                data::swimForward
                            },
                        );
                        self.put_i16(actor + field::Actor_actionStep, 0);
                        return;
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                        self.cameraAiming(self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ));
                    }
                    break 'cases1;
                }
                4 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x180000000000);
                    };
                    if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                        self.put_u64(actor + field::Actor_actionFlags, 0x20000000);
                        self.setActorAction(actor, 96);
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 512) != 0) {
                        self.playMotion(actor, 197, 4);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                        angle = self.wrapAngle(
                            self.f32(actor + field::Actor_inputYaw) - 3.1415927410125732f32,
                        );
                        if (angle >= ((-3.0f32 * 3.1415927410125732f32) / 4.0f32))
                            && (angle <= (-3.1415927410125732f32 / 4.0f32))
                        {
                            self.turnActor(actor, self.diveTurn());
                        } else if (angle >= (3.1415927410125732f32 / 4.0f32))
                            && (angle <= ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                        {
                            self.turnActor(actor, -self.diveTurn());
                        }
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                        self.cameraAiming(self.i32(
                            data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                        ));
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}

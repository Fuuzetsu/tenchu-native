use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn wallHug(&self, actor: i32) {
        let mut pose: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut ready: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !2);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.chooseWallPose(actor);
                    self.playMotion(actor, self.i16(actor + field::Actor_wallMotion) as i32, 6);
                    self.put_f32(
                        actor + field::Actor_wallStartYaw,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_f32(
                        actor + field::Actor_turnSpeed,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - self.f32(actor + field::Actor_wallContactYaw),
                        ) / 6.0f32,
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 6);
                    self.put_f32(
                        actor + field::Actor_wallViewYaw,
                        self.addYaw(
                            self.f32(actor + field::Actor_wallContactYaw),
                            self.f32(actor + field::Actor_wallViewOffset),
                        ),
                    );
                    self.setCameraTurnSource(
                        actor,
                        actor + field::Actor_wallViewYaw,
                        self.i32(actor + field::Actor_action) as i16,
                        2,
                    );
                    self.put_i16(
                        actor + field::Actor_stance,
                        self.i32(
                            (data::wallPoses
                                + (self.i8(actor + field::Actor_wallPose) as i32) * 60)
                                + field::WallPose_stance,
                        ) as i16,
                    );
                    self.put_i8(actor + field::Actor_wallBlocked, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_wallSteps, 0);
                    self.put_i16(actor + field::Actor_wallExitTimer, 0);
                    self.put_i16(actor + field::Actor_wallStep, 0);
                    self.put_i8(actor + field::Actor_wallTurned, 1);
                    self.put_i16(actor + field::Actor_wallPoseTimer, 0);
                    self.put_i8(
                        actor + field::Actor_previousWallPose,
                        self.i8(actor + field::Actor_wallPose),
                    );
                    self.put_i8(actor + field::Actor_branch, 0);
                    return;
                }
                1 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        self.turnActor(actor, -self.f32(actor + field::Actor_turnSpeed));
                    } else {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_wallContactYaw));
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 8);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                2 => {
                    self.put_f32(
                        actor + field::Actor_wallViewYaw,
                        self.addYaw(
                            self.f32(actor + field::Actor_wallContactYaw),
                            self.f32(actor + field::Actor_wallViewOffset),
                        ),
                    );
                    pose = data::wallPoses + (self.i8(actor + field::Actor_wallPose) as i32) * 60;
                    if (((self.i16(actor + field::Actor_wallStep) as i32) <= 4)
                        && ((self.u32(actor + field::Actor_abilities) & 16) != 0))
                        && ((self.u32(actor + field::Actor_inputFlags) & 1024) != 0)
                    {
                        self.put_i16(
                            actor + field::Actor_resumeMotion,
                            self.i32(actor + field::Actor_motion) as i16,
                        );
                        self.put_i16(
                            actor + field::Actor_resumeStep,
                            self.i16(actor + field::Actor_wallStep),
                        );
                        self.put_i16(actor + field::Actor_wallStep, 30);
                    }
                    let mut choice2 = self.i16(actor + field::Actor_wallStep) as i32;
                    'cases2: loop {
                        match choice2 {
                            0 => {
                                self.put_i8(actor + field::Actor_branch, 1);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ) + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_leftMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            15 | 16 | 13 | 14 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 13)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 15)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i16(actor + field::Actor_wallSteps, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 1);
                                        break 'cases2;
                                    }
                                    angle = self.wrapAngle(
                                        self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ) + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_rightMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            15 | 16 | 13 | 14 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 14)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 16)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i16(actor + field::Actor_wallSteps, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 2);
                                        break 'cases2;
                                    }
                                }
                                if (self.i8(actor + field::Actor_wallPose) as i32)
                                    != (self.i8(actor + field::Actor_previousWallPose) as i32)
                                {
                                    self.put_i8(
                                        actor + field::Actor_previousWallPose,
                                        self.i8(actor + field::Actor_wallPose),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_stance) as i16,
                                    );
                                    if self.i32(actor + field::Actor_motion)
                                        != (self.i16(actor + field::Actor_wallMotion) as i32)
                                    {
                                        self.playMotion(
                                            actor,
                                            self.i16(actor + field::Actor_wallMotion) as i32,
                                            8,
                                        );
                                    }
                                }
                                break 'cases2;
                            }
                            1 => {
                                self.put_i8(actor + field::Actor_branch, 2);
                                if !(self.i8(actor + field::Actor_wallTurned) != 0)
                                    && ((self.i16(actor + field::Actor_wallSteps) as i32) >= 3)
                                {
                                    self.updateWallView(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_leftStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_leftStance) as i16,
                                    );
                                    self.put_i8(actor + field::Actor_branch, 3);
                                    self.put_i8(actor + field::Actor_wallTurned, 1);
                                }
                                if (self.i8(actor + field::Actor_wallBlocked) as i32) >= 3 {
                                    if self.i32(actor + field::Actor_motion) == 138 {
                                        self.playMotion(actor, 136, 8);
                                    } else {
                                        self.playMotion(actor, 135, 8);
                                    }
                                    self.updateWallView(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_leftStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_leftStance) as i16,
                                    );
                                    self.put_i16(actor + field::Actor_wallStep, 3);
                                } else {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle > (70.0f32 * 0.01745329238474369f32) {
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            11 | 14 => {
                                                self.playMotion(actor, 135, 8);
                                            }
                                            12 | 13 => {
                                                self.playMotion(actor, 136, 8);
                                            }
                                            _ => {
                                                self.playMotion(
                                                    actor,
                                                    self.i16(actor + field::Actor_wallMotion)
                                                        as i32,
                                                    8,
                                                );
                                            }
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 0);
                                    } else {
                                        self.put_f32(
                                            actor + field::Actor_wallMoveYaw,
                                            self.wrapAngle(
                                                self.f32(
                                                    ((actor + field::Actor_model)
                                                        + field::ActorModel_rotation)
                                                        + field::Vec4_y,
                                                ) + self.f32(pose + field::WallPose_leftYaw),
                                            ),
                                        );
                                        self.moveActorForward(
                                            actor,
                                            self.f32(actor + field::Actor_wallMoveYaw),
                                            3.0f32,
                                        );
                                    }
                                }
                                break 'cases2;
                            }
                            2 => {
                                self.put_i8(actor + field::Actor_branch, 2);
                                if !(self.i8(actor + field::Actor_wallTurned) != 0)
                                    && ((self.i16(actor + field::Actor_wallSteps) as i32) >= 3)
                                {
                                    self.updateWallView(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_rightStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_rightStance) as i16,
                                    );
                                    self.put_i8(actor + field::Actor_wallTurned, 1);
                                    self.put_i8(actor + field::Actor_branch, 3);
                                }
                                if (self.i8(actor + field::Actor_wallBlocked) as i32) >= 3 {
                                    if self.i32(actor + field::Actor_motion) == 138 {
                                        self.playMotion(actor, 136, 8);
                                    } else {
                                        self.playMotion(actor, 135, 8);
                                    }
                                    self.updateWallView(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_rightStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_rightStance) as i16,
                                    );
                                    self.put_i16(actor + field::Actor_wallStep, 4);
                                } else {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle > (70.0f32 * 0.01745329238474369f32) {
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            11 | 14 => {
                                                self.playMotion(actor, 135, 8);
                                            }
                                            12 | 13 => {
                                                self.playMotion(actor, 136, 8);
                                            }
                                            _ => {
                                                self.playMotion(
                                                    actor,
                                                    self.i16(actor + field::Actor_wallMotion)
                                                        as i32,
                                                    8,
                                                );
                                            }
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 0);
                                    } else {
                                        self.put_f32(
                                            actor + field::Actor_wallMoveYaw,
                                            self.wrapAngle(
                                                self.f32(
                                                    ((actor + field::Actor_model)
                                                        + field::ActorModel_rotation)
                                                        + field::Vec4_y,
                                                ) + self.f32(pose + field::WallPose_rightYaw),
                                            ),
                                        );
                                        self.moveActorForward(
                                            actor,
                                            self.f32(actor + field::Actor_wallMoveYaw),
                                            3.0f32,
                                        );
                                    }
                                }
                                break 'cases2;
                            }
                            3 => {
                                self.put_i8(actor + field::Actor_branch, 3);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_rightMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            13 | 14 | 15 | 16 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 14)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 16)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i8(actor + field::Actor_wallBlocked, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 2);
                                        return;
                                    }
                                }
                                break 'cases2;
                            }
                            4 => {
                                self.put_i8(actor + field::Actor_branch, 3);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_leftMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            13 | 14 | 15 | 16 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 13)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 15)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i8(actor + field::Actor_wallBlocked, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 1);
                                        return;
                                    }
                                }
                                break 'cases2;
                            }
                            5 => {
                                self.playMotion(actor, 134, 8);
                                self.put_i8(actor + field::Actor_wallPose, 0);
                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                self.put_i16(actor + field::Actor_wallPoseTimer, 30);
                                self.put_f32(
                                    actor + field::Actor_wallViewOffset,
                                    3.1415927410125732f32,
                                );
                                {
                                    let place = actor + field::Actor_statusFlags;
                                    self.put_u64(place, self.u64(place) | 0x800000);
                                };
                                {
                                    let place = actor + field::Actor_flags;
                                    self.put_u32(place, self.u32(place) | 64);
                                };
                                self.put_i16(
                                    actor + field::Actor_wallStep,
                                    self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                );
                                self.put_i8(actor + field::Actor_branch, 5);
                                choice2 = 6;
                                continue 'cases2;
                            }
                            6 => {
                                ready = !((self
                                    .u32((actor + field::Actor_model) + field::ActorModel_flags)
                                    & 64)
                                    != 0) as i32;
                                if ready != 0 {
                                    self.put_i16(
                                        actor + field::Actor_wallStep,
                                        self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                    );
                                }
                                return;
                                choice2 = 7;
                                continue 'cases2;
                            }
                            7 => {
                                self.put_f32(
                                    actor + field::Actor_wallContactYaw,
                                    self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    ),
                                );
                                self.put_f32(
                                    actor + field::Actor_wallViewYaw,
                                    self.addYaw(
                                        self.f32(actor + field::Actor_wallContactYaw),
                                        self.f32(actor + field::Actor_wallViewOffset),
                                    ),
                                );
                                return;
                            }
                            8 => {
                                self.put_i16(actor + field::Actor_wallStep, 0);
                                return;
                            }
                            20 => {
                                self.playMotion(actor, 148, 4);
                                self.put_i16(
                                    actor + field::Actor_wallStep,
                                    self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                );
                                return;
                            }
                            21 => {
                                if self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                                    > 16
                                {
                                    self.playRandomItemSound(actor, 0);
                                    self.put_i16(
                                        actor + field::Actor_wallStep,
                                        self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                    );
                                    return;
                                }
                                if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0) {
                                    self.put_i16(actor + field::Actor_wallStep, 23);
                                    return;
                                }
                                choice2 = 22;
                                continue 'cases2;
                            }
                            22 => {
                                if self.motionEnded(actor) != 0 {
                                    self.put_i16(actor + field::Actor_wallStep, 23);
                                }
                                return;
                            }
                            23 => {
                                self.playMotion(
                                    actor,
                                    self.i16(actor + field::Actor_resumeMotion) as i32,
                                    4,
                                );
                                self.put_i16(
                                    actor + field::Actor_wallStep,
                                    self.i16(actor + field::Actor_resumeStep),
                                );
                                return;
                            }
                            30 => {
                                self.playMotion(actor, 227, 4);
                                {
                                    let place =
                                        (actor + field::Actor_model) + field::ActorModel_flags;
                                    self.put_u32(place, self.u32(place) | 1);
                                };
                                {
                                    let place = actor + field::Actor_actionFlags;
                                    self.put_u64(place, self.u64(place) | 0x80000000000);
                                };
                                self.put_i16(
                                    actor + field::Actor_wallStep,
                                    self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                );
                                return;
                            }
                            31 => {
                                if self.motionEnded(actor) != 0 {
                                    self.playMotion(actor, 228, 0);
                                    {
                                        let place =
                                            (actor + field::Actor_model) + field::ActorModel_flags;
                                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                                    };
                                    self.put_i16(
                                        actor + field::Actor_wallStep,
                                        self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                    );
                                }
                                return;
                            }
                            32 => {
                                if (self.i8(actor + field::Actor_wallPose) as i32)
                                    != (self.i8(actor + field::Actor_previousWallPose) as i32)
                                {
                                    self.put_i8(
                                        actor + field::Actor_previousWallPose,
                                        self.i8(actor + field::Actor_wallPose),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_stance) as i16,
                                    );
                                }
                                if !((self.u32(actor + field::Actor_inputFlags) & 1024) != 0) {
                                    self.playMotion(actor, 229, 0);
                                    {
                                        let place =
                                            (actor + field::Actor_model) + field::ActorModel_flags;
                                        self.put_u32(place, self.u32(place) | 1);
                                    };
                                    {
                                        let place = actor + field::Actor_actionFlags;
                                        self.put_u64(place, self.u64(place) & !0x80000000000);
                                    };
                                    self.put_i16(actor + field::Actor_wallStep, 34);
                                } else if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0)
                                {
                                    self.playMotion(actor, 229, 0);
                                    {
                                        let place =
                                            (actor + field::Actor_model) + field::ActorModel_flags;
                                        self.put_u32(place, self.u32(place) | 1);
                                    };
                                    {
                                        let place = actor + field::Actor_actionFlags;
                                        self.put_u64(place, self.u64(place) & !0x80000000000);
                                    };
                                    self.put_i16(actor + field::Actor_wallStep, 33);
                                }
                                break 'cases2;
                            }
                            33 => {
                                if self.motionEnded(actor) != 0 {
                                    self.blendToIdle(actor, 16, 16);
                                }
                                return;
                            }
                            34 => {
                                if self.motionEnded(actor) != 0 {
                                    self.playMotion(actor, 150, 0);
                                    self.put_i16(
                                        actor + field::Actor_wallStep,
                                        self.i16(actor + field::Actor_wallStep).wrapping_add(1),
                                    );
                                }
                                break 'cases2;
                            }
                            35 => {
                                if self.motionEnded(actor) != 0 {
                                    if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0) {
                                        self.blendToIdle(actor, 16, 16);
                                    } else {
                                        self.playMotion(
                                            actor,
                                            self.i16(actor + field::Actor_wallMotion) as i32,
                                            4,
                                        );
                                        if ((self.i16(actor + field::Actor_resumeStep) as i32) == 1)
                                            || ((self.i16(actor + field::Actor_resumeStep) as i32)
                                                == 2)
                                        {
                                            self.put_i16(actor + field::Actor_wallStep, 0);
                                        } else {
                                            self.put_i16(
                                                actor + field::Actor_wallStep,
                                                self.i16(actor + field::Actor_resumeStep),
                                            );
                                        }
                                        {
                                            let place = (actor + field::Actor_model)
                                                + field::ActorModel_flags;
                                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                                        };
                                    }
                                }
                                return;
                            }
                            _ => {}
                        }
                        break;
                    }
                    'cases9: {
                        match self.i16(actor + field::Actor_stance) as i32 {
                            16 | 13 | 14 | 15 => {}
                            _ => {
                                if (self.i16(actor + field::Actor_wallPoseTimer) as i32) <= 0 {
                                    if (((self.i16(actor + field::Actor_wallStep) as i32) < 3)
                                        || ((self.i16(actor + field::Actor_wallStep) as i32) == 32))
                                        || ((self.i16(actor + field::Actor_wallStep) as i32) == 34)
                                    {
                                        break 'cases9;
                                    }
                                }
                                self.put_i16(
                                    actor + field::Actor_wallPoseTimer,
                                    self.i16(actor + field::Actor_wallPoseTimer).wrapping_sub(1),
                                );
                            }
                        }
                    }
                    break 'cases1;
                }
                3 => {
                    match self.i16(actor + field::Actor_stance) as i32 {
                        11 => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    self.f32(
                                        ((actor + field::Actor_model) + field::ActorModel_rotation)
                                            + field::Vec4_y,
                                    ) - 1.5707963705062866f32,
                                ),
                            );
                        }
                        12 => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    1.5707963705062866f32
                                        + self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ),
                                ),
                            );
                        }
                        _ => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    3.1415927410125732f32
                                        + self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ),
                                ),
                            );
                        }
                    }
                    self.put_f32(
                        actor + field::Actor_turnSpeed,
                        self.wrapAngle(
                            self.f32(actor + field::Actor_wallStartYaw)
                                - self.f32(
                                    ((actor + field::Actor_model) + field::ActorModel_rotation)
                                        + field::Vec4_y,
                                ),
                        ) / 6.0f32,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    self.turnActor(actor, self.f32(actor + field::Actor_turnSpeed));
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        >= 6
                    {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_wallStartYaw));
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        self.put_i16(actor + field::Actor_stance, 0);
                        self.setActorAction(
                            actor,
                            if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                                1
                            } else {
                                5
                            },
                        );
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if (self.i16(actor + field::Actor_wallStep) as i32) < 30 {
            if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0) {
                self.playMotion(actor, 0, 3);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & !8);
                };
                self.put_i16(actor + field::Actor_actionStep, 3);
                return;
            }
            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                angle = self.f32(actor + field::Actor_inputYaw);
                if ((-3.1415927410125732f32 / 4.0f32) < angle)
                    && (angle < (3.1415927410125732f32 / 4.0f32))
                {
                    self.setActorAction(actor, 16);
                } else if ((3.1415927410125732f32 / 4.0f32) <= angle)
                    && (angle < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
                {
                    self.setActorAction(actor, 18);
                } else if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32) < angle)
                    && (angle <= (-3.1415927410125732f32 / 4.0f32))
                {
                    self.setActorAction(actor, 17);
                } else {
                    self.setActorAction(actor, 15);
                }
                return;
            }
            if (self.i16(actor + field::Actor_actionStep) as i32) >= 2 {
                if self.canUseCrouchSkill(actor) != 0 {
                    self.put_i16(
                        actor + field::Actor_resumeMotion,
                        self.i32(actor + field::Actor_motion) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_resumeStep,
                        self.i16(actor + field::Actor_wallStep),
                    );
                    self.put_i16(actor + field::Actor_wallStep, 20);
                    return;
                }
                pose = data::wallPoses + (self.i8(actor + field::Actor_wallPose) as i32) * 60;
                if ((self.i16(actor + field::Actor_stance) as i32)
                    != self.i32(pose + field::WallPose_stance))
                    && ((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
                {
                    match self.i32(actor + field::Actor_motion) {
                        135 | 137 => {
                            self.put_i16(actor + field::Actor_throwMotion, 139);
                            self.put_i16(actor + field::Actor_itemJoint, 1);
                        }
                        136 | 138 => {
                            self.put_i16(actor + field::Actor_throwMotion, 140);
                            self.put_i16(actor + field::Actor_itemJoint, 2);
                        }
                        _ => {
                            self.put_i16(actor + field::Actor_throwMotion, 140);
                            self.put_i16(actor + field::Actor_itemJoint, 2);
                        }
                    }
                    self.put_i16(
                        actor + field::Actor_resumeMotion,
                        self.i32(actor + field::Actor_motion) as i16,
                    );
                    self.put_i16(actor + field::Actor_resumeAction, 28);
                    self.put_i16(actor + field::Actor_resumeStep, 2);
                    if self.trySelectedItem(actor) != 0 {
                        self.setCameraTurnSource(
                            actor,
                            actor + field::Actor_wallViewYaw,
                            self.i32(actor + field::Actor_action) as i16,
                            2,
                        );
                        return;
                    }
                }
                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                    angle = self.wrapAngle(
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                            + self.f32(pose + field::WallPose_facing),
                    );
                    angle = self.wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                    if (self.absoluteAngle(angle) < (40.0f32 * 0.01745329238474369f32))
                        && (({
                            let place = actor + field::Actor_wallExitTimer;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            > 20)
                    {
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            20.0f32,
                        );
                        self.playMotion(actor, 106, 4);
                        self.setActorAction(actor, 8);
                        self.setActorYaw(actor, self.f32(actor + field::Actor_wallViewYaw));
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                    }
                }
            }
        }
    }
    pub(crate) fn wallHug30(&self, actor: i32) {
        let mut pose: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        actor + field::Actor_wallContactYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_wallContactYaw),
                        ),
                    );
                    self.put_f32(
                        actor + field::Actor_wallTargetYaw,
                        self.wrapAngle(
                            3.1415927410125732f32 + self.f32(actor + field::Actor_wallTargetYaw),
                        ),
                    );
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !2);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.chooseWallPose30(actor);
                    self.playMotion(actor, self.i16(actor + field::Actor_wallMotion) as i32, 6);
                    self.put_f32(
                        actor + field::Actor_wallStartYaw,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    self.put_f32(
                        actor + field::Actor_turnSpeed,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - self.f32(actor + field::Actor_wallContactYaw),
                        ) / 6.0f32,
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 6);
                    self.put_f32(
                        actor + field::Actor_wallViewYaw,
                        self.addYaw(
                            self.f32(actor + field::Actor_wallContactYaw),
                            self.f32(actor + field::Actor_wallViewOffset),
                        ),
                    );
                    self.setCameraTurnSource(
                        actor,
                        actor + field::Actor_wallViewYaw,
                        self.i32(actor + field::Actor_action) as i16,
                        2,
                    );
                    self.put_i16(
                        actor + field::Actor_stance,
                        self.i32(
                            (data::wallPoses30
                                + (self.i8(actor + field::Actor_wallPose) as i32) * 60)
                                + field::WallPose_stance,
                        ) as i16,
                    );
                    self.put_i8(actor + field::Actor_wallBlocked, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(actor + field::Actor_wallSteps, 0);
                    self.put_i16(actor + field::Actor_wallExitTimer, 0);
                    self.put_i16(actor + field::Actor_wallStep, 0);
                    self.put_i8(actor + field::Actor_wallTurned, 1);
                    self.put_i16(actor + field::Actor_wallPoseTimer, 0);
                    self.put_i8(
                        actor + field::Actor_previousWallPose,
                        self.i8(actor + field::Actor_wallPose),
                    );
                    self.put_i8(actor + field::Actor_branch, 0);
                    return;
                }
                1 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        self.turnActor(actor, -self.f32(actor + field::Actor_turnSpeed));
                    } else {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_wallContactYaw));
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) | 8);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                2 => {
                    pose = data::wallPoses30 + (self.i8(actor + field::Actor_wallPose) as i32) * 60;
                    'cases2: {
                        match self.i16(actor + field::Actor_wallStep) as i32 {
                            0 => {
                                self.put_i8(actor + field::Actor_branch, 1);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ) + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = self.absoluteAngle(angle);
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_leftMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            15 | 16 | 13 | 14 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 13)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 15)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i16(actor + field::Actor_wallSteps, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 1);
                                        break 'cases2;
                                    }
                                    angle = self.wrapAngle(
                                        self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ) + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_rightMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            15 | 16 | 13 | 14 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 14)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 16)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i16(actor + field::Actor_wallSteps, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 2);
                                        break 'cases2;
                                    }
                                }
                                if (self.i8(actor + field::Actor_wallPose) as i32)
                                    != (self.i8(actor + field::Actor_previousWallPose) as i32)
                                {
                                    self.put_i8(
                                        actor + field::Actor_previousWallPose,
                                        self.i8(actor + field::Actor_wallPose),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_stance) as i16,
                                    );
                                    if self.i32(actor + field::Actor_motion)
                                        != (self.i16(actor + field::Actor_wallMotion) as i32)
                                    {
                                        self.playMotion(
                                            actor,
                                            self.i16(actor + field::Actor_wallMotion) as i32,
                                            8,
                                        );
                                    }
                                }
                            }
                            1 => {
                                self.put_i8(actor + field::Actor_branch, 2);
                                if !(self.i8(actor + field::Actor_wallTurned) != 0)
                                    && ((self.i16(actor + field::Actor_wallSteps) as i32) >= 3)
                                {
                                    self.updateWallView30(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_leftStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_leftStance) as i16,
                                    );
                                    self.put_i8(actor + field::Actor_branch, 3);
                                    self.put_i8(actor + field::Actor_wallTurned, 1);
                                }
                                if (self.i8(actor + field::Actor_wallBlocked) as i32) >= 3 {
                                    if self.i32(actor + field::Actor_motion) == 138 {
                                        self.playMotion(actor, 136, 8);
                                    } else {
                                        self.playMotion(actor, 135, 8);
                                    }
                                    self.updateWallView30(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_leftStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_leftStance) as i16,
                                    );
                                    self.put_i16(actor + field::Actor_wallStep, 3);
                                } else {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle > (70.0f32 * 0.01745329238474369f32) {
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            11 | 14 => {
                                                self.playMotion(actor, 136, 8);
                                            }
                                            12 | 13 => {
                                                self.playMotion(actor, 135, 8);
                                            }
                                            _ => {
                                                self.playMotion(
                                                    actor,
                                                    self.i16(actor + field::Actor_wallMotion)
                                                        as i32,
                                                    8,
                                                );
                                            }
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 0);
                                    } else {
                                        self.put_f32(
                                            actor + field::Actor_wallMoveYaw,
                                            self.wrapAngle(
                                                self.f32(
                                                    ((actor + field::Actor_model)
                                                        + field::ActorModel_rotation)
                                                        + field::Vec4_y,
                                                ) + self.f32(pose + field::WallPose_leftYaw),
                                            ),
                                        );
                                        self.moveActorForward(
                                            actor,
                                            self.f32(actor + field::Actor_wallMoveYaw),
                                            3.0f32,
                                        );
                                    }
                                }
                            }
                            2 => {
                                self.put_i8(actor + field::Actor_branch, 2);
                                if !(self.i8(actor + field::Actor_wallTurned) != 0)
                                    && ((self.i16(actor + field::Actor_wallSteps) as i32) >= 3)
                                {
                                    self.updateWallView30(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_rightStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_rightStance) as i16,
                                    );
                                    self.put_i8(actor + field::Actor_wallTurned, 1);
                                    self.put_i8(actor + field::Actor_branch, 3);
                                }
                                if (self.i8(actor + field::Actor_wallBlocked) as i32) >= 3 {
                                    if self.i32(actor + field::Actor_motion) == 138 {
                                        self.playMotion(actor, 136, 8);
                                    } else {
                                        self.playMotion(actor, 135, 8);
                                    }
                                    self.updateWallView30(
                                        actor,
                                        pose,
                                        self.i32(pose + field::WallPose_rightStance),
                                    );
                                    self.put_i16(
                                        actor + field::Actor_stance,
                                        self.i32(pose + field::WallPose_rightStance) as i16,
                                    );
                                    self.put_i16(actor + field::Actor_wallStep, 4);
                                } else {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle > (70.0f32 * 0.01745329238474369f32) {
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            11 | 14 => {
                                                self.playMotion(actor, 136, 8);
                                            }
                                            12 | 13 => {
                                                self.playMotion(actor, 135, 8);
                                            }
                                            _ => {
                                                self.playMotion(
                                                    actor,
                                                    self.i16(actor + field::Actor_wallMotion)
                                                        as i32,
                                                    8,
                                                );
                                            }
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 0);
                                    } else {
                                        self.put_f32(
                                            actor + field::Actor_wallMoveYaw,
                                            self.wrapAngle(
                                                self.f32(
                                                    ((actor + field::Actor_model)
                                                        + field::ActorModel_rotation)
                                                        + field::Vec4_y,
                                                ) + self.f32(pose + field::WallPose_rightYaw),
                                            ),
                                        );
                                        self.moveActorForward(
                                            actor,
                                            self.f32(actor + field::Actor_wallMoveYaw),
                                            3.0f32,
                                        );
                                    }
                                }
                            }
                            3 => {
                                self.put_i8(actor + field::Actor_branch, 3);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_rightYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_rightMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            13 | 14 | 15 | 16 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 14)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 16)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i8(actor + field::Actor_wallBlocked, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 2);
                                        return;
                                    }
                                }
                            }
                            4 => {
                                self.put_i8(actor + field::Actor_branch, 3);
                                if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                                    angle = self.wrapAngle(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                            + self.f32(pose + field::WallPose_leftYaw),
                                    );
                                    angle = self
                                        .wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                                    angle = if (self.i16(actor + field::Actor_stick) as i32) == 0 {
                                        3.1415927410125732f32
                                    } else {
                                        self.absoluteAngle(angle)
                                    };
                                    if angle <= (70.0f32 * 0.01745329238474369f32) {
                                        self.playMotion(
                                            actor,
                                            self.i32(pose + field::WallPose_leftMotion),
                                            8,
                                        );
                                        match self.i16(actor + field::Actor_stance) as i32 {
                                            13 | 14 | 15 | 16 => {
                                                self.put_i8(actor + field::Actor_wallPose, 0);
                                                self.put_i16(actor + field::Actor_wallMotion, 134);
                                                self.put_f32(
                                                    actor + field::Actor_wallViewOffset,
                                                    3.1415927410125732f32,
                                                );
                                                self.put_i16(
                                                    actor + field::Actor_wallPoseTimer,
                                                    30,
                                                );
                                            }
                                            _ => {}
                                        }
                                        if ((self.i16(actor + field::Actor_stance) as i32) == 13)
                                            || ((self.i16(actor + field::Actor_stance) as i32)
                                                == 15)
                                        {
                                            self.put_i16(actor + field::Actor_stance, 10);
                                            self.put_i8(actor + field::Actor_wallBlocked, 0);
                                        }
                                        self.put_i16(actor + field::Actor_wallStep, 1);
                                        return;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    'cases9: {
                        match self.i16(actor + field::Actor_stance) as i32 {
                            16 | 13 | 14 | 15 => {}
                            _ => {
                                if (self.i16(actor + field::Actor_wallPoseTimer) as i32) <= 0 {
                                    if (((self.i16(actor + field::Actor_wallStep) as i32) < 3)
                                        || ((self.i16(actor + field::Actor_wallStep) as i32) == 32))
                                        || ((self.i16(actor + field::Actor_wallStep) as i32) == 34)
                                    {
                                        break 'cases9;
                                    }
                                }
                                self.put_i16(
                                    actor + field::Actor_wallPoseTimer,
                                    self.i16(actor + field::Actor_wallPoseTimer).wrapping_sub(1),
                                );
                            }
                        }
                    }
                    break 'cases1;
                }
                3 => {
                    match self.i16(actor + field::Actor_stance) as i32 {
                        11 => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    self.f32(
                                        ((actor + field::Actor_model) + field::ActorModel_rotation)
                                            + field::Vec4_y,
                                    ) - 1.5707963705062866f32,
                                ),
                            );
                        }
                        12 => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    1.5707963705062866f32
                                        + self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ),
                                ),
                            );
                        }
                        _ => {
                            self.put_f32(
                                actor + field::Actor_wallStartYaw,
                                self.wrapAngle(
                                    3.1415927410125732f32
                                        + self.f32(
                                            ((actor + field::Actor_model)
                                                + field::ActorModel_rotation)
                                                + field::Vec4_y,
                                        ),
                                ),
                            );
                        }
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        >= 6
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !8);
                        };
                        self.put_i16(actor + field::Actor_stance, 0);
                        self.setActorAction(
                            actor,
                            if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                                1
                            } else {
                                5
                            },
                        );
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 8192) != 0) {
            self.playMotion(actor, 0, 3);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !8);
            };
            self.put_i16(actor + field::Actor_actionStep, 3);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            angle = self.f32(actor + field::Actor_inputYaw);
            if ((-3.1415927410125732f32 / 4.0f32) < angle)
                && (angle < (3.1415927410125732f32 / 4.0f32))
            {
                self.setActorAction(actor, 16);
            } else if ((3.1415927410125732f32 / 4.0f32) <= angle)
                && (angle < ((3.0f32 * 3.1415927410125732f32) / 4.0f32))
            {
                self.setActorAction(actor, 18);
            } else if (((-3.0f32 * 3.1415927410125732f32) / 4.0f32) < angle)
                && (angle <= (-3.1415927410125732f32 / 4.0f32))
            {
                self.setActorAction(actor, 17);
            } else {
                self.setActorAction(actor, 15);
            }
            return;
        }
        if (self.i16(actor + field::Actor_actionStep) as i32) >= 2 {
            if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                angle = self.wrapAngle(
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                        + self.f32(pose + field::WallPose_facing),
                );
                angle = self.wrapAngle(self.f32(actor + field::Actor_moveYaw) - angle);
                if (self.absoluteAngle(angle) < (40.0f32 * 0.01745329238474369f32))
                    && (({
                        let place = actor + field::Actor_wallExitTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        > 20)
                {
                    self.moveActorForward(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        20.0f32,
                    );
                    self.playMotion(actor, 106, 4);
                    self.setActorAction(actor, 8);
                    self.setActorYaw(actor, self.f32(actor + field::Actor_wallViewYaw));
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !8);
                    };
                }
            }
        }
    }
}

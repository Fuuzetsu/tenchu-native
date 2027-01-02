use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn viewDirection(&self, actor: i32) -> f32 {
        let x: f32 = self
            .f32((self.i32(actor + field::Actor_view) + field::ActorView_lookAt) + field::Vec4_x)
            - self
                .f32((self.i32(actor + field::Actor_view) + field::ActorView_eye) + field::Vec4_x);
        let z: f32 = self
            .f32((self.i32(actor + field::Actor_view) + field::ActorView_lookAt) + field::Vec4_z)
            - self
                .f32((self.i32(actor + field::Actor_view) + field::ActorView_eye) + field::Vec4_z);
        if (x == 0.0f32) && (z == 0.0f32) {
            self.f32((self.i32(actor + field::Actor_view) + 16) + field::ActorView_yaw)
        } else {
            self.bearing(x, z)
        }
    }
    pub(crate) fn controlPlayer(&self, task: i32) {
        let mut position: i32 = 0;
        let mut blocked: u32 = 0;
        let mut hold: i32 = 0;
        let actor: i32 = task;
        if (((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14))
            && ((self.u16(data::stageState) as i32) != 17)
        {
            return;
        }
        if ((self.u32(data::missionRules) & 4) != 0) && ((self.u32(data::controlMask) & 64) != 0) {
            self.drawPausedPlayer(task);
            return;
        }
        self.put_u16((actor + field::Actor_model) + field::ActorModel_detail, 1);
        if (self.u32(data::controlMask)
            & ((1 as i32).wrapping_shl((self.i16(actor + field::Actor_slot) as i32) as u32) as u32))
            != 0
        {
            self.put_u32(
                actor + field::Actor_inputFlags,
                self.put_u32(
                    actor + field::Actor_recentPresses,
                    self.put_u32(actor + field::Actor_pressed, 0),
                ),
            );
            self.put_i16(actor + field::Actor_stick, 0);
            self.put_i16(
                (actor + field::Actor_inputStick) + field::StickPosition_value,
                1028,
            );
        } else {
            if self.i32(actor + field::Actor_controller) != 0 {
                self.put_u32(
                    actor + field::Actor_inputFlags,
                    self.remapButtons(
                        actor + field::Actor_bindings,
                        self.u32(
                            self.i32(actor + field::Actor_controller)
                                + field::Controller_analogHeld,
                        ),
                        self.i16(actor + field::Actor_slot) as i32,
                        self.u64(actor + field::Actor_actionFlags) as u32,
                    ),
                );
                self.put_u32(
                    actor + field::Actor_recentPresses,
                    self.remapButtons(
                        actor + field::Actor_bindings,
                        self.u32(
                            self.i32(actor + field::Actor_controller)
                                + field::Controller_analogRecent,
                        ),
                        self.i16(actor + field::Actor_slot) as i32,
                        self.u64(actor + field::Actor_actionFlags) as u32,
                    ),
                );
                self.put_u32(
                    actor + field::Actor_pressed,
                    self.remapButtons(
                        actor + field::Actor_bindings,
                        self.u32(
                            self.i32(actor + field::Actor_controller)
                                + field::Controller_analogPressed,
                        ),
                        self.i16(actor + field::Actor_slot) as i32,
                        self.u64(actor + field::Actor_actionFlags) as u32,
                    ),
                );
                self.put_i16(
                    actor + field::Actor_stick,
                    self.i16(
                        self.i32(actor + field::Actor_controller) + field::Controller_strength,
                    ),
                );
                self.put_u16(
                    (actor + field::Actor_inputStick) + field::StickPosition_packed,
                    self.u16(
                        (self.i32(actor + field::Actor_controller) + field::Controller_stick)
                            + field::StickPosition_packed,
                    ),
                );
                self.put_f32(
                    actor + field::Actor_inputYaw,
                    self.f32(self.i32(actor + field::Actor_controller) + field::Controller_yaw),
                );
                self.put_u32(
                    actor + field::Actor_inputFlags,
                    (self.u32(actor + field::Actor_inputFlags) & ((!240) as u32))
                        | (self.u32(
                            self.i32(actor + field::Actor_controller) + field::Controller_held,
                        ) & 240),
                );
                self.readMovement(
                    actor + field::Actor_bindings,
                    actor + field::Actor_inputYaw,
                    actor + field::Actor_inputStick,
                    actor + field::Actor_stick,
                    actor + field::Actor_inputFlags,
                    self.i16(actor + field::Actor_slot) as i32,
                );
            }
            if self.i32((actor + field::Actor_bindings) + field::PlayerBindings_toggleLock) != 0 {
                if (self.u32(actor + field::Actor_pressed) & 4096) != 0 {
                    if (self.u64(actor + field::Actor_statusFlags) & 0x1000000000) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & !0x1000000000);
                        };
                    } else {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x1000000000);
                        };
                    }
                }
                if (self.u64(actor + field::Actor_statusFlags) & 0x1000000000) != 0 {
                    {
                        let place = actor + field::Actor_inputFlags;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                } else {
                    {
                        let place = actor + field::Actor_inputFlags;
                        self.put_u32(place, self.u32(place) & ((!4096) as u32));
                    };
                    {
                        let place = actor + field::Actor_recentPresses;
                        self.put_u32(place, self.u32(place) & ((!4096) as u32));
                    };
                    {
                        let place = actor + field::Actor_pressed;
                        self.put_u32(place, self.u32(place) & ((!4096) as u32));
                    };
                }
            }
            if (self.u32(data::controlMask) & 32) != 0 {
                blocked = (((((4 | 256) | 512) | 4096) | 8192) | 0x4000) as u32;
                {
                    let place = actor + field::Actor_inputFlags;
                    self.put_u32(place, self.u32(place) & !blocked);
                };
                {
                    let place = actor + field::Actor_recentPresses;
                    self.put_u32(place, self.u32(place) & !blocked);
                };
                {
                    let place = actor + field::Actor_pressed;
                    self.put_u32(place, self.u32(place) & !blocked);
                };
            }
            if ((self.u16(actor + field::Actor_modifiers) as i32) & 16) != 0 {
                {
                    let place = actor + field::Actor_inputFlags;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                {
                    let place = actor + field::Actor_recentPresses;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                {
                    let place = actor + field::Actor_pressed;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
            }
            if (self.u64(actor + field::Actor_actionFlags) & 0x8420) != 0 {
                {
                    let place = actor + field::Actor_inputFlags;
                    self.put_u32(place, self.u32(place) & ((!(4 | 256)) as u32));
                };
                {
                    let place = actor + field::Actor_recentPresses;
                    self.put_u32(place, self.u32(place) & ((!(4 | 256)) as u32));
                };
                {
                    let place = actor + field::Actor_pressed;
                    self.put_u32(place, self.u32(place) & ((!(4 | 256)) as u32));
                };
            }
        }
        if self.cameraAiming(
            self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
        ) != 0
        {
            {
                let place = actor + field::Actor_inputFlags;
                self.put_u32(place, self.u32(place) & ((!1275) as u32));
            };
            {
                let place = actor + field::Actor_recentPresses;
                self.put_u32(place, self.u32(place) & ((!1275) as u32));
            };
            {
                let place = actor + field::Actor_pressed;
                self.put_u32(place, self.u32(place) & ((!1275) as u32));
            };
            self.put_i16(actor + field::Actor_stick, 0);
            self.put_i16(
                (actor + field::Actor_inputStick) + field::StickPosition_value,
                1028,
            );
            if (self.cameraClose(
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
            ) != 0)
                && (self.i32(data::localPlayerSlot) == (self.i16(actor + field::Actor_slot) as i32))
            {
                self.hideCloseModels(actor, self.i32(actor + field::Actor_victim));
            }
        }
        if (self.cameraInSpecialStance(
            self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
        ) != 0)
            && (self.i32(data::localPlayerSlot) == (self.i16(actor + field::Actor_slot) as i32))
        {
            self.hideCloseModels(actor, self.i32(actor + field::Actor_victim));
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !2048);
        };
        position = actor + field::Actor_previousPosition;
        self.storeVector(position, actor + field::Actor_position);
        self.zeroVector(actor + field::Actor_displacement);
        position = actor + field::Actor_rotation;
        self.storeVector(position, actor + field::Actor_collisionRotation);
        if (self.i16(actor + field::Actor_holdMoveYaw) as i32) != 1 {
            hold = 0;
            if hold != 0 {
                self.put_i16(actor + field::Actor_holdMoveYaw, 1);
            } else {
                self.put_f32(actor + field::Actor_viewYaw, self.viewDirection(actor));
                self.put_f32(
                    actor + field::Actor_moveYaw,
                    if self.f32(actor + field::Actor_inputYaw) == 6.2831854820251465f32 {
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                    } else {
                        self.wrapAngle(
                            self.f32(actor + field::Actor_viewYaw)
                                - self.f32(actor + field::Actor_inputYaw),
                        )
                    },
                );
            }
        } else {
            if ((self.wrapAngle(
                self.f32(actor + field::Actor_inputYaw)
                    - self.f32(self.i32(actor + field::Actor_controller) + field::Controller_yaw),
            ) as f32)
                .abs()
                > (3.1415927410125732f32 / 4.0f32))
                || !(self.i16(actor + field::Actor_stick) != 0)
            {
                self.put_f32(actor + field::Actor_viewYaw, self.viewDirection(actor));
                self.put_f32(
                    actor + field::Actor_inputYaw,
                    self.f32(self.i32(actor + field::Actor_controller) + field::Controller_yaw),
                );
                self.put_i16(actor + field::Actor_holdMoveYaw, 0);
            }
            self.put_f32(
                actor + field::Actor_moveYaw,
                if self.f32(self.i32(actor + field::Actor_controller) + field::Controller_yaw)
                    == 6.2831854820251465f32
                {
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                } else {
                    self.wrapAngle(
                        self.f32(actor + field::Actor_viewYaw)
                            - self.f32(
                                self.i32(actor + field::Actor_controller) + field::Controller_yaw,
                            ),
                    )
                },
            );
        }
        self.updatePlayerSight(actor);
        if self.u8(actor + field::Actor_killRole) != 0 {
            self.updatePendingKill(actor);
        }
        self.recoverActionTimers(actor);
        if (self.i8(actor + field::Actor_parryCooldown) as i32) <= 0 {
            if (self.u32(actor + field::Actor_pressed) & 1024) != 0 {
                self.put_i8(
                    actor + field::Actor_parryWindow,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        2
                    } else {
                        3
                    }) as i8,
                );
                self.put_i8(
                    actor + field::Actor_parryCooldown,
                    ((self.i8(actor + field::Actor_parryWindow) as i32)
                        + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            8
                        } else {
                            10
                        })) as i8,
                );
            }
        } else {
            if (self.u32(actor + field::Actor_pressed) & 1024) != 0 {
                self.put_i8(
                    actor + field::Actor_parryCooldown,
                    ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        2
                    } else {
                        3
                    }) + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        8
                    } else {
                        10
                    })) as i8,
                );
            } else {
                self.put_i8(
                    actor + field::Actor_parryCooldown,
                    self.i8(actor + field::Actor_parryCooldown).wrapping_sub(1),
                );
            }
            if (self.i8(actor + field::Actor_parryWindow) as i32) > 0 {
                self.put_i8(
                    actor + field::Actor_parryWindow,
                    self.i8(actor + field::Actor_parryWindow).wrapping_sub(1),
                );
            }
        }
        self.updateActorEffects(actor);
        if (((((!(self.checkPlayerRemoval(actor) != 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 512) != 0))
            && !(self.processActorHits(actor) != 0))
            && !(self.checkAilmentAction(actor) != 0))
            && !(self.checkTerrain15Action(actor) != 0))
            && !(self.checkItemContact(actor) != 0))
            && !(self.checkWeaponClash(actor) != 0)
        {
            self.dispatchPlayerInput(actor, self.i16(actor + field::Actor_slot) as i32);
        }
        self.updateTargetLock(actor);
        self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
        self.advanceMotionTrack(actor);
        if (self.i16(actor + field::Actor_slideMotion) as i32) != -1 {
            if self.i32(actor + field::Actor_motion)
                != (self.i16(actor + field::Actor_slideMotion) as i32)
            {
                self.put_i16(actor + field::Actor_slideMotion, -1);
            } else {
                self.moveActorForward(
                    actor,
                    self.wrapAngle(
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                            + self.f32(actor + field::Actor_slideAngle),
                    ),
                    self.f32(actor + field::Actor_slideSpeed),
                );
                {
                    let place = actor + field::Actor_slideSpeed;
                    self.put_f32(
                        place,
                        self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                    );
                };
            }
        }
        self.advanceActorMotion(actor);
        self.updateBodyCylinder(actor);
        self.resolvePlayerContacts(actor);
        if (self.u64(actor + field::Actor_statusFlags) & 2048) != 0 {
            self.setModelRotation(
                actor + field::Actor_model,
                actor + field::Actor_rotation,
                actor,
            );
        }
        self.checkPlayerFall(actor);
        if (self.u64(actor + field::Actor_statusFlags) & 0x10000000) != 0 {
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) | 1);
            };
            position = (actor + 80) + field::Actor_collisionCenter;
            self.addXYZ(position, position, actor + field::Actor_displacement);
            self.put_f32(
                ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_w,
                1.0f32,
            );
        } else {
            self.resolveActorMovement(actor);
        }
        self.setModelPosition(
            actor + field::Actor_model,
            (actor + 80) + field::Actor_collisionCenter,
            actor,
        );
        if !((self.u64(actor + field::Actor_statusFlags) & 0x100000000000) != 0) {
            self.playerDisplayHook(actor);
            if (self.u32((actor + field::Actor_model) + field::ActorModel_state) & 0x20000) != 0 {
                self.updateActorModel(actor + field::Actor_model, 0x3002);
            } else {
                self.updateActorModel(actor + field::Actor_model, 2);
            }
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x100000000000);
        };
        self.updateAttackLatch(actor);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!512) as u32));
        };
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            self.put_i32(
                (actor + field::Actor_task) + field::Task_update,
                data::waitForPlayerControl,
            );
            self.setActorAction(actor, 1);
            self.playMotion(actor, 0, 0);
            if self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32 {
                self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                self.setModelRotation(
                    actor + field::Actor_model,
                    actor + field::Actor_rotation,
                    actor,
                );
            }
            self.put_i16(actor + field::Actor_stance, 0);
            self.put_i32(actor + field::Actor_partner, 0);
            self.put_i32(actor + field::Actor_lockedTarget, 0);
        }
        self.updateWeapon(actor);
        self.addPlayerGroundMark(
            (actor + 80) + field::Actor_collisionCenter,
            60.0f32,
            self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y),
        );
    }
}

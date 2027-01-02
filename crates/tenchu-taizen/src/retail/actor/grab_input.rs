use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkGrabInput(&self, actor: i32) -> i32 {
        let mut command: u32 = 0;
        let mut grabbed: i32 = 0;
        if ((self.u32(actor + field::Actor_recentPresses) & 8) != 0)
            && (self.hasActorAction(actor, 66) != 0)
        {
            if !(((self.u16(actor + field::Actor_modifiers) as i32) & 128) != 0) {
                if ((self.u8(actor + field::Actor_specialMoves) as i32) & 4) != 0 {
                    command = self.u32(actor + field::Actor_commands) & 0x3000000;
                    if self.tryInputGrab(actor, command) != 0 {
                        if (self.i32(actor + field::Actor_attacker) == actor) && (command != 0) {
                            self.put_i32(actor + field::Actor_action, 68);
                            self.put_i32(
                                actor + field::Actor_updateAction,
                                self.i32(
                                    self.i32(
                                        self.i32(actor + field::Actor_profile)
                                            + field::ActorProfile_actions,
                                    ) + 272,
                                ),
                            );
                            self.put_i32(
                                self.i32(actor + field::Actor_victim) + field::Actor_action,
                                69,
                            );
                            self.put_i32(
                                self.i32(actor + field::Actor_victim) + field::Actor_updateAction,
                                self.i32(
                                    self.i32(
                                        self.i32(actor + field::Actor_profile)
                                            + field::ActorProfile_actions,
                                    ) + 276,
                                ),
                            );
                        }
                        grabbed = 1;
                    }
                } else if ((self.u8(actor + field::Actor_specialMoves) as i32) & 64) != 0 {
                    command = self.u32(actor + field::Actor_commands) & 0x3000000;
                    if command != 0 {
                        self.setActorAction(actor, 112);
                        grabbed = 1;
                    } else {
                        grabbed = self.tryInputGrab(actor, 0)
                    }
                } else {
                    grabbed = self.tryInputGrab(actor, 0)
                }
            } else {
                grabbed = self.tryInputGrab(actor, 0)
            }
        }
        grabbed
    }
    pub(crate) fn tryPlayerGrab(&self, actor: i32) -> i32 {
        let mut count: i32 = 0;
        let mut targets: i32 = 0;
        let mut grabbed: i32 = 0;
        if self.hasActorAction(actor, 66) != 0 {
            count = 1;
            targets = data::collisionPlayers;
            grabbed = self.tryGrabTargets(actor, targets, count);
        }
        grabbed
    }
    pub(crate) fn tryInputGrab(&self, actor: i32, command: u32) -> i32 {
        let mut count: i32 = 0;
        let mut targets: i32 = 0;
        let mut grabbed: i32 = 0;
        if !(command != 0) {
            if (self.i16(actor + field::Actor_stick) as i32) < 2 {
                return grabbed;
            }
            if (self.wrapAngle(
                self.f32(actor + field::Actor_moveYaw)
                    - self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    ),
            ) as f32)
                .abs()
                > (20.0f32 * 0.01745329238474369f32)
            {
                return grabbed;
            }
        }
        if !(((self.u16(actor + field::Actor_modifiers) as i32) & 16) != 0) {
            count = self.i16(data::actorCount) as i32;
            targets = self.i32(data::actorList);
            grabbed = self.tryGrabTargets(actor, targets, count);
        }
        grabbed
    }
    pub(crate) fn targetInArc(&self, actor: i32, other: i32, yaw: f32) -> i32 {
        let locals = self.locals(16);
        let mut target: i32 = 0;
        let distance = locals.at(0);
        let mut angle: f32 = 0.0f32;
        target = 0;
        if self.lockCandidate(actor, other, distance, (600 * 600) as f32, 300.0f32) != 0 {
            angle = self.lockYaw(
                self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z),
            );
            angle = (self.wrapAngle(angle - yaw) as f32).abs();
            if angle < (70.0f32 * 0.01745329238474369f32) {
                target = other;
            }
        }
        target
    }
    pub(crate) fn findTargetInArc(&self, actor: i32, yaw: f32) -> i32 {
        let mut other: i32 = 0;
        let mut i: i32 = 0;
        let mut target: i32 = 0;
        if !(target != 0) {
            i = 0;
            'cycle1: while i < (self.i16(data::actorCount) as i32) {
                other = self.i32(self.i32(data::actorList) + i * 4);
                target = self.targetInArc(actor, other, yaw);
                if target != 0 {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
        }
        target
    }
}

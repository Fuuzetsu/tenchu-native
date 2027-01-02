use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor20Throw(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if (1 != 0)
                        && ((self.f32(actor + field::Actor_health) as i32)
                            > ((0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth))
                                as i32))
                    {
                        self.blendToIdle(actor, 0, 0);
                        return;
                    }
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if (self.i32(actor + field::Actor_target) != 0)
                        && (self.f32(actor + field::Actor_targetDistance) < 200.0f32)
                    {
                        self.playMotion(actor, 102, 0);
                        self.put_f32(actor + field::Actor_moveSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.playMotion(actor, 91, 0);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2768,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        if !(1 != 0) {
                            self.put_i8(
                                actor + field::Actor_objectCount,
                                self.i8(actor + field::Actor_objectCount).wrapping_sub(1),
                            );
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 12 {
                        self.moveActorForward(
                            actor,
                            self.addYaw(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                3.1415927410125732f32,
                            ),
                            self.f32(actor + field::Actor_moveSpeed),
                        );
                        {
                            let place = actor + field::Actor_moveSpeed;
                            self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
                        };
                    }
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor72Throw(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if (0 != 0)
                        && ((self.f32(actor + field::Actor_health) as i32)
                            > ((0.30000001192092896f32 * self.f32(actor + field::Actor_maxHealth))
                                as i32))
                    {
                        self.blendToIdle(actor, 0, 0);
                        return;
                    }
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 16);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    if (self.i32(actor + field::Actor_target) != 0)
                        && (self.f32(actor + field::Actor_targetDistance) < 200.0f32)
                    {
                        self.playMotion(actor, 102, 0);
                        self.put_f32(actor + field::Actor_moveSpeed, 12.0f32);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.playMotion(actor, 91, 0);
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2768,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.turnTowardTarget(actor);
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                        if !(0 != 0) {
                            self.put_i8(
                                actor + field::Actor_objectCount,
                                self.i8(actor + field::Actor_objectCount).wrapping_sub(1),
                            );
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                4 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 12 {
                        self.moveActorForward(
                            actor,
                            self.addYaw(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                3.1415927410125732f32,
                            ),
                            self.f32(actor + field::Actor_moveSpeed),
                        );
                        {
                            let place = actor + field::Actor_moveSpeed;
                            self.put_f32(place, self.f32(place) * 0.9599999785423279f32);
                        };
                    }
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor02Grab66(&self, actor: i32) {
        let mut turn: f32 = 0.0f32;
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    if (1 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 8);
                        break 'cases1;
                    }
                    if !(1 != 0) {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        break 'cases1;
                    }
                    if 1 != 0 {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        ((self.randomBelow(42) * 5) + 150) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    if !(1 != 0) {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 1 != 0 {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.playMotion(actor, 186, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, victim);
                    self.put_i16(actor + field::Actor_carryStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        if 0 != 0 {
                            break 'cases1;
                        }
                        return;
                    }
                    self.playMotion(actor, 188, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i16(actor + field::Actor_stick) != 0 {
                        self.playMotion(actor, 166, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if (0 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 7);
                        break 'cases1;
                    }
                    if !(self.i16(actor + field::Actor_stick) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        turn = self.limitCarryTurn(turn);
                        self.turnActor(actor, turn);
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            2.4000000953674316f32,
                        );
                    }
                    break 'cases1;
                }
                6 | 7 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 8);
                    choice1 = 8;
                    continue 'cases1;
                }
                8 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.playMotion(actor, 0, 2);
                    self.setActorAction(actor, 1);
                    return;
                }
                _ => {}
            }
            break;
        }
        if ({
            let place = actor + field::Actor_actionTimer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.playMotion(actor, 39, 0);
            self.unlinkActors(actor);
            self.put_i16(actor + field::Actor_actionStep, 6);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 8) != 0) {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.playMotion(actor, 190, 0);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !0x40000000);
            };
            self.put_i16(actor + field::Actor_actionStep, 6);
        }
        if !(0 != 0) && (self.checkGrabBreak(actor, victim, 67) != 0) {
            return;
        }
    }
    pub(crate) fn actor29Grab66(&self, actor: i32) {
        let mut turn: f32 = 0.0f32;
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    if (0 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 8);
                        break 'cases1;
                    }
                    if !(0 != 0) {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        break 'cases1;
                    }
                    if 0 != 0 {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        ((self.randomBelow(42) * 5) + 150) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    if !(0 != 0) {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 0 != 0 {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.playMotion(actor, 186, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, victim);
                    self.put_i16(actor + field::Actor_carryStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        if 1 != 0 {
                            break 'cases1;
                        }
                        return;
                    }
                    self.playMotion(actor, 188, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i16(actor + field::Actor_stick) != 0 {
                        self.playMotion(actor, 166, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if (1 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 7);
                        break 'cases1;
                    }
                    if !(self.i16(actor + field::Actor_stick) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        turn = self.limitCarryTurn(turn);
                        self.turnActor(actor, turn);
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            2.4000000953674316f32,
                        );
                    }
                    break 'cases1;
                }
                6 | 7 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 8);
                    choice1 = 8;
                    continue 'cases1;
                }
                8 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.playMotion(actor, 0, 2);
                    self.setActorAction(actor, 1);
                    return;
                }
                _ => {}
            }
            break;
        }
        if ({
            let place = actor + field::Actor_actionTimer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.playMotion(actor, 39, 0);
            self.unlinkActors(actor);
            self.put_i16(actor + field::Actor_actionStep, 6);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 8) != 0) {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.playMotion(actor, 190, 0);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !0x40000000);
            };
            self.put_i16(actor + field::Actor_actionStep, 6);
        }
        if !(1 != 0) && (self.checkGrabBreak(actor, victim, 67) != 0) {
            return;
        }
    }
    pub(crate) fn actor49Grab66(&self, actor: i32) {
        let mut turn: f32 = 0.0f32;
        let victim: i32 = self.i32(actor + field::Actor_victim);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 11);
                    self.put_u64(actor + field::Actor_actionFlags, 8192);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    if (0 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 8);
                        break 'cases1;
                    }
                    if !(0 != 0) {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        break 'cases1;
                    }
                    if 0 != 0 {
                        self.put_i16(actor + field::Actor_killFrame, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        ((self.randomBelow(42) * 5) + 150) as i16,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    if !(0 != 0) {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    if 0 != 0 {
                        self.setModelPosition(
                            actor + field::Actor_model,
                            (victim + field::Actor_model) + field::ActorModel_position,
                            actor,
                        );
                    }
                    self.playMotion(actor, 186, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x800000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.linkActors(actor, victim);
                    self.put_i16(actor + field::Actor_carryStep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                2 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        return;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.checkGrabEscape(actor, victim) != 0 {
                        if 0 != 0 {
                            break 'cases1;
                        }
                        return;
                    }
                    self.playMotion(actor, 188, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i16(actor + field::Actor_stick) != 0 {
                        self.playMotion(actor, 166, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                5 => {
                    if (0 != 0) && (self.i32(victim + field::Actor_action) != 67) {
                        self.put_i16(actor + field::Actor_actionStep, 7);
                        break 'cases1;
                    }
                    if !(self.i16(actor + field::Actor_stick) != 0) {
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    } else {
                        turn = self.wrapAngle(
                            self.f32(actor + field::Actor_moveYaw)
                                - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        );
                        turn = self.limitCarryTurn(turn);
                        self.turnActor(actor, turn);
                        self.moveActorForward(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            2.4000000953674316f32,
                        );
                    }
                    break 'cases1;
                }
                6 | 7 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.put_i16(actor + field::Actor_actionStep, 8);
                    choice1 = 8;
                    continue 'cases1;
                }
                8 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    self.playMotion(actor, 0, 2);
                    self.setActorAction(actor, 1);
                    return;
                }
                _ => {}
            }
            break;
        }
        if ({
            let place = actor + field::Actor_actionTimer;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_sub(1));
            changed
        } as i32)
            < 0
        {
            self.playMotion(actor, 39, 0);
            self.unlinkActors(actor);
            self.put_i16(actor + field::Actor_actionStep, 6);
            return;
        }
        if !((self.u32(actor + field::Actor_inputFlags) & 8) != 0) {
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.playMotion(actor, 190, 0);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !0x40000000);
            };
            self.put_i16(actor + field::Actor_actionStep, 6);
        }
        if !(0 != 0) && (self.checkGrabBreak(actor, victim, 67) != 0) {
            return;
        }
    }
}

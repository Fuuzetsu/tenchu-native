use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playerJump19(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_jumpType, 0);
                self.put_i32(
                    actor + field::Actor_jump,
                    data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            1 | 2 => {
                if self.tryJumpSpecial(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    return;
                }
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump20(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_jumpType, 1);
                self.put_i32(
                    actor + field::Actor_jump,
                    data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            1 | 2 => {
                if self.tryJumpSpecial(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    return;
                }
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump21(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_jumpType, 4);
                self.put_i32(
                    actor + field::Actor_jump,
                    data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            1 | 2 => {
                if self.tryJumpSpecial(actor) != 0 {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    return;
                }
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump22(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(
                    actor + field::Actor_jumpType,
                    (if (self.i16(actor + field::Actor_jumpType) as i32) == 0 {
                        6
                    } else {
                        2
                    }) as i16,
                );
                self.put_i32(
                    actor + field::Actor_jump,
                    data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump23(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 3);
            self.put_i32(
                actor + field::Actor_jump,
                data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump95(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 7);
            self.put_i32(
                actor + field::Actor_jump,
                data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump96(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 8);
            self.put_i32(
                actor + field::Actor_jump,
                data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn enemyJump19(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 0);
            self.put_i32(
                actor + field::Actor_jump,
                data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn enemyJump20(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 1);
            self.put_i32(
                actor + field::Actor_jump,
                data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn enemyJump21(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 4);
            self.put_i32(
                actor + field::Actor_jump,
                data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn enemyJump22(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(
                    actor + field::Actor_jumpType,
                    (if (self.i16(actor + field::Actor_jumpType) as i32) == 0 {
                        6
                    } else {
                        2
                    }) as i16,
                );
                self.put_i32(
                    actor + field::Actor_jump,
                    data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn enemyJump23(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 3);
            self.put_i32(
                actor + field::Actor_jump,
                data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
        }
        self.updateJump(actor);
    }
    pub(crate) fn playerJump58(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i16(actor + field::Actor_jumpType, 9);
            self.put_i32(
                actor + field::Actor_jump,
                data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
            );
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!16) as u64));
            };
            self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
        }
        self.updateJump(actor);
    }
    pub(crate) fn actor67Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_jumpType, 10);
                if (self.i32(actor + field::Actor_target) != 0)
                    && (self.f32(actor + field::Actor_targetDistance) < 200.0f32)
                {
                    self.put_i16(actor + field::Actor_jumpType, 11);
                }
                self.put_i32(
                    actor + field::Actor_jump,
                    data::enemyJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                );
            }
            _ => {}
        }
        self.updateJump(actor);
    }
    pub(crate) fn tryJumpSpecial(&self, actor: i32) -> i32 {
        if ((((((self.u8(actor + field::Actor_specialMoves) as i32) & 16) != 0)
            && ((self.u64(actor + field::Actor_actionFlags) & 2) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 2) != 0))
            && (self.hasActorAction(actor, 56) != 0)
        {
            self.setActorAction(actor, 56);
            return 1;
        }
        if (((((((self.u8(actor + field::Actor_specialMoves) as i32) & 8) != 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 2) != 0))
            && !(((self.u16(actor + field::Actor_modifiers) as i32) & 128) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 2) != 0))
            && (self.hasActorAction(actor, 61) != 0)
        {
            self.setActorAction(actor, 61);
            return 1;
        }
        0
    }
    pub(crate) fn tryWallJump(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 0x20000) != 0 {
            return 0;
        }
        if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
            match self.i16(actor + field::Actor_jumpType) as i32 {
                2 | 6 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 4)
                        && ((self.u32(actor + field::Actor_recentPresses) & 2) != 0)
                    {
                        self.put_f32(
                            actor + field::Actor_grabYaw,
                            self.wrapAngle(self.bearing(
                                self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                                self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                            )),
                        );
                        if (self.u32(actor + field::Actor_abilities) & 0x4000) != 0 {
                            self.setActorAction(actor, 58);
                        } else {
                            self.setActorAction(actor, 24);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 16);
                            };
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 256);
                            };
                        }
                        return 1;
                    }
                }
                9 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 4)
                        && !((self.u32(actor + field::Actor_inputFlags) & 2) != 0)
                    {
                        self.put_f32(
                            actor + field::Actor_grabYaw,
                            self.wrapAngle(self.bearing(
                                self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                                self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                            )),
                        );
                        self.setActorAction(actor, 24);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 256);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 16);
                        };
                        return 1;
                    }
                }
                _ => {}
            }
        }
        0
    }
    pub(crate) fn moveJump(&self, actor: i32) {
        let mut speed: f32 = 0.0f32;
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_velocityY),
            );
        };
        {
            let place = actor + field::Actor_velocityY;
            self.put_f32(
                place,
                self.f32(place)
                    - self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_gravity),
            );
        };
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
            match self.i16(actor + field::Actor_jumpType) as i32 {
                2 => {
                    if !(self.isPlayer(actor) != 0)
                        && ((self.u16(actor + field::Actor_reaction) as i32) >= 14)
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!256) as u64));
                        };
                    } else {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!272) as u64));
                        };
                    }
                }
                4 | 10 | 11 | 12 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!256) as u64));
                    };
                }
                _ => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!272) as u64));
                    };
                }
            }
        }
        speed = 1.0f32;
        self.moveActorForward(
            actor,
            self.f32(actor + field::Actor_slideAngle),
            self.f32(actor + field::Actor_slideSpeed) * speed,
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(
                place,
                self.f32(place)
                    * self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_drag),
            );
        };
        match self.i16(actor + field::Actor_jumpType) as i32 {
            5 => speed = 9.0f32,
            7 | 8 => speed = 9.0f32,
            _ => speed = 7.199999809265137f32,
        }
        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
            self.moveActorForward(
                actor,
                self.f32(actor + field::Actor_moveYaw),
                speed * self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_drag),
            );
        } else if (self.i16(actor + field::Actor_jumpType) as i32) != 0 {
            self.moveActorForward(
                actor,
                self.f32(actor + field::Actor_slideAngle),
                speed * self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_drag),
            );
        }
    }
    pub(crate) fn moveJump30(&self, actor: i32) {
        let mut speed: f32 = 0.0f32;
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32(actor + field::Actor_velocityY),
            );
        };
        {
            let place = actor + field::Actor_velocityY;
            self.put_f32(
                place,
                self.f32(place)
                    - self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_gravity),
            );
        };
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) > 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!272) as u64));
            };
        }
        speed = 1.0f32;
        self.moveActorForward(
            actor,
            self.f32(actor + field::Actor_slideAngle),
            self.f32(actor + field::Actor_slideSpeed) * speed,
        );
        {
            let place = actor + field::Actor_slideSpeed;
            self.put_f32(
                place,
                self.f32(place)
                    * self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_drag),
            );
        };
        speed = 9.0f32;
        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
            self.moveActorForward(
                actor,
                self.f32(actor + field::Actor_moveYaw),
                speed * self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_drag),
            );
        }
    }
    pub(crate) fn tryPlayerLandingAction(&self, actor: i32) -> i32 {
        'cycle1: loop {
            if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                self.playMotion(actor, 106, 4);
                self.setActorAction(actor, 8);
                return 1;
            }
            if self.tryJumpSpecial(actor) != 0 {
                return 1;
            }
            if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                    if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.setActorAction(actor, 11);
                        return 1;
                    }
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (self.f32((actor + field::Actor_model) + field::ActorModel_motionLength)
                            * 0.33000001311302185f32)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.setActorAction(actor, 21);
                        return 1;
                    }
                }
                if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                    > (self.f32((actor + field::Actor_model) + field::ActorModel_motionLength)
                        * 0.33000001311302185f32)
                {
                    if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                        self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                        self.setActorAction(actor, 20);
                        return 1;
                    }
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.setActorAction(actor, 19);
                    return 1;
                }
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        0
    }
    pub(crate) fn tryLandingAction(&self, actor: i32) -> i32 {
        if self.isPlayer(actor) != 0 {
            'cycle1: loop {
                if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                    self.playMotion(actor, 106, 4);
                    self.setActorAction(actor, 8);
                    return 1;
                }
                if self.tryJumpSpecial(actor) != 0 {
                    return 1;
                }
                if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                    if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !4);
                            };
                            self.setActorAction(actor, 11);
                            return 1;
                        }
                        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                            > (self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength)
                                * 0.33000001311302185f32)
                        {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) & !4);
                            };
                            self.setActorAction(actor, 21);
                            return 1;
                        }
                    }
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (self.f32((actor + field::Actor_model) + field::ActorModel_motionLength)
                            * 0.33000001311302185f32)
                    {
                        if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                            self.setActorYaw(actor, self.f32(actor + field::Actor_moveYaw));
                            self.setActorAction(actor, 20);
                            return 1;
                        }
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.setActorAction(actor, 19);
                        return 1;
                    }
                }
                if !(0 != 0) {
                    break 'cycle1;
                }
            }
        } else if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & ((!2) as u64));
                };
                self.setActorAction(actor, 62);
                return 1;
            }
            if (self.u32(actor + field::Actor_commands) & 256) != 0 {
                self.setActorAction(actor, 22);
                return 1;
            }
            if (self.u32(actor + field::Actor_commands) & 512) != 0 {
                self.setActorAction(actor, 21);
                return 1;
            }
            if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                self.setActorAction(actor, 20);
                return 1;
            }
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.setActorAction(actor, 23);
                return 1;
            }
            self.setActorAction(actor, 19);
            return 1;
        }
        0
    }
    pub(crate) fn tryFallingAttack(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 64) != 0 {
            match self.i16(actor + field::Actor_jumpType) as i32 {
                10 | 11 | 12 => {
                    if self.hasActorAction(actor, 50) != 0 {
                        self.setActorAction(actor, 50);
                        return 1;
                    }
                }
                _ => {
                    if (((self.u32(actor + field::Actor_inputFlags) & 1) != 0)
                        && !(self.tryStealthKill(actor) != 0))
                        && (self.hasActorAction(actor, 50) != 0)
                    {
                        self.setActorAction(actor, 50);
                        return 1;
                    }
                }
            }
        }
        0
    }
    pub(crate) fn updateJump(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(
                        actor + field::Actor_stance,
                        (if (self.i16(actor + field::Actor_jumpType) as i32) == 3 {
                            8
                        } else {
                            4
                        }) as i16,
                    );
                    self.setActorMode(actor, 1);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!464) as u64));
                    };
                    match self.i16(actor + field::Actor_jumpType) as i32 {
                        2 | 3 => {
                            if !(self.isPlayer(actor) != 0)
                                && ((self.u16(actor + field::Actor_reaction) as i32) >= 14)
                            {
                                {
                                    let place = actor + field::Actor_statusFlags;
                                    self.put_u64(place, self.u64(place) | 16);
                                };
                            }
                        }
                        4 | 10 | 11 | 12 => {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 16);
                            };
                        }
                        _ => {}
                    }
                    self.playMotion(
                        actor,
                        self.i16(self.i32(actor + field::Actor_jump) + field::JumpSpec_start)
                            as i32,
                        0,
                    );
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 4);
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_lift),
                    );
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_speed),
                    );
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    );
                    if self.f32(actor + field::Actor_slideSpeed) >= 7.199999809265137f32 {
                        {
                            let place = actor + field::Actor_slideSpeed;
                            self.put_f32(place, self.f32(place) - 7.199999809265137f32);
                        };
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if (((self.i16(actor + field::Actor_jumpType) as i32) == 0)
                            || ((self.i16(actor + field::Actor_jumpType) as i32) == 7))
                            || ((self.i16(actor + field::Actor_jumpType) as i32) == 10)
                        {
                            1
                        } else {
                            2
                        }) as i16,
                    );
                    return;
                }
                1 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(
                            actor,
                            self.i16(self.i32(actor + field::Actor_jump) + field::JumpSpec_airborne)
                                as i32,
                            0,
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    return;
                }
                2 => {
                    if self.i32(actor + field::Actor_action) == 22 {
                        self.playSoundAtActor(80, actor);
                    } else {
                        self.playSoundAtActor(79, actor);
                    }
                    if self.isPlayer(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 256);
                        };
                    } else {
                        self.playProfileSound(actor, 26);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        (if (self.i16(actor + field::Actor_jumpType) as i32) == 4 {
                            3
                        } else {
                            4
                        }) as i16,
                    );
                    break 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(
                            actor,
                            self.i16(self.i32(actor + field::Actor_jump) + field::JumpSpec_airborne)
                                as i32,
                            0,
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    if self.landed(actor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.playMotion(
                            actor,
                            self.i16(self.i32(actor + field::Actor_jump) + field::JumpSpec_landing)
                                as i32,
                            0,
                        );
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        return;
                    }
                    if !(((self.u16(data::jumpRules) as i32) & 2) != 0)
                        && (self.isPlayer(actor) != 0)
                    {
                        if self.isProfile30(actor) != 0 {
                            if self.tryProfile30WallJump(actor) != 0 {
                                {
                                    let place = actor + field::Actor_statusFlags;
                                    self.put_u64(place, self.u64(place) | 256);
                                };
                                return;
                            }
                        } else if self.tryWallJump(actor) != 0 {
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 256);
                            };
                            return;
                        }
                    }
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 5 {
                        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
                            match self.i16(actor + field::Actor_jumpType) as i32 {
                                0 | 1 => {
                                    if self.isPlayer(actor) != 0 {
                                        self.setActorAction(actor, 22);
                                    }
                                }
                                2 | 6 => {
                                    if ((self.u16(data::jumpRules) as i32) & 2) != 0 {
                                        self.setActorAction(actor, 22);
                                    }
                                }
                                _ => {}
                            }
                        }
                        if self.tryWallItem(actor) != 0 {
                            return;
                        }
                    }
                    if self.tryFallingAttack(actor) != 0 {
                        break 'cases1;
                    }
                    choice1 = 999;
                    continue 'cases1;
                }
                5 => {
                    if self.tryLandingAction(actor) != 0 {
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(actor, 2);
                    }
                    return;
                }
                _ => {
                    break 'cases1;
                }
            }
            break;
        }
        self.moveJump(actor);
    }
    pub(crate) fn moveInFreeFall(&self, actor: i32) {
        {
            let place = actor + field::Actor_velocityY;
            self.put_f32(
                place,
                self.f32(place) + self.f32(actor + field::Actor_gravity),
            );
        };
        if self.f32(actor + field::Actor_velocityY) < -45.0f32 {
            self.put_f32(actor + field::Actor_velocityY, -45.0f32);
        }
        {
            let place = (actor + field::Actor_displacement) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + self.f32(actor + field::Actor_velocityY),
            );
        };
        if self.f32((actor + field::Actor_displacement) + field::Vec4_y) >= 0.0f32 {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) | 64);
            };
        }
        if (self.i16(actor + field::Actor_actionTimer) as i32) < 0 {
            if (self.i16(actor + field::Actor_stick) as i32) > 0 {
                self.moveActorForward(
                    actor,
                    self.f32(actor + field::Actor_moveYaw),
                    3.5999999046325684f32,
                );
            }
        } else {
            self.put_i16(
                actor + field::Actor_actionTimer,
                self.i16(actor + field::Actor_actionTimer).wrapping_sub(1),
            );
        }
    }
    pub(crate) fn fallingAttack(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 272);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & ((!128) as u64));
                };
                self.playMotion(actor, 82, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.landed(actor) != 0 {
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.playMotion(actor, 83, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_actionStep, 2);
                    return;
                }
            }
            2 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!16) as u64));
                    };
                    self.returnToIdle(actor, 3);
                }
                return;
            }
            _ => {}
        }
        if self.i32(actor + field::Actor_jump) != 0 {
            self.moveJump(actor);
        } else {
            self.moveInFreeFall(actor);
        }
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 272);
        };
    }
    pub(crate) fn wallJump(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!320) as u64));
                    };
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    self.put_f32(
                        actor + field::Actor_aimYaw,
                        self.addYaw(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            3.1415927410125732f32,
                        ),
                    );
                    self.put_i16(actor + field::Actor_jumpType, 5);
                    self.playMotion(actor, 80, 8);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_jumpType, 5);
                    self.put_i32(
                        actor + field::Actor_jump,
                        data::playerJumps + (self.i16(actor + field::Actor_jumpType) as i32) * 24,
                    );
                    self.put_f32(
                        actor + field::Actor_velocityY,
                        self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_lift),
                    );
                    self.put_f32(
                        actor + field::Actor_slideSpeed,
                        9.0f32
                            + self.f32(self.i32(actor + field::Actor_jump) + field::JumpSpec_speed),
                    );
                    self.adjustWallJumpHeight(
                        actor,
                        if (self
                            .u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                            as i32)
                            == 1
                        {
                            -120.0f32
                        } else {
                            -80.0f32
                        },
                    );
                    self.put_f32(
                        actor + field::Actor_slideAngle,
                        self.f32(actor + field::Actor_aimYaw),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                1 => {
                    if !(self.motionEnded(actor) != 0) {
                        return;
                    }
                    self.adjustWallJumpHeight(
                        actor,
                        if (self
                            .u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                            as i32)
                            == 1
                        {
                            -120.0f32
                        } else {
                            -80.0f32
                        },
                    );
                    self.playMotion(actor, 81, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    return;
                }
                2 => {
                    if self.landed(actor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.playMotion(actor, 73, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 3);
                        return;
                    }
                    if self.tryWallItem(actor) != 0 {
                        return;
                    }
                    if self.tryFallingAttack(actor) != 0 {
                        break 'cases1;
                    }
                    choice1 = 999;
                    continue 'cases1;
                }
                3 => {
                    if self.tryLandingAction(actor) != 0 {
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(actor, 2);
                    }
                    return;
                }
                _ => {
                    break 'cases1;
                }
            }
            break;
        }
        self.moveJump(actor);
    }
    pub(crate) fn fallFromEdge(&self, actor: i32) {
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.setActorMode(actor, 2);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!800) as u64));
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 72);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 256);
                    };
                    if self.i32(actor + field::Actor_motion) != 69 {
                        self.playMotion(actor, 69, 4);
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    if ((self.u64(actor + field::Actor_actionFlags) & 128) != 0)
                        || (self.f32((actor + field::Actor_rotation) + field::Vec4_x) != 0.0f32)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & ((!128) as u64));
                        };
                        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 2048);
                        };
                    }
                    self.put_u64(actor + field::Actor_actionFlags, 4);
                    self.put_i32(actor + field::Actor_jump, 0);
                    self.put_f32(actor + field::Actor_velocityY, 7.699999809265137f32);
                    self.put_f32(actor + field::Actor_gravity, 0.20000000298023224f32);
                    self.put_f32(actor + field::Actor_slideSpeed, 0.0f32);
                    self.put_i16(actor + field::Actor_stance, 8);
                    self.put_f32(
                        (actor + field::Actor_fallOrigin) + field::Vec4_y,
                        self.f32((actor + field::Actor_position) + field::Vec4_y),
                    );
                    self.put_i16(actor + field::Actor_actionTimer, 10);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if self.landed(actor) != 0 {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        if ((self.isPlayer(actor) != 0)
                            && !((self.u32(actor + field::Actor_inputFlags) & 512) != 0))
                            && ((self.f32((actor + field::Actor_fallOrigin) + field::Vec4_y)
                                - self.f32((actor + field::Actor_position) + field::Vec4_y))
                                < -600.0f32)
                        {
                            self.playMotion(actor, 70, 0);
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(place, self.u64(place) | 0x800000);
                            };
                            self.emitNoise(
                                (actor + field::Actor_model) + field::ActorModel_position,
                                (1000 * 1000) as f32,
                                2,
                                4,
                            );
                        } else {
                            self.playMotion(actor, 73, 0);
                        }
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        return;
                    }
                    if self.tryWallItem(actor) != 0 {
                        return;
                    }
                    if self.isPlayer(actor) != 0 {
                        if self.tryFallingAttack(actor) != 0 {
                            break 'cases1;
                        }
                    }
                }
                2 => {
                    if ((self.i32(actor + field::Actor_motion) != 70)
                        && (self.isPlayer(actor) != 0))
                        && ((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        self.playMotion(actor, 106, 4);
                        self.setActorAction(actor, 8);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_stance, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !4);
                        };
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!16) as u64));
                        };
                        self.returnToIdle(
                            actor,
                            if self.i32(actor + field::Actor_motion) != 70 {
                                2
                            } else {
                                26
                            },
                        );
                    }
                    return;
                }
                _ => {}
            }
        }
        self.moveInFreeFall(actor);
    }
    pub(crate) fn tryProfile30WallJump(&self, actor: i32) -> i32 {
        if (self.u64(actor + field::Actor_statusFlags) & 0x20000) != 0 {
            return 0;
        }
        if (self.u64(actor + field::Actor_statusFlags) & 1024) != 0 {
            match self.i16(actor + field::Actor_jumpType) as i32 {
                0 | 1 | 2 | 6 | 5 => {
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.wrapAngle(self.bearing(
                            self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                            self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                        )),
                    );
                    self.setActorAction(actor, 24);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 16);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 256);
                    };
                    return 1;
                }
                _ => {}
            }
        }
        0
    }
    pub(crate) fn tryWallItem(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let start = locals.at(0);
        let delta = locals.at(16);
        let mut dst: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        if (self.u64(actor + field::Actor_statusFlags) & 0x20000) != 0 {
            return 0;
        }
        if (self.i16(actor + field::Actor_wallGripCharge) as i32) <= 0 {
            return 0;
        }
        if (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id) as i32) != 1 {
            return 0;
        }
        if ((((self.itemQuantity(0x274e, actor + field::Actor_inventory) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 4) != 0))
            && ((self.u64(actor + field::Actor_statusFlags) & 1024) != 0))
            && !((self.u64(actor + field::Actor_statusFlags) & 128) != 0))
            && !((self.u64(actor + field::Actor_actionFlags) & 64) != 0)
        {
            self.defaultVector(start);
            self.defaultVector(delta);
            dst = start;
            self.storeVector(dst, actor + field::Actor_position);
            {
                let place = start + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 120.0f32);
            };
            yaw = self.wrapAngle(self.bearing(
                self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
            ));
            self.put_f32(
                delta + field::Vec4_x,
                (25.0f32 + self.f32((actor + 80) + field::Actor_radius)) * -self.angleSin(yaw),
            );
            self.put_f32(
                delta + field::Vec4_z,
                (25.0f32 + self.f32((actor + 80) + field::Actor_radius)) * -self.angleCos(yaw),
            );
            self.put_f32(
                delta + field::Vec4_y,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            );
            if !(self.clearSight(start, delta, 0x840000, 0x8000) != 0) {
                self.put_f32(actor + field::Actor_grabYaw, yaw);
                self.put_i16(actor + field::Actor_singleBlend, 0);
                self.put_i16(actor + field::Actor_throwItem, 0x274e);
                self.setActorMode(actor, 6);
                self.setActorAction(actor, 97);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
                return 1;
            }
        }
        0
    }
    pub(crate) fn fallAction27(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & ((!64) as u64));
                };
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 0x20000000000000);
                };
            }
            1 => {}
            _ => {}
        }
        self.dispatch(
            self.i32(
                self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_actions)
                    + 100,
            ),
            &[actor as i32],
        );
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !0x20000000000000);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 16);
        };
    }
    pub(crate) fn crouchJump(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & ((!8) as u64));
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 115, 4);
                self.startFall(actor, 6.0f32, 0.20000000298023224f32);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.tryJumpSpecial(actor) != 0 {
                    return;
                }
                match self.updateFall(actor) {
                    1 => {
                        self.playMotion(actor, 106, 0);
                        self.setActorAction(actor, 8);
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 16);
                        };
                        return;
                    }
                    2 => {
                        self.setActorAction(actor, 25);
                        return;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    pub(crate) fn directionalJump(&self, actor: i32, motion: i32) {
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    if (self.u64(actor + field::Actor_actionFlags) & 8) != 0 {
                        self.setActorYaw(
                            actor,
                            self.wrapAngle(
                                3.1415927410125732f32
                                    + self.f32(
                                        (self.i32(actor + field::Actor_view)
                                            + field::ActorView_rotation)
                                            + field::Vec4_y,
                                    ),
                            ),
                        );
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & ((!8) as u64));
                        };
                        return;
                    }
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 2);
                    };
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, motion, 1);
                    self.put_f32(
                        actor + field::Actor_travelYaw,
                        self.wrapAngle(
                            self.f32(
                                ((actor + field::Actor_model) + field::ActorModel_rotation)
                                    + field::Vec4_y,
                            ) + self.f32(actor + field::Actor_travelYaw),
                        ),
                    );
                    self.put_f32(actor + field::Actor_moveSpeed, 15.5f32);
                    self.startFall(actor, 7.0f32, 0.20000000298023224f32);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                        if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                            if self.tryFallingAttack(actor) != 0 {
                                break 'cases1;
                            }
                        } else {
                            if self.tryJumpSpecial(actor) != 0 {
                                return;
                            }
                            if (((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
                                && (self.isPlayer(actor) != 0))
                                && (self.tryStealthKill(actor) != 0)
                            {
                                return;
                            }
                        }
                    }
                    match self.updateFall(actor) {
                        1 => {
                            self.stopFall(actor);
                            {
                                let place = actor + field::Actor_statusFlags;
                                self.put_u64(place, self.u64(place) | 16);
                            };
                            if self.isPlayer(actor) != 0 {
                                if (((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
                                    && (self.i32(actor + field::Actor_motion) != 112))
                                    && (self.tryWallHug(
                                        actor,
                                        1,
                                        self.f32(actor + field::Actor_travelYaw),
                                    ) != 0)
                                {
                                    return;
                                }
                                self.playMotion(actor, 106, 0);
                                self.setActorAction(actor, 8);
                            } else if self.hasActorAction(actor, 54) != 0 {
                                {
                                    let place = actor + field::Actor_actionFlags;
                                    self.put_u64(place, self.u64(place) & ((!2) as u64));
                                };
                                self.setActorAction(actor, 54);
                            }
                            return;
                        }
                        2 => {
                            self.setActorAction(actor, 25);
                            return;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            > (0.5f32 * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength))
        {
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & ((!16) as u64));
            };
        }
        self.applyScaledMovement(
            actor,
            self.f32(actor + field::Actor_travelYaw),
            self.f32(actor + field::Actor_moveSpeed),
            0.30000001192092896f32,
        );
        {
            let place = actor + field::Actor_moveSpeed;
            self.put_f32(place, self.f32(place) * 0.9350000023841858f32);
        };
    }
    pub(crate) fn jumpForward(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_f32(actor + field::Actor_travelYaw, 0.0f32);
        }
        self.directionalJump(actor, 111);
    }
    pub(crate) fn jumpBack(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_f32(actor + field::Actor_travelYaw, -3.1415927410125732f32);
        }
        self.directionalJump(actor, 112);
    }
    pub(crate) fn jumpLeft(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_f32(actor + field::Actor_travelYaw, -1.5707963705062866f32);
        }
        self.directionalJump(actor, 113);
    }
    pub(crate) fn jumpRight(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_f32(actor + field::Actor_travelYaw, 1.5707963705062866f32);
        }
        self.directionalJump(actor, 114);
    }
}

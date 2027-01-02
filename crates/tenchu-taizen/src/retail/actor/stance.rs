use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn guardStance(&self, actor: i32) {
        let mut ready: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    self.put_i16(actor + field::Actor_stance, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.playMotion(actor, 18, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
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
                    if ready != 0 {
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else if self.tryJumpSpecial(actor) != 0 {
                        return;
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if !((self.u32(actor + field::Actor_inputFlags) & 1024) != 0) {
                        self.blendToIdle(actor, 6, 6);
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
            && !(self.tryWallHug(
                actor,
                0,
                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
            ) != 0)
        {
            self.playMotion(actor, 106, 4);
            self.setActorAction(actor, 8);
            return;
        }
        self.turnToLock(actor, 24.0f32 * 0.01745329238474369f32);
    }
    pub(crate) fn wallHugRestriction(&self, actor: i32) -> i32 {
        0
    }
    pub(crate) fn waitAction10(&self, actor: i32) {}
    pub(crate) fn exitWater(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 0);
                self.playMotion(actor, 205, 4);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn playAction60(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_i16(actor + field::Actor_stance, 0);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.put_u64(actor + field::Actor_actionFlags, 0x400200000);
                self.playMotion(
                    actor,
                    if self.i32(actor + field::Actor_motion) == 151 {
                        262
                    } else {
                        151
                    },
                    0,
                );
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 2, 2);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn canUseCrouchSkill(&self, actor: i32) -> i32 {
        if ((((self.u32(actor + field::Actor_abilities) & 2) != 0)
            && !(((self.u16(actor + field::Actor_modifiers) as i32) & 16) != 0))
            && ((self.u32(actor + field::Actor_inputFlags) & 512) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn alternateCrouchSkill(&self, actor: i32) -> i32 {
        if (((self.u32(actor + field::Actor_abilities) & 32) != 0)
            && ((self.u32(actor + field::Actor_inputFlags) & 512) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1024) != 0)
        {
            return 1;
        }
        0
    }
}

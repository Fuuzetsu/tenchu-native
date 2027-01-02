use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn soundStance(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 149, 4);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 16 {
                        self.playRandomItemSound(actor, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                        break 'cases1;
                    }
                    if !((self.u32(actor + field::Actor_inputFlags) & 512) != 0) {
                        self.blendToIdle(actor, 4, 4);
                        break 'cases1;
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 106, 0);
                        self.setActorAction(actor, 8);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor00Stance59(&self, actor: i32) {
        self.soundStance(actor);
    }
    pub(crate) fn actor03Stance59(&self, actor: i32) {
        self.soundStance(actor);
    }
    pub(crate) fn holdMarkerStance(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 11, 4);
                if self.isLocalPlayer(actor) != 0 {
                    self.put_i32(data::markerMode, 1);
                }
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x20000000000);
                };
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
                    self.playMotion(actor, 12, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if !((self.u32(actor + field::Actor_inputFlags) & 512) != 0)
                    || !((self.u32(actor + field::Actor_inputFlags) & 1024) != 0)
                {
                    if self.isLocalPlayer(actor) != 0 {
                        self.put_i32(data::markerMode, 0);
                    }
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !0x20000000000);
                    };
                    self.playMotion(actor, 13, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 106, 0);
                    self.setActorAction(actor, 8);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor01Stance59(&self, actor: i32) {
        self.holdMarkerStance(actor);
    }
    pub(crate) fn actor05Stance59(&self, actor: i32) {
        self.holdMarkerStance(actor);
    }
}

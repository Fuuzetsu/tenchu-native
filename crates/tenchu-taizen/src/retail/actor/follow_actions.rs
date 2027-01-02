use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor42WaitForTarget(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.playMotion(actor, 145, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.playMotion(actor, 146, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playProfileSoundMode(actor, 27, 0);
                    self.put_i16(actor + field::Actor_actionTimer, 300);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if !(self.targetOutOfReach(actor) != 0) {
                    self.playMotion(actor, 147, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                } else {
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        self.i16(actor + field::Actor_actionTimer).wrapping_sub(1),
                    );
                    if !(self.i16(actor + field::Actor_actionTimer) != 0) {
                        self.put_i16(actor + field::Actor_actionTimer, 300);
                        self.playProfileSoundMode(actor, 27, 0);
                    }
                }
            }
            3 => {
                if self.motionEnded(actor) != 0 {
                    self.setActorAction(actor, 1);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor42WaitForCalm(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.playMotion(actor, 0, 0);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if !(self.targetInAlarm(actor) != 0) {
                    self.setActorAction(actor, 1);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor52WaitForTarget(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playMotion(actor, 14, 0);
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
                    if !(self.targetOutOfReach(actor) != 0) {
                        self.setActorAction(actor, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn actor52WaitForCalm(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.playMotion(actor, 8, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !(self.targetInAlarm(actor) != 0) {
                        self.playMotion(actor, 8, 0);
                        self.setActorAction(actor, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}

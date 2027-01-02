use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn alternateMotion(&self, actor: i32) -> i32 {
        let mut motion: i32 = 102;
        if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
            motion = 103;
        } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
            motion = 104;
        }
        motion
    }
    pub(crate) fn actor102AltFinish(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.put_i8(actor + field::Actor_branch, 5);
            } else {
                self.queueCombo(actor, data::actor102Steps + 40, 5, 0);
            }
        }
    }
    pub(crate) fn actor102RepeatAlt(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueCombo(actor, data::actor102Steps + 96, 12, data::actor102AltFinish);
        }
    }
    pub(crate) fn actor102Finish(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor102Steps + 48, 6, 0);
        }
    }
    pub(crate) fn actor102Chain7(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor102Steps + 32, 4, 0);
            } else {
                self.queueCombo(actor, data::actor102Steps + 80, 10, data::actor102Finish);
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueCombo(actor, data::actor102Steps + 96, 12, data::actor102AltFinish);
        }
    }
    pub(crate) fn actor102Chain6(&self, actor: i32) {
        let mut motion: i32 = 0;
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor102Steps + 32, 4, 0);
            } else {
                self.queueCombo(actor, data::actor102Steps + 72, 9, data::actor102Chain7);
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            motion = 103;
            if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                motion = 104;
            }
            self.queueComboMotion(
                actor,
                data::actor102Steps + 88,
                11,
                data::actor102RepeatAlt,
                motion,
            );
        }
    }
    pub(crate) fn actor102Chain5(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor102Steps + 32, 4, 0);
            } else {
                self.queueCombo(actor, data::actor102Steps + 64, 8, data::actor102Chain6);
            }
        }
    }
    pub(crate) fn actor102EarlyFinish(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if self.i32(actor + field::Actor_motion) == 102 {
                self.put_i8(actor + field::Actor_branch, 5);
            } else {
                self.queueCombo(actor, data::actor102Steps + 48, 6, 0);
            }
        }
    }
    pub(crate) fn actor102Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor102Steps + 48, 6, 0);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor102Steps + 56,
                7,
                data::actor102Chain5,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor102Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor102Steps + 32, 4, 0);
            } else {
                self.queueCombo(actor, data::actor102Steps + 16, 2, data::actor102Chain4);
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor102Steps + 24,
                3,
                data::actor102EarlyFinish,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor102Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor102Steps + 8, 1, data::actor102Chain3);
        }
    }
    pub(crate) fn actor102Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor102Steps, 0, data::actor102Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor105AltFinish(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.put_i8(actor + field::Actor_branch, 8);
                self.queueCombo(actor, 0, 0, 0);
            } else {
                self.queueCombo(actor, data::actor105Steps + 24, 3, 0);
            }
            return;
        }
    }
    pub(crate) fn actor105AltThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor105Steps + 56, 7, 0);
            } else {
                self.queueCombo(
                    actor,
                    data::actor105Steps + 112,
                    14,
                    data::actor105AltFinish,
                );
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor105Steps + 104,
                13,
                0,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor105AltSecond(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor105Steps + 96, 12, data::actor105AltThird);
        }
    }
    pub(crate) fn actor105AltFirst(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor105Steps + 88, 11, data::actor105AltSecond);
        }
    }
    pub(crate) fn actor105EarlyFinish(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.put_i8(actor + field::Actor_branch, 5);
                self.queueCombo(actor, 0, 0, 0);
            } else {
                self.put_i8(actor + field::Actor_branch, 8);
                self.queueCombo(actor, 0, 0, 0);
            }
        }
    }
    pub(crate) fn actor105Chain6(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor105Steps + 24, 3, 0);
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor105Steps + 72,
                9,
                0,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor105Chain5(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor105Steps + 24, 3, 0);
            } else {
                self.queueCombo(actor, data::actor105Steps + 32, 4, data::actor105Chain6);
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor105Steps + 80,
                10,
                data::actor105AltFirst,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor105Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor105Steps + 56, 7, 0);
            } else {
                self.queueCombo(actor, data::actor105Steps + 48, 6, data::actor105Chain5);
            }
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor105Steps + 80,
                10,
                data::actor105AltFirst,
                self.alternateMotion(actor),
            );
        }
    }
    pub(crate) fn actor105Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor105Steps + 16, 2, data::actor105Chain4);
            return;
        }
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            self.queueComboMotion(
                actor,
                data::actor105Steps + 40,
                5,
                data::actor105EarlyFinish,
                102,
            );
        }
    }
    pub(crate) fn actor105Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor105Steps + 8, 1, data::actor105Chain3);
        }
    }
    pub(crate) fn actor105Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor105Steps, 0, data::actor105Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01Fall88(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                167 => {
                    self.put_i16(actor + field::Actor_finishMotion, 185);
                    wait = 0;
                }
                169 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    wait = 1;
                }
                171 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                173 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        self.reactFatalFall(
            actor,
            self.i16(actor + field::Actor_deathMotion) as i32,
            self.i16(actor + field::Actor_finishMotion) as i32,
            wait as i16,
        );
    }
    pub(crate) fn actor03Fall88(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                167 => {
                    self.put_i16(actor + field::Actor_finishMotion, 185);
                    wait = 0;
                }
                169 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    wait = 1;
                }
                171 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                173 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        self.reactFatalFall(
            actor,
            self.i16(actor + field::Actor_deathMotion) as i32,
            self.i16(actor + field::Actor_finishMotion) as i32,
            wait as i16,
        );
    }
    pub(crate) fn actor05Fall88(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                167 => {
                    self.put_i16(actor + field::Actor_finishMotion, 185);
                    wait = 0;
                }
                169 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    wait = 1;
                }
                171 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                173 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        self.reactFatalFall(
            actor,
            self.i16(actor + field::Actor_deathMotion) as i32,
            self.i16(actor + field::Actor_finishMotion) as i32,
            wait as i16,
        );
    }
    pub(crate) fn actor01Fall90(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                175 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 253);
                    wait = 0;
                }
                177 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 254);
                    wait = 1;
                }
                179 => {
                    self.put_i16(actor + field::Actor_finishMotion, 183);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                181 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        if (self.i16(actor + field::Actor_secondDeathMotion) as i32) == -1 {
            self.reactFatalFall(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        } else {
            self.reactFatalFallPair(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_secondDeathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        }
    }
    pub(crate) fn actor03Fall90(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                175 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 253);
                    wait = 0;
                }
                177 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 254);
                    wait = 1;
                }
                179 => {
                    self.put_i16(actor + field::Actor_finishMotion, 183);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                181 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        if (self.i16(actor + field::Actor_secondDeathMotion) as i32) == -1 {
            self.reactFatalFall(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        } else {
            self.reactFatalFallPair(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_secondDeathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        }
    }
    pub(crate) fn actor05Fall90(&self, actor: i32) {
        let mut wait: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_deathMotion) as i32 {
                175 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 253);
                    wait = 0;
                }
                177 => {
                    self.put_i16(actor + field::Actor_finishMotion, 184);
                    self.put_i16(actor + field::Actor_secondDeathMotion, 254);
                    wait = 1;
                }
                179 => {
                    self.put_i16(actor + field::Actor_finishMotion, 183);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                181 => {
                    self.put_i16(actor + field::Actor_finishMotion, 182);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_finishMotion, -1);
                    self.put_i16(actor + field::Actor_secondDeathMotion, -1);
                    wait = 0;
                }
            },
            _ => {}
        }
        if (self.i16(actor + field::Actor_secondDeathMotion) as i32) == -1 {
            self.reactFatalFall(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        } else {
            self.reactFatalFallPair(
                actor,
                self.i16(actor + field::Actor_deathMotion) as i32,
                self.i16(actor + field::Actor_secondDeathMotion) as i32,
                self.i16(actor + field::Actor_finishMotion) as i32,
                wait as i16,
            );
        }
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01DoubleKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                170 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 2) as i8);
                }
                172 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleKill(
            actor,
            166,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            20,
        );
    }
    pub(crate) fn actor01DoubleDropKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                178 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 2) as i8);
                }
                180 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleDropKill(
            actor,
            174,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            24,
        );
    }
    pub(crate) fn actor05DoubleKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                170 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 2) as i8);
                }
                172 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleKill(
            actor,
            166,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            20,
        );
    }
    pub(crate) fn actor05DoubleDropKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                178 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 2) as i8);
                }
                180 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleDropKill(
            actor,
            174,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            24,
        );
    }
    pub(crate) fn actor03DoubleKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                170 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 2) as i8);
                }
                172 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (20 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleKill(
            actor,
            166,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            20,
        );
    }
    pub(crate) fn actor03DoubleDropKill(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => match self.i16(actor + field::Actor_singleMotion) as i32 {
                178 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 2) as i8);
                }
                180 => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 3) as i8);
                }
                _ => {
                    self.put_i8(actor + field::Actor_secondKillCamera, (24 + 1) as i8);
                }
            },
            _ => {}
        }
        self.doubleDropKill(
            actor,
            174,
            4,
            self.i8(actor + field::Actor_secondKillCamera) as i32,
            24,
        );
    }
    pub(crate) fn directionFromVictim(&self, actor: i32, victim: i32) -> f32 {
        self.bearing(
            self.f32((actor + field::Actor_position) + field::Vec4_x)
                - self.f32((victim + field::Actor_position) + field::Vec4_x),
            self.f32((actor + field::Actor_position) + field::Vec4_z)
                - self.f32((victim + field::Actor_position) + field::Vec4_z),
        )
    }
}

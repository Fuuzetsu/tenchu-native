use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor101AltChain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor101AltSteps + 16, 2, 0);
        }
    }
    pub(crate) fn actor101AltChain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(
                actor,
                data::actor101AltSteps + 8,
                1,
                data::actor101AltChain3,
            );
        }
    }
}

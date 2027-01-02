use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor08Action89(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 6);
                self.put_i16(actor + field::Actor_stance, 0);
                self.startKillCamera(actor, 0, 42);
                self.playMotion(actor, 2, 0);
                self.playProfileSound(actor, 19);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.blendToIdle(actor, 0, 0);
                }
            }
            _ => {}
        }
    }
}

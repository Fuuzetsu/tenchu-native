use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn triggerHitReaction(&self, actor: i32, other: i32, flags: u32) {
        let mut type_: u32 = 0;
        self.put_f32(
            actor + field::Actor_previousHealth,
            self.f32(actor + field::Actor_health),
        );
        self.put_u32(other + field::Actor_hitFlags, flags);
        self.setupActorHit(actor, other, 0);
        self.put_f32((actor + field::Actor_rotation) + field::Vec4_x, 0.0f32);
        self.put_i16(actor + field::Actor_hitStepTimer, 0);
        self.setActorMode(actor, 6);
        type_ = flags & 4032;
        if type_ == 256 {
            self.setActorAction(actor, 46);
            return;
        }
        if type_ == 192 {
            self.setActorAction(actor, 47);
            return;
        }
        if type_ == 64 {
            self.setActorAction(actor, 44);
            return;
        }
        if type_ == 128 {
            self.setActorAction(actor, 45);
            return;
        }
        if type_ == 320 {
            self.setActorAction(actor, 42);
            return;
        }
        self.setActorAction(actor, 36);
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn alignGrab(&self, actor: i32, victim: i32) {
        self.put_i16(actor + field::Actor_stance, 0);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 8);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
        self.put_f32(
            (actor + field::Actor_rotation) + field::Vec4_y,
            self.wrapAngle(self.f32((victim + field::Actor_collisionRotation) + field::Vec4_y)),
        );
        self.setModelRotation(
            actor + field::Actor_model,
            actor + field::Actor_rotation,
            actor,
        );
        self.setModelPosition(
            actor + field::Actor_model,
            (victim + field::Actor_model) + field::ActorModel_position,
            actor,
        );
        self.linkActors(actor, victim);
    }
    pub(crate) fn prepareGrabVictim(&self, actor: i32, extraFlags: u64) {
        self.setActorMode(actor, 12);
        self.put_i16(actor + field::Actor_stance, 0);
        self.put_u64(actor + field::Actor_actionFlags, 8192 | extraFlags);
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 24);
        };
        {
            let place = actor + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) & !0x800000);
        };
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 64);
        };
        {
            let place = (actor + field::Actor_model) + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 1);
        };
    }
    pub(crate) fn faceGrabAttacker(&self, actor: i32, attacker: i32, motion: i32, blend: i32) {
        self.put_f32(
            actor + field::Actor_grabYaw,
            self.bearing(
                self.f32((actor + field::Actor_position) + field::Vec4_x)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                self.f32((actor + field::Actor_position) + field::Vec4_z)
                    - self.f32((attacker + field::Actor_position) + field::Vec4_z),
            ),
        );
        self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
        self.playPartnerMotion(actor, motion, blend);
    }
    pub(crate) fn beginGrabVictim(
        &self,
        actor: i32,
        attacker: i32,
        motion: i32,
        blend: i32,
        extraFlags: u64,
    ) {
        self.prepareGrabVictim(actor, extraFlags);
        self.faceGrabAttacker(actor, attacker, motion, blend);
    }
}

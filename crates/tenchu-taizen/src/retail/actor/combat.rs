use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actorAilments(&self, actor: i32) -> i32 {
        (self.u8(actor + field::Actor_ailments) as i32) & 3
    }
    pub(crate) fn clearAilments(&self, actor: i32) {
        {
            let place = actor + field::Actor_ailments;
            self.put_u8(place, ((self.u8(place) as i32) & !3) as u8);
        };
        self.put_i32(actor + field::Actor_afflictionSource, 0);
        self.put_i16(actor + field::Actor_afflictionTimer, 0);
        if self.isLocalPlayer(actor) != 0 {
            {
                let place = ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_flags;
                self.put_u32(place, self.u32(place) & ((!32) as u32));
            };
        }
    }
    pub(crate) fn countStealthKill(&self) {
        self.put_i16(
            data::activeStealthKills,
            self.i16(data::activeStealthKills).wrapping_add(1),
        );
    }
    pub(crate) fn releaseStealthKill(&self) {
        if (self.i16(data::activeStealthKills) as i32) > 0 {
            self.put_i16(
                data::activeStealthKills,
                self.i16(data::activeStealthKills).wrapping_sub(1),
            );
        }
    }
    pub(crate) fn linkActors(&self, attacker: i32, victim: i32) {
        self.unlinkActors(attacker);
        self.put_i32(attacker + field::Actor_partner, victim);
        self.put_i32(
            attacker + field::Actor_linkedAction,
            self.i32(attacker + field::Actor_action),
        );
        self.put_i32(attacker + field::Actor_attacker, attacker);
        self.put_i32(attacker + field::Actor_victim, victim);
        {
            let place = attacker + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x100000);
        };
        self.put_i32(victim + field::Actor_partner, attacker);
        self.put_i32(
            victim + field::Actor_linkedAction,
            self.i32(victim + field::Actor_action),
        );
        self.put_i32(victim + field::Actor_attacker, attacker);
        self.put_i32(victim + field::Actor_victim, victim);
        {
            let place = victim + field::Actor_statusFlags;
            self.put_u64(place, self.u64(place) | 0x100000);
        };
    }
    pub(crate) fn unlinkActors(&self, actor: i32) {
        if self.i32(actor + field::Actor_partner) != 0 {
            self.put_i32(
                self.i32(actor + field::Actor_partner) + field::Actor_partner,
                0,
            );
            self.put_i32(actor + field::Actor_partner, 0);
        }
    }
    pub(crate) fn updateSlide(&self, actor: i32) {
        let mut angle: f32 = 0.0f32;
        if (self.i16(actor + field::Actor_slideMotion) as i32) != -1 {
            if self.i32(actor + field::Actor_motion)
                == (self.i16(actor + field::Actor_slideMotion) as i32)
            {
                angle = self.wrapAngle(
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                        + self.f32(actor + field::Actor_slideAngle),
                );
                self.moveActorForward(actor, angle, self.f32(actor + field::Actor_slideSpeed));
                {
                    let place = actor + field::Actor_slideSpeed;
                    self.put_f32(
                        place,
                        self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                    );
                };
            } else {
                self.stopSlide(actor);
            }
        }
    }
    pub(crate) fn startSlide(&self, actor: i32, speed: f32, decay: f32, angle: f32) {
        self.put_i16(
            actor + field::Actor_slideMotion,
            self.i32(actor + field::Actor_motion) as i16,
        );
        self.put_f32(actor + field::Actor_slideSpeed, speed);
        self.put_f32(actor + field::Actor_slideDecay, decay);
        self.put_f32(actor + field::Actor_slideAngle, angle);
    }
    pub(crate) fn stopSlide(&self, actor: i32) {
        self.put_i16(actor + field::Actor_slideMotion, -1);
    }
}

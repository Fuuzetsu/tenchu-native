use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resolveContact(&self, actor: i32, other: i32, next: i32) {
        let locals = self.locals(16);
        let mut priority: i32 = 0;
        let mut otherPriority: i32 = 0;
        let travel = locals.at(0);
        priority = 0;
        if (self.i8(self.i32(actor + field::Actor_profile) + field::ActorProfile_contactClass)
            as i32)
            == 2
        {
            priority = priority + 2;
        }
        if self.hasPlayerSlot(actor) != 0 {
            priority = priority.wrapping_add(1);
        }
        otherPriority = 0;
        if (self.i8(self.i32(other + field::Actor_profile) + field::ActorProfile_contactClass)
            as i32)
            == 2
        {
            otherPriority = otherPriority + 2;
        }
        if self.hasPlayerSlot(other) != 0 {
            otherPriority = otherPriority.wrapping_add(1);
        }
        if priority > otherPriority {
            self.defaultVector(travel);
            if (self.u64(actor + field::Actor_actionFlags) & 72) != 0 {
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
                self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            } else {
                self.put_f32(
                    travel + field::Vec4_x,
                    self.f32(next + field::Vec4_x)
                        - self.f32((actor + field::Actor_previousPosition) + field::Vec4_x),
                );
                self.put_f32(
                    travel + field::Vec4_z,
                    self.f32(next + field::Vec4_z)
                        - self.f32((actor + field::Actor_previousPosition) + field::Vec4_z),
                );
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) - (0.699999988079071f32 * self.f32(travel + field::Vec4_x)),
                    );
                };
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) - (0.699999988079071f32 * self.f32(travel + field::Vec4_z)),
                    );
                };
            }
        } else {
            self.separateActors(actor, other, next);
        }
    }
    pub(crate) fn resolveEnemyContacts(&self, actor: i32) {
        let locals = self.locals(32);
        let id = locals.at(0);
        let next = locals.at(16);
        let mut p: i32 = 0;
        let mut center: i32 = 0;
        let mut other: i32 = 0;
        let mut delta: f32 = 0.0f32;
        self.defaultVector(next);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x3000000) as u32));
        };
        self.clearPlayerContacts(actor);
        if (self.u32(actor + field::Actor_flags) & 64) != 0 {
            return;
        }
        p = next;
        center = (actor + 80) + field::Actor_collisionCenter;
        self.addXYZ(p, center, actor + field::Actor_displacement);
        self.put_f32(next + field::Vec4_w, 1.0f32);
        other = self.findEnemyObstacle(
            actor,
            next,
            self.f32((actor + 80) + field::Actor_radius),
            self.f32((actor + 80) + field::Actor_collisionOffset),
            id,
        );
        if ((other != 0) && ((self.i16(other + field::Actor_id) as i32) >= 100))
            && ((self.i16(other + field::Actor_id) as i32) <= 9999)
        {
            self.resolveContact(actor, other, next);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x2000000);
            };
            delta = ((self.f32((other + field::Actor_collisionRotation) + field::Vec4_y)
                - self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y))
                as f32)
                .abs();
            if (delta >= (160.0f32 * 0.01745329238474369f32))
                && (delta <= (200.0f32 * 0.01745329238474369f32))
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x4000000);
                };
            } else {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) & ((!0x4000000) as u32));
                };
            }
        }
        other = self.findTouchingPlayer(
            next,
            self.f32((actor + 80) + field::Actor_radius),
            self.f32((actor + 80) + field::Actor_collisionOffset),
            2,
            id,
        );
        if (other != 0) && !((self.u64(other + field::Actor_actionFlags) & 0x80000000000) != 0) {
            self.resolveContact(actor, other, next);
            if !((self.u32(actor + field::Actor_flags) & 0x8000000) != 0)
                || ((self.u64(actor + field::Actor_actionFlags) & 0x40000000000) != 0)
            {
                if ((other != 0) && (self.actorDeathState(other) != 0))
                    && !(self.actorMovementMode(other) != 0)
                {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.recordPlayerContact(actor, other);
                }
            }
        }
    }
    pub(crate) fn resolvePlayerContacts(&self, actor: i32) {
        let locals = self.locals(32);
        let id = locals.at(0);
        let next = locals.at(16);
        let mut p: i32 = 0;
        let mut center: i32 = 0;
        let mut other: i32 = 0;
        self.defaultVector(next);
        p = next;
        center = (actor + 80) + field::Actor_collisionCenter;
        self.addXYZ(p, center, actor + field::Actor_displacement);
        self.put_f32(next + field::Vec4_w, 1.0f32);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) & ((!0x3000000) as u32));
        };
        self.clearPlayerContacts(actor);
        if (self.u32(actor + field::Actor_flags) & 64) != 0 {
            return;
        }
        other = self.findPlayerObstacle(
            actor,
            next,
            self.f32((actor + 80) + field::Actor_radius),
            self.f32((actor + 80) + field::Actor_collisionOffset),
            id,
        );
        if ((other != 0) && ((self.i16(other + field::Actor_id) as i32) >= 100))
            && ((self.i16(other + field::Actor_id) as i32) <= 9999)
        {
            self.resolveContact(actor, other, next);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x2000000);
            };
            if ((!((self.u32(other + field::Actor_flags) & 0x8000000) != 0)
                && !((self.u32(other + field::Actor_flags) & 0x8000000) != 0))
                && !(((other != 0) && (self.actorDeathState(other) != 0))
                    && !(self.actorMovementMode(other) != 0)))
                && !(((actor != 0) && (self.actorDeathState(actor) != 0))
                    && !(self.actorMovementMode(actor) != 0))
            {
                {
                    let place = other + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.recordPlayerContact(other, actor);
            }
        }
        other = self.findTouchingPartner(
            actor,
            next,
            self.f32((actor + 80) + field::Actor_radius),
            self.f32((actor + 80) + field::Actor_collisionOffset),
            2,
            id,
        );
        if (other != 0) && !((self.u64(other + field::Actor_actionFlags) & 0x80000000000) != 0) {
            self.resolveContact(actor, other, next);
            if !((self.u32(actor + field::Actor_flags) & 0x8000000) != 0)
                || ((self.u64(actor + field::Actor_actionFlags) & 0x40000000000) != 0)
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.recordPlayerContact(actor, other);
            }
        }
    }
}

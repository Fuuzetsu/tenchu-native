use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateBodyCylinder(&self, actor: i32) {
        let mut radius: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut base: f32 = 0.0f32;
        let mut offset: i32 = 0;
        let mut width: f32 = 0.0f32;
        let mut depth: f32 = 0.0f32;
        self.zeroVector(actor + field::Actor_bodyOffset);
        if (self.u64(actor + field::Actor_actionFlags) & 0x80000000) != 0 {
            base = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
        } else if (self.u64(actor + field::Actor_actionFlags) & 0x200000000) != 0 {
            self.put_f32(
                (actor + field::Actor_bodyOffset) + field::Vec4_x,
                50.0f32
                    * -self.angleSin(self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    )),
            );
            self.put_f32(
                (actor + field::Actor_bodyOffset) + field::Vec4_z,
                50.0f32
                    * -self.angleCos(self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    )),
            );
            base = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
        } else if (self.u64(actor + field::Actor_actionFlags) & 64) != 0 {
            if self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                    + field::Vec4_y,
            ) > self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
            {
                radius = 30.0f32;
                self.put_f32(
                    (actor + field::Actor_bodyOffset) + field::Vec4_x,
                    radius * self.angleSin(self.f32(actor + field::Actor_bodyYaw)),
                );
                self.put_f32(
                    (actor + field::Actor_bodyOffset) + field::Vec4_z,
                    radius * self.angleCos(self.f32(actor + field::Actor_bodyYaw)),
                );
            }
            if (20.0f32
                + self.f32(
                    (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                        + field::Vec4_y,
                ))
                > self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
            {
                self.put_f32(
                    (actor + field::Actor_bodyOffset) + field::Vec4_y,
                    self.f32(
                        (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                            + field::Vec4_y,
                    ) - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y),
                );
            } else {
                self.put_f32(
                    (actor + field::Actor_bodyOffset) + field::Vec4_y,
                    (20.0f32
                        + self.f32(
                            (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                                + field::Vec4_y,
                        ))
                        - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y),
                );
            }
            base = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                + self.f32((actor + field::Actor_bodyOffset) + field::Vec4_y);
        } else if (self.u64(actor + field::Actor_actionFlags) & 128) != 0 {
            self.jointPosition(
                actor + field::Actor_bodyOffset,
                actor + field::Actor_model,
                20,
            );
            offset = actor + field::Actor_bodyOffset;
            self.subtractVector(offset, offset, (actor + 80) + field::Actor_collisionCenter);
            self.put_f32(
                (actor + field::Actor_bodyOffset) + field::Vec4_y,
                self.f32(
                    (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                        + field::Vec4_y,
                ) - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y),
            );
            base = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                + self.f32((actor + field::Actor_bodyOffset) + field::Vec4_y);
        } else {
            base = self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y)
        }
        height = self.f32(
            (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0) + field::Vec4_y,
        ) - base;
        if self.isPlayer(actor) != 0 {
            match self.i32(actor + field::Actor_action) {
                19 | 20 | 21 | 22 | 23 | 24 => {
                    if height > -90.0f32 {
                        height = -90.0f32;
                    }
                }
                100 => {
                    if height > -50.0f32 {
                        height = -50.0f32;
                    }
                }
                102 => {
                    height = self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_position) + field::Vec4_y,
                    ) - self
                        .f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
                }
                _ => {}
            }
        }
        if (self.u64(actor + field::Actor_actionFlags) & 0x8081c020) != 0 {
            width = ((self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                    + field::Vec4_x,
            ) - self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                    + field::Vec4_x,
            )) as f32)
                .abs();
            depth = ((self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                    + field::Vec4_z,
            ) - self.f32(
                (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 16)
                    + field::Vec4_z,
            )) as f32)
                .abs();
            radius = if width > depth { width } else { depth };
            radius = radius * 0.5f32;
            if self.f32((actor + 80) + field::Actor_radius)
                < self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
            {
                self.put_f32(
                    (actor + 80) + field::Actor_radius,
                    self.f32(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius,
                    ),
                );
            }
        } else if ((self.u16(actor + field::Actor_reaction) as i32) > 0)
            && ((self.u16(actor + field::Actor_reaction) as i32) <= 7)
        {
            radius = 0.6000000238418579f32
                * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
        } else {
            radius =
                self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius)
        }
        self.setBodyCylinder(actor, radius, height, actor + field::Actor_bodyOffset);
    }
    pub(crate) fn canStartAction55(&self, actor: i32) -> i32 {
        let mut other: i32 = 0;
        let mut i: i32 = 0;
        let mut reach: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut range: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        if !(self.isPlayer(actor) != 0) {
            return 0;
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 128) != 0 {
            return 0;
        }
        reach = 35.0f32 + self.f32((actor + 80) + field::Actor_radius);
        i = 0;
        'cycle1: while i < (self.i16(data::actorCount) as i32) {
            other = self.i32(self.i32(data::actorList) + i * 4);
            if ((other != 0)
                && ((((self.i16(other + field::Actor_id) as i32) >= 1)
                    && ((self.i16(other + field::Actor_id) as i32) < 6))
                    || (((self.i16(other + field::Actor_id) as i32) >= 1000)
                        && ((self.i16(other + field::Actor_id) as i32) <= 9600))))
                && (actor != other)
            {
                if !((self.u64(other + field::Actor_actionFlags) & 0x10000) != 0) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                if (self.f32(other + field::Actor_health) < 1.0f32)
                    || ((self.u32(other + field::Actor_flags) & 0x4000) != 0)
                {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                y = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y);
                if (y < -90.0f32) || (y > 50.0f32) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                x = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
                z = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                    - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
                distance = (x * x) + (z * z);
                range = reach + self.f32((other + 80) + field::Actor_radius);
                if distance > (range * range) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                angle = self.facingOffset(
                    x,
                    z,
                    self.f32(
                        ((actor + field::Actor_model) + field::ActorModel_rotation) + field::Vec4_y,
                    ),
                );
                return ((angle >= (-3.1415927410125732f32 / 3.0f32))
                    && (angle <= (3.1415927410125732f32 / 3.0f32))) as i32;
            }
            i = i.wrapping_add(1);
        }
        0
    }
}

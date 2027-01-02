use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn separateActors(&self, actor: i32, other: i32, next: i32) {
        let locals = self.locals(32);
        let travel = locals.at(0);
        let origin = locals.at(16);
        let mut push: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut radiusSquared: f32 = 0.0f32;
        self.defaultVector(travel);
        self.defaultVector(origin);
        if (self.u64(actor + field::Actor_actionFlags) & 72) != 0 {
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_x, 0.0f32);
            self.put_f32((actor + field::Actor_displacement) + field::Vec4_z, 0.0f32);
            return;
        }
        self.storeVector(origin, next);
        self.subtractVector(travel, next, actor + field::Actor_previousPosition);
        {
            let place = origin + field::Vec4_x;
            self.put_f32(place, self.f32(place) - self.f32(travel + field::Vec4_x));
        };
        {
            let place = origin + field::Vec4_z;
            self.put_f32(place, self.f32(place) - self.f32(travel + field::Vec4_z));
        };
        radiusSquared = (self.f32((other + 80) + field::Actor_radius)
            + self.f32((actor + 80) + field::Actor_radius))
            * (self.f32((other + 80) + field::Actor_radius)
                + self.f32((actor + 80) + field::Actor_radius));
        push = self.distanceSquaredXZ(other + field::Actor_position, origin) - radiusSquared;
        push = 0.05000000074505806f32 * self.squareRoot((push as f32).abs());
        yaw = self.yawBetween(origin, other + field::Actor_position);
        x = push * -self.angleSin(yaw);
        z = push * -self.angleCos(yaw);
        if push > 0.5f32 {
            if !(((self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32)
                && (x > 0.0f32))
                || ((self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32)
                    && (x < 0.0f32)))
            {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + ((0.800000011920929f32 * x)
                                - (0.699999988079071f32 * self.f32(travel + field::Vec4_x))),
                    );
                };
            }
            if !(((self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32)
                && (z > 0.0f32))
                || ((self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32)
                    && (z < 0.0f32)))
            {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + ((0.800000011920929f32 * z)
                                - (0.699999988079071f32 * self.f32(travel + field::Vec4_z))),
                    );
                };
            }
        } else {
            if !(((self.f32((actor + field::Actor_displacement) + field::Vec4_x) > 0.0f32)
                && (x > 0.0f32))
                || ((self.f32((actor + field::Actor_displacement) + field::Vec4_x) < 0.0f32)
                    && (x < 0.0f32)))
            {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + ((0.800000011920929f32 * x) - self.f32(travel + field::Vec4_x)),
                    );
                };
            }
            if !(((self.f32((actor + field::Actor_displacement) + field::Vec4_z) > 0.0f32)
                && (z > 0.0f32))
                || ((self.f32((actor + field::Actor_displacement) + field::Vec4_z) < 0.0f32)
                    && (z < 0.0f32)))
            {
                {
                    let place = (actor + field::Actor_displacement) + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + ((0.800000011920929f32 * z) - self.f32(travel + field::Vec4_z)),
                    );
                };
            }
        }
    }
}

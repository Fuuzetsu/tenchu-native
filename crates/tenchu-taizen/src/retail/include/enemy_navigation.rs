use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn wallHeading(&self, actor: i32, heading: i32, tangent: i32, target: i32) -> i32 {
        if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x) == 0.0f32)
            && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
        {
            return 0;
        }
        self.put_f32(
            heading,
            self.bearing(
                -self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                -self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
            ),
        );
        if self.wrapAngle(
            self.yawBetween(target, (actor + 80) + field::Actor_collisionCenter)
                - self.f32(heading),
        ) < 0.0f32
        {
            self.put_f32(
                tangent,
                self.wrapAngle(self.f32(heading) - 1.5707963705062866f32),
            );
        } else {
            self.put_f32(
                tangent,
                self.wrapAngle(1.5707963705062866f32 + self.f32(heading)),
            );
        }
        1
    }
    pub(crate) fn chooseTurnDirection(&self, actor: i32, angle: f32) {
        if (self.nextRandom() & 1) != 0 {
            self.put_f32(
                actor + field::Actor_retreatYaw,
                self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) - angle),
            );
        } else {
            self.put_f32(
                actor + field::Actor_retreatYaw,
                self.wrapAngle(angle + self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
        }
    }
    pub(crate) fn selectSide(&self, actor: i32, extra: u32) {
        match self.chooseSidestep(actor, 120.0f32) {
            0 => {
                self.put_u32(actor + field::Actor_reactionInput, 0);
            }
            1 => {
                self.put_u32(actor + field::Actor_reactionInput, 4224 | extra);
            }
            2 => {
                self.put_u32(actor + field::Actor_reactionInput, 4128 | extra);
            }
            _ => {}
        }
    }
}

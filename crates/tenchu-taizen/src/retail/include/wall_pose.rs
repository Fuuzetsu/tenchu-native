use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateWallView(&self, actor: i32, pose: i32, stance: i32) {
        if self.i32(pose + field::WallPose_stance) == 11 {
            if stance == 13 {
                self.put_f32(actor + field::Actor_wallViewOffset, 3.1415927410125732f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            } else if stance == 14 {
                self.put_f32(actor + field::Actor_wallViewOffset, -3.1415927410125732f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            }
        } else if self.i32(pose + field::WallPose_stance) == 12 {
            if stance == 14 {
                self.put_f32(actor + field::Actor_wallViewOffset, 3.1415927410125732f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            } else {
                self.put_f32(actor + field::Actor_wallViewOffset, -3.1415927410125732f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            }
        }
    }
    pub(crate) fn updateWallView30(&self, actor: i32, pose: i32, stance: i32) {
        if self.i32(pose + field::WallPose_stance) == 11 {
            if stance == 13 {
                self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            } else if stance == 14 {
                self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            }
        } else if self.i32(pose + field::WallPose_stance) == 12 {
            if stance == 14 {
                self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            } else {
                self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
                self.put_f32(
                    actor + field::Actor_wallViewYaw,
                    self.addYaw(
                        self.f32(actor + field::Actor_wallContactYaw),
                        self.f32(actor + field::Actor_wallViewOffset),
                    ),
                );
            }
        }
    }
    pub(crate) fn chooseWallPose(&self, actor: i32) {
        let angle: f32 = self.wrapAngle(
            (3.1415927410125732f32 + self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                - self.f32(actor + field::Actor_wallContactYaw),
        );
        if ((-3.1415927410125732f32 / 6.0f32) < angle) && (angle < (3.1415927410125732f32 / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 134);
            self.put_i8(actor + field::Actor_wallPose, 0);
            self.put_f32(actor + field::Actor_wallViewOffset, 3.1415927410125732f32);
        } else if (((-5.0f32 * 3.1415927410125732f32) / 6.0f32) < angle)
            && (angle <= (-3.1415927410125732f32 / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 136);
            self.put_i8(actor + field::Actor_wallPose, 2);
            self.put_f32(actor + field::Actor_wallViewOffset, 1.5707963705062866f32);
        } else if ((3.1415927410125732f32 / 6.0f32) <= angle)
            && (angle < ((5.0f32 * 3.1415927410125732f32) / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 135);
            self.put_i8(actor + field::Actor_wallPose, 1);
            self.put_f32(actor + field::Actor_wallViewOffset, -1.5707963705062866f32);
        } else {
            self.put_i16(actor + field::Actor_wallMotion, 134);
            self.put_i8(actor + field::Actor_wallPose, 0);
            self.put_f32(actor + field::Actor_wallViewOffset, 3.1415927410125732f32);
        }
    }
    pub(crate) fn chooseWallPose30(&self, actor: i32) {
        let angle: f32 = self.wrapAngle(
            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                - self.f32(actor + field::Actor_wallContactYaw),
        );
        if ((-3.1415927410125732f32 / 6.0f32) < angle) && (angle < (3.1415927410125732f32 / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 134);
            self.put_i8(actor + field::Actor_wallPose, 0);
            self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
        } else if (((-5.0f32 * 3.1415927410125732f32) / 6.0f32) < angle)
            && (angle <= (-3.1415927410125732f32 / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 136);
            self.put_i8(actor + field::Actor_wallPose, 2);
            self.put_f32(actor + field::Actor_wallViewOffset, -1.5707963705062866f32);
        } else if ((3.1415927410125732f32 / 6.0f32) <= angle)
            && (angle < ((5.0f32 * 3.1415927410125732f32) / 6.0f32))
        {
            self.put_i16(actor + field::Actor_wallMotion, 135);
            self.put_i8(actor + field::Actor_wallPose, 1);
            self.put_f32(
                actor + field::Actor_wallViewOffset,
                -(-1.5707963705062866f32),
            );
        } else {
            self.put_i16(actor + field::Actor_wallMotion, 134);
            self.put_i8(actor + field::Actor_wallPose, 0);
            self.put_f32(actor + field::Actor_wallViewOffset, 0.0f32);
        }
    }
}

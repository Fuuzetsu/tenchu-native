use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn beginJointBlend(&self, model: i32, frames: i32) -> i32 {
        let mut joint: i32 = 0;
        let mut step: f32 = 0.0f32;
        let mut i: i32 = 0;
        self.put_i32(data::jointStream, 0x10000);
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!8) as u32));
        };
        self.put_u32(model + field::ActorModel_sampleIndex, 0);
        self.put_i32(model + field::ActorModel_frame, 0);
        joint = self.i32(model + field::ActorModel_joints);
        step = 1.0f32 / (frames as f32);
        if !(self.i32(model + field::ActorModel_clipStarted) != 0) {
            self.put_i32(self.i32(data::jointStream) + field::JointStream_track, 0);
            self.put_i32(
                self.i32(data::jointStream) + field::JointStream_model,
                model,
            );
            self.put_i32(
                self.i32(data::jointStream) + field::JointStream_joint,
                joint,
            );
            self.put_i32(
                self.i32(data::jointStream) + field::JointStream_toFrame,
                self.u32(model + field::ActorModel_sampleIndex) as i32,
            );
            i = 0;
            'cycle1: while i < (self.u16(model + field::ActorModel_jointCount) as i32) {
                self.put_f32(
                    self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                        + field::ModelJoint_blendStep,
                    step,
                );
                self.put_f32(
                    self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                        + field::ModelJoint_blend,
                    0.0f32,
                );
                self.dispatch(self.i32(data::blendReaders + i * 4), &[]);
                i = i.wrapping_add(1);
            }
        }
        0
    }
    pub(crate) fn updateJointBlend(&self, model: i32) -> i32 {
        let locals = self.locals(96);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut joint: i32 = 0;
        let rotation = locals.at(0);
        let translation = locals.at(16);
        let look = locals.at(32);
        let mut out: i32 = 0;
        let mut out2: i32 = 0;
        let mut out3: i32 = 0;
        let mut out4: i32 = 0;
        count = 1;
        self.defaultVector(rotation + field::RotationDelta_value);
        self.defaultVector(translation);
        joint = self.i32(model + field::ActorModel_joints);
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        if (self.u16(model + field::ActorModel_jointCount) as i32) > 1 {
            count = 29;
        }
        i = 0;
        'cycle1: while i < count {
            if !(self.f32(model + field::ActorModel_motionLength) != 0.0f32) {
                self.put_f32(
                    (rotation + field::RotationDelta_value) + field::Vec4_x,
                    100.0f32,
                );
            } else {
                self.subtractVector(
                    rotation + field::RotationDelta_value,
                    joint + field::ModelJoint_fromRotation,
                    joint + field::ModelJoint_toRotation,
                );
            }
            if ((((self.u32((rotation + field::RotationDelta_bits) + 0)
                | self.u32((rotation + field::RotationDelta_bits) + 4))
                | self.u32((rotation + field::RotationDelta_bits) + 8))
                | self.u32((rotation + field::RotationDelta_bits) + 12))
                != 0)
                || (self.f32(model + field::ActorModel_motionTime) <= 1.0f32)
            {
                self.interpolateQuaternion(
                    rotation + field::RotationDelta_value,
                    joint + field::ModelJoint_fromRotation,
                    joint + field::ModelJoint_toRotation,
                    self.f32(joint + field::ModelJoint_blend),
                );
                self.quaternionMatrix(
                    joint + field::ModelJoint_local,
                    rotation + field::RotationDelta_value,
                );
            } else {
                self.quaternionMatrix(
                    joint + field::ModelJoint_local,
                    joint + field::ModelJoint_toRotation,
                );
            }
            if i <= 1 {
                if (self.u32(model + field::ActorModel_flags) & 16) != 0 {
                    out = translation;
                    self.storeVector(out, joint + field::ModelJoint_toTranslation);
                } else {
                    self.interpolateVector(
                        translation,
                        joint + field::ModelJoint_fromTranslation,
                        joint + field::ModelJoint_toTranslation,
                        self.f32(joint + field::ModelJoint_blend),
                    );
                }
            } else {
                out2 = translation;
                self.storeVector(out2, joint + field::ModelJoint_toTranslation);
            }
            if self.f32(joint + field::ModelJoint_blend) < 1.0f32 {
                {
                    let place = joint + field::ModelJoint_blend;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(joint + field::ModelJoint_blendStep),
                    );
                };
            } else {
                out3 = joint + field::ModelJoint_fromRotation;
                self.storeVector(out3, joint + field::ModelJoint_toRotation);
                out3 = joint + field::ModelJoint_fromTranslation;
                self.storeVector(out3, joint + field::ModelJoint_toTranslation);
            }
            if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
                self.put_f32(model + field::ActorModel_lookYaw, 0.0f32);
                self.put_f32(model + field::ActorModel_lookPitch, 0.0f32);
            } else if i == 10 {
                self.rotateMatrixX(
                    look,
                    data::identityMatrix,
                    self.f32(model + field::ActorModel_lookYaw),
                );
                self.rotateMatrixZ(look, look, self.f32(model + field::ActorModel_lookPitch));
                out4 = joint + field::ModelJoint_local;
                self.multiplyMatrices(out4, look, joint + field::ModelJoint_local);
            }
            self.translateMatrix(joint + field::ModelJoint_local, translation);
            {
                let place = joint + field::ModelJoint_state;
                self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
            };
            {
                let prior_value = joint;
                joint = prior_value.wrapping_add(272);
            };
            i = i.wrapping_add(1);
        }
        joint = (self.i32(model + field::ActorModel_joints)
            + (self.u16(model + field::ActorModel_jointCount) as i32) * 272)
            - 1 * 272;
        self.transformSkeleton(model);
        if self.f32(joint + field::ModelJoint_blend) >= 1.0f32 {
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 8);
            };
            {
                let place = model + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) & ((!784) as u32));
            };
            return 1;
        }
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!8) as u32));
        };
        0
    }
}

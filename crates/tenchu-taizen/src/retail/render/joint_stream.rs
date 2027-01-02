use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readChannels(&self, end: i32, quaternion: i32) {
        let sample: i32 = if end != 0 {
            self.i32(data::jointStream) + field::JointStream_to
        } else {
            self.i32(data::jointStream) + field::JointStream_from
        };
        let track: i32 = self.i32(self.i32(data::jointStream) + field::JointStream_track);
        let frame: u16 = (if end != 0 {
            self.i32(self.i32(data::jointStream) + field::JointStream_toFrame)
        } else {
            self.i32(self.i32(data::jointStream) + field::JointStream_fromFrame)
        }) as u16;
        let clip: i32 = self.i32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_clip,
        );
        if quaternion != 0
            && let Some(key) = self.player_key(clip, frame, track)
        {
            for (axis, v) in key.into_iter().enumerate() {
                self.put_i16(sample + axis as i32 * 2, v);
            }
            return;
        }
        let mut channel: i32 = (clip + field::MotionClip_channels) + track * 16;
        if (self.u32(channel) & 0x80000000) != 0 {
            self.put_i16(sample + field::MotionSample_x, self.u32(channel) as i16);
        } else {
            self.put_i16(
                sample + field::MotionSample_x,
                self.i16((clip + (self.u32(channel) as i32) * 1) + (frame as i32) * 2),
            );
        }
        {
            let prior_value = channel;
            channel = prior_value.wrapping_add(4);
        };
        if (self.u32(channel) & 0x80000000) != 0 {
            self.put_i16(sample + field::MotionSample_y, self.u32(channel) as i16);
        } else {
            self.put_i16(
                sample + field::MotionSample_y,
                self.i16((clip + (self.u32(channel) as i32) * 1) + (frame as i32) * 2),
            );
        }
        {
            let prior_value = channel;
            channel = prior_value.wrapping_add(4);
        };
        if (self.u32(channel) & 0x80000000) != 0 {
            self.put_i16(sample + field::MotionSample_z, self.u32(channel) as i16);
        } else {
            self.put_i16(
                sample + field::MotionSample_z,
                self.i16((clip + (self.u32(channel) as i32) * 1) + (frame as i32) * 2),
            );
        }
        if quaternion != 0 {
            {
                let prior_value = channel;
                channel = prior_value.wrapping_add(4);
            };
            if (self.u32(channel) & 0x80000000) != 0 {
                self.put_i16(sample + field::MotionSample_w, self.u32(channel) as i16);
            } else {
                self.put_i16(
                    sample + field::MotionSample_w,
                    self.i16((clip + (self.u32(channel) as i32) * 1) + (frame as i32) * 2),
                );
            }
        }
    }
    pub(crate) fn unpackQuaternion(&self, dest: i32, src: i32) {
        let out: i32 = dest;
        let sample: i32 = src;
        self.unpack_joint(out, sample, true);
    }
    pub(crate) fn blendJointRotation(&self) {
        let mut out: i32 = 0;
        self.readChannels(1, 1);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.unpackQuaternion(out, self.i32(data::jointStream) + field::JointStream_to);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn unpackTranslation(&self, dest: i32, src: i32) {
        let out: i32 = dest;
        let sample: i32 = src;
        self.unpack_joint(out, sample, false);
    }
    pub(crate) fn readTranslationPair(&self) {
        let mut out: i32 = 0;
        self.readChannels(1, 0);
        self.readChannels(0, 0);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toTranslation;
        self.unpackTranslation(out, self.i32(data::jointStream) + field::JointStream_to);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_fromTranslation;
        self.unpackTranslation(out, self.i32(data::jointStream) + field::JointStream_from);
    }
    pub(crate) fn readRotationPair(&self) {
        let mut out: i32 = 0;
        self.readChannels(1, 1);
        self.readChannels(0, 1);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.unpackQuaternion(out, self.i32(data::jointStream) + field::JointStream_to);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_fromRotation;
        self.unpackQuaternion(out, self.i32(data::jointStream) + field::JointStream_from);
    }
    pub(crate) fn sampleJointTranslation(&self) {
        self.readTranslationPair();
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn initJointTranslation(&self) {
        self.readTranslationPair();
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_fromRotation,
        );
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn sampleFixedJoint(&self) {
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
    }
    pub(crate) fn initFixedJoint(&self) {
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_fromRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
    }
    pub(crate) fn sampleSecondJoint(&self) {
        if !((self.u32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_flags,
        ) & 2)
            != 0)
            || !(self.i32(
                self.i32(self.i32(data::jointStream) + field::JointStream_model)
                    + field::ActorModel_frame,
            ) != 0)
        {
            self.readTranslationPair();
        }
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        self.readRotationPair();
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn sampleRootJoint(&self) {
        if !((self.u32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_flags,
        ) & 2)
            != 0)
            || !(self.i32(
                self.i32(self.i32(data::jointStream) + field::JointStream_model)
                    + field::ActorModel_frame,
            ) != 0)
        {
            self.readTranslationPair();
        }
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        self.readRotationPair();
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
    }
    pub(crate) fn sampleJointRotation(&self) {
        self.readRotationPair();
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn sampleJoint10(&self) {
        let mut source: i32 = 0;
        let extra: i32 = self.i32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_joints,
        ) + 7344;
        self.readRotationPair();
        source = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_fromRotation;
        self.storeVector(extra + field::ModelJoint_fromRotation, source);
        source = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.storeVector(extra + field::ModelJoint_toRotation, source);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn sampleJoint11(&self) {
        let mut source: i32 = 0;
        let extra: i32 = self.i32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_joints,
        ) + 7616;
        self.readRotationPair();
        source = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_fromRotation;
        self.storeVector(extra + field::ModelJoint_fromRotation, source);
        source = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.storeVector(extra + field::ModelJoint_toRotation, source);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn skipExtraJoint(&self) {}
    pub(crate) fn blendJointTranslation(&self) {
        let mut out: i32 = 0;
        self.readChannels(1, 0);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toTranslation;
        self.unpackTranslation(out, self.i32(data::jointStream) + field::JointStream_to);
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn blendFixedJoint(&self) {
        self.defaultVector(
            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                + field::ModelJoint_toRotation,
        );
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
    }
    pub(crate) fn blendSecondJoint(&self) {
        let mut out: i32 = 0;
        if (self.u32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_flags,
        ) & 256)
            != 0
        {
            self.put_f32(
                self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                    + field::ModelJoint_blend,
                1.0f32,
            );
            self.put_f32(
                self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                    + field::ModelJoint_blendStep,
                0.0f32,
            );
        }
        self.readChannels(1, 0);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toTranslation;
        self.unpackTranslation(out, self.i32(data::jointStream) + field::JointStream_to);
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        self.readChannels(1, 1);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.unpackQuaternion(out, self.i32(data::jointStream) + field::JointStream_to);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn blendRootJoint(&self) {
        let mut out: i32 = 0;
        if !((self.u32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_flags,
        ) & 512)
            != 0)
        {
            self.put_f32(
                self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                    + field::ModelJoint_blend,
                1.0f32,
            );
            self.put_f32(
                self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                    + field::ModelJoint_blendStep,
                0.0f32,
            );
        }
        self.readChannels(1, 0);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toTranslation;
        self.unpackTranslation(out, self.i32(data::jointStream) + field::JointStream_to);
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        self.readChannels(1, 1);
        out = self.i32(self.i32(data::jointStream) + field::JointStream_joint)
            + field::ModelJoint_toRotation;
        self.unpackQuaternion(out, self.i32(data::jointStream) + field::JointStream_to);
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
    }
    pub(crate) fn blendJoint10(&self) {
        let mut sample: i32 = 0;
        let extra: i32 = self.i32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_joints,
        ) + 7344;
        self.readChannels(1, 1);
        sample = self.i32(data::jointStream) + field::JointStream_to;
        self.unpackQuaternion(extra + field::ModelJoint_toRotation, sample);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn blendJoint11(&self) {
        let mut sample: i32 = 0;
        let extra: i32 = self.i32(
            self.i32(self.i32(data::jointStream) + field::JointStream_model)
                + field::ActorModel_joints,
        ) + 7616;
        self.readChannels(1, 1);
        sample = self.i32(data::jointStream) + field::JointStream_to;
        self.unpackQuaternion(extra + field::ModelJoint_toRotation, sample);
        {
            let place = self.i32(data::jointStream) + field::JointStream_joint;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(272));
        };
        {
            let place = self.i32(data::jointStream) + field::JointStream_track;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
    }
    pub(crate) fn skipBlendExtra(&self) {}
}

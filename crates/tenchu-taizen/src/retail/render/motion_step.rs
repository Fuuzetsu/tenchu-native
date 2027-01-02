use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn motionFrame(&self, model: i32) -> i32 {
        ((5.0f32 + (1000.0f32 * self.f32(model + field::ActorModel_motionTime))) as i32) / 1000
    }
    pub(crate) fn evaluateMotion(&self, source: i32, first: i32) -> i32 {
        let locals = self.locals(128);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut joint: i32 = 0;
        let mut model: i32 = 0;
        let mut initial: i32 = 0;
        let parent = locals.at(0);
        let inverse = locals.at(64);
        let mut out: i32 = 0;
        let mut set: i32 = 0;
        let mut changed: i32 = 0;
        let mut bind: i32 = 0;
        let mut out2: i32 = 0;
        let mut base: i32 = 0;
        let mut out3: i32 = 0;
        let mut out4: i32 = 0;
        let mut step: f32 = 0.0f32;
        let mut to: u32 = 0;
        let mut from: u32 = 0;
        let mut to2: u32 = 0;
        let mut from2: u32 = 0;
        let mut blend: f32 = 0.0f32;
        model = source;
        initial = first;
        count = 1;
        self.put_i32(data::jointStream, 0x10000);
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) | 0x40000000);
        };
        if !((self.u32(model + field::ActorModel_flags) & 32) != 0) {
            self.setModelTransform(model);
            if self.i32(model + field::ActorModel_parentModel) != 0 {
                self.jointMatrix(
                    parent,
                    self.i32(model + field::ActorModel_parentModel),
                    self.u16(model + field::ActorModel_parentJoint) as i32,
                    self.u16(model + field::ActorModel_parentMode) as i32,
                );
                out = model + field::ActorModel_transform;
                self.multiplyMatrices(out, parent, model + field::ActorModel_transform);
            }
        }
        if (self.u32(model + field::ActorModel_flags) & 4) != 0 {
            self.put_i32(
                model + field::ActorModel_frame,
                self.f32(model + field::ActorModel_motionLength) as i32,
            );
            self.put_f32(
                model + field::ActorModel_motionTime,
                self.f32(model + field::ActorModel_motionLength),
            );
            self.updateJointBlend(model);
            return 1;
        }
        if (self.u32(model + field::ActorModel_flags) & 0x80000000) != 0 {
            joint = self.i32(model + field::ActorModel_joints);
            if (self.u16(model + field::ActorModel_jointCount) as i32) > 2 {
                changed = 0;
                set = self.i32(
                    ((data::modelResources
                        + (self.u16(model + field::ActorModel_resourceIndex) as i32) * 340)
                        + field::ModelResource_sets)
                        + ((self.u16(model + field::ActorModel_detail) as i32) & 3) * 4,
                );
                bind = set + field::JointMatrices_joints;
                i = 0;
                'cycle1: while i < (self.u16(model + field::ActorModel_jointCount) as i32) {
                    if !(((self.u16(joint + field::ModelJoint_state) as i32) & 8) != 0) {
                        self.invertMatrix(bind + i * 64, joint + field::ModelJoint_local);
                        {
                            let place = joint + field::ModelJoint_state;
                            self.put_u16(place, ((self.u16(place) as i32) | 8) as u16);
                        };
                        out2 = joint + field::ModelJoint_transform;
                        self.multiplyMatrices(
                            out2,
                            model + field::ActorModel_transform,
                            joint + field::ModelJoint_local,
                        );
                        changed = 1;
                    } else {
                        {
                            let place = joint + field::ModelJoint_state;
                            self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
                        };
                    }
                    {
                        let prior_value = joint;
                        joint = prior_value.wrapping_add(272);
                    };
                    i = i.wrapping_add(1);
                }
                if changed != 0 {
                    joint = self.i32(model + field::ActorModel_joints);
                    i = 0;
                    'cycle2: while i < (self.u16(model + field::ActorModel_jointCount) as i32) {
                        base = self.i32(joint + field::ModelJoint_parent);
                        if base == -1 {
                            self.invertMatrix(model + field::ActorModel_transform, inverse);
                        } else {
                            self.invertMatrix(base + field::ModelJoint_transform, inverse);
                        }
                        out3 = joint + field::ModelJoint_local;
                        self.multiplyMatrices(out3, inverse, joint + field::ModelJoint_local);
                        {
                            let prior_value = joint;
                            joint = prior_value.wrapping_add(272);
                        };
                        i = i.wrapping_add(1);
                    }
                }
                joint = self.i32(model + field::ActorModel_joints);
                self.copyJointPose(joint + 7344, joint + 2720);
                self.copyJointPose(joint + 7616, joint + 2992);
                self.transformSkeleton(model);
            } else {
                i = 0;
                'cycle3: while i < (self.u16(model + field::ActorModel_jointCount) as i32) {
                    out4 = joint + field::ModelJoint_transform;
                    self.copyMatrix(out4, model + field::ActorModel_transform);
                    {
                        let prior_value = joint;
                        joint = prior_value.wrapping_add(272);
                    };
                    i = i.wrapping_add(1);
                }
            }
        } else {
            if (self.u16(model + field::ActorModel_jointCount) as i32) > 1 {
                count = 29;
            }
            joint = self.i32(model + field::ActorModel_joints);
            step = ((0.5f32 * self.f32(model + field::ActorModel_motionSpeed)) as f32).abs();
            if self.u16(model + field::ActorModel_hitStop) != 0 {
                step = step
                    * self.f32(
                        data::hitStopRates
                            + (self.u16(model + field::ActorModel_hitStop) as i32) * 4,
                    );
            }
            i = 0;
            'cycle4: while i < count {
                {
                    let place = joint + field::ModelJoint_state;
                    self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
                };
                self.put_f32(joint + field::ModelJoint_blendStep, step);
                {
                    let prior_value = joint;
                    joint = prior_value.wrapping_add(272);
                };
                i = i.wrapping_add(1);
            }
            self.put_i32(model + field::ActorModel_frame, self.motionFrame(model));
            if !(self.f32(model + field::ActorModel_motionLength) != 0.0f32) {
                self.put_i32(model + field::ActorModel_frame, 0);
                self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
            }
            if initial != 0 {
                self.put_u32(model + field::ActorModel_sampleIndex, 0);
                joint = self.i32(model + field::ActorModel_joints);
                from = self.u32(model + field::ActorModel_sampleIndex);
                to = (from as u32).wrapping_add(1);
                if to > ((self.f32(model + field::ActorModel_motionLength) as i32) as u32) {
                    to = from;
                }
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
                        self.i32(data::jointStream) + field::JointStream_fromFrame,
                        from as i32,
                    );
                    self.put_i32(
                        self.i32(data::jointStream) + field::JointStream_toFrame,
                        to as i32,
                    );
                    i = 0;
                    'cycle5: while i < count {
                        self.put_f32(
                            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                                + field::ModelJoint_blend,
                            0.0f32,
                        );
                        self.dispatch(self.i32(data::initialReaders + i * 4), &[]);
                        i = i.wrapping_add(1);
                    }
                }
            } else if !((self.i32(model + field::ActorModel_frame) & 1) != 0) {
                joint = self.i32(model + field::ActorModel_joints);
                if self.i32(model + field::ActorModel_frame)
                    >= (self.f32(model + field::ActorModel_motionLength) as i32)
                {
                    if !((self.u32(model + field::ActorModel_flags) & 1) != 0) {
                        self.put_u32(model + field::ActorModel_sampleIndex, 0);
                        from2 = (self.f32(model + field::ActorModel_motionLength) as i32)
                            .wrapping_shr(1) as u32;
                    } else {
                        self.put_u32(
                            model + field::ActorModel_sampleIndex,
                            self.i32(model + field::ActorModel_frame).wrapping_shr(1) as u32,
                        );
                        from2 = self.u32(model + field::ActorModel_sampleIndex);
                    }
                } else {
                    self.put_u32(
                        model + field::ActorModel_sampleIndex,
                        (self.i32(model + field::ActorModel_frame).wrapping_shr(1) + 1) as u32,
                    );
                    from2 = self
                        .u32(model + field::ActorModel_sampleIndex)
                        .wrapping_sub(1);
                }
                to2 = self.u32(model + field::ActorModel_sampleIndex);
                blend = 0.0010000000474974513f32
                    * (((((0.5f32 + (1000.0f32 * self.f32(model + field::ActorModel_motionTime)))
                        as i32)
                        % 1000)
                        / 2) as f32);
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
                        self.i32(data::jointStream) + field::JointStream_fromFrame,
                        from2 as i32,
                    );
                    self.put_i32(
                        self.i32(data::jointStream) + field::JointStream_toFrame,
                        to2 as i32,
                    );
                    i = 0;
                    'cycle6: while i < count {
                        self.put_f32(
                            self.i32(self.i32(data::jointStream) + field::JointStream_joint)
                                + field::ModelJoint_blend,
                            blend,
                        );
                        self.dispatch(self.i32(data::frameReaders + i * 4), &[]);
                        i = i.wrapping_add(1);
                    }
                }
            }
            self.updateJointBlend(model);
            step = self.f32(model + field::ActorModel_motionSpeed);
            match initial {
                0 => {
                    if self.u16(model + field::ActorModel_hitStop) != 0 {
                        step = step
                            * self.f32(
                                data::hitStopRates
                                    + (self.u16(model + field::ActorModel_hitStop) as i32) * 4,
                            );
                        self.put_u16(
                            model + field::ActorModel_hitStop,
                            self.u16(model + field::ActorModel_hitStop).wrapping_sub(1),
                        );
                    }
                    if (self.f32(model + field::ActorModel_motionTime) < 0.0f32)
                        && (self.f32(model + field::ActorModel_motionSpeed) < 0.0f32)
                    {
                        if (self.u32(model + field::ActorModel_flags) & 1) != 0 {
                            self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
                            {
                                let place = model + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 4);
                            };
                        } else {
                            {
                                let place = model + field::ActorModel_motionTime;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + self.f32(model + field::ActorModel_motionLength),
                                );
                            };
                        }
                        self.put_i32(model + field::ActorModel_frame, self.motionFrame(model));
                        self.updateRootPosition(model);
                        return 1;
                    }
                    if (self.u32(model + field::ActorModel_flags) & 1) != 0 {
                        if self.f32(model + field::ActorModel_motionTime)
                            >= self.f32(model + field::ActorModel_motionLength)
                        {
                            {
                                let place = model + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 4);
                            };
                            self.put_f32(
                                model + field::ActorModel_motionTime,
                                self.f32(model + field::ActorModel_motionLength),
                            );
                            self.put_i32(model + field::ActorModel_frame, self.motionFrame(model));
                            self.updateRootPosition(model);
                            return 1;
                        }
                    } else if self.f32(model + field::ActorModel_motionTime)
                        >= (self.f32(model + field::ActorModel_motionLength) - 1.0f32)
                    {
                        self.put_f32(model + field::ActorModel_motionTime, 0.0f32);
                        self.put_i32(model + field::ActorModel_frame, self.motionFrame(model));
                        self.updateRootPosition(model);
                        return 1;
                    }
                    self.put_f32(
                        model + field::ActorModel_motionTime,
                        0.009999999776482582f32
                            * (((0.5f32
                                + (100.0f32
                                    * (self.f32(model + field::ActorModel_motionTime) + step)))
                                as i32) as f32),
                    );
                    if self.f32(model + field::ActorModel_motionTime)
                        > self.f32(model + field::ActorModel_motionLength)
                    {
                        self.put_f32(
                            model + field::ActorModel_motionTime,
                            self.f32(model + field::ActorModel_motionLength),
                        );
                    }
                }
                _ => {}
            }
            self.put_i32(model + field::ActorModel_frame, self.motionFrame(model));
        }
        self.updateRootPosition(model);
        0
    }
}

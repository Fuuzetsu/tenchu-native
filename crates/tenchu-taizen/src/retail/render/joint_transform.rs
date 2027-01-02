use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn refreshJoints(&self, model: i32) {
        let mut joint: i32 = self.i32(model + field::ActorModel_joints);
        let mut i: i32 = 0;
        'cycle1: while i < (self.u16(model + field::ActorModel_jointCount) as i32) {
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
        self.transformSkeleton(model);
    }
    pub(crate) fn updateRootPosition(&self, model: i32) {
        let mut root: i32 = 0;
        let mut root2: i32 = 0;
        if self.i32(model + field::ActorModel_parentModel) != 0 {
            root = model + field::ActorModel_rootPosition;
            self.storeVector(
                root,
                ((model + field::ActorModel_transform) + field::Matrix_column) + 48,
            );
        } else if (self.u16(model + field::ActorModel_jointCount) as i32) > 1 {
            self.jointPosition(model + field::ActorModel_rootPosition, model, 0);
        } else {
            root2 = model + field::ActorModel_rootPosition;
            self.storeVector(
                root2,
                ((model + field::ActorModel_transform) + field::Matrix_column) + 48,
            );
        }
        {
            let place = model + field::ActorModel_flags;
            self.put_u32(place, self.u32(place) & ((!128) as u32));
        };
    }
    pub(crate) fn transformSkeleton(&self, model: i32) {
        let mut i: i32 = 0;
        let mut max: i32 = 0;
        let mut lower: i32 = 0;
        let mut upper: i32 = 0;
        let mut count: i32 = 1;
        let mut joint: i32 = self.i32(model + field::ActorModel_joints);
        let min: i32 = (model + field::ActorModel_localBounds) + 0;
        self.storeVector(min, data::emptyMin);
        max = (model + field::ActorModel_localBounds) + 16;
        self.storeVector(max, data::emptyMax);
        if (self.u16(model + field::ActorModel_jointCount) as i32) > 1 {
            count = 29;
        }
        i = 0;
        'cycle1: while i < count {
            self.transformJoint(model, joint, 1);
            {
                let prior_value = joint;
                joint = prior_value.wrapping_add(272);
            };
            i = i.wrapping_add(1);
        }
        joint = self.i32(model + field::ActorModel_joints);
        if ((self.u16(model + field::ActorModel_jointCount) as i32) > 1)
            && !((self.u32(model + field::ActorModel_parts) & 0x4000) != 0)
        {
            self.copyJointPose(joint + 7344, joint + 2720);
            self.copyJointPose(joint + 7616, joint + 2992);
        }
        lower = (model + field::ActorModel_localBounds) + 0;
        self.subtractPosition(lower, model + field::ActorModel_position);
        upper = (model + field::ActorModel_localBounds) + 16;
        self.subtractPosition(upper, model + field::ActorModel_position);
    }
    pub(crate) fn scaleTransform(&self, dst: i32, src: i32, scale: f32) {
        let out: i32 = dst;
        let in_: i32 = src;
        self.write_matrix(out, self.matrix(in_) * scale);
    }
    pub(crate) fn composeJoint(&self, dst: i32, parent: i32, local: i32) {
        let child: i32 = local;
        let base: i32 = parent;
        let out: i32 = dst;
        self.multiplyMatrices(out, base, child);
    }
    pub(crate) fn transformJoint(&self, model: i32, joint: i32, mut includeInBounds: i32) {
        let mut parent: i32 = 0;
        let mut world: i32 = 0;
        let mut local: i32 = 0;
        let mut point: i32 = 0;
        let mut min: i32 = 0;
        let mut max: i32 = 0;
        if ((self.u16(joint + field::ModelJoint_state) as i32) & 1) != 0 {
            return;
        }
        parent = self.i32(joint + field::ModelJoint_parent);
        if parent == -1 {
            self.scaleTransform(
                joint + field::ModelJoint_transform,
                model + field::ActorModel_transform,
                self.f32(model + field::ActorModel_scale),
            );
            self.composeJoint(
                joint + field::ModelJoint_transform,
                joint + field::ModelJoint_transform,
                joint + field::ModelJoint_local,
            );
            includeInBounds = 0;
        } else {
            if !(((self.u16(parent + field::ModelJoint_state) as i32) & 1) != 0) {
                self.transformJoint(model, parent, includeInBounds);
            }
            if (self.u32(model + field::ActorModel_parts) & 0x4000) != 0 {
                if (self.i32(model + field::ActorModel_joints) + 2720) == joint {
                    local = joint + field::ModelJoint_local;
                    world = joint + field::ModelJoint_transform;
                    self.multiplyMatrices(world, data::identityMatrix, local);
                } else {
                    self.composeJoint(
                        joint + field::ModelJoint_transform,
                        parent + field::ModelJoint_transform,
                        joint + field::ModelJoint_local,
                    );
                }
            } else {
                self.composeJoint(
                    joint + field::ModelJoint_transform,
                    parent + field::ModelJoint_transform,
                    joint + field::ModelJoint_local,
                );
            }
        }
        if includeInBounds != 0 {
            point = ((joint + field::ModelJoint_transform) + field::Matrix_column) + 48;
            min = (model + field::ActorModel_localBounds) + 0;
            self.minVector(min, (model + field::ActorModel_localBounds) + 0, point);
            point = ((joint + field::ModelJoint_transform) + field::Matrix_column) + 48;
            max = (model + field::ActorModel_localBounds) + 16;
            self.maxVector(max, (model + field::ActorModel_localBounds) + 16, point);
        }
        {
            let place = joint + field::ModelJoint_state;
            self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
        };
    }
    pub(crate) fn resetRootPose(&self, model: i32) {
        let root: i32 = self.i32(model + field::ActorModel_joints);
        self.defaultVector(root + field::ModelJoint_fromTranslation);
        self.defaultVector(root + field::ModelJoint_toTranslation);
        self.defaultMatrix(root + field::ModelJoint_local);
        self.defaultVector(root + field::ModelJoint_fromRotation);
        self.defaultVector(root + field::ModelJoint_toRotation);
        {
            let place = root + field::ModelJoint_state;
            self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
        };
    }
    pub(crate) fn higherJointY(&self, model: i32) -> f32 {
        let locals = self.locals(32);
        let left = locals.at(0);
        let right = locals.at(16);
        if model != 0 {
            self.jointPosition(left, model, 2);
            self.jointPosition(right, model, 3);
            return if self.f32(right + field::Vec4_y) < self.f32(left + field::Vec4_y) {
                self.f32(left + field::Vec4_y)
            } else {
                self.f32(right + field::Vec4_y)
            };
        }
        0.0f32
    }
}

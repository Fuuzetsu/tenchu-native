use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateRootJoints(&self, model: i32) {
        let mut joint: i32 = self.i32(model + field::ActorModel_joints);
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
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
    pub(crate) fn setModelTransform(&self, model: i32) {
        self.rotateMatrixX(
            model + field::ActorModel_transform,
            data::identityMatrix,
            self.f32((model + field::ActorModel_rotation) + field::Vec4_x),
        );
        self.rotateMatrixY(
            model + field::ActorModel_transform,
            model + field::ActorModel_transform,
            self.f32((model + field::ActorModel_rotation) + field::Vec4_y),
        );
        self.translateMatrix(
            model + field::ActorModel_transform,
            model + field::ActorModel_position,
        );
    }
    pub(crate) fn copyJointPose(&self, dst: i32, src: i32) {
        let mut world: i32 = 0;
        let mut from: i32 = 0;
        let mut to: i32 = 0;
        let out: i32 = dst;
        let in_: i32 = src;
        let local: i32 = out + field::ModelJoint_local;
        self.copyMatrix(local, in_ + field::ModelJoint_local);
        world = out + field::ModelJoint_transform;
        self.copyMatrix(world, in_ + field::ModelJoint_transform);
        from = out + field::ModelJoint_fromRotation;
        self.storeVector(from, in_ + field::ModelJoint_fromRotation);
        to = out + field::ModelJoint_toRotation;
        self.storeVector(to, in_ + field::ModelJoint_toRotation);
    }
}

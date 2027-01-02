use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setModelPosition(&self, model: i32, position: i32, actor: i32) {
        let locals = self.locals(16);
        let delta = locals.at(0);
        let mut d: i32 = 0;
        let mut center: i32 = 0;
        self.defaultVector(delta);
        d = delta;
        self.subtractXYZ(d, position, model + field::ActorModel_rootPosition);
        self.storeVector(model + field::ActorModel_rootPosition, position);
        center = model + field::ActorModel_position;
        self.addXYZ(center, center, delta);
        self.setModelTransform(model);
        self.updateRootJoints(model);
        self.storeVector((actor + 80) + field::Actor_collisionCenter, position);
    }
    pub(crate) fn setModelRotation(&self, model: i32, rotation: i32, actor: i32) {
        let locals = self.locals(96);
        let offset = locals.at(0);
        let delta = locals.at(16);
        let turn = locals.at(32);
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        let mut d2: i32 = 0;
        let mut out: i32 = 0;
        let mut base: i32 = 0;
        let mut p2: i32 = 0;
        let mut p3: i32 = 0;
        let mut p4: i32 = 0;
        self.defaultVector(offset);
        self.defaultVector(delta);
        self.defaultMatrix(turn);
        d = offset;
        p = model + field::ActorModel_position;
        self.subtractXYZ(d, p, model + field::ActorModel_rootPosition);
        d2 = delta;
        self.subtractXYZ(d2, rotation, model + field::ActorModel_rootRotation);
        out = turn;
        base = data::identityMatrix;
        self.rotateMatrixX(out, base, self.f32(delta + field::Vec4_x));
        self.rotateMatrixY(turn, turn, self.f32(delta + field::Vec4_y));
        self.loadTransform(turn);
        self.transformInPlace(offset);
        self.put_f32(offset + field::Vec4_w, 1.0f32);
        p2 = offset;
        self.addXYZ(p2, p2, model + field::ActorModel_rootPosition);
        self.storeVector(model + field::ActorModel_rootRotation, rotation);
        p3 = model + field::ActorModel_rotation;
        self.addXYZ(p3, p3, delta);
        self.put_f32(
            (model + field::ActorModel_rotation) + field::Vec4_x,
            self.wrapAngle(self.f32((model + field::ActorModel_rotation) + field::Vec4_x)),
        );
        self.put_f32(
            (model + field::ActorModel_rotation) + field::Vec4_y,
            self.wrapAngle(self.f32((model + field::ActorModel_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            (model + field::ActorModel_rotation) + field::Vec4_z,
            self.wrapAngle(self.f32((model + field::ActorModel_rotation) + field::Vec4_z)),
        );
        self.storeVector(actor + field::Actor_collisionRotation, rotation);
        p4 = model + field::ActorModel_position;
        self.storeVector(p4, offset);
        self.setModelTransform(model);
        self.updateRootJoints(model);
    }
    pub(crate) fn advanceModel(&self, model: i32, actor: i32) -> i32 {
        let locals = self.locals(80);
        let mut ended: i32 = 0;
        let mut out: i32 = 0;
        let root = locals.at(0);
        let forward = locals.at(64);
        let mut dest: i32 = 0;
        let mut joint: i32 = 0;
        let mut position: i32 = 0;
        ended = 0;
        if (self.u32(model + field::ActorModel_flags) & 64) != 0 {
            if self.advanceJointBlend(model) != 0 {
                {
                    let place = model + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) & ((!64) as u32));
                };
            }
        } else {
            ended = self.evaluateMotion(model, 0);
            self.put_i32(model + field::ActorModel_clipStarted, 0);
        }
        self.defaultVector(forward);
        joint = self.i32(model + field::ActorModel_joints);
        dest = root;
        self.copyMatrix(dest, joint + field::ModelJoint_local);
        self.defaultVector((root + field::Matrix_column) + 48);
        self.put_f32(forward + field::Vec4_x, 0.0f32);
        self.put_f32(forward + field::Vec4_y, 0.0f32);
        self.put_f32(forward + field::Vec4_z, 10.0f32);
        self.put_f32(forward + field::Vec4_w, 1.0f32);
        self.loadTransform(root);
        self.transformInPlace(forward);
        self.put_f32(
            forward + field::Vec4_y,
            self.wrapAngle(self.bearing(
                self.f32(forward + field::Vec4_x),
                self.f32(forward + field::Vec4_z),
            )),
        );
        self.put_f32(
            (model + field::ActorModel_rootRotation) + field::Vec4_x,
            self.f32((model + field::ActorModel_rotation) + field::Vec4_x),
        );
        self.put_f32(
            (model + field::ActorModel_rootRotation) + field::Vec4_y,
            self.wrapAngle(
                self.f32(forward + field::Vec4_y)
                    + self.f32((model + field::ActorModel_rotation) + field::Vec4_y),
            ),
        );
        self.put_f32(
            (model + field::ActorModel_rootRotation) + field::Vec4_z,
            self.f32((model + field::ActorModel_rotation) + field::Vec4_z),
        );
        if ended != 0 {
            position = model + field::ActorModel_position;
            self.storeVector(position, model + field::ActorModel_rootPosition);
            self.put_f32(
                (model + field::ActorModel_rotation) + field::Vec4_y,
                self.f32((model + field::ActorModel_rootRotation) + field::Vec4_y),
            );
            self.resetRootPose(model);
            self.setModelTransform(model);
            self.updateRootJoints(model);
        }
        out = (actor + 80) + field::Actor_collisionCenter;
        self.storeVector(out, model + field::ActorModel_rootPosition);
        out = actor + field::Actor_collisionRotation;
        self.storeVector(out, model + field::ActorModel_rootRotation);
        ended
    }
}

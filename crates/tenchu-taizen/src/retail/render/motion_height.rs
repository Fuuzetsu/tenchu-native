use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn adjustMotionHeight(&self, pose: i32, model: i32, source: i32) -> f32 {
        let mut count: f32 = 0.0f32;
        let mut current: f32 = 0.0f32;
        let mut missing: i32 = 0;
        let mut i: i32 = 0;
        let mut offsets: i32 = 0;
        let mut local: i32 = 0;
        let mut target: i32 = 0;
        let joints: i32 = self.i32(model + field::ActorModel_joints);
        let set: i32 = self.firstJointSet(source as u32);
        let mut height: f32 = 0.0f32;
        if (self.u16(model + field::ActorModel_resourceIndex) as i32) == source {
            return height;
        }
        if (source == 1)
            && ((((self.u16(model + field::ActorModel_resourceIndex) as i32) == 41)
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 44))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 48))
        {
            return height;
        }
        if (source == 33)
            && ((((((self.u16(model + field::ActorModel_resourceIndex) as i32) == 34)
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 35))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 36))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 37))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 38))
        {
            return height;
        }
        if ((source == 39) || (source == 40))
            && (((((self.u16(model + field::ActorModel_resourceIndex) as i32) == 40)
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 42))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 43))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 47))
        {
            return height;
        }
        if (source == 41)
            && ((((self.u16(model + field::ActorModel_resourceIndex) as i32) == 1)
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 44))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 48))
        {
            return height;
        }
        if (source == 64)
            && ((((self.u16(model + field::ActorModel_resourceIndex) as i32) == 65)
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 66))
                || ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 27))
        {
            return height;
        }
        if (source == 15) && ((self.u16(model + field::ActorModel_resourceIndex) as i32) == 56) {
            return height;
        }
        count = 29.0f32;
        missing = (!(set != 0) || (set == -1)) as i32;
        if missing != 0 {
            match source {
                33 => offsets = data::motionOffsets33,
                39 | 40 => offsets = data::motionOffsets39,
                41 | 44 | 48 => offsets = data::motionOffsets41,
                45 => offsets = data::motionOffsets45,
                46 => offsets = data::motionOffsets46,
                49 => offsets = data::motionOffsets49,
                56 => offsets = data::motionOffsets56,
                9 => offsets = data::motionOffsets09,
                5 => offsets = data::motionOffsets05,
                4 => offsets = data::motionOffsets04,
                3 => offsets = data::motionOffsets03,
                2 => offsets = data::motionOffsets02,
                1 => offsets = data::motionOffsets01,
                0 => offsets = data::motionOffsets00,
                64 => offsets = data::motionOffsets00,
                _ => {
                    return height;
                }
            }
            self.initSkeleton(
                data::motionLinks,
                offsets,
                self.u16(model + field::ActorModel_jointCount),
                pose,
            );
        } else {
            self.initSkeleton(
                set + field::JointMatrices_links,
                set + field::JointMatrices_offsets,
                self.u16(model + field::ActorModel_jointCount),
                pose,
            );
        }
        i = 0;
        'cycle2: while (i as f32) < count {
            local = (pose + i * 272) + field::ModelJoint_local;
            self.copyMatrix(local, (joints + i * 272) + field::ModelJoint_local);
            {
                let place = (joints + i * 272) + field::ModelJoint_state;
                self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
            };
            {
                let place = (pose + i * 272) + field::ModelJoint_state;
                self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
            };
            if i != 1 {
                target = (pose + i * 272) + field::ModelJoint_local;
                self.translateMatrix(target, (pose + i * 272) + field::ModelJoint_fromTranslation);
            }
            i = i.wrapping_add(1);
        }
        self.transformJoint(model, pose + 544, 0);
        self.transformJoint(model, pose + 816, 0);
        if self.f32(
            ((((pose + 544) + field::ModelJoint_transform) + field::Matrix_column) + 48)
                + field::Vec4_y,
        ) < self.f32(
            ((((pose + 816) + field::ModelJoint_transform) + field::Matrix_column) + 48)
                + field::Vec4_y,
        ) {
            height = self.f32(
                ((((pose + 816) + field::ModelJoint_transform) + field::Matrix_column) + 48)
                    + field::Vec4_y,
            );
        } else {
            height = self.f32(
                ((((pose + 544) + field::ModelJoint_transform) + field::Matrix_column) + 48)
                    + field::Vec4_y,
            )
        }
        current = self.higherJointY(model);
        {
            let place =
                (((joints + field::ModelJoint_local) + field::Matrix_column) + 48) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + (height - current));
        };
        self.transformSkeleton(model);
        height
    }
}

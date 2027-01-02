use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn relocateJointSet(&self, set: i32) -> i32 {
        let mut i: i32 = 0;
        if !(set != 0) {
            return -1;
        }
        if (self.u32(set + field::JointMatrices_magic) & 0x7fffffff) != 0x444d4e53 {
            return -1;
        }
        if !((self.u32(set + field::JointMatrices_magic) & 0x80000000) != 0) {
            {
                let place = set + field::JointMatrices_magic;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            self.put_i32(
                set + field::JointMatrices_formats,
                (self.i32(set + field::JointMatrices_formats) as u32).wrapping_add(set as u32)
                    as i32,
            );
            self.put_i32(
                set + field::JointMatrices_textures,
                (self.i32(set + field::JointMatrices_textures) as u32).wrapping_add(set as u32)
                    as i32,
            );
            self.put_i32(
                set + field::JointMatrices_boneCounts,
                (self.i32(set + field::JointMatrices_boneCounts) as u32).wrapping_add(set as u32)
                    as i32,
            );
            self.put_i32(
                set + field::JointMatrices_bones,
                (self.i32(set + field::JointMatrices_bones) as u32).wrapping_add(set as u32) as i32,
            );
            self.put_i32(
                set + field::JointMatrices_vertexCounts,
                (self.i32(set + field::JointMatrices_vertexCounts) as u32).wrapping_add(set as u32)
                    as i32,
            );
            self.put_i32(
                set + field::JointMatrices_parts,
                (self.i32(set + field::JointMatrices_parts) as u32).wrapping_add(set as u32) as i32,
            );
            i = 0;
            'cycle1: while i < self.i32(set + field::JointMatrices_partCount) {
                self.put_i32(
                    self.i32(set + field::JointMatrices_parts) + i * 4,
                    set + ((self.i32(self.i32(set + field::JointMatrices_parts) + i * 4) as u32)
                        as i32)
                        * 1,
                );
                i = i.wrapping_add(1);
            }
        }
        1
    }
    pub(crate) fn copyJointOffsets(&self, joint: i32, source: i32) {
        let mut offset: i32 = 0;
        let translation: i32 = joint + field::ModelJoint_fromTranslation;
        self.storeVector(translation, source + field::ModelJoint_fromTranslation);
        offset = joint + field::ModelJoint_toTranslation;
        self.storeVector(offset, source + field::ModelJoint_toTranslation);
    }
    pub(crate) fn resetRootJoint(&self, joint: i32, initialize: i32) {
        let mut world: i32 = 0;
        self.put_i32(joint + field::ModelJoint_parent, -1);
        self.put_u16(joint + field::ModelJoint_state, 0);
        if initialize != 0 {
            self.put_u16(joint + field::ModelJoint_flags, 0);
        }
        self.defaultMatrix(joint + field::ModelJoint_local);
        world = joint + field::ModelJoint_transform;
        self.copyMatrix(world, joint + field::ModelJoint_local);
        self.defaultVector(joint + field::ModelJoint_fromTranslation);
        self.defaultVector(joint + field::ModelJoint_toTranslation);
    }
    pub(crate) fn initSkeleton(&self, mut links: i32, mut offsets: i32, count: u16, joints: i32) {
        let mut source: i32 = 0;
        let mut i: i32 = 0;
        let mut world: i32 = 0;
        let mut joint: i32 = joints;
        if (count as i32) < 2 {
            self.resetRootJoint(joint, 1);
            return;
        }
        i = 0;
        'cycle1: while i < (count as i32) {
            if (self.u16(links + field::JointLink_parent) as i32) == 0xffff {
                self.put_i32(joint + field::ModelJoint_parent, -1);
            } else {
                self.put_i32(
                    joint + field::ModelJoint_parent,
                    joints + (self.u16(links + field::JointLink_parent) as i32) * 272,
                );
            }
            self.put_u16(joint + field::ModelJoint_state, 0);
            self.put_u16(joint + field::ModelJoint_flags, 0);
            self.defaultMatrix(joint + field::ModelJoint_local);
            if i == 1 {
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_x,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_x,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_x,
                            self.f32(
                                ((((joint + (-1) * 272) + field::ModelJoint_local)
                                    + field::Matrix_column)
                                    + 48)
                                    + field::Vec4_x,
                            ) + self.f32(offsets + field::JointOffset_x),
                        ),
                    ),
                );
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_y,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_y,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_y,
                            self.f32(
                                ((((joint + (-1) * 272) + field::ModelJoint_local)
                                    + field::Matrix_column)
                                    + 48)
                                    + field::Vec4_y,
                            ) + self.f32(offsets + field::JointOffset_y),
                        ),
                    ),
                );
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_z,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_z,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_z,
                            self.f32(
                                ((((joint + (-1) * 272) + field::ModelJoint_local)
                                    + field::Matrix_column)
                                    + 48)
                                    + field::Vec4_w,
                            ) + self.f32(offsets + field::JointOffset_z),
                        ),
                    ),
                );
                self.put_f32(
                    ((((joint + (-1) * 272) + field::ModelJoint_local) + field::Matrix_column)
                        + 48)
                        + field::Vec4_z,
                    self.put_f32(
                        ((joint + (-1) * 272) + field::ModelJoint_fromTranslation) + field::Vec4_z,
                        self.put_f32(
                            ((joint + (-1) * 272) + field::ModelJoint_toTranslation)
                                + field::Vec4_z,
                            0.0f32,
                        ),
                    ),
                );
                self.put_f32(
                    ((((joint + (-1) * 272) + field::ModelJoint_local) + field::Matrix_column)
                        + 48)
                        + field::Vec4_y,
                    self.put_f32(
                        ((joint + (-1) * 272) + field::ModelJoint_fromTranslation) + field::Vec4_y,
                        self.put_f32(
                            ((joint + (-1) * 272) + field::ModelJoint_toTranslation)
                                + field::Vec4_y,
                            0.0f32,
                        ),
                    ),
                );
                self.put_f32(
                    ((((joint + (-1) * 272) + field::ModelJoint_local) + field::Matrix_column)
                        + 48)
                        + field::Vec4_x,
                    self.put_f32(
                        ((joint + (-1) * 272) + field::ModelJoint_fromTranslation) + field::Vec4_x,
                        self.put_f32(
                            ((joint + (-1) * 272) + field::ModelJoint_toTranslation)
                                + field::Vec4_x,
                            0.0f32,
                        ),
                    ),
                );
            } else {
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_x,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_x,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_x,
                            self.f32(offsets + field::JointOffset_x),
                        ),
                    ),
                );
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_y,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_y,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_y,
                            self.f32(offsets + field::JointOffset_y),
                        ),
                    ),
                );
                self.put_f32(
                    (((joint + field::ModelJoint_local) + field::Matrix_column) + 48)
                        + field::Vec4_z,
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_z,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_z,
                            self.f32(offsets + field::JointOffset_z),
                        ),
                    ),
                );
            }
            self.put_f32(
                (((joint + field::ModelJoint_local) + field::Matrix_column) + 48) + field::Vec4_w,
                self.put_f32(
                    (joint + field::ModelJoint_fromTranslation) + field::Vec4_w,
                    self.put_f32(
                        (joint + field::ModelJoint_toTranslation) + field::Vec4_w,
                        1.0f32,
                    ),
                ),
            );
            world = joint + field::ModelJoint_transform;
            self.copyMatrix(world, joint + field::ModelJoint_local);
            {
                let prior_value = offsets;
                offsets = prior_value.wrapping_add(12);
            };
            {
                let prior_value = joint;
                joint = prior_value.wrapping_add(272);
            };
            {
                let prior_value = links;
                links = prior_value.wrapping_add(4);
            };
            i = i.wrapping_add(1);
        }
        joint = joints + 7344;
        source = joints + 2720;
        self.put_i32(
            joint + field::ModelJoint_parent,
            self.i32(source + field::ModelJoint_parent),
        );
        self.put_u16(joint + field::ModelJoint_state, 0);
        self.copyJointOffsets(joint, source);
        joint = joints + 7616;
        source = joints + 2992;
        self.put_i32(joint + field::ModelJoint_parent, joints + 7344);
        self.put_u16(joint + field::ModelJoint_state, 0);
        self.copyJointOffsets(joint, source);
    }
    pub(crate) fn resetSkeleton(&self, mut links: i32, mut offsets: i32, count: u16, joints: i32) {
        let mut source: i32 = 0;
        let mut i: i32 = 0;
        let mut joint: i32 = joints;
        if (count as i32) < 2 {
            self.resetRootJoint(joint, 0);
            return;
        }
        i = 0;
        'cycle1: while i < (count as i32) {
            if (self.u16(links + field::JointLink_parent) as i32) == 0xffff {
                self.put_i32(joint + field::ModelJoint_parent, -1);
            } else {
                self.put_i32(
                    joint + field::ModelJoint_parent,
                    joints + (self.u16(links + field::JointLink_parent) as i32) * 272,
                );
            }
            self.put_u16(joint + field::ModelJoint_state, 0);
            match i {
                1 | 4 | 6 => {}
                _ => {
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_x,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_x,
                            self.f32(offsets + field::JointOffset_x),
                        ),
                    );
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_y,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_y,
                            self.f32(offsets + field::JointOffset_y),
                        ),
                    );
                    self.put_f32(
                        (joint + field::ModelJoint_fromTranslation) + field::Vec4_z,
                        self.put_f32(
                            (joint + field::ModelJoint_toTranslation) + field::Vec4_z,
                            self.f32(offsets + field::JointOffset_z),
                        ),
                    );
                }
            }
            self.put_f32(
                (joint + field::ModelJoint_fromTranslation) + field::Vec4_w,
                self.put_f32(
                    (joint + field::ModelJoint_toTranslation) + field::Vec4_w,
                    1.0f32,
                ),
            );
            {
                let prior_value = offsets;
                offsets = prior_value.wrapping_add(12);
            };
            {
                let prior_value = joint;
                joint = prior_value.wrapping_add(272);
            };
            {
                let prior_value = links;
                links = prior_value.wrapping_add(4);
            };
            i = i.wrapping_add(1);
        }
        joint = joints + 7344;
        source = joints + 2720;
        self.put_i32(
            joint + field::ModelJoint_parent,
            self.i32(source + field::ModelJoint_parent),
        );
        self.put_u16(joint + field::ModelJoint_state, 0);
        self.copyJointOffsets(joint, source);
        joint = joints + 7616;
        source = joints + 2992;
        self.put_i32(joint + field::ModelJoint_parent, joints + 7344);
        self.put_u16(joint + field::ModelJoint_state, 0);
        self.copyJointOffsets(joint, source);
    }
}

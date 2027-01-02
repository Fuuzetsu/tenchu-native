use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawPart(&self, resource: i32, set: i32, part: i32) {
        let format: u32 = self.u32(self.i32(set + field::JointMatrices_formats) + part * 4);
        let count: i32 = self.i32(self.i32(set + field::JointMatrices_vertexCounts) + part * 4);
        let texture: i32 = self
            .u32(resource + field::ModelResource_textureBase)
            .wrapping_add(self.i32(self.i32(set + field::JointMatrices_textures) + part * 4) as u32)
            as i32;
        let vertices: i32 = self.i32(self.i32(set + field::JointMatrices_parts) + part * 4);
        if texture >= 1000 {
            self.geBindTexture(texture);
        } else {
            self.geObjectTexture(texture);
        }
        {
            let place = data::mapVertexCount;
            self.put_i32(
                place,
                self.i32(place) + self.geDraw(vertices, count as u16, 4, format),
            );
        };
    }
    pub(crate) fn drawSceneModel(&self, model: i32, mode: i32) {
        let mut i: i32 = 0;
        let mut jointIndex: i32 = 0;
        let mut set: i32 = 0;
        let mut work: i32 = 0;
        let mut commands: i32 = 0;
        let mut joint: i32 = 0;
        let mut bind: i32 = 0;
        let mut part: i32 = 0;
        let mut slot: i32 = 0;
        let mut mask: u32 = 0;
        let mut bone: i32 = 0;
        let mut extra: i32 = 0;
        let (resource, geometry) = self.model_geometry(model);
        set = geometry;
        work = 0x10000;
        commands = 13;
        if self.i32(model + field::ActorModel_data)
            == self.i32(
                (data::modelResources
                    + (self.u16(model + field::ActorModel_resourceIndex) as i32) * 340)
                    + field::ModelResource_data,
            )
        {
            self.geWorldMatrix(data::modelAxes);
            if self.draw_import(model) {
                return;
            }
            self.clearBoneIds();
            self.geMaterialDiffuse(
                ((self.u8((data::mapColors + 6) + 0) as i32)
                    | ((self.u8((data::mapColors + 6) + 2) as i32).wrapping_shl(16)
                        | (self.u8((data::mapColors + 6) + 1) as i32).wrapping_shl(8)))
                    as u32,
            );
            self.geMaterialAmbient(
                (self.u8((data::mapColors + 9) + 0) as u32)
                    | ((((self.u8((data::mapColors + 9) + 2) as i32).wrapping_shl(16) as u32)
                        | 0xff000000)
                        | ((self.u8((data::mapColors + 9) + 1) as i32).wrapping_shl(8) as u32)),
            );
            self.geSpecularPower(0.0f32);
            joint = self.i32(model + field::ActorModel_joints);
            commands = (model + field::ActorModel_boneCommands) + self.i32(data::drawBuffer) * 1508;
            bind = set + field::JointMatrices_joints;
            jointIndex = 0;
            'cycle1: while jointIndex < 27 {
                self.multiplyMatrices(work, joint + field::ModelJoint_transform, bind);
                {
                    let prior_value = bind;
                    bind = prior_value.wrapping_add(64);
                };
                {
                    let prior_value = joint;
                    joint = prior_value.wrapping_add(272);
                };
                self.makeBoneMatrix(commands, work);
                {
                    let prior_value = commands;
                    commands = prior_value.wrapping_add(52);
                };
                jointIndex = jointIndex.wrapping_add(1);
            }
            self.multiplyMatrices(
                work,
                joint + field::ModelJoint_transform,
                (set + field::JointMatrices_joints) + 640,
            );
            {
                let prior_value = joint;
                joint = prior_value.wrapping_add(272);
            };
            self.makeBoneMatrix(commands, work);
            {
                let prior_value = commands;
                commands = prior_value.wrapping_add(52);
            };
            self.multiplyMatrices(
                work,
                joint + field::ModelJoint_transform,
                (set + field::JointMatrices_joints) + 704,
            );
            self.makeBoneMatrix(commands, work);
            part = 0;
            'cycle2: while part < self.i32(set + field::JointMatrices_partCount) {
                bone = self.i32(set + field::JointMatrices_bones) + part * 8;
                slot = 0;
                'cycle3: while slot
                    < self.i32(self.i32(set + field::JointMatrices_boneCounts) + part * 4)
                {
                    self.geBone(
                        slot,
                        self.i8(bone) as i32,
                        ((model + field::ActorModel_boneCommands)
                            + self.i32(data::drawBuffer) * 1508)
                            + (self.i8(bone) as i32) * 52,
                    );
                    bone = bone.wrapping_add(1);
                    slot = slot.wrapping_add(1);
                }
                self.drawPart(resource, set, part);
                part = part.wrapping_add(1);
            }
            {
                mask = 1;
                i = 0;
            };
            'cycle4: while i < 8 {
                if (self.u32(model + field::ActorModel_parts) & mask) != 0 {
                    extra = self.i32((resource + field::ModelResource_variants) + i * 4);
                    if extra != -1 {
                        part = 0;
                        'cycle5: while part < self.i32(extra + field::JointMatrices_partCount) {
                            slot = 0;
                            'cycle6: while slot
                                < self.i32(
                                    self.i32(extra + field::JointMatrices_boneCounts) + part * 4,
                                )
                            {
                                self.geBone(
                                    slot,
                                    self.i8((self.i32(extra + field::JointMatrices_bones)
                                        + part * 8)
                                        + slot) as i32,
                                    ((model + field::ActorModel_boneCommands)
                                        + self.i32(data::drawBuffer) * 1508)
                                        + (self.i8((self.i32(extra + field::JointMatrices_bones)
                                            + part * 8)
                                            + slot)
                                            as i32)
                                            * 52,
                                );
                                slot = slot.wrapping_add(1);
                            }
                            self.drawPart(resource, extra, part);
                            part = part.wrapping_add(1);
                        }
                    }
                }
                {
                    i = i.wrapping_add(1);
                    mask = (mask as u32).wrapping_shl(1);
                };
            }
            {
                let place = model + field::ActorModel_state;
                self.put_u32(place, self.u32(place) & ((!256) as u32));
            };
        }
    }
}

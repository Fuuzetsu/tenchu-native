use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn jointPosition(&self, out: i32, model: i32, mut joint: i32) {
        let mut src: i32 = 0;
        if model != 0 {
            if joint > 29 {
                joint = 0;
            }
            src = (((self.i32(model + field::ActorModel_joints) + joint * 272)
                + field::ModelJoint_transform)
                + field::Matrix_column)
                + 48;
            self.storeVector(out, src);
        }
    }
    pub(crate) fn jointMatrix(&self, out: i32, model: i32, joint: i32, mode: i32) {
        let locals = self.locals(64);
        let mut entry: i32 = 0;
        let local = locals.at(0);
        let mut set: i32 = 0;
        let mut i: i32 = 0;
        self.defaultMatrix(out);
        if (model != 0) && ((self.u16(model + field::ActorModel_jointCount) as i32) >= joint) {
            entry = self.i32(model + field::ActorModel_joints) + joint * 272;
            match mode {
                0 => match joint {
                    0 | 1 | 4 | 5 | 6 | 7 => {
                        self.copyMatrix(out, entry + field::ModelJoint_transform);
                    }
                    _ => {
                        self.multiplyMatrices(
                            out,
                            entry + field::ModelJoint_transform,
                            data::jointAxisCorrection,
                        );
                    }
                },
                1 => {
                    self.copyMatrix(out, entry + field::ModelJoint_transform);
                }
                2 => {
                    set = 0;
                    i = 0;
                    'cycle3: while i < 3 {
                        set = self.i32(
                            ((data::modelResources
                                + (self.u16(model + field::ActorModel_resourceIndex) as i32)
                                    * 340)
                                + field::ModelResource_sets)
                                + i * 4,
                        );
                        if set >= 0 {
                            break 'cycle3;
                        }
                        i = i.wrapping_add(1);
                    }
                    self.copyMatrix(local, (set + field::JointMatrices_joints) + joint * 64);
                    self.multiplyMatrices(out, entry + field::ModelJoint_transform, local);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn parentPosition(&self, out: i32, model: i32, index: i32) {
        let mut entry: i32 = 0;
        let mut parent: i32 = 0;
        self.defaultVector(out);
        if (model != 0) && ((self.u16(model + field::ActorModel_jointCount) as i32) >= index) {
            entry = self.i32(model + field::ActorModel_joints) + index * 272;
            parent = self.i32(entry + field::ModelJoint_parent);
            if parent == -1 {
                self.loadBoundsTransform(model + field::ActorModel_transform);
            } else {
                self.loadBoundsTransform(parent + field::ModelJoint_transform);
            }
            self.transformCornerInPlace(out);
        }
    }
    pub(crate) fn drawModelDetail(&self, model: i32, mode: i32) {
        let locals = self.locals(192);
        let position = locals.at(0);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let axes = locals.at(16);
        let mut color: u32 = 0;
        let mut vertices: i32 = 0;
        let mut joints: i32 = 0;
        let root = locals.at(80);
        let arrow = locals.at(144);
        let mut j: i32 = 0;
        let mut triangle: i32 = 0;
        let mut out: i32 = 0;
        let mut base: i32 = 0;
        count = 0;
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        joints = 29;
        self.setDepthMode(0, 0);
        self.setBlendMode(0);
        vertices = self.colorVertices();
        i = 1;
        'cycle1: while i < (joints - 1) {
            self.jointPosition(position, model, i);
            count = count.wrapping_add(1);
            color = 0xffffffff;
            self.putLineVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(position + field::Vec4_x),
                self.f32(position + field::Vec4_y),
                self.f32(position + field::Vec4_z),
                color,
            );
            self.parentPosition(position, model, i);
            count = count.wrapping_add(1);
            color = 0xffffffff;
            self.putLineVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(position + field::Vec4_x),
                self.f32(position + field::Vec4_y),
                self.f32(position + field::Vec4_z),
                color,
            );
            i = i.wrapping_add(1);
        }
        self.sceGuSetMatrix(2, axes);
        self.drawColorLines(count);
        self.memset(arrow, 0, 48);
        self.put_f32(arrow + 0, 0.0f32);
        self.put_f32(arrow + 4, 0.0f32);
        self.put_f32(arrow + 8, -80.0f32);
        self.put_f32(arrow + 12, 1.0f32);
        self.put_f32(arrow + 16, -20.0f32);
        self.put_f32(arrow + 20, 0.0f32);
        self.put_f32(arrow + 24, 0.0f32);
        self.put_f32(arrow + 28, 1.0f32);
        self.put_f32(arrow + 32, 20.0f32);
        self.put_f32(arrow + 36, 0.0f32);
        self.put_f32(arrow + 40, 0.0f32);
        self.put_f32(arrow + 44, 1.0f32);
        self.setDepthMode(1, 0);
        self.setBlendMode(1);
        i = 0;
        'cycle2: while i <= 0 {
            triangle = self.colorVertices();
            self.jointMatrix(root, model, i, 1);
            out = root;
            base = axes;
            self.multiplyMatrices(out, base, root);
            j = 0;
            'cycle3: while j < 3 {
                self.putLineVertex(
                    {
                        let prior_value = triangle;
                        triangle = prior_value.wrapping_add(16);
                        prior_value
                    },
                    self.f32((arrow + j * 16) + field::Vec4_x),
                    self.f32((arrow + j * 16) + field::Vec4_y),
                    self.f32((arrow + j * 16) + field::Vec4_z),
                    0x8000ff00,
                );
                j = j.wrapping_add(1);
            }
            self.sceGuSetMatrix(2, root);
            self.drawColorTriangles(3);
            i = i.wrapping_add(1);
        }
    }
}

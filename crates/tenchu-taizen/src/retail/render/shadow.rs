use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startShadow(&self) {
        let task: i32 = self.createTask(
            data::updateShadows,
            0x55f0,
            64,
            0,
            17,
            data::shadowName,
            data::cleanupShadow,
            data::cleanupShadow,
            0,
        );
        self.put_i32(task + field::Task_alternate, data::drawShadows);
        self.put_i32(data::shadowTask, task);
    }
    pub(crate) fn cleanupShadow(&self, task: i32) -> i32 {
        if task != 0 {
            self.endTask(task);
        } else if self.i32(data::shadowTask) != 0 {
            self.endTask(self.i32(data::shadowTask));
        }
        self.put_i32(data::shadowTask, 0);
        1
    }
    pub(crate) fn updateShadows(&self, task: i32) {
        self.drawShadows(task);
        self.put_i32(data::collectingShadows, 0);
    }
    pub(crate) fn shadowVertex(
        &self,
        vertex: i32,
        u: u16,
        v: u16,
        color: u32,
        x: f32,
        y: f32,
        z: f32,
    ) {
        self.put_u16(vertex + field::TextureVertex_u, u);
        self.put_u16(vertex + field::TextureVertex_v, v);
        self.put_u32(vertex + field::TextureVertex_color, color);
        self.put_f32(vertex + field::TextureVertex_x, x);
        self.put_f32(vertex + field::TextureVertex_y, y);
        self.put_f32(vertex + field::TextureVertex_z, z);
    }
    pub(crate) fn drawShadows(&self, task: i32) {
        let start = self.display.cursor.get() as usize;
        self.drawShadowCommands(task);
        self.display
            .shadow
            .set((start, self.display.cursor.get() as usize));
    }
    fn drawShadowCommands(&self, task: i32) {
        let locals = self.locals(64);
        let mut i: i32 = 0;
        let mut vertices: i32 = 0;
        let mut left: u16 = 0;
        let mut top: u16 = 0;
        let mut right: u16 = 0;
        let mut bottom: u16 = 0;
        let mut color: u32 = 0;
        let mut lower: f32 = 0.0f32;
        let mut upper: f32 = 0.0f32;
        let side = locals.at(0);
        let forward = locals.at(16);
        let edgeA = locals.at(32);
        let edgeB = locals.at(48);
        let mut dx: f32 = 0.0f32;
        let mut dz: f32 = 0.0f32;
        let mut out: i32 = 0;
        let mut axis: i32 = 0;
        vertices = self.textureVertices();
        left = 0x7000;
        top = 8192;
        right = 0x8000;
        bottom = 0x3000;
        color = 0xffffffff;
        lower = 1.0f32;
        upper = 3.5f32;
        self.bindTexture(5);
        self.setBlendMode(5);
        self.sceGuAlphaFunc(6, 0, 255);
        self.sceGuEnable(0);
        self.sceGuStencilOp(0, 0, 4);
        self.sceGuStencilFunc(1, 1, 255);
        self.sceGuEnable(3);
        self.setDepthMode(1, 0);
        self.sceGuDepthFunc(7);
        self.sceGuEnable(7);
        i = 0;
        'cycle1: while i < self.i32(data::shadowCount) {
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                left,
                top,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    - self.f32(data::shadowSize + i * 4),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_y) - lower,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    - self.f32(data::shadowSize + i * 4),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                right,
                top,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    + self.f32(data::shadowSize + i * 4),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_y) - lower,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    - self.f32(data::shadowSize + i * 4),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                left,
                bottom,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    - self.f32(data::shadowSize + i * 4),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_y) - lower,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    + self.f32(data::shadowSize + i * 4),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                right,
                bottom,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    + self.f32(data::shadowSize + i * 4),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_y) - lower,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    + self.f32(data::shadowSize + i * 4),
            );
            self.drawTextureQuad();
            i = i.wrapping_add(1);
        }
        self.setBlendMode(1);
        self.sceGuDisable(0);
        self.sceGuStencilFunc(5, 1, 255);
        self.sceGuDepthFunc(5);
        i = 0;
        'cycle2: while i < self.i32(data::shadowCount) {
            dx = 0.800000011920929f32
                * (self.f32(data::shadowSize + i * 4) * self.f32(data::shadowYaw + i * 4).cos());
            dz = 0.800000011920929f32
                * (self.f32(data::shadowSize + i * 4) * self.f32(data::shadowYaw + i * 4).sin());
            self.put_f32(side + field::Vec4_x, dx);
            self.put_f32(side + field::Vec4_y, 0.0f32);
            self.put_f32(side + field::Vec4_z, -dz);
            self.put_f32(forward + field::Vec4_x, dz);
            self.put_f32(forward + field::Vec4_y, 0.0f32);
            self.put_f32(forward + field::Vec4_z, dx);
            out = edgeA;
            axis = forward;
            self.subtractXYZ(out, axis, side);
            out = edgeB;
            axis = forward;
            self.addXYZ(out, axis, side);
            color = (self.u8(data::shadowAlpha + i) as u32).wrapping_shl(24);
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                left,
                top,
                color,
                self.f32(edgeA + field::Vec4_x)
                    + self.f32((data::shadowPosition + i * 16) + field::Vec4_x),
                upper + self.f32((data::shadowPosition + i * 16) + field::Vec4_y),
                self.f32(edgeA + field::Vec4_z)
                    + self.f32((data::shadowPosition + i * 16) + field::Vec4_z),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                right,
                top,
                color,
                self.f32(edgeB + field::Vec4_x)
                    + self.f32((data::shadowPosition + i * 16) + field::Vec4_x),
                upper + self.f32((data::shadowPosition + i * 16) + field::Vec4_y),
                self.f32(edgeB + field::Vec4_z)
                    + self.f32((data::shadowPosition + i * 16) + field::Vec4_z),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                left,
                bottom,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    - self.f32(edgeB + field::Vec4_x),
                upper + self.f32((data::shadowPosition + i * 16) + field::Vec4_y),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    - self.f32(edgeB + field::Vec4_z),
            );
            self.shadowVertex(
                {
                    let prior_value = vertices;
                    vertices = prior_value.wrapping_add(20);
                    prior_value
                },
                right,
                bottom,
                color,
                self.f32((data::shadowPosition + i * 16) + field::Vec4_x)
                    - self.f32(edgeA + field::Vec4_x),
                upper + self.f32((data::shadowPosition + i * 16) + field::Vec4_y),
                self.f32((data::shadowPosition + i * 16) + field::Vec4_z)
                    - self.f32(edgeA + field::Vec4_z),
            );
            self.drawTextureQuad();
            i = i.wrapping_add(1);
        }
        self.sceGuStencilFunc(1, 1, 255);
        self.sceGuDisable(3);
        self.sceGuDisable(7);
    }
    pub(crate) fn addPlayerGroundMark(&self, position: i32, size: f32, yaw: f32) {
        let mut y: f32 = 0.0f32;
        let mut ground: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        if !(self.i32(data::collectingShadows) != 0) {
            self.put_i32(data::collectingShadows, 1);
            self.put_i32(data::shadowCount, 0);
        }
        if self.i32(data::shadowCount) <= (16 - 1) {
            y = self.f32(position + field::Vec4_y);
            {
                let place = position + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 10.0f32);
            };
            ground = self.terrainHeight(position, 0, 0xfffffff, 0);
            self.put_f32(position + field::Vec4_y, y);
            distance = ground - y;
            if distance < 0.0f32 {
                distance = -distance;
            }
            distance = if distance < 0.0f32 {
                0.0f32
            } else if distance > 500.0f32 {
                500.0f32
            } else {
                distance
            };
            self.storeVector(
                data::shadowPosition + self.i32(data::shadowCount) * 16,
                position,
            );
            self.put_f32(
                (data::shadowPosition + self.i32(data::shadowCount) * 16) + field::Vec4_y,
                -ground,
            );
            {
                let place =
                    (data::shadowPosition + self.i32(data::shadowCount) * 16) + field::Vec4_z;
                self.put_f32(place, self.f32(place) * -1.0f32);
            };
            self.put_f32(
                data::shadowSize + self.i32(data::shadowCount) * 4,
                size - (size * (distance / 500.0f32)),
            );
            self.put_f32(data::shadowYaw + self.i32(data::shadowCount) * 4, -yaw);
            self.put_u8(
                data::shadowAlpha + self.i32(data::shadowCount) * 1,
                ((128.0f32 - (128.0f32 * (distance / 500.0f32))) as u32) as u8,
            );
            self.put_i32(
                data::shadowCount,
                self.i32(data::shadowCount).wrapping_add(1),
            );
        }
    }
}

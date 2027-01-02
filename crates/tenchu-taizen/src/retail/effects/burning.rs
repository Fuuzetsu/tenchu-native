use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetBurning(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 10 {
            self.put_i32(data::burningTasks + i * 4, 0);
            self.put_i16(data::burningActive + i * 2, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn checkBurning(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 10 {
            if (self.i16(data::burningActive + i * 2) != 0)
                && ((self.i16(self.i32(data::burningTasks + i * 4) + field::Burning_remaining)
                    as i32)
                    < 2)
            {
                self.put_i16(data::burningActive + i * 2, 0);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn igniteModel(&self, model: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 10 {
            if (self.i16(data::burningActive + i * 2) != 0)
                && (model == self.i32(self.i32(data::burningTasks + i * 4) + field::Burning_model))
            {
                self.put_i16(
                    self.i32(data::burningTasks + i * 4) + field::Burning_remaining,
                    60,
                );
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 10 {
            if !(self.i16(data::burningActive + i * 2) != 0) {
                self.put_i32(data::burningTasks + i * 4, self.startBurning(model));
                self.put_i16(data::burningActive + i * 2, 1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn startBurning(&self, model: i32) -> i32 {
        let burn: i32 = self.createTask(
            data::updateBurning,
            0x59d8,
            1664,
            0,
            17,
            0x3336f8,
            data::cleanupEffectTask,
            data::cleanupEffectTask,
            0,
        );
        if burn != 0 {
            self.put_i32(
                (burn + field::Burning_task) + field::Task_alternate,
                data::drawBurning,
            );
            self.put_i32(burn + field::Burning_model, model);
            self.put_i16(burn + field::Burning_count, 11);
            self.put_i16(burn + field::Burning_remaining, 60);
            self.put_i16(burn + field::Burning_step, 0);
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_x,
                64.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_y,
                64.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_z,
                64.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_w,
                255.0f32,
            );
        }
        burn
    }
    pub(crate) fn randomVector(&self, dst: i32) {
        self.write4(dst, self.random_vector());
    }
    pub(crate) fn initFlame(&self, burn: i32, flame: i32, joint: i32, respawn: i32) {
        let locals = self.locals(32);
        let offset = locals.at(0);
        let variation = locals.at(16);
        let mut result: i32 = 0;
        let mut source: i32 = 0;
        let mut result2: i32 = 0;
        let mut source2: i32 = 0;
        self.randomVector(offset);
        self.randomVector(variation);
        if !(respawn != 0) && !(flame != 0) {
            'cycle1: loop {
                result = (burn + field::Burning_previous) + joint * 16;
                source = (burn + field::Burning_joint) + joint * 16;
                self.storeVector(result, source);
                if !(0 != 0) {
                    break 'cycle1;
                }
            }
        }
        'cycle2: loop {
            result2 = ((burn + field::Burning_position) + joint * 48) + flame * 16;
            source2 = (burn + field::Burning_joint) + joint * 16;
            self.storeVector(result2, source2);
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        {
            let place =
                (((burn + field::Burning_position) + joint * 48) + flame * 16) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (20.0f32 * (self.f32(offset + field::Vec4_x) - 0.5f32)),
            );
        };
        {
            let place =
                (((burn + field::Burning_position) + joint * 48) + flame * 16) + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place) + (20.0f32 * (self.f32(offset + field::Vec4_y) - 0.5f32)),
            );
        };
        self.put_f32(
            (((burn + field::Burning_velocity) + joint * 48) + flame * 16) + field::Vec4_x,
            1.5f32 * (self.f32(offset + field::Vec4_z) - 0.5f32),
        );
        self.put_f32(
            (((burn + field::Burning_velocity) + joint * 48) + flame * 16) + field::Vec4_y,
            -self.f32(offset + field::Vec4_w) - 3.0f32,
        );
        self.put_f32(
            (((burn + field::Burning_velocity) + joint * 48) + flame * 16) + field::Vec4_z,
            1.5f32 * (self.f32(variation + field::Vec4_x) - 0.5f32),
        );
        self.put_f32(
            (((burn + field::Burning_velocity) + joint * 48) + flame * 16) + field::Vec4_w,
            0.0f32,
        );
        self.put_f32(
            ((burn + field::Burning_size) + joint * 12) + flame * 4,
            18.0f32 + (10.0f32 * self.f32(variation + field::Vec4_y)),
        );
        if !(respawn != 0) {
            self.put_u8(
                ((burn + field::Burning_alpha) + joint * 3) + flame,
                (236.0f32 * self.f32(variation + field::Vec4_z)) as u8,
            );
        } else {
            self.put_u8(
                ((burn + field::Burning_alpha) + joint * 3) + flame,
                (100.0f32 + (16.0f32 * self.f32(variation + field::Vec4_w))) as u8,
            );
        }
    }
    pub(crate) fn moveFlame(&self, burn: i32, flame: i32, joint: i32) {
        let locals = self.locals(16);
        let delta = locals.at(0);
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result2: i32 = 0;
        let mut source: i32 = 0;
        let mut result3: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut result4: i32 = 0;
        let mut source2: i32 = 0;
        {
            let place =
                (((burn + field::Burning_velocity) + joint * 48) + flame * 16) + field::Vec4_y;
            self.put_f32(place, self.f32(place) + 0.05000000074505806f32);
        };
        'cycle1: loop {
            result = ((burn + field::Burning_position) + joint * 48) + flame * 16;
            first = ((burn + field::Burning_position) + joint * 48) + flame * 16;
            second = ((burn + field::Burning_velocity) + joint * 48) + flame * 16;
            self.addVector(result, first, second);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        if ((self.u8(((burn + field::Burning_alpha) + joint * 3) + flame) as i32) > 48)
            && ((self.u8(((burn + field::Burning_alpha) + joint * 3) + flame) as i32) < 239)
        {
            self.subtractVector(
                delta,
                (burn + field::Burning_joint) + joint * 16,
                (burn + field::Burning_previous) + joint * 16,
            );
            'cycle2: loop {
                result2 = delta;
                source = delta;
                self.scaleXYZ(result2, 0.25f32, source);
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                result3 = ((burn + field::Burning_position) + joint * 48) + flame * 16;
                first2 = ((burn + field::Burning_position) + joint * 48) + flame * 16;
                second2 = delta;
                self.addVector(result3, first2, second2);
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            'cycle4: loop {
                result4 = (burn + field::Burning_previous) + joint * 16;
                source2 = (burn + field::Burning_joint) + joint * 16;
                self.storeVector(result4, source2);
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
        }
        if (self.u8(((burn + field::Burning_alpha) + joint * 3) + flame) as i32) >= 16 {
            {
                let place = ((burn + field::Burning_alpha) + joint * 3) + flame;
                self.put_u8(place, ((self.u8(place) as i32) - 16) as u8);
            };
        } else {
            self.put_u8(((burn + field::Burning_alpha) + joint * 3) + flame, 0);
        }
    }
    pub(crate) fn updateBurning(&self, task: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut value: f32 = 0.0f32;
        let burn: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || !(self.i16(burn + field::Burning_remaining) != 0)
        {
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_x,
                255.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_y,
                255.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_z,
                255.0f32,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_w,
                255.0f32,
            );
            self.endTask(task);
            return;
        }
        if ((self.i16(burn + field::Burning_remaining) as i32) % 5) == 0 {
            i = 0;
            'cycle1: while i < (self.i16(burn + field::Burning_count) as i32) {
                self.jointPosition(
                    (burn + field::Burning_joint) + i * 16,
                    self.i32(burn + field::Burning_model),
                    self.i16(data::burningJoints + i * 2) as i32,
                );
                {
                    let place = ((burn + field::Burning_joint) + i * 16) + field::Vec4_y;
                    self.put_f32(place, self.f32(place) - 5.0f32);
                };
                i = i.wrapping_add(1);
            }
        }
        match self.i16(burn + field::Burning_step) as i32 {
            0 => {
                i = 0;
                'cycle3: while i < (self.i16(burn + field::Burning_count) as i32) {
                    j = 0;
                    'cycle4: while j < 3 {
                        self.initFlame(burn, j, i, 0);
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                self.put_i16(
                    burn + field::Burning_step,
                    self.i16(burn + field::Burning_step).wrapping_add(1),
                );
            }
            1 => {
                i = 0;
                'cycle5: while i < (self.i16(burn + field::Burning_count) as i32) {
                    j = 0;
                    'cycle6: while j < 3 {
                        if ((self.i16(burn + field::Burning_remaining) as i32) > 12)
                            && ((self.u8(((burn + field::Burning_alpha) + i * 3) + j) as i32) < 16)
                        {
                            self.initFlame(burn, j, i, 1);
                        } else {
                            self.moveFlame(burn, j, i);
                        }
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                self.drawBurning(task);
            }
            _ => {}
        }
        if self.i16(burn + field::Burning_remaining) != 0 {
            self.put_i16(
                burn + field::Burning_remaining,
                self.i16(burn + field::Burning_remaining).wrapping_sub(1),
            );
        }
        if (self.i16(burn + field::Burning_remaining) as i32) < 12 {
            value = 64.0f32
                + (16.0f32 * ((12 - (self.i16(burn + field::Burning_remaining) as i32)) as f32));
            value = if value > 255.0f32 { value } else { 255.0f32 };
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_x,
                value,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_y,
                value,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_z,
                value,
            );
            self.put_f32(
                (self.i32(burn + field::Burning_model) + field::ActorModel_color) + field::Vec4_w,
                255.0f32,
            );
        }
    }
    pub(crate) fn drawBurning(&self, task: i32) {
        let burn: i32 = task;
        if self.u32(self.i32(burn + field::Burning_model) + field::ActorModel_lastDrawFrame)
            != self.u32(data::frameCounter)
        {
            return;
        }
        if !(self.i16(burn + field::Burning_step) != 0) {
            return;
        }
        self.setDepthMode(1, 0);
        self.setBlendMode(2);
        self.bindTexture(5);
        self.drawFlames(burn);
    }
    pub(crate) fn flameVertex(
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
    pub(crate) fn drawFlames(&self, burn: i32) {
        let locals = self.locals(64);
        let x = locals.at(0);
        let y = locals.at(16);
        let left = locals.at(32);
        let right = locals.at(48);
        let mut j: i32 = 0;
        let mut p: i32 = 0;
        let mut color: u32 = 0;
        let mut vertex: i32 = 0;
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result2: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let rightAxis: i32 = (data::billboard + field::Matrix_column) + 0;
        let upAxis: i32 = (data::billboard + field::Matrix_column) + 16;
        let u: u16 = 4096;
        let v: u16 = 0x3000;
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(burn + field::Burning_count) as i32) {
            j = 0;
            'cycle2: while j < 3 {
                if !(self.u8(((burn + field::Burning_alpha) + i * 3) + j) != 0) {
                    j = j.wrapping_add(1);
                    continue 'cycle2;
                }
                p = ((burn + field::Burning_position) + i * 48) + j * 16;
                self.scaleXYZ(
                    x,
                    self.f32(((burn + field::Burning_size) + i * 12) + j * 4),
                    rightAxis,
                );
                self.scaleXYZ(
                    y,
                    self.f32(((burn + field::Burning_size) + i * 12) + j * 4),
                    upAxis,
                );
                'cycle3: loop {
                    result = left;
                    first = y;
                    second = x;
                    self.subtractXYZ(result, first, second);
                    if !(0 != 0) {
                        break 'cycle3;
                    }
                }
                'cycle4: loop {
                    result2 = right;
                    first2 = y;
                    second2 = x;
                    self.addXYZ(result2, first2, second2);
                    if !(0 != 0) {
                        break 'cycle4;
                    }
                }
                color = (self.u8(((burn + field::Burning_alpha) + i * 3) + j) as u32)
                    .wrapping_shl(24)
                    | 0x808080;
                vertex = self.textureVertices();
                self.flameVertex(
                    {
                        let prior_value = vertex;
                        vertex = prior_value.wrapping_add(20);
                        prior_value
                    },
                    u,
                    v,
                    color,
                    self.f32(p + field::Vec4_x) + self.f32(left + field::Vec4_x),
                    -self.f32(p + field::Vec4_y) + self.f32(left + field::Vec4_y),
                    -self.f32(p + field::Vec4_z) + self.f32(left + field::Vec4_z),
                );
                self.flameVertex(
                    {
                        let prior_value = vertex;
                        vertex = prior_value.wrapping_add(20);
                        prior_value
                    },
                    8192,
                    v,
                    color,
                    self.f32(p + field::Vec4_x) + self.f32(right + field::Vec4_x),
                    -self.f32(p + field::Vec4_y) + self.f32(right + field::Vec4_y),
                    -self.f32(p + field::Vec4_z) + self.f32(right + field::Vec4_z),
                );
                self.flameVertex(
                    {
                        let prior_value = vertex;
                        vertex = prior_value.wrapping_add(20);
                        prior_value
                    },
                    u,
                    0x4000,
                    color,
                    self.f32(p + field::Vec4_x) - self.f32(right + field::Vec4_x),
                    -self.f32(p + field::Vec4_y) - self.f32(right + field::Vec4_y),
                    -self.f32(p + field::Vec4_z) - self.f32(right + field::Vec4_z),
                );
                self.flameVertex(
                    {
                        let prior_value = vertex;
                        vertex = prior_value.wrapping_add(20);
                        prior_value
                    },
                    8192,
                    0x4000,
                    color,
                    self.f32(p + field::Vec4_x) - self.f32(left + field::Vec4_x),
                    -self.f32(p + field::Vec4_y) - self.f32(left + field::Vec4_y),
                    -self.f32(p + field::Vec4_z) - self.f32(left + field::Vec4_z),
                );
                self.drawTextureQuad();
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn colorVertex(&self, vertex: i32, color: u32, x: f32, y: f32, z: f32) {
        self.put_u32(vertex + field::ColorVertex_color, color);
        self.put_f32(vertex + field::ColorVertex_x, x);
        self.put_f32(vertex + field::ColorVertex_y, y);
        self.put_f32(vertex + field::ColorVertex_z, z);
    }
    pub(crate) fn textureVertex(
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
    pub(crate) fn drawEffect(&self, effect: i32) {
        let kind = match self.u16(effect + field::Effect_type) {
            45 | 56 => 0,
            46..=51 => 1,
            52..=55 => 2,
            _ => return self.drawEffectCommands(effect),
        };
        let start = self.display.cursor.get();
        self.drawEffectCommands(effect);
        let end = self.display.cursor.get();
        if end > start {
            self.display
                .blood
                .borrow_mut()
                .push((start as usize, end as usize, kind));
        }
    }
    fn drawEffectCommands(&self, effect: i32) {
        let locals = self.locals(2240);
        let mut count: i32 = 0;
        let mut front: i32 = 0;
        let mut color: u32 = 0;
        let mut right: i32 = 0;
        let mut up: i32 = 0;
        let mut settings: i32 = 0;
        let mut p: i32 = 0;
        let mut i: i32 = 0;
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut vertex: i32 = 0;
        let tip = locals.at(0);
        let mut vertex2: i32 = 0;
        let mut length: f32 = 0.0f32;
        let mut result2: i32 = 0;
        let mut source: i32 = 0;
        let mut result3: i32 = 0;
        let mut source2: i32 = 0;
        let mut result4: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let corner = locals.at(16);
        let x = locals.at(32);
        let y = locals.at(48);
        let mut vertex3: i32 = 0;
        let mut c: f32 = 0.0f32;
        let mut s: f32 = 0.0f32;
        let mut result5: i32 = 0;
        let mut first3: i32 = 0;
        let mut second3: i32 = 0;
        let mut result6: i32 = 0;
        let mut source3: i32 = 0;
        let x2 = locals.at(64);
        let y2 = locals.at(80);
        let a = locals.at(96);
        let b = locals.at(112);
        let mut c2: f32 = 0.0f32;
        let mut s2: f32 = 0.0f32;
        let mut width: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut result7: i32 = 0;
        let mut source4: i32 = 0;
        let mut result8: i32 = 0;
        let mut source5: i32 = 0;
        let mut result9: i32 = 0;
        let mut first4: i32 = 0;
        let mut second4: i32 = 0;
        let mut result10: i32 = 0;
        let mut first5: i32 = 0;
        let mut second5: i32 = 0;
        let mut vertex4: i32 = 0;
        let a2 = locals.at(128);
        let b2 = locals.at(144);
        let axes = locals.at(160);
        let mut width2: f32 = 0.0f32;
        let mut height2: f32 = 0.0f32;
        let mut result11: i32 = 0;
        let mut source6: i32 = 0;
        let mut result12: i32 = 0;
        let mut source7: i32 = 0;
        let mut result13: i32 = 0;
        let mut first6: i32 = 0;
        let mut second6: i32 = 0;
        let mut result14: i32 = 0;
        let mut first7: i32 = 0;
        let mut second7: i32 = 0;
        let mut vertex5: i32 = 0;
        let x3 = locals.at(224);
        let z = locals.at(240);
        let a3 = locals.at(256);
        let b3 = locals.at(272);
        let mut c3: f32 = 0.0f32;
        let mut s3: f32 = 0.0f32;
        let mut vertex6: i32 = 0;
        let mut result15: i32 = 0;
        let mut first8: i32 = 0;
        let mut second8: i32 = 0;
        let mut result16: i32 = 0;
        let mut first9: i32 = 0;
        let mut second9: i32 = 0;
        let x4 = locals.at(288);
        let y3 = locals.at(304);
        let a4 = locals.at(320);
        let b4 = locals.at(336);
        let axis = locals.at(352);
        let mut c4: f32 = 0.0f32;
        let mut s4: f32 = 0.0f32;
        let mut result17: i32 = 0;
        let mut first10: i32 = 0;
        let mut second10: i32 = 0;
        let mut result18: i32 = 0;
        let mut source8: i32 = 0;
        let mut result19: i32 = 0;
        let mut first11: i32 = 0;
        let mut second11: i32 = 0;
        let mut result20: i32 = 0;
        let mut source9: i32 = 0;
        let mut result21: i32 = 0;
        let mut first12: i32 = 0;
        let mut second12: i32 = 0;
        let mut result22: i32 = 0;
        let mut first13: i32 = 0;
        let mut second13: i32 = 0;
        let mut vertex7: i32 = 0;
        let x5 = locals.at(368);
        let y4 = locals.at(384);
        let a5 = locals.at(400);
        let b5 = locals.at(416);
        let mut vertex8: i32 = 0;
        let mut result23: i32 = 0;
        let mut source10: i32 = 0;
        let mut result24: i32 = 0;
        let mut first14: i32 = 0;
        let mut second14: i32 = 0;
        let mut result25: i32 = 0;
        let mut source11: i32 = 0;
        let mut width3: f32 = 0.0f32;
        let mut height3: f32 = 0.0f32;
        let mut result26: i32 = 0;
        let mut source12: i32 = 0;
        let mut result27: i32 = 0;
        let mut source13: i32 = 0;
        let mut result28: i32 = 0;
        let mut first15: i32 = 0;
        let mut second15: i32 = 0;
        let mut result29: i32 = 0;
        let mut first16: i32 = 0;
        let mut second16: i32 = 0;
        let x6 = locals.at(432);
        let y5 = locals.at(448);
        let a6 = locals.at(464);
        let b6 = locals.at(480);
        let min = locals.at(496);
        let max = locals.at(512);
        let transform = locals.at(528);
        let mut destination: i32 = 0;
        let mut projection: i32 = 0;
        let mut vertex9: i32 = 0;
        let mut result30: i32 = 0;
        let mut first17: i32 = 0;
        let mut second17: i32 = 0;
        let mut result31: i32 = 0;
        let mut first18: i32 = 0;
        let mut second18: i32 = 0;
        let mut result32: i32 = 0;
        let mut first19: i32 = 0;
        let mut second19: i32 = 0;
        let mut result33: i32 = 0;
        let mut first20: i32 = 0;
        let mut second20: i32 = 0;
        let x7 = locals.at(592);
        let y6 = locals.at(608);
        let center = locals.at(624);
        let a7 = locals.at(640);
        let b7 = locals.at(656);
        let towardEye = locals.at(672);
        let mut result34: i32 = 0;
        let mut first21: i32 = 0;
        let mut second21: i32 = 0;
        let mut result35: i32 = 0;
        let mut source14: i32 = 0;
        let mut result36: i32 = 0;
        let mut source15: i32 = 0;
        let mut vertex10: i32 = 0;
        let mut result37: i32 = 0;
        let mut first22: i32 = 0;
        let mut second22: i32 = 0;
        let mut result38: i32 = 0;
        let mut first23: i32 = 0;
        let mut second23: i32 = 0;
        let mut result39: i32 = 0;
        let mut first24: i32 = 0;
        let mut second24: i32 = 0;
        let points = locals.at(688);
        let leftEdge = locals.at(816);
        let rightEdge = locals.at(944);
        let smoothLeft = locals.at(1072);
        let smoothRight = locals.at(1424);
        let mut vertex11: i32 = 0;
        let mut width4: u16 = 0;
        let mut u: u16 = 0;
        let mut step: u16 = 0;
        let mut v0: u16 = 0;
        let mut v1: u16 = 0;
        let mut result40: i32 = 0;
        let mut source16: i32 = 0;
        let x8 = locals.at(1776);
        let y7 = locals.at(1792);
        let a8 = locals.at(1808);
        let b8 = locals.at(1824);
        let axis2 = locals.at(1840);
        let mut vertex12: i32 = 0;
        let mut result41: i32 = 0;
        let mut source17: i32 = 0;
        let mut result42: i32 = 0;
        let mut first25: i32 = 0;
        let mut second25: i32 = 0;
        let mut result43: i32 = 0;
        let mut source18: i32 = 0;
        let mut width5: f32 = 0.0f32;
        let mut height4: f32 = 0.0f32;
        let mut result44: i32 = 0;
        let mut source19: i32 = 0;
        let mut result45: i32 = 0;
        let mut source20: i32 = 0;
        let mut result46: i32 = 0;
        let mut first26: i32 = 0;
        let mut second26: i32 = 0;
        let mut result47: i32 = 0;
        let mut first27: i32 = 0;
        let mut second27: i32 = 0;
        let points2 = locals.at(1856);
        let leftEdge2 = locals.at(1984);
        let rightEdge2 = locals.at(2112);
        let mut vertex13: i32 = 0;
        let mut width6: u16 = 0;
        let mut u2: u16 = 0;
        let mut step2: u16 = 0;
        let mut v02: u16 = 0;
        let mut v12: u16 = 0;
        let mut result48: i32 = 0;
        let mut source21: i32 = 0;
        let mut result49: i32 = 0;
        let mut first28: i32 = 0;
        let mut second28: i32 = 0;
        settings = data::effectTypes + (self.u16(effect + field::Effect_type) as i32) * 184;
        p = effect + field::Effect_particles;
        count = 0;
        right = (data::billboard + field::Matrix_column) + 0;
        up = (data::billboard + field::Matrix_column) + 16;
        front = (data::billboard + field::Matrix_column) + 32;
        if (((self.u16(data::sceneFlags) as i32) & 1) != 0)
            && ((self.u16(effect + field::Effect_type) as i32) >= 20)
        {
            return;
        }
        match self.u16(effect + field::Effect_type) as i32 {
            236 => {
                if !(((self.i16(
                    (self.i32(effect + field::Effect_owner) + field::Actor_weapon)
                        + field::WeaponState_flags,
                ) as i32)
                    & 1)
                    != 0)
                {
                    return;
                }
                if !((self.u32(
                    (self.i32(effect + field::Effect_owner) + field::Actor_model)
                        + field::ActorModel_state,
                ) & 256)
                    != 0)
                {
                    return;
                }
                if (self.u16(
                    self.i32(self.i32(effect + field::Effect_owner) + field::Actor_equipment)
                        + field::ActorEquipment_id,
                ) as i32)
                    != 17
                {
                    return;
                }
            }
            235 => {
                if !((self.u32(
                    (self.i32(effect + field::Effect_owner) + field::Actor_model)
                        + field::ActorModel_state,
                ) & 256)
                    != 0)
                {
                    return;
                }
            }
            _ => {}
        }
        self.setDepthMode(1, 0);
        self.setBlendMode(self.u8(settings + field::EffectType_blend) as i32);
        self.bindTexture((self.u8(settings + field::EffectType_texture) as i32) + 5);
        match self.u8(settings + field::EffectType_transform) as i32 {
            0 => {
                self.sceGuSetMatrix(1, data::screenEffectView);
                self.setDepthMode(0, 0);
                right = (data::screenEffectView + field::Matrix_column) + 0;
                up = (data::screenEffectView + field::Matrix_column) + 16;
                front = (data::screenEffectView + field::Matrix_column) + 32;
            }
            8 => {
                if (self.i32(effect + field::Effect_owner) != 0)
                    && ((self.i8(effect + field::Effect_attachment) as i32) == 1)
                {
                    self.jointPosition(
                        effect + field::Effect_position,
                        self.i32(effect + field::Effect_owner) + field::Actor_model,
                        self.i8(effect + field::Effect_joint) as i32,
                    );
                    self.put_f32(
                        (effect + field::Effect_position) + field::Vec4_y,
                        -self.f32((effect + field::Effect_position) + field::Vec4_y),
                    );
                    self.put_f32(
                        (effect + field::Effect_position) + field::Vec4_z,
                        -self.f32((effect + field::Effect_position) + field::Vec4_z),
                    );
                    i = 0;
                    'cycle3: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        'cycle4: loop {
                            result = ((effect + field::Effect_particles) + i * 128)
                                + field::Particle_position;
                            first = ((effect + field::Effect_particles) + i * 128)
                                + field::Particle_position;
                            second = effect + field::Effect_position;
                            self.addXYZ(result, first, second);
                            if !(0 != 0) {
                                break 'cycle4;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
            _ => {}
        }
        let mut choice5 = self.u8(settings + field::EffectType_drawMode) as i32;
        'cases5: loop {
            match choice5 {
                0 => {
                    self.setDepthMode(0, 0);
                    self.drawAxes(
                        effect + field::Effect_position,
                        effect + field::Effect_rotation,
                        100.0f32,
                    );
                    i = 0;
                    'cycle6: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        self.drawAxes(
                            p + field::Particle_position,
                            p + field::Particle_rotation,
                            10.0f32,
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                }
                1 => {
                    vertex = self.colorVertices();
                    i = 0;
                    'cycle7: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle7;
                        }
                        count = count.wrapping_add(1);
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        self.colorVertex(
                            {
                                let prior_value = vertex;
                                vertex = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z),
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    self.drawColorPoints(count);
                    break 'cases5;
                    choice5 = 2;
                    continue 'cases5;
                }
                2 => {
                    vertex2 = self.colorVertices();
                    i = 0;
                    'cycle8: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle8;
                        }
                        count = count.wrapping_add(1);
                        'cycle9: loop {
                            result2 = tip;
                            source = p + field::Particle_velocity;
                            self.normalizeXYZ(result2, source);
                            if !(0 != 0) {
                                break 'cycle9;
                            }
                        }
                        length = self.f32((p + field::Particle_size) + field::Vec4_x);
                        'cycle10: loop {
                            result3 = tip;
                            source2 = tip;
                            self.scaleXYZ(result3, length, source2);
                            if !(0 != 0) {
                                break 'cycle10;
                            }
                        }
                        'cycle11: loop {
                            result4 = tip;
                            first2 = p + field::Particle_position;
                            second2 = tip;
                            self.addXYZ(result4, first2, second2);
                            if !(0 != 0) {
                                break 'cycle11;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        self.colorVertex(
                            {
                                let prior_value = vertex2;
                                vertex2 = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z),
                        );
                        self.colorVertex(
                            {
                                let prior_value = vertex2;
                                vertex2 = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32(tip + 0),
                            self.f32(tip + 4),
                            self.f32(tip + 8),
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    self.drawColorLines(count * 2);
                    break 'cases5;
                    choice5 = 3;
                    continue 'cases5;
                }
                3 => {
                    vertex3 = self.colorVertices();
                    i = 0;
                    'cycle12: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle12;
                        }
                        count = count.wrapping_add(1);
                        c = self.f32((p + field::Particle_size) + field::Vec4_x)
                            * self
                                .angleCos(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        s = self.f32((p + field::Particle_size) + field::Vec4_y)
                            * self
                                .angleSin(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        'cycle13: loop {
                            self.put_f32(
                                x + field::Vec4_x,
                                (c * self.f32(right + field::Vec4_x))
                                    + (s * self.f32(up + field::Vec4_x)),
                            );
                            self.put_f32(
                                x + field::Vec4_y,
                                (c * self.f32(right + field::Vec4_y))
                                    + (s * self.f32(up + field::Vec4_y)),
                            );
                            self.put_f32(
                                x + field::Vec4_z,
                                (c * self.f32(right + field::Vec4_z))
                                    + (s * self.f32(up + field::Vec4_z)),
                            );
                            self.put_f32(
                                y + field::Vec4_x,
                                (-s * self.f32(right + field::Vec4_x))
                                    + (c * self.f32(up + field::Vec4_x)),
                            );
                            self.put_f32(
                                y + field::Vec4_y,
                                (-s * self.f32(right + field::Vec4_y))
                                    + (c * self.f32(up + field::Vec4_y)),
                            );
                            self.put_f32(
                                y + field::Vec4_z,
                                (-s * self.f32(right + field::Vec4_z))
                                    + (c * self.f32(up + field::Vec4_z)),
                            );
                            if !(0 != 0) {
                                break 'cycle13;
                            }
                        }
                        'cycle14: loop {
                            result5 = corner;
                            first3 = x;
                            second3 = y;
                            self.addXYZ(result5, first3, second3);
                            if !(0 != 0) {
                                break 'cycle14;
                            }
                        }
                        'cycle15: loop {
                            result6 = corner;
                            source3 = corner;
                            self.scaleXYZ(result6, 0.7071099877357483f32, source3);
                            if !(0 != 0) {
                                break 'cycle15;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        self.colorVertex(
                            {
                                let prior_value = vertex3;
                                vertex3 = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(corner + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                - self.f32(corner + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(corner + field::Vec4_z),
                        );
                        self.colorVertex(
                            {
                                let prior_value = vertex3;
                                vertex3 = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(x + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(x + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(x + field::Vec4_z),
                        );
                        self.colorVertex(
                            {
                                let prior_value = vertex3;
                                vertex3 = prior_value.wrapping_add(16);
                                prior_value
                            },
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(y + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(y + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(y + field::Vec4_z),
                        );
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    self.drawColorTriangles(count * 3);
                    break 'cases5;
                    choice5 = 4;
                    continue 'cases5;
                }
                4 => {
                    i = 0;
                    'cycle16: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle16;
                        }
                        c2 =
                            self.angleCos(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        s2 =
                            self.angleSin(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        'cycle17: loop {
                            self.put_f32(
                                x2 + field::Vec4_x,
                                (c2 * self.f32(right + field::Vec4_x))
                                    + (s2 * self.f32(up + field::Vec4_x)),
                            );
                            self.put_f32(
                                x2 + field::Vec4_y,
                                (c2 * self.f32(right + field::Vec4_y))
                                    + (s2 * self.f32(up + field::Vec4_y)),
                            );
                            self.put_f32(
                                x2 + field::Vec4_z,
                                (c2 * self.f32(right + field::Vec4_z))
                                    + (s2 * self.f32(up + field::Vec4_z)),
                            );
                            self.put_f32(
                                y2 + field::Vec4_x,
                                (-s2 * self.f32(right + field::Vec4_x))
                                    + (c2 * self.f32(up + field::Vec4_x)),
                            );
                            self.put_f32(
                                y2 + field::Vec4_y,
                                (-s2 * self.f32(right + field::Vec4_y))
                                    + (c2 * self.f32(up + field::Vec4_y)),
                            );
                            self.put_f32(
                                y2 + field::Vec4_z,
                                (-s2 * self.f32(right + field::Vec4_z))
                                    + (c2 * self.f32(up + field::Vec4_z)),
                            );
                            if !(0 != 0) {
                                break 'cycle17;
                            }
                        }
                        'cycle18: loop {
                            width = self.f32((p + field::Particle_size) + field::Vec4_x);
                            'cycle19: loop {
                                result7 = x2;
                                source4 = x2;
                                self.scaleXYZ(result7, width, source4);
                                if !(0 != 0) {
                                    break 'cycle19;
                                }
                            }
                            height = self.f32((p + field::Particle_size) + field::Vec4_y);
                            'cycle20: loop {
                                result8 = y2;
                                source5 = y2;
                                self.scaleXYZ(result8, height, source5);
                                if !(0 != 0) {
                                    break 'cycle20;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle18;
                            }
                        }
                        'cycle21: loop {
                            'cycle22: loop {
                                result9 = a;
                                first4 = y2;
                                second4 = x2;
                                self.subtractXYZ(result9, first4, second4);
                                if !(0 != 0) {
                                    break 'cycle22;
                                }
                            }
                            'cycle23: loop {
                                result10 = b;
                                first5 = y2;
                                second5 = x2;
                                self.addXYZ(result10, first5, second5);
                                if !(0 != 0) {
                                    break 'cycle23;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle21;
                            }
                        }
                        'cycle24: loop {
                            color = (((self.u8(p + field::Particle_alpha) as u32)
                                .wrapping_shl(24)
                                | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                    as u32))
                                | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8)
                                    as u32))
                                | (self.u8(p + field::Particle_red) as u32);
                            vertex4 = self.textureVertices();
                            self.textureVertex(
                                {
                                    let prior_value = vertex4;
                                    vertex4 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(a + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(a + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(a + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex4;
                                    vertex4 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(b + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(b + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(b + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex4;
                                    vertex4 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(b + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(b + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(b + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex4;
                                    vertex4 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(a + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(a + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(a + field::Vec4_z),
                            );
                            self.drawTextureQuad();
                            if !(0 != 0) {
                                break 'cycle24;
                            }
                        }
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 5;
                    continue 'cases5;
                }
                5 => {
                    i = 0;
                    'cycle25: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle25;
                        }
                        self.defaultMatrix(axes);
                        self.rotateMatrix(axes, axes, p + field::Particle_rotation);
                        'cycle26: loop {
                            width2 = self.f32((p + field::Particle_size) + field::Vec4_x);
                            'cycle27: loop {
                                result11 = (axes + field::Matrix_column) + 0;
                                source6 = (axes + field::Matrix_column) + 0;
                                self.scaleXYZ(result11, width2, source6);
                                if !(0 != 0) {
                                    break 'cycle27;
                                }
                            }
                            height2 = self.f32((p + field::Particle_size) + field::Vec4_y);
                            'cycle28: loop {
                                result12 = (axes + field::Matrix_column) + 16;
                                source7 = (axes + field::Matrix_column) + 16;
                                self.scaleXYZ(result12, height2, source7);
                                if !(0 != 0) {
                                    break 'cycle28;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle26;
                            }
                        }
                        'cycle29: loop {
                            'cycle30: loop {
                                result13 = a2;
                                first6 = (axes + field::Matrix_column) + 16;
                                second6 = (axes + field::Matrix_column) + 0;
                                self.subtractXYZ(result13, first6, second6);
                                if !(0 != 0) {
                                    break 'cycle30;
                                }
                            }
                            'cycle31: loop {
                                result14 = b2;
                                first7 = (axes + field::Matrix_column) + 16;
                                second7 = (axes + field::Matrix_column) + 0;
                                self.addXYZ(result14, first7, second7);
                                if !(0 != 0) {
                                    break 'cycle31;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle29;
                            }
                        }
                        'cycle32: loop {
                            color = (((self.u8(p + field::Particle_alpha) as u32)
                                .wrapping_shl(24)
                                | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                    as u32))
                                | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8)
                                    as u32))
                                | (self.u8(p + field::Particle_red) as u32);
                            vertex5 = self.textureVertices();
                            self.textureVertex(
                                {
                                    let prior_value = vertex5;
                                    vertex5 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(a2 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(a2 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(a2 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex5;
                                    vertex5 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(b2 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(b2 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(b2 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex5;
                                    vertex5 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(b2 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(b2 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(b2 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex5;
                                    vertex5 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(a2 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(a2 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(a2 + field::Vec4_z),
                            );
                            self.drawTextureQuad();
                            if !(0 != 0) {
                                break 'cycle32;
                            }
                        }
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 6;
                    continue 'cases5;
                }
                6 => {
                    i = 0;
                    'cycle33: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle33;
                        }
                        c3 = self.f32((p + field::Particle_size) + field::Vec4_x)
                            * self
                                .angleCos(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        s3 = self.f32((p + field::Particle_size) + field::Vec4_y)
                            * self
                                .angleSin(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        self.put_f32(x3 + field::Vec4_x, c3);
                        self.put_f32(x3 + field::Vec4_y, 0.0f32);
                        self.put_f32(x3 + field::Vec4_z, -s3);
                        self.put_f32(z + field::Vec4_x, s3);
                        self.put_f32(z + field::Vec4_y, 0.0f32);
                        self.put_f32(z + field::Vec4_z, c3);
                        'cycle34: loop {
                            'cycle35: loop {
                                result15 = a3;
                                first8 = z;
                                second8 = x3;
                                self.subtractXYZ(result15, first8, second8);
                                if !(0 != 0) {
                                    break 'cycle35;
                                }
                            }
                            'cycle36: loop {
                                result16 = b3;
                                first9 = z;
                                second9 = x3;
                                self.addXYZ(result16, first9, second9);
                                if !(0 != 0) {
                                    break 'cycle36;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle34;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        vertex6 = self.textureVertices();
                        self.textureVertex(
                            {
                                let prior_value = vertex6;
                                vertex6 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(a3 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(a3 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex6;
                                vertex6 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(b3 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(b3 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex6;
                                vertex6 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(b3 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(b3 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex6;
                                vertex6 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(a3 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(a3 + field::Vec4_z),
                        );
                        self.drawTextureQuad();
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 7;
                    continue 'cases5;
                }
                7 => {
                    self.memset(axis, 0, 16);
                    self.put_f32(axis + 0, 0.0f32);
                    self.put_f32(axis + 4, 1.0f32);
                    self.put_f32(axis + 8, 0.0f32);
                    self.put_f32(axis + 12, 0.0f32);
                    i = 0;
                    'cycle37: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle37;
                        }
                        if (self.f32((p + field::Particle_velocity) + field::Vec4_x) == 0.0f32)
                            && (self.f32((p + field::Particle_velocity) + field::Vec4_z) == 0.0f32)
                        {
                            self.put_f32(axis + field::Vec4_y, 0.0f32);
                            self.put_f32(axis + field::Vec4_z, 1.0f32);
                        }
                        'cycle38: loop {
                            result17 = a4;
                            first10 = axis;
                            second10 = p + field::Particle_velocity;
                            self.crossProduct(result17, first10, second10);
                            if !(0 != 0) {
                                break 'cycle38;
                            }
                        }
                        'cycle39: loop {
                            result18 = a4;
                            source8 = a4;
                            self.normalizeXYZ(result18, source8);
                            if !(0 != 0) {
                                break 'cycle39;
                            }
                        }
                        'cycle40: loop {
                            result19 = b4;
                            first11 = p + field::Particle_velocity;
                            second11 = a4;
                            self.crossProduct(result19, first11, second11);
                            if !(0 != 0) {
                                break 'cycle40;
                            }
                        }
                        'cycle41: loop {
                            result20 = b4;
                            source9 = b4;
                            self.normalizeXYZ(result20, source9);
                            if !(0 != 0) {
                                break 'cycle41;
                            }
                        }
                        c4 = self.f32((p + field::Particle_size) + field::Vec4_x)
                            * self
                                .angleCos(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        s4 = self.f32((p + field::Particle_size) + field::Vec4_y)
                            * self
                                .angleSin(self.f32((p + field::Particle_rotation) + field::Vec4_z));
                        'cycle42: loop {
                            self.put_f32(
                                x4 + field::Vec4_x,
                                (c4 * self.f32(a4 + field::Vec4_x))
                                    + (s4 * self.f32(b4 + field::Vec4_x)),
                            );
                            self.put_f32(
                                x4 + field::Vec4_y,
                                (c4 * self.f32(a4 + field::Vec4_y))
                                    + (s4 * self.f32(b4 + field::Vec4_y)),
                            );
                            self.put_f32(
                                x4 + field::Vec4_z,
                                (c4 * self.f32(a4 + field::Vec4_z))
                                    + (s4 * self.f32(b4 + field::Vec4_z)),
                            );
                            self.put_f32(
                                y3 + field::Vec4_x,
                                (-s4 * self.f32(a4 + field::Vec4_x))
                                    + (c4 * self.f32(b4 + field::Vec4_x)),
                            );
                            self.put_f32(
                                y3 + field::Vec4_y,
                                (-s4 * self.f32(a4 + field::Vec4_y))
                                    + (c4 * self.f32(b4 + field::Vec4_y)),
                            );
                            self.put_f32(
                                y3 + field::Vec4_z,
                                (-s4 * self.f32(a4 + field::Vec4_z))
                                    + (c4 * self.f32(b4 + field::Vec4_z)),
                            );
                            if !(0 != 0) {
                                break 'cycle42;
                            }
                        }
                        'cycle43: loop {
                            'cycle44: loop {
                                result21 = a4;
                                first12 = y3;
                                second12 = x4;
                                self.subtractXYZ(result21, first12, second12);
                                if !(0 != 0) {
                                    break 'cycle44;
                                }
                            }
                            'cycle45: loop {
                                result22 = b4;
                                first13 = y3;
                                second13 = x4;
                                self.addXYZ(result22, first13, second13);
                                if !(0 != 0) {
                                    break 'cycle45;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle43;
                            }
                        }
                        'cycle46: loop {
                            color = (((self.u8(p + field::Particle_alpha) as u32)
                                .wrapping_shl(24)
                                | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                    as u32))
                                | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8)
                                    as u32))
                                | (self.u8(p + field::Particle_red) as u32);
                            vertex7 = self.textureVertices();
                            self.textureVertex(
                                {
                                    let prior_value = vertex7;
                                    vertex7 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(a4 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(a4 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(a4 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex7;
                                    vertex7 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v0),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    + self.f32(b4 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    + self.f32(b4 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    + self.f32(b4 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex7;
                                    vertex7 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u0),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(b4 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(b4 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(b4 + field::Vec4_z),
                            );
                            self.textureVertex(
                                {
                                    let prior_value = vertex7;
                                    vertex7 = prior_value.wrapping_add(20);
                                    prior_value
                                },
                                self.u16(p + field::Particle_u1),
                                self.u16(p + field::Particle_v1),
                                color,
                                self.f32((p + field::Particle_position) + field::Vec4_x)
                                    - self.f32(a4 + field::Vec4_x),
                                self.f32((p + field::Particle_position) + field::Vec4_y)
                                    - self.f32(a4 + field::Vec4_y),
                                self.f32((p + field::Particle_position) + field::Vec4_z)
                                    - self.f32(a4 + field::Vec4_z),
                            );
                            self.drawTextureQuad();
                            if !(0 != 0) {
                                break 'cycle46;
                            }
                        }
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 8;
                    continue 'cases5;
                }
                8 => {
                    i = 0;
                    'cycle47: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle47;
                        }
                        if ((self.f32((p + field::Particle_velocity) + field::Vec4_x) == 0.0f32)
                            && (self.f32((p + field::Particle_velocity) + field::Vec4_y) == 0.0f32))
                            && (self.f32((p + field::Particle_velocity) + field::Vec4_z) == 0.0f32)
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle47;
                        }
                        'cycle48: loop {
                            result23 = y4;
                            source10 = p + field::Particle_velocity;
                            self.normalizeXYZ(result23, source10);
                            if !(0 != 0) {
                                break 'cycle48;
                            }
                        }
                        'cycle49: loop {
                            result24 = x5;
                            first14 = front;
                            second14 = p + field::Particle_velocity;
                            self.crossProduct(result24, first14, second14);
                            if !(0 != 0) {
                                break 'cycle49;
                            }
                        }
                        'cycle50: loop {
                            result25 = x5;
                            source11 = x5;
                            self.normalizeXYZ(result25, source11);
                            if !(0 != 0) {
                                break 'cycle50;
                            }
                        }
                        if ((self.f32(x5 + field::Vec4_x) == 0.0f32)
                            && (self.f32(x5 + field::Vec4_y) == 0.0f32))
                            && (self.f32(x5 + field::Vec4_z) == 0.0f32)
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle47;
                        }
                        'cycle51: loop {
                            width3 = self.f32((p + field::Particle_size) + field::Vec4_x);
                            'cycle52: loop {
                                result26 = x5;
                                source12 = x5;
                                self.scaleXYZ(result26, width3, source12);
                                if !(0 != 0) {
                                    break 'cycle52;
                                }
                            }
                            height3 = self.f32((p + field::Particle_size) + field::Vec4_y);
                            'cycle53: loop {
                                result27 = y4;
                                source13 = y4;
                                self.scaleXYZ(result27, height3, source13);
                                if !(0 != 0) {
                                    break 'cycle53;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle51;
                            }
                        }
                        'cycle54: loop {
                            'cycle55: loop {
                                result28 = a5;
                                first15 = y4;
                                second15 = x5;
                                self.subtractXYZ(result28, first15, second15);
                                if !(0 != 0) {
                                    break 'cycle55;
                                }
                            }
                            'cycle56: loop {
                                result29 = b5;
                                first16 = y4;
                                second16 = x5;
                                self.addXYZ(result29, first16, second16);
                                if !(0 != 0) {
                                    break 'cycle56;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle54;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        vertex8 = self.textureVertices();
                        self.textureVertex(
                            {
                                let prior_value = vertex8;
                                vertex8 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(a5 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(a5 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(a5 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex8;
                                vertex8 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(b5 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(b5 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(b5 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex8;
                                vertex8 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(x5 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                - self.f32(x5 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(x5 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex8;
                                vertex8 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(x5 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(x5 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(x5 + field::Vec4_z),
                        );
                        self.drawTextureQuad();
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 9;
                    continue 'cases5;
                }
                9 => {
                    destination = transform;
                    projection = data::effectProjection;
                    self.multiplyMatrices(destination, projection, data::effectView);
                    self.loadTransform(transform);
                    self.bindFrameBuffer(0);
                    i = 0;
                    'cycle57: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle57;
                        }
                        self.scaleXYZ(
                            x6,
                            self.f32((p + field::Particle_size) + field::Vec4_x),
                            right,
                        );
                        self.scaleXYZ(y5, self.f32((p + field::Particle_size) + field::Vec4_y), up);
                        'cycle58: loop {
                            'cycle59: loop {
                                result30 = a6;
                                first17 = y5;
                                second17 = x6;
                                self.subtractXYZ(result30, first17, second17);
                                if !(0 != 0) {
                                    break 'cycle59;
                                }
                            }
                            'cycle60: loop {
                                result31 = b6;
                                first18 = y5;
                                second18 = x6;
                                self.addXYZ(result31, first18, second18);
                                if !(0 != 0) {
                                    break 'cycle60;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle58;
                            }
                        }
                        'cycle61: loop {
                            result32 = min;
                            first19 = p + field::Particle_position;
                            second19 = a6;
                            self.addXYZ(result32, first19, second19);
                            if !(0 != 0) {
                                break 'cycle61;
                            }
                        }
                        'cycle62: loop {
                            result33 = max;
                            first20 = p + field::Particle_position;
                            second20 = a6;
                            self.subtractXYZ(result33, first20, second20);
                            if !(0 != 0) {
                                break 'cycle62;
                            }
                        }
                        self.put_f32(
                            min + field::Vec4_w,
                            self.put_f32(max + field::Vec4_w, 1.0f32),
                        );
                        self.transformInPlace(min);
                        self.transformInPlace(max);
                        self.put_f32(
                            min + field::Vec4_x,
                            0.5f32
                                + (0.5f32
                                    * (self.f32(min + field::Vec4_x)
                                        / self.f32(min + field::Vec4_w))),
                        );
                        self.put_f32(
                            min + field::Vec4_y,
                            0.5f32
                                + (-0.5f32
                                    * (self.f32(min + field::Vec4_y)
                                        / self.f32(min + field::Vec4_w))),
                        );
                        self.put_f32(
                            max + field::Vec4_x,
                            0.5f32
                                + (0.5f32
                                    * (self.f32(max + field::Vec4_x)
                                        / self.f32(max + field::Vec4_w))),
                        );
                        self.put_f32(
                            max + field::Vec4_y,
                            0.5f32
                                + (-0.5f32
                                    * (self.f32(max + field::Vec4_y)
                                        / self.f32(max + field::Vec4_w))),
                        );
                        if (((self.f32(min + field::Vec4_x) < 0.0f32)
                            || (self.f32(min + field::Vec4_y) < 0.0f32))
                            || (self.f32(max + field::Vec4_x) > 1.0f32))
                            || (self.f32(max + field::Vec4_y) > 1.0f32)
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle57;
                        }
                        self.put_u16(
                            p + field::Particle_u0,
                            (32768.0f32 * ((480.0f32 / 512.0f32) * self.f32(min + field::Vec4_x)))
                                as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v0,
                            (32768.0f32 * ((272.0f32 / 512.0f32) * self.f32(min + field::Vec4_y)))
                                as u16,
                        );
                        self.put_u16(
                            p + field::Particle_u1,
                            (32768.0f32 * ((480.0f32 / 512.0f32) * self.f32(max + field::Vec4_x)))
                                as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v1,
                            (32768.0f32 * ((272.0f32 / 512.0f32) * self.f32(max + field::Vec4_y)))
                                as u16,
                        );
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        vertex9 = self.textureVertices();
                        self.textureVertex(
                            {
                                let prior_value = vertex9;
                                vertex9 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            ((self.u16(p + field::Particle_u0) as i32) + 20) as u16,
                            ((self.u16(p + field::Particle_v0) as i32) + 20) as u16,
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(a6 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(a6 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(a6 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex9;
                                vertex9 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            ((self.u16(p + field::Particle_u1) as i32) - 20) as u16,
                            ((self.u16(p + field::Particle_v0) as i32) + 20) as u16,
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(b6 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                + self.f32(b6 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(b6 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex9;
                                vertex9 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            ((self.u16(p + field::Particle_u0) as i32) + 20) as u16,
                            ((self.u16(p + field::Particle_v1) as i32) - 20) as u16,
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(b6 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                - self.f32(b6 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(b6 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex9;
                                vertex9 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            ((self.u16(p + field::Particle_u1) as i32) - 20) as u16,
                            ((self.u16(p + field::Particle_v1) as i32) - 20) as u16,
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(a6 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y)
                                - self.f32(a6 + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(a6 + field::Vec4_z),
                        );
                        self.drawTextureQuad();
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    self.sceKernelDcacheWritebackAll();
                    break 'cases5;
                    choice5 = 10;
                    continue 'cases5;
                }
                10 => {
                    'cycle63: loop {
                        result34 = towardEye;
                        first21 = data::effectEye;
                        second21 = p + field::Particle_position;
                        self.subtractXYZ(result34, first21, second21);
                        if !(0 != 0) {
                            break 'cycle63;
                        }
                    }
                    'cycle64: loop {
                        result35 = towardEye;
                        source14 = towardEye;
                        self.normalizeXYZ(result35, source14);
                        if !(0 != 0) {
                            break 'cycle64;
                        }
                    }
                    'cycle65: loop {
                        result36 = towardEye;
                        source15 = towardEye;
                        self.scaleXYZ(result36, 100.0f32, source15);
                        if !(0 != 0) {
                            break 'cycle65;
                        }
                    }
                    i = 0;
                    'cycle66: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle66;
                        }
                        self.scaleXYZ(
                            x7,
                            self.f32((p + field::Particle_size) + field::Vec4_x),
                            right,
                        );
                        self.scaleXYZ(y6, self.f32((p + field::Particle_size) + field::Vec4_y), up);
                        'cycle67: loop {
                            result37 = a7;
                            first22 = y6;
                            second22 = x7;
                            self.subtractXYZ(result37, first22, second22);
                            if !(0 != 0) {
                                break 'cycle67;
                            }
                        }
                        'cycle68: loop {
                            result38 = b7;
                            first23 = y6;
                            second23 = x7;
                            self.addXYZ(result38, first23, second23);
                            if !(0 != 0) {
                                break 'cycle68;
                            }
                        }
                        'cycle69: loop {
                            result39 = center;
                            first24 = p + field::Particle_position;
                            second24 = towardEye;
                            self.addXYZ(result39, first24, second24);
                            if !(0 != 0) {
                                break 'cycle69;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        vertex10 = self.textureVertices();
                        self.textureVertex(
                            {
                                let prior_value = vertex10;
                                vertex10 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32(center + 0) + self.f32(a7 + 0),
                            self.f32(center + 4) + self.f32(a7 + 4),
                            self.f32(center + 8) + self.f32(a7 + 8),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex10;
                                vertex10 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32(center + 0) + self.f32(b7 + 0),
                            self.f32(center + 4) + self.f32(b7 + 4),
                            self.f32(center + 8) + self.f32(b7 + 8),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex10;
                                vertex10 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32(center + 0) - self.f32(b7 + 0),
                            self.f32(center + 4) - self.f32(b7 + 4),
                            self.f32(center + 8) - self.f32(b7 + 8),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex10;
                                vertex10 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32(center + 0) - self.f32(a7 + 0),
                            self.f32(center + 4) - self.f32(a7 + 4),
                            self.f32(center + 8) - self.f32(a7 + 8),
                        );
                        self.drawTextureQuad();
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 11;
                    continue 'cases5;
                }
                11 => {
                    u = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_u0);
                    width4 = ((self
                        .u16(((effect + field::Effect_particles) + 0) + field::Particle_u1)
                        as i32)
                        - (self.u16(((effect + field::Effect_particles) + 0) + field::Particle_u0)
                            as i32)) as u16;
                    step = (((width4 as i32)
                        / (self.u8(settings + field::EffectType_count) as i32))
                        / 3) as u16;
                    v0 = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_v0);
                    v1 = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_v1);
                    if (self.u8(settings + field::EffectType_count) as i32) < 2 {
                        break 'cases5;
                    }
                    color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                        | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16) as u32))
                        | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                        | (self.u8(p + field::Particle_red) as u32);
                    i = 0;
                    'cycle70: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        'cycle71: loop {
                            result40 = points + i * 16;
                            source16 = ((effect + field::Effect_particles) + i * 128)
                                + field::Particle_position;
                            self.storeVector(result40, source16);
                            if !(0 != 0) {
                                break 'cycle71;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    self.makeEffectStrip(
                        leftEdge,
                        rightEdge,
                        points,
                        front,
                        self.u8(settings + field::EffectType_count) as i32,
                        self.f32(
                            (((effect + field::Effect_particles) + 0) + field::Particle_size)
                                + field::Vec4_x,
                        ),
                    );
                    self.subdivideCurve(
                        smoothLeft,
                        leftEdge,
                        self.u8(settings + field::EffectType_count) as i32,
                        3,
                    );
                    self.subdivideCurve(
                        smoothRight,
                        rightEdge,
                        self.u8(settings + field::EffectType_count) as i32,
                        3,
                    );
                    self.sceGuShadeModel(1);
                    vertex11 = self.textureVertices();
                    i = 0;
                    'cycle72: while i
                        < ((((self.u8(settings + field::EffectType_count) as i32) - 1) * 3) + 1)
                    {
                        self.textureVertex(
                            {
                                let prior_value = vertex11;
                                vertex11 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            u,
                            v0,
                            color,
                            self.f32((smoothLeft + i * 16) + field::Vec4_x),
                            self.f32((smoothLeft + i * 16) + field::Vec4_y),
                            self.f32((smoothLeft + i * 16) + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex11;
                                vertex11 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            u,
                            v1,
                            color,
                            self.f32((smoothRight + i * 16) + field::Vec4_x),
                            self.f32((smoothRight + i * 16) + field::Vec4_y),
                            self.f32((smoothRight + i * 16) + field::Vec4_z),
                        );
                        u = ((u as i32) + (step as i32)) as u16;
                        i = i.wrapping_add(1);
                    }
                    self.drawTextureStrip(
                        ((((self.u8(settings + field::EffectType_count) as i32) - 1) * 3) + 1) * 2,
                    );
                    self.sceGuShadeModel(0);
                    break 'cases5;
                    choice5 = 12;
                    continue 'cases5;
                }
                12 => {
                    self.memset(axis2, 0, 16);
                    self.put_f32(axis2 + 0, 0.0f32);
                    self.put_f32(axis2 + 4, 1.0f32);
                    self.put_f32(axis2 + 8, 0.0f32);
                    self.put_f32(axis2 + 12, 0.0f32);
                    i = 0;
                    'cycle73: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        if ((self.i16(p + field::Particle_age) as i32) <= 0)
                            || ((self.i16(p + field::Particle_life) as i32)
                                < (self.i16(p + field::Particle_age) as i32))
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle73;
                        }
                        if ((self.f32((p + field::Particle_velocity) + field::Vec4_x) == 0.0f32)
                            && (self.f32((p + field::Particle_velocity) + field::Vec4_y) == 0.0f32))
                            && (self.f32((p + field::Particle_velocity) + field::Vec4_z) == 0.0f32)
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle73;
                        }
                        'cycle74: loop {
                            result41 = y7;
                            source17 = p + field::Particle_velocity;
                            self.normalizeXYZ(result41, source17);
                            if !(0 != 0) {
                                break 'cycle74;
                            }
                        }
                        'cycle75: loop {
                            result42 = x8;
                            first25 = axis2;
                            second25 = p + field::Particle_velocity;
                            self.crossProduct(result42, first25, second25);
                            if !(0 != 0) {
                                break 'cycle75;
                            }
                        }
                        'cycle76: loop {
                            result43 = x8;
                            source18 = x8;
                            self.normalizeXYZ(result43, source18);
                            if !(0 != 0) {
                                break 'cycle76;
                            }
                        }
                        if ((self.f32(x8 + field::Vec4_x) == 0.0f32)
                            && (self.f32(x8 + field::Vec4_y) == 0.0f32))
                            && (self.f32(x8 + field::Vec4_z) == 0.0f32)
                        {
                            {
                                i = i.wrapping_add(1);
                                {
                                    let prior_value = p;
                                    p = prior_value.wrapping_add(128);
                                }
                            };
                            continue 'cycle73;
                        }
                        'cycle77: loop {
                            width5 = self.f32((p + field::Particle_size) + field::Vec4_x);
                            'cycle78: loop {
                                result44 = x8;
                                source19 = x8;
                                self.scaleXYZ(result44, width5, source19);
                                if !(0 != 0) {
                                    break 'cycle78;
                                }
                            }
                            height4 = self.f32((p + field::Particle_size) + field::Vec4_y);
                            'cycle79: loop {
                                result45 = y7;
                                source20 = y7;
                                self.scaleXYZ(result45, height4, source20);
                                if !(0 != 0) {
                                    break 'cycle79;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle77;
                            }
                        }
                        'cycle80: loop {
                            'cycle81: loop {
                                result46 = a8;
                                first26 = y7;
                                second26 = x8;
                                self.subtractXYZ(result46, first26, second26);
                                if !(0 != 0) {
                                    break 'cycle81;
                                }
                            }
                            'cycle82: loop {
                                result47 = b8;
                                first27 = y7;
                                second27 = x8;
                                self.addXYZ(result47, first27, second27);
                                if !(0 != 0) {
                                    break 'cycle82;
                                }
                            }
                            if !(0 != 0) {
                                break 'cycle80;
                            }
                        }
                        color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                            | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16)
                                as u32))
                            | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                            | (self.u8(p + field::Particle_red) as u32);
                        vertex12 = self.textureVertices();
                        self.textureVertex(
                            {
                                let prior_value = vertex12;
                                vertex12 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(a8 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(a8 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex12;
                                vertex12 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v0),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(b8 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(b8 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex12;
                                vertex12 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u0),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                - self.f32(x8 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                - self.f32(x8 + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex12;
                                vertex12 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            self.u16(p + field::Particle_u1),
                            self.u16(p + field::Particle_v1),
                            color,
                            self.f32((p + field::Particle_position) + field::Vec4_x)
                                + self.f32(x8 + field::Vec4_x),
                            self.f32((p + field::Particle_position) + field::Vec4_y),
                            self.f32((p + field::Particle_position) + field::Vec4_z)
                                + self.f32(x8 + field::Vec4_z),
                        );
                        self.drawTextureQuad();
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = p;
                                p = prior_value.wrapping_add(128);
                            }
                        };
                    }
                    break 'cases5;
                    choice5 = 13;
                    continue 'cases5;
                }
                13 => {
                    u2 = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_u0);
                    width6 = ((self
                        .u16(((effect + field::Effect_particles) + 0) + field::Particle_u1)
                        as i32)
                        - (self.u16(((effect + field::Effect_particles) + 0) + field::Particle_u0)
                            as i32)) as u16;
                    step2 = ((width6 as i32) / (self.u8(settings + field::EffectType_count) as i32))
                        as u16;
                    v02 = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_v0);
                    v12 = self.u16(((effect + field::Effect_particles) + 0) + field::Particle_v1);
                    if (self.u8(settings + field::EffectType_count) as i32) < 2 {
                        break 'cases5;
                    }
                    color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                        | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16) as u32))
                        | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                        | (self.u8(p + field::Particle_red) as u32);
                    i = 0;
                    'cycle83: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        'cycle84: loop {
                            result48 = points2 + i * 16;
                            source21 = ((effect + field::Effect_particles) + i * 128)
                                + field::Particle_position;
                            self.storeVector(result48, source21);
                            if !(0 != 0) {
                                break 'cycle84;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    self.makeEffectStrip(
                        leftEdge2,
                        rightEdge2,
                        points2,
                        front,
                        self.u8(settings + field::EffectType_count) as i32,
                        self.f32(
                            (((effect + field::Effect_particles) + 0) + field::Particle_size)
                                + field::Vec4_x,
                        ),
                    );
                    vertex13 = self.textureVertices();
                    i = 0;
                    'cycle85: while i < (self.u8(settings + field::EffectType_count) as i32) {
                        self.textureVertex(
                            {
                                let prior_value = vertex13;
                                vertex13 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            u2,
                            v02,
                            color,
                            self.f32((leftEdge2 + i * 16) + field::Vec4_x),
                            self.f32((leftEdge2 + i * 16) + field::Vec4_y),
                            self.f32((leftEdge2 + i * 16) + field::Vec4_z),
                        );
                        self.textureVertex(
                            {
                                let prior_value = vertex13;
                                vertex13 = prior_value.wrapping_add(20);
                                prior_value
                            },
                            u2,
                            v12,
                            color,
                            self.f32((rightEdge2 + i * 16) + field::Vec4_x),
                            self.f32((rightEdge2 + i * 16) + field::Vec4_y),
                            self.f32((rightEdge2 + i * 16) + field::Vec4_z),
                        );
                        u2 = ((u2 as i32) + (step2 as i32)) as u16;
                        i = i.wrapping_add(1);
                    }
                    self.drawTextureStrip((self.u8(settings + field::EffectType_count) as i32) * 2);
                    break 'cases5;
                    choice5 = 14;
                    continue 'cases5;
                }
                14 => {
                    if ((self.i16(p + field::Particle_age) as i32) <= 0)
                        || ((self.i16(p + field::Particle_life) as i32)
                            < (self.i16(p + field::Particle_age) as i32))
                    {
                        break 'cases5;
                    }
                    color = (((self.u8(p + field::Particle_alpha) as u32).wrapping_shl(24)
                        | ((self.u8(p + field::Particle_blue) as i32).wrapping_shl(16) as u32))
                        | ((self.u8(p + field::Particle_green) as i32).wrapping_shl(8) as u32))
                        | (self.u8(p + field::Particle_red) as u32);
                    self.drawRectangle(0, 0, 0, 480, 272, color);
                    break 'cases5;
                }
                _ => {}
            }
            break;
        }
        match self.u8(settings + field::EffectType_transform) as i32 {
            0 => {
                self.sceGuSetMatrix(1, data::effectView);
            }
            8 => {
                i = 0;
                'cycle87: while i < (self.u8(settings + field::EffectType_count) as i32) {
                    'cycle88: loop {
                        result49 = ((effect + field::Effect_particles) + i * 128)
                            + field::Particle_position;
                        first28 = ((effect + field::Effect_particles) + i * 128)
                            + field::Particle_position;
                        second28 = effect + field::Effect_position;
                        self.subtractXYZ(result49, first28, second28);
                        if !(0 != 0) {
                            break 'cycle88;
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            _ => {}
        }
    }
}

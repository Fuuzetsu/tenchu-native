use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawWeaponTrail(&self, weapon: i32) {
        let locals = self.locals(64);
        let identity = locals.at(0);
        self.memset(identity, 0, 64);
        self.put_f32(identity + 0, 1.0f32);
        self.put_f32(identity + 4, 0.0f32);
        self.put_f32(identity + 8, 0.0f32);
        self.put_f32(identity + 12, 0.0f32);
        self.put_f32(identity + 16, 0.0f32);
        self.put_f32(identity + 20, 1.0f32);
        self.put_f32(identity + 24, 0.0f32);
        self.put_f32(identity + 28, 0.0f32);
        self.put_f32(identity + 32, 0.0f32);
        self.put_f32(identity + 36, 0.0f32);
        self.put_f32(identity + 40, 1.0f32);
        self.put_f32(identity + 44, 0.0f32);
        self.put_f32(identity + 48, 0.0f32);
        self.put_f32(identity + 52, 0.0f32);
        self.put_f32(identity + 56, 0.0f32);
        self.put_f32(identity + 60, 1.0f32);
        self.setDepthMode(1, 0);
        self.setBlendMode(1);
        self.bindTexture(6);
        self.sceGuShadeModel(1);
        self.sceGuSetMatrix(2, identity);
        match self.i16(self.i32(weapon + field::ActorEquipment_owner) + field::Actor_id) as i32 {
            2 | 3 | 4 => {
                self.drawTexturedBladeStrip(weapon);
            }
            _ => {
                self.drawBladeStrip(weapon);
            }
        }
        self.sceGuShadeModel(0);
    }
    pub(crate) fn drawBladeStrip(&self, weapon: i32) {
        let locals = self.locals(960);
        let bases = locals.at(0);
        let tips = locals.at(480);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut opacity: f32 = 0.0f32;
        let mut alpha: i32 = 0;
        let mut vertex: i32 = self.colorVertices();
        let mut color: u32 = 0x807070;
        match self.u16(weapon + field::ActorEquipment_id) as i32 {
            17 => color = 0x408080,
            19 => color = 0,
            _ => {}
        }
        if (self.i16(weapon + field::ActorEquipment_trailLength) as i32) < 2 {
            return;
        }
        self.subdivideCurve(
            bases,
            (weapon + field::ActorEquipment_history) + field::WeaponTrail_bases,
            self.i16(weapon + field::ActorEquipment_trailLength) as i32,
            4,
        );
        self.subdivideCurve(
            tips,
            (weapon + field::ActorEquipment_history) + field::WeaponTrail_tips,
            self.i16(weapon + field::ActorEquipment_trailLength) as i32,
            4,
        );
        count = (((self.i16(weapon + field::ActorEquipment_trailLength) as i32) - 1) * 4) + 1;
        i = 0;
        'cycle2: while i < count {
            opacity = self.f32(weapon + field::ActorEquipment_opacity)
                * (1.0f32 - ((i as f32) / ((count as f32) - 1.0f32)));
            alpha = (96.0f32 * opacity) as i32;
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32((tips + i * 16) + field::Vec4_x),
                -self.f32((tips + i * 16) + field::Vec4_y),
                -self.f32((tips + i * 16) + field::Vec4_z),
                (alpha as u32).wrapping_shl(24) | color,
            );
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32((bases + i * 16) + field::Vec4_x),
                -self.f32((bases + i * 16) + field::Vec4_y),
                -self.f32((bases + i * 16) + field::Vec4_z),
                color,
            );
            i = i.wrapping_add(1);
        }
        self.drawColorStrip(count * 2);
    }
    pub(crate) fn putTrailVertex(
        &self,
        vertex: i32,
        x: f32,
        y: f32,
        z: f32,
        color: u32,
        u: i32,
        v: i32,
    ) {
        self.put_u16(vertex + field::TextureVertex_u, u as u16);
        self.put_u16(vertex + field::TextureVertex_v, v as u16);
        self.put_u32(vertex + field::TextureVertex_color, color);
        self.put_f32(vertex + field::TextureVertex_x, x);
        self.put_f32(vertex + field::TextureVertex_y, y);
        self.put_f32(vertex + field::TextureVertex_z, z);
    }
    pub(crate) fn drawTexturedBladeStrip(&self, weapon: i32) {
        let locals = self.locals(1408);
        let bases = locals.at(0);
        let tips = locals.at(704);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut opacity: f32 = 0.0f32;
        let mut alpha: i32 = 0;
        let mut vertex: i32 = self.textureVertices();
        let tipU: i32 = 0x6080;
        let baseU: i32 = 0x6f80;
        let v: i32 = 0x5c00;
        let mut color: u32 = 0xffffff;
        match self.u16(weapon + field::ActorEquipment_id) as i32 {
            4 => color = 0x306030,
            17 => color = 0x80ffff,
            19 => color = 0,
            _ => {}
        }
        if (self.i16(weapon + field::ActorEquipment_trailLength) as i32) < 2 {
            return;
        }
        self.subdivideCurve(
            tips,
            (weapon + field::ActorEquipment_history) + field::WeaponTrail_tips,
            self.i16(weapon + field::ActorEquipment_trailLength) as i32,
            6,
        );
        self.subdivideCurve(
            bases,
            (weapon + field::ActorEquipment_history) + field::WeaponTrail_bases,
            self.i16(weapon + field::ActorEquipment_trailLength) as i32,
            6,
        );
        count = (((self.i16(weapon + field::ActorEquipment_trailLength) as i32) - 1) * 6) + 1;
        i = 0;
        'cycle2: while i < count {
            opacity = self.f32(weapon + field::ActorEquipment_opacity)
                * (1.0f32 - ((i as f32) / ((count as f32) - 1.0f32)));
            alpha = (192.0f32 * opacity) as i32;
            self.putTrailVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(20);
                    prior_value
                },
                self.f32((tips + i * 16) + field::Vec4_x),
                -self.f32((tips + i * 16) + field::Vec4_y),
                -self.f32((tips + i * 16) + field::Vec4_z),
                (alpha as u32).wrapping_shl(24) | color,
                tipU,
                v,
            );
            self.putTrailVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(20);
                    prior_value
                },
                self.f32((bases + i * 16) + field::Vec4_x),
                -self.f32((bases + i * 16) + field::Vec4_y),
                -self.f32((bases + i * 16) + field::Vec4_z),
                color,
                baseU,
                v,
            );
            i = i.wrapping_add(1);
        }
        self.drawTextureStrip(count * 2);
    }
}

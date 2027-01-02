use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn buildPanelF0(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(128);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        group = 0;
        count = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
        }
        count = count + 2;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p + field::Vec4_y) > high {
            high = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) > high {
            high = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) > high {
            high = self.f32(r + field::Vec4_y);
        }
        if self.f32(p + field::Vec4_y) < low {
            low = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) < low {
            low = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) < low {
            low = self.f32(r + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag + field::Local_bits, 0xf08028);
        self.storeVector(face + field::Triangle_a, p);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag + field::Local_value),
        );
        dest = face + field::Triangle_b;
        self.storeVector(dest, q);
        dest = face + field::Triangle_c;
        self.storeVector(dest, r);
        self.triangleNormal(face + field::Triangle_normal, p, q, r);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p2, 16);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p2 + field::Vec4_y) > high {
            high = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) > high {
            high = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) > high {
            high = self.f32(r2 + field::Vec4_y);
        }
        if self.f32(p2 + field::Vec4_y) < low {
            low = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) < low {
            low = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) < low {
            low = self.f32(r2 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag2 + field::Local_bits, 0xf08028);
        self.storeVector(face + field::Triangle_a, p2);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag2 + field::Local_value),
        );
        dest2 = face + field::Triangle_b;
        self.storeVector(dest2, q2);
        dest2 = face + field::Triangle_c;
        self.storeVector(dest2, r2);
        self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p2),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildPanelE4(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(128);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        group = 0;
        count = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
        }
        count = count + 2;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p + field::Vec4_y) > high {
            high = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) > high {
            high = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) > high {
            high = self.f32(r + field::Vec4_y);
        }
        if self.f32(p + field::Vec4_y) < low {
            low = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) < low {
            low = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) < low {
            low = self.f32(r + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag + field::Local_bits, 0xe40020);
        self.storeVector(face + field::Triangle_a, p);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag + field::Local_value),
        );
        dest = face + field::Triangle_b;
        self.storeVector(dest, q);
        dest = face + field::Triangle_c;
        self.storeVector(dest, r);
        self.triangleNormal(face + field::Triangle_normal, p, q, r);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p2, 16);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p2 + field::Vec4_y) > high {
            high = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) > high {
            high = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) > high {
            high = self.f32(r2 + field::Vec4_y);
        }
        if self.f32(p2 + field::Vec4_y) < low {
            low = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) < low {
            low = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) < low {
            low = self.f32(r2 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag2 + field::Local_bits, 0xe40020);
        self.storeVector(face + field::Triangle_a, p2);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag2 + field::Local_value),
        );
        dest2 = face + field::Triangle_b;
        self.storeVector(dest2, q2);
        dest2 = face + field::Triangle_c;
        self.storeVector(dest2, r2);
        self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p2),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildPlatform(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(256);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        group = 0;
        count = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        count = count + 4;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p + field::Vec4_y) > high {
            high = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) > high {
            high = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) > high {
            high = self.f32(r + field::Vec4_y);
        }
        if self.f32(p + field::Vec4_y) < low {
            low = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) < low {
            low = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) < low {
            low = self.f32(r + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag + field::Local_value),
        );
        dest = face + field::Triangle_b;
        self.storeVector(dest, q);
        dest = face + field::Triangle_c;
        self.storeVector(dest, r);
        self.triangleNormal(face + field::Triangle_normal, p, q, r);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p2, 16);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r2, 16);
        self.put_f32(
            r2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p2 + field::Vec4_y) > high {
            high = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) > high {
            high = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) > high {
            high = self.f32(r2 + field::Vec4_y);
        }
        if self.f32(p2 + field::Vec4_y) < low {
            low = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) < low {
            low = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) < low {
            low = self.f32(r2 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag2 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p2);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag2 + field::Local_value),
        );
        dest2 = face + field::Triangle_b;
        self.storeVector(dest2, q2);
        dest2 = face + field::Triangle_c;
        self.storeVector(dest2, r2);
        self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p2),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p3, 16);
        self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p3 + field::Vec4_y,
            20.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p3 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q3, 16);
        self.put_f32(
            q3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q3 + field::Vec4_y,
            20.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q3 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r3, 16);
        self.put_f32(
            r3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r3 + field::Vec4_y,
            20.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p3 + field::Vec4_y) > high {
            high = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) > high {
            high = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) > high {
            high = self.f32(r3 + field::Vec4_y);
        }
        if self.f32(p3 + field::Vec4_y) < low {
            low = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) < low {
            low = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) < low {
            low = self.f32(r3 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag3 + field::Local_bits, 0x840020);
        self.storeVector(face + field::Triangle_a, p3);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag3 + field::Local_value),
        );
        dest3 = face + field::Triangle_b;
        self.storeVector(dest3, q3);
        dest3 = face + field::Triangle_c;
        self.storeVector(dest3, r3);
        self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p3),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p4, 16);
        self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p4 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q4, 16);
        self.put_f32(
            q4 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r4, 16);
        self.put_f32(r4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p4 + field::Vec4_y) > high {
            high = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) > high {
            high = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) > high {
            high = self.f32(r4 + field::Vec4_y);
        }
        if self.f32(p4 + field::Vec4_y) < low {
            low = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) < low {
            low = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) < low {
            low = self.f32(r4 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag4 + field::Local_bits, 0x840020);
        self.storeVector(face + field::Triangle_a, p4);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag4 + field::Local_value),
        );
        dest4 = face + field::Triangle_b;
        self.storeVector(dest4, q4);
        dest4 = face + field::Triangle_c;
        self.storeVector(dest4, r4);
        self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p4),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildOpenBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(640);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        count = 0;
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(
                r2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q3 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(
                q4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(r4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q5 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r7 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag9 + field::Local_bits, 0x2700008);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag10 + field::Local_bits, 0x2700008);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, 0);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildIndexedOpenBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(640);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        count = 0;
        material = flags & 0xff00;
        group = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(
                r2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q3 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(
                q4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(r4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q5 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r7 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r9 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag9 + field::Local_bits, (0x6a0000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r10 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag10 + field::Local_bits, (0x6a0000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildRecessedBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(768);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        let p11 = locals.at(640);
        let q11 = locals.at(656);
        let r11 = locals.at(672);
        let tag11 = locals.at(688);
        let mut dest11: i32 = 0;
        let p12 = locals.at(704);
        let q12 = locals.at(720);
        let r12 = locals.at(736);
        let tag12 = locals.at(752);
        let mut dest12: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        count = 0;
        material = flags & 0xff00;
        group = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(
                r2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q3 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(
                q4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(r4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q5 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r7 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag9 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            (100.0f32 + self.f32(size + field::Vec4_y)) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag10 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag11 + field::Local_bits, (0x840020 | flags) as u32);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag12 + field::Local_bits, (0x840020 | flags) as u32);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 1);
    }
    pub(crate) fn buildSolidBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(768);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        let p11 = locals.at(640);
        let q11 = locals.at(656);
        let r11 = locals.at(672);
        let tag11 = locals.at(688);
        let mut dest11: i32 = 0;
        let p12 = locals.at(704);
        let q12 = locals.at(720);
        let r12 = locals.at(736);
        let tag12 = locals.at(752);
        let mut dest12: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        count = 0;
        material = flags & 0xff00;
        group = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if (self.f32(sides + field::SideHeights_south) != 0.0f32) || (group == 1) {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_north) != 0.0f32) || (group == 1) {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_east) != 0.0f32) || (group == 1) {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_west) != 0.0f32) || (group == 1) {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if group == 1 {
            self.put_f32(
                sides + field::SideHeights_north,
                self.f32(size + field::Vec4_y),
            );
            self.put_f32(
                sides + field::SideHeights_east,
                self.f32(size + field::Vec4_y),
            );
            self.put_f32(
                sides + field::SideHeights_south,
                self.f32(size + field::Vec4_y),
            );
            self.put_f32(
                sides + field::SideHeights_west,
                self.f32(size + field::Vec4_y),
            );
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if (self.f32(sides + field::SideHeights_south) != 0.0f32) || (group == 1) {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_south) != 0.0f32) || (group == 1) {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(
                q2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q2 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_north) != 0.0f32) || (group == 1) {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r3 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_north) != 0.0f32) || (group == 1) {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(
                r4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r4 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_east) != 0.0f32) || (group == 1) {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r5 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_east) != 0.0f32) || (group == 1) {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r6 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_west) != 0.0f32) || (group == 1) {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q7 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_west) != 0.0f32) || (group == 1) {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q8 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag9 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag10 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag11 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag12 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildTaggedBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(768);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let mut attributes: i32 = 0;
        let mut topFlags: i32 = 0;
        let mut surface: i32 = 0;
        let mut category: i32 = 0;
        let mut special: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        let p11 = locals.at(640);
        let q11 = locals.at(656);
        let r11 = locals.at(672);
        let tag11 = locals.at(688);
        let mut dest11: i32 = 0;
        let p12 = locals.at(704);
        let q12 = locals.at(720);
        let r12 = locals.at(736);
        let tag12 = locals.at(752);
        let mut dest12: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        count = 0;
        attributes = flags & 0xffff;
        topFlags = ((attributes & 1) as i32).wrapping_shl(16);
        surface = ((attributes & 2) as i32).wrapping_shl(16);
        category = ((attributes & 112) as i32).wrapping_shl(20);
        special = attributes & 128;
        if !((surface & 0x20000) != 0) {
            surface = 0x20000;
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q + field::Vec4_y,
            self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p + field::Vec4_y) > high {
            high = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) > high {
            high = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) > high {
            high = self.f32(r + field::Vec4_y);
        }
        if self.f32(p + field::Vec4_y) < low {
            low = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) < low {
            low = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) < low {
            low = self.f32(r + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag + field::Local_value),
        );
        dest = face + field::Triangle_b;
        self.storeVector(dest, q);
        dest = face + field::Triangle_c;
        self.storeVector(dest, r);
        self.triangleNormal(face + field::Triangle_normal, p, q, r);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p2, 16);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p2 + field::Vec4_y,
            self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q2 + field::Vec4_y,
            self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p2 + field::Vec4_y) > high {
            high = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) > high {
            high = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) > high {
            high = self.f32(r2 + field::Vec4_y);
        }
        if self.f32(p2 + field::Vec4_y) < low {
            low = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) < low {
            low = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) < low {
            low = self.f32(r2 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag2 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p2);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag2 + field::Local_value),
        );
        dest2 = face + field::Triangle_b;
        self.storeVector(dest2, q2);
        dest2 = face + field::Triangle_c;
        self.storeVector(dest2, r2);
        self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p2),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p3, 16);
        self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            p3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q3, 16);
        self.put_f32(
            q3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r3, 16);
        self.put_f32(
            r3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r3 + field::Vec4_y,
            self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p3 + field::Vec4_y) > high {
            high = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) > high {
            high = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) > high {
            high = self.f32(r3 + field::Vec4_y);
        }
        if self.f32(p3 + field::Vec4_y) < low {
            low = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) < low {
            low = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) < low {
            low = self.f32(r3 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag3 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p3);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag3 + field::Local_value),
        );
        dest3 = face + field::Triangle_b;
        self.storeVector(dest3, q3);
        dest3 = face + field::Triangle_c;
        self.storeVector(dest3, r3);
        self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p3),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p4, 16);
        self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p4 + field::Vec4_y,
            self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            p4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q4, 16);
        self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r4, 16);
        self.put_f32(
            r4 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r4 + field::Vec4_y,
            self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p4 + field::Vec4_y) > high {
            high = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) > high {
            high = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) > high {
            high = self.f32(r4 + field::Vec4_y);
        }
        if self.f32(p4 + field::Vec4_y) < low {
            low = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) < low {
            low = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) < low {
            low = self.f32(r4 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag4 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p4);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag4 + field::Local_value),
        );
        dest4 = face + field::Triangle_b;
        self.storeVector(dest4, q4);
        dest4 = face + field::Triangle_c;
        self.storeVector(dest4, r4);
        self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p4),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p5, 16);
        self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q5, 16);
        self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q5 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r5, 16);
        self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r5 + field::Vec4_y,
            self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r5 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p5 + field::Vec4_y) > high {
            high = self.f32(p5 + field::Vec4_y);
        }
        if self.f32(q5 + field::Vec4_y) > high {
            high = self.f32(q5 + field::Vec4_y);
        }
        if self.f32(r5 + field::Vec4_y) > high {
            high = self.f32(r5 + field::Vec4_y);
        }
        if self.f32(p5 + field::Vec4_y) < low {
            low = self.f32(p5 + field::Vec4_y);
        }
        if self.f32(q5 + field::Vec4_y) < low {
            low = self.f32(q5 + field::Vec4_y);
        }
        if self.f32(r5 + field::Vec4_y) < low {
            low = self.f32(r5 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag5 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p5);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag5 + field::Local_value),
        );
        dest5 = face + field::Triangle_b;
        self.storeVector(dest5, q5);
        dest5 = face + field::Triangle_c;
        self.storeVector(dest5, r5);
        self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p5),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p6, 16);
        self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p6 + field::Vec4_y,
            self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q6, 16);
        self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r6, 16);
        self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r6 + field::Vec4_y,
            self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r6 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p6 + field::Vec4_y) > high {
            high = self.f32(p6 + field::Vec4_y);
        }
        if self.f32(q6 + field::Vec4_y) > high {
            high = self.f32(q6 + field::Vec4_y);
        }
        if self.f32(r6 + field::Vec4_y) > high {
            high = self.f32(r6 + field::Vec4_y);
        }
        if self.f32(p6 + field::Vec4_y) < low {
            low = self.f32(p6 + field::Vec4_y);
        }
        if self.f32(q6 + field::Vec4_y) < low {
            low = self.f32(q6 + field::Vec4_y);
        }
        if self.f32(r6 + field::Vec4_y) < low {
            low = self.f32(r6 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag6 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p6);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag6 + field::Local_value),
        );
        dest6 = face + field::Triangle_b;
        self.storeVector(dest6, q6);
        dest6 = face + field::Triangle_c;
        self.storeVector(dest6, r6);
        self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p6),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p7, 16);
        self.put_f32(
            p7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q7, 16);
        self.put_f32(
            q7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q7 + field::Vec4_y,
            self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q7 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r7, 16);
        self.put_f32(
            r7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r7 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p7 + field::Vec4_y) > high {
            high = self.f32(p7 + field::Vec4_y);
        }
        if self.f32(q7 + field::Vec4_y) > high {
            high = self.f32(q7 + field::Vec4_y);
        }
        if self.f32(r7 + field::Vec4_y) > high {
            high = self.f32(r7 + field::Vec4_y);
        }
        if self.f32(p7 + field::Vec4_y) < low {
            low = self.f32(p7 + field::Vec4_y);
        }
        if self.f32(q7 + field::Vec4_y) < low {
            low = self.f32(q7 + field::Vec4_y);
        }
        if self.f32(r7 + field::Vec4_y) < low {
            low = self.f32(r7 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag7 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p7);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag7 + field::Local_value),
        );
        dest7 = face + field::Triangle_b;
        self.storeVector(dest7, q7);
        dest7 = face + field::Triangle_c;
        self.storeVector(dest7, r7);
        self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p7),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p8, 16);
        self.put_f32(
            p8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            p8 + field::Vec4_y,
            self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q8, 16);
        self.put_f32(
            q8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q8 + field::Vec4_y,
            self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q8 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r8, 16);
        self.put_f32(
            r8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p8 + field::Vec4_y) > high {
            high = self.f32(p8 + field::Vec4_y);
        }
        if self.f32(q8 + field::Vec4_y) > high {
            high = self.f32(q8 + field::Vec4_y);
        }
        if self.f32(r8 + field::Vec4_y) > high {
            high = self.f32(r8 + field::Vec4_y);
        }
        if self.f32(p8 + field::Vec4_y) < low {
            low = self.f32(p8 + field::Vec4_y);
        }
        if self.f32(q8 + field::Vec4_y) < low {
            low = self.f32(q8 + field::Vec4_y);
        }
        if self.f32(r8 + field::Vec4_y) < low {
            low = self.f32(r8 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag8 + field::Local_bits, (0x848000 | category) as u32);
        self.storeVector(face + field::Triangle_a, p8);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag8 + field::Local_value),
        );
        dest8 = face + field::Triangle_b;
        self.storeVector(dest8, q8);
        dest8 = face + field::Triangle_c;
        self.storeVector(dest8, r8);
        self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p8),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(
            tag9 + field::Local_bits,
            ((category | (surface | topFlags)) | 0x8000) as u32,
        );
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(
            tag10 + field::Local_bits,
            ((category | (surface | topFlags)) | 0x8000) as u32,
        );
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag11 + field::Local_bits, (0x848020 | category) as u32);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag12 + field::Local_bits, (0x848020 | category) as u32);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, 0);
        if special != 0 {
            {
                let place = bounds + field::MeshBounds_group;
                self.put_u8(place, ((self.u8(place) as i32) | 64) as u8);
            };
        }
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildEmptyBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        self.put_i32(bounds + field::MeshBounds_triangles, 0);
        self.put_u16(bounds + field::MeshBounds_count, 0);
        self.put_i32(out, self.gameAlloc((4 as u32).wrapping_mul(64) as i32, 0));
        self.put_u8(bounds + field::MeshBounds_group, 16);
        self.put_u8(bounds + field::MeshBounds_flags, 0);
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        self.put_f32(
            (bounds + field::MeshBounds_min) + field::Vec4_x,
            self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_min) + field::Vec4_z,
            self.f32(origin + field::Vec4_z),
        );
        self.put_f32(
            (bounds + field::MeshBounds_min) + field::Vec4_w,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_x, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_max) + field::Vec4_y,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_z, 0.0f32);
        self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_w, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_x,
            (self.f32(size + field::Vec4_x) / 2.0f32) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_center) + field::Vec4_y, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_z,
            (self.f32(size + field::Vec4_z) / 2.0f32) + self.f32(origin + field::Vec4_z),
        );
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_w,
            200.0f32,
        );
        self.put_f32(
            (bounds + field::MeshBounds_origin) + field::Vec4_x,
            self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_origin) + field::Vec4_y, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_origin) + field::Vec4_z,
            self.f32(origin + field::Vec4_z),
        );
        self.put_f32((bounds + field::MeshBounds_origin) + field::Vec4_w, 0.0f32);
    }
    pub(crate) fn buildStackedSlabs(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(1536);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut roofMaterial: i32 = 0;
        let mut group: i32 = 0;
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(0);
        let q = locals.at(16);
        let r = locals.at(32);
        let tag = locals.at(48);
        let mut dest: i32 = 0;
        let p2 = locals.at(64);
        let q2 = locals.at(80);
        let r2 = locals.at(96);
        let tag2 = locals.at(112);
        let mut dest2: i32 = 0;
        let p3 = locals.at(128);
        let q3 = locals.at(144);
        let r3 = locals.at(160);
        let tag3 = locals.at(176);
        let mut dest3: i32 = 0;
        let p4 = locals.at(192);
        let q4 = locals.at(208);
        let r4 = locals.at(224);
        let tag4 = locals.at(240);
        let mut dest4: i32 = 0;
        let p5 = locals.at(256);
        let q5 = locals.at(272);
        let r5 = locals.at(288);
        let tag5 = locals.at(304);
        let mut dest5: i32 = 0;
        let p6 = locals.at(320);
        let q6 = locals.at(336);
        let r6 = locals.at(352);
        let tag6 = locals.at(368);
        let mut dest6: i32 = 0;
        let p7 = locals.at(384);
        let q7 = locals.at(400);
        let r7 = locals.at(416);
        let tag7 = locals.at(432);
        let mut dest7: i32 = 0;
        let p8 = locals.at(448);
        let q8 = locals.at(464);
        let r8 = locals.at(480);
        let tag8 = locals.at(496);
        let mut dest8: i32 = 0;
        let p9 = locals.at(512);
        let q9 = locals.at(528);
        let r9 = locals.at(544);
        let tag9 = locals.at(560);
        let mut dest9: i32 = 0;
        let p10 = locals.at(576);
        let q10 = locals.at(592);
        let r10 = locals.at(608);
        let tag10 = locals.at(624);
        let mut dest10: i32 = 0;
        let p11 = locals.at(640);
        let q11 = locals.at(656);
        let r11 = locals.at(672);
        let tag11 = locals.at(688);
        let mut dest11: i32 = 0;
        let p12 = locals.at(704);
        let q12 = locals.at(720);
        let r12 = locals.at(736);
        let tag12 = locals.at(752);
        let mut dest12: i32 = 0;
        let p13 = locals.at(768);
        let q13 = locals.at(784);
        let r13 = locals.at(800);
        let tag13 = locals.at(816);
        let mut dest13: i32 = 0;
        let p14 = locals.at(832);
        let q14 = locals.at(848);
        let r14 = locals.at(864);
        let tag14 = locals.at(880);
        let mut dest14: i32 = 0;
        let p15 = locals.at(896);
        let q15 = locals.at(912);
        let r15 = locals.at(928);
        let tag15 = locals.at(944);
        let mut dest15: i32 = 0;
        let p16 = locals.at(960);
        let q16 = locals.at(976);
        let r16 = locals.at(992);
        let tag16 = locals.at(1008);
        let mut dest16: i32 = 0;
        let p17 = locals.at(1024);
        let q17 = locals.at(1040);
        let r17 = locals.at(1056);
        let tag17 = locals.at(1072);
        let mut dest17: i32 = 0;
        let p18 = locals.at(1088);
        let q18 = locals.at(1104);
        let r18 = locals.at(1120);
        let tag18 = locals.at(1136);
        let mut dest18: i32 = 0;
        let p19 = locals.at(1152);
        let q19 = locals.at(1168);
        let r19 = locals.at(1184);
        let tag19 = locals.at(1200);
        let mut dest19: i32 = 0;
        let p20 = locals.at(1216);
        let q20 = locals.at(1232);
        let r20 = locals.at(1248);
        let tag20 = locals.at(1264);
        let mut dest20: i32 = 0;
        let p21 = locals.at(1280);
        let q21 = locals.at(1296);
        let r21 = locals.at(1312);
        let tag21 = locals.at(1328);
        let mut dest21: i32 = 0;
        let p22 = locals.at(1344);
        let q22 = locals.at(1360);
        let r22 = locals.at(1376);
        let tag22 = locals.at(1392);
        let mut dest22: i32 = 0;
        let p23 = locals.at(1408);
        let q23 = locals.at(1424);
        let r23 = locals.at(1440);
        let tag23 = locals.at(1456);
        let mut dest23: i32 = 0;
        let p24 = locals.at(1472);
        let q24 = locals.at(1488);
        let r24 = locals.at(1504);
        let tag24 = locals.at(1520);
        let mut dest24: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        roofMaterial = (((flags as u32) & 0xff000000) as u32).wrapping_shr(16) as i32;
        group = 0;
        count = 0;
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if (roofMaterial & 0xf000) != 0 {
            roofMaterial = roofMaterial & 4095;
            roofMaterial = roofMaterial | 0x4000000;
        }
        count = count + 24;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p + field::Vec4_y) > high {
            high = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) > high {
            high = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) > high {
            high = self.f32(r + field::Vec4_y);
        }
        if self.f32(p + field::Vec4_y) < low {
            low = self.f32(p + field::Vec4_y);
        }
        if self.f32(q + field::Vec4_y) < low {
            low = self.f32(q + field::Vec4_y);
        }
        if self.f32(r + field::Vec4_y) < low {
            low = self.f32(r + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag + field::Local_value),
        );
        dest = face + field::Triangle_b;
        self.storeVector(dest, q);
        dest = face + field::Triangle_c;
        self.storeVector(dest, r);
        self.triangleNormal(face + field::Triangle_normal, p, q, r);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p2, 16);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p2 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q2 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p2 + field::Vec4_y) > high {
            high = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) > high {
            high = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) > high {
            high = self.f32(r2 + field::Vec4_y);
        }
        if self.f32(p2 + field::Vec4_y) < low {
            low = self.f32(p2 + field::Vec4_y);
        }
        if self.f32(q2 + field::Vec4_y) < low {
            low = self.f32(q2 + field::Vec4_y);
        }
        if self.f32(r2 + field::Vec4_y) < low {
            low = self.f32(r2 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag2 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p2);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag2 + field::Local_value),
        );
        dest2 = face + field::Triangle_b;
        self.storeVector(dest2, q2);
        dest2 = face + field::Triangle_c;
        self.storeVector(dest2, r2);
        self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p2),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p3, 16);
        self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            p3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q3, 16);
        self.put_f32(
            q3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r3, 16);
        self.put_f32(
            r3 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r3 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r3 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p3 + field::Vec4_y) > high {
            high = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) > high {
            high = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) > high {
            high = self.f32(r3 + field::Vec4_y);
        }
        if self.f32(p3 + field::Vec4_y) < low {
            low = self.f32(p3 + field::Vec4_y);
        }
        if self.f32(q3 + field::Vec4_y) < low {
            low = self.f32(q3 + field::Vec4_y);
        }
        if self.f32(r3 + field::Vec4_y) < low {
            low = self.f32(r3 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag3 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p3);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag3 + field::Local_value),
        );
        dest3 = face + field::Triangle_b;
        self.storeVector(dest3, q3);
        dest3 = face + field::Triangle_c;
        self.storeVector(dest3, r3);
        self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p3),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p4, 16);
        self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p4 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            p4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q4, 16);
        self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r4, 16);
        self.put_f32(
            r4 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r4 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r4 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p4 + field::Vec4_y) > high {
            high = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) > high {
            high = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) > high {
            high = self.f32(r4 + field::Vec4_y);
        }
        if self.f32(p4 + field::Vec4_y) < low {
            low = self.f32(p4 + field::Vec4_y);
        }
        if self.f32(q4 + field::Vec4_y) < low {
            low = self.f32(q4 + field::Vec4_y);
        }
        if self.f32(r4 + field::Vec4_y) < low {
            low = self.f32(r4 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag4 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p4);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag4 + field::Local_value),
        );
        dest4 = face + field::Triangle_b;
        self.storeVector(dest4, q4);
        dest4 = face + field::Triangle_c;
        self.storeVector(dest4, r4);
        self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p4),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p5, 16);
        self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q5, 16);
        self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q5 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r5, 16);
        self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r5 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r5 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p5 + field::Vec4_y) > high {
            high = self.f32(p5 + field::Vec4_y);
        }
        if self.f32(q5 + field::Vec4_y) > high {
            high = self.f32(q5 + field::Vec4_y);
        }
        if self.f32(r5 + field::Vec4_y) > high {
            high = self.f32(r5 + field::Vec4_y);
        }
        if self.f32(p5 + field::Vec4_y) < low {
            low = self.f32(p5 + field::Vec4_y);
        }
        if self.f32(q5 + field::Vec4_y) < low {
            low = self.f32(q5 + field::Vec4_y);
        }
        if self.f32(r5 + field::Vec4_y) < low {
            low = self.f32(r5 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag5 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p5);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag5 + field::Local_value),
        );
        dest5 = face + field::Triangle_b;
        self.storeVector(dest5, q5);
        dest5 = face + field::Triangle_c;
        self.storeVector(dest5, r5);
        self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p5),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p6, 16);
        self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p6 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q6, 16);
        self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r6, 16);
        self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r6 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r6 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p6 + field::Vec4_y) > high {
            high = self.f32(p6 + field::Vec4_y);
        }
        if self.f32(q6 + field::Vec4_y) > high {
            high = self.f32(q6 + field::Vec4_y);
        }
        if self.f32(r6 + field::Vec4_y) > high {
            high = self.f32(r6 + field::Vec4_y);
        }
        if self.f32(p6 + field::Vec4_y) < low {
            low = self.f32(p6 + field::Vec4_y);
        }
        if self.f32(q6 + field::Vec4_y) < low {
            low = self.f32(q6 + field::Vec4_y);
        }
        if self.f32(r6 + field::Vec4_y) < low {
            low = self.f32(r6 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag6 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p6);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag6 + field::Local_value),
        );
        dest6 = face + field::Triangle_b;
        self.storeVector(dest6, q6);
        dest6 = face + field::Triangle_c;
        self.storeVector(dest6, r6);
        self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p6),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p7, 16);
        self.put_f32(
            p7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q7, 16);
        self.put_f32(
            q7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q7 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q7 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r7, 16);
        self.put_f32(
            r7 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r7 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p7 + field::Vec4_y) > high {
            high = self.f32(p7 + field::Vec4_y);
        }
        if self.f32(q7 + field::Vec4_y) > high {
            high = self.f32(q7 + field::Vec4_y);
        }
        if self.f32(r7 + field::Vec4_y) > high {
            high = self.f32(r7 + field::Vec4_y);
        }
        if self.f32(p7 + field::Vec4_y) < low {
            low = self.f32(p7 + field::Vec4_y);
        }
        if self.f32(q7 + field::Vec4_y) < low {
            low = self.f32(q7 + field::Vec4_y);
        }
        if self.f32(r7 + field::Vec4_y) < low {
            low = self.f32(r7 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag7 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p7);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag7 + field::Local_value),
        );
        dest7 = face + field::Triangle_b;
        self.storeVector(dest7, q7);
        dest7 = face + field::Triangle_c;
        self.storeVector(dest7, r7);
        self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p7),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p8, 16);
        self.put_f32(
            p8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            p8 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q8, 16);
        self.put_f32(
            q8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q8 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q8 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r8, 16);
        self.put_f32(
            r8 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p8 + field::Vec4_y) > high {
            high = self.f32(p8 + field::Vec4_y);
        }
        if self.f32(q8 + field::Vec4_y) > high {
            high = self.f32(q8 + field::Vec4_y);
        }
        if self.f32(r8 + field::Vec4_y) > high {
            high = self.f32(r8 + field::Vec4_y);
        }
        if self.f32(p8 + field::Vec4_y) < low {
            low = self.f32(p8 + field::Vec4_y);
        }
        if self.f32(q8 + field::Vec4_y) < low {
            low = self.f32(q8 + field::Vec4_y);
        }
        if self.f32(r8 + field::Vec4_y) < low {
            low = self.f32(r8 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag8 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p8);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag8 + field::Local_value),
        );
        dest8 = face + field::Triangle_b;
        self.storeVector(dest8, q8);
        dest8 = face + field::Triangle_c;
        self.storeVector(dest8, r8);
        self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p8),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag9 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag10 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag11 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag12 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        self.clearBytes(p13, 16);
        self.put_f32(p13 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p13 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q13, 16);
        self.put_f32(
            q13 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q13 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r13, 16);
        self.put_f32(
            r13 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r13 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p13 + field::Vec4_y) > high {
            high = self.f32(p13 + field::Vec4_y);
        }
        if self.f32(q13 + field::Vec4_y) > high {
            high = self.f32(q13 + field::Vec4_y);
        }
        if self.f32(r13 + field::Vec4_y) > high {
            high = self.f32(r13 + field::Vec4_y);
        }
        if self.f32(p13 + field::Vec4_y) < low {
            low = self.f32(p13 + field::Vec4_y);
        }
        if self.f32(q13 + field::Vec4_y) < low {
            low = self.f32(q13 + field::Vec4_y);
        }
        if self.f32(r13 + field::Vec4_y) < low {
            low = self.f32(r13 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag13 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p13);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag13 + field::Local_value),
        );
        dest13 = face + field::Triangle_b;
        self.storeVector(dest13, q13);
        dest13 = face + field::Triangle_c;
        self.storeVector(dest13, r13);
        self.triangleNormal(face + field::Triangle_normal, p13, q13, r13);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p13),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p14, 16);
        self.put_f32(p14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p14 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q14, 16);
        self.put_f32(
            q14 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q14 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r14, 16);
        self.put_f32(r14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r14 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p14 + field::Vec4_y) > high {
            high = self.f32(p14 + field::Vec4_y);
        }
        if self.f32(q14 + field::Vec4_y) > high {
            high = self.f32(q14 + field::Vec4_y);
        }
        if self.f32(r14 + field::Vec4_y) > high {
            high = self.f32(r14 + field::Vec4_y);
        }
        if self.f32(p14 + field::Vec4_y) < low {
            low = self.f32(p14 + field::Vec4_y);
        }
        if self.f32(q14 + field::Vec4_y) < low {
            low = self.f32(q14 + field::Vec4_y);
        }
        if self.f32(r14 + field::Vec4_y) < low {
            low = self.f32(r14 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag14 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p14);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag14 + field::Local_value),
        );
        dest14 = face + field::Triangle_b;
        self.storeVector(dest14, q14);
        dest14 = face + field::Triangle_c;
        self.storeVector(dest14, r14);
        self.triangleNormal(face + field::Triangle_normal, p14, q14, r14);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p14),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p15, 16);
        self.put_f32(p15 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p15 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            p15 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q15, 16);
        self.put_f32(
            q15 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q15 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q15 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r15, 16);
        self.put_f32(
            r15 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r15 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r15 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p15 + field::Vec4_y) > high {
            high = self.f32(p15 + field::Vec4_y);
        }
        if self.f32(q15 + field::Vec4_y) > high {
            high = self.f32(q15 + field::Vec4_y);
        }
        if self.f32(r15 + field::Vec4_y) > high {
            high = self.f32(r15 + field::Vec4_y);
        }
        if self.f32(p15 + field::Vec4_y) < low {
            low = self.f32(p15 + field::Vec4_y);
        }
        if self.f32(q15 + field::Vec4_y) < low {
            low = self.f32(q15 + field::Vec4_y);
        }
        if self.f32(r15 + field::Vec4_y) < low {
            low = self.f32(r15 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag15 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p15);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag15 + field::Local_value),
        );
        dest15 = face + field::Triangle_b;
        self.storeVector(dest15, q15);
        dest15 = face + field::Triangle_c;
        self.storeVector(dest15, r15);
        self.triangleNormal(face + field::Triangle_normal, p15, q15, r15);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p15),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p16, 16);
        self.put_f32(p16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p16 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            p16 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(q16, 16);
        self.put_f32(q16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q16 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q16 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r16, 16);
        self.put_f32(
            r16 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r16 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r16 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p16 + field::Vec4_y) > high {
            high = self.f32(p16 + field::Vec4_y);
        }
        if self.f32(q16 + field::Vec4_y) > high {
            high = self.f32(q16 + field::Vec4_y);
        }
        if self.f32(r16 + field::Vec4_y) > high {
            high = self.f32(r16 + field::Vec4_y);
        }
        if self.f32(p16 + field::Vec4_y) < low {
            low = self.f32(p16 + field::Vec4_y);
        }
        if self.f32(q16 + field::Vec4_y) < low {
            low = self.f32(q16 + field::Vec4_y);
        }
        if self.f32(r16 + field::Vec4_y) < low {
            low = self.f32(r16 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag16 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p16);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag16 + field::Local_value),
        );
        dest16 = face + field::Triangle_b;
        self.storeVector(dest16, q16);
        dest16 = face + field::Triangle_c;
        self.storeVector(dest16, r16);
        self.triangleNormal(face + field::Triangle_normal, p16, q16, r16);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p16),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p17, 16);
        self.put_f32(p17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p17 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p17 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q17, 16);
        self.put_f32(q17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q17 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q17 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r17, 16);
        self.put_f32(r17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r17 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r17 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p17 + field::Vec4_y) > high {
            high = self.f32(p17 + field::Vec4_y);
        }
        if self.f32(q17 + field::Vec4_y) > high {
            high = self.f32(q17 + field::Vec4_y);
        }
        if self.f32(r17 + field::Vec4_y) > high {
            high = self.f32(r17 + field::Vec4_y);
        }
        if self.f32(p17 + field::Vec4_y) < low {
            low = self.f32(p17 + field::Vec4_y);
        }
        if self.f32(q17 + field::Vec4_y) < low {
            low = self.f32(q17 + field::Vec4_y);
        }
        if self.f32(r17 + field::Vec4_y) < low {
            low = self.f32(r17 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag17 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p17);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag17 + field::Local_value),
        );
        dest17 = face + field::Triangle_b;
        self.storeVector(dest17, q17);
        dest17 = face + field::Triangle_c;
        self.storeVector(dest17, r17);
        self.triangleNormal(face + field::Triangle_normal, p17, q17, r17);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p17),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p18, 16);
        self.put_f32(p18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p18 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q18, 16);
        self.put_f32(q18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q18 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r18, 16);
        self.put_f32(r18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r18 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r18 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p18 + field::Vec4_y) > high {
            high = self.f32(p18 + field::Vec4_y);
        }
        if self.f32(q18 + field::Vec4_y) > high {
            high = self.f32(q18 + field::Vec4_y);
        }
        if self.f32(r18 + field::Vec4_y) > high {
            high = self.f32(r18 + field::Vec4_y);
        }
        if self.f32(p18 + field::Vec4_y) < low {
            low = self.f32(p18 + field::Vec4_y);
        }
        if self.f32(q18 + field::Vec4_y) < low {
            low = self.f32(q18 + field::Vec4_y);
        }
        if self.f32(r18 + field::Vec4_y) < low {
            low = self.f32(r18 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag18 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p18);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag18 + field::Local_value),
        );
        dest18 = face + field::Triangle_b;
        self.storeVector(dest18, q18);
        dest18 = face + field::Triangle_c;
        self.storeVector(dest18, r18);
        self.triangleNormal(face + field::Triangle_normal, p18, q18, r18);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p18),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p19, 16);
        self.put_f32(
            p19 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            p19 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p19 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q19, 16);
        self.put_f32(
            q19 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q19 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q19 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r19, 16);
        self.put_f32(
            r19 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r19 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r19 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p19 + field::Vec4_y) > high {
            high = self.f32(p19 + field::Vec4_y);
        }
        if self.f32(q19 + field::Vec4_y) > high {
            high = self.f32(q19 + field::Vec4_y);
        }
        if self.f32(r19 + field::Vec4_y) > high {
            high = self.f32(r19 + field::Vec4_y);
        }
        if self.f32(p19 + field::Vec4_y) < low {
            low = self.f32(p19 + field::Vec4_y);
        }
        if self.f32(q19 + field::Vec4_y) < low {
            low = self.f32(q19 + field::Vec4_y);
        }
        if self.f32(r19 + field::Vec4_y) < low {
            low = self.f32(r19 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag19 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p19);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag19 + field::Local_value),
        );
        dest19 = face + field::Triangle_b;
        self.storeVector(dest19, q19);
        dest19 = face + field::Triangle_c;
        self.storeVector(dest19, r19);
        self.triangleNormal(face + field::Triangle_normal, p19, q19, r19);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p19),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p20, 16);
        self.put_f32(
            p20 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            p20 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q20, 16);
        self.put_f32(
            q20 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q20 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q20 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r20, 16);
        self.put_f32(
            r20 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r20 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p20 + field::Vec4_y) > high {
            high = self.f32(p20 + field::Vec4_y);
        }
        if self.f32(q20 + field::Vec4_y) > high {
            high = self.f32(q20 + field::Vec4_y);
        }
        if self.f32(r20 + field::Vec4_y) > high {
            high = self.f32(r20 + field::Vec4_y);
        }
        if self.f32(p20 + field::Vec4_y) < low {
            low = self.f32(p20 + field::Vec4_y);
        }
        if self.f32(q20 + field::Vec4_y) < low {
            low = self.f32(q20 + field::Vec4_y);
        }
        if self.f32(r20 + field::Vec4_y) < low {
            low = self.f32(r20 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag20 + field::Local_bits, 0x840000);
        self.storeVector(face + field::Triangle_a, p20);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag20 + field::Local_value),
        );
        dest20 = face + field::Triangle_b;
        self.storeVector(dest20, q20);
        dest20 = face + field::Triangle_c;
        self.storeVector(dest20, r20);
        self.triangleNormal(face + field::Triangle_normal, p20, q20, r20);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p20),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p21, 16);
        self.put_f32(p21 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q21, 16);
        self.put_f32(
            q21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q21 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r21, 16);
        self.put_f32(
            r21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p21 + field::Vec4_y) > high {
            high = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) > high {
            high = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) > high {
            high = self.f32(r21 + field::Vec4_y);
        }
        if self.f32(p21 + field::Vec4_y) < low {
            low = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) < low {
            low = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) < low {
            low = self.f32(r21 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag21 + field::Local_bits, (0x620000 | roofMaterial) as u32);
        self.storeVector(face + field::Triangle_a, p21);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag21 + field::Local_value),
        );
        dest21 = face + field::Triangle_b;
        self.storeVector(dest21, q21);
        dest21 = face + field::Triangle_c;
        self.storeVector(dest21, r21);
        self.triangleNormal(face + field::Triangle_normal, p21, q21, r21);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p21),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p22, 16);
        self.put_f32(p22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p22 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q22, 16);
        self.put_f32(q22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r22, 16);
        self.put_f32(
            r22 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p22 + field::Vec4_y) > high {
            high = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) > high {
            high = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) > high {
            high = self.f32(r22 + field::Vec4_y);
        }
        if self.f32(p22 + field::Vec4_y) < low {
            low = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) < low {
            low = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) < low {
            low = self.f32(r22 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag22 + field::Local_bits, (0x620000 | roofMaterial) as u32);
        self.storeVector(face + field::Triangle_a, p22);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag22 + field::Local_value),
        );
        dest22 = face + field::Triangle_b;
        self.storeVector(dest22, q22);
        dest22 = face + field::Triangle_c;
        self.storeVector(dest22, r22);
        self.triangleNormal(face + field::Triangle_normal, p22, q22, r22);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p22),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p23, 16);
        self.put_f32(p23 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p23 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p23 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q23, 16);
        self.put_f32(
            q23 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q23 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q23 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r23, 16);
        self.put_f32(
            r23 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r23 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r23 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p23 + field::Vec4_y) > high {
            high = self.f32(p23 + field::Vec4_y);
        }
        if self.f32(q23 + field::Vec4_y) > high {
            high = self.f32(q23 + field::Vec4_y);
        }
        if self.f32(r23 + field::Vec4_y) > high {
            high = self.f32(r23 + field::Vec4_y);
        }
        if self.f32(p23 + field::Vec4_y) < low {
            low = self.f32(p23 + field::Vec4_y);
        }
        if self.f32(q23 + field::Vec4_y) < low {
            low = self.f32(q23 + field::Vec4_y);
        }
        if self.f32(r23 + field::Vec4_y) < low {
            low = self.f32(r23 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag23 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p23);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag23 + field::Local_value),
        );
        dest23 = face + field::Triangle_b;
        self.storeVector(dest23, q23);
        dest23 = face + field::Triangle_c;
        self.storeVector(dest23, r23);
        self.triangleNormal(face + field::Triangle_normal, p23, q23, r23);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p23),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p24, 16);
        self.put_f32(p24 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p24 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p24 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q24, 16);
        self.put_f32(
            q24 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q24 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q24 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r24, 16);
        self.put_f32(r24 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r24 + field::Vec4_y,
            ((-300) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r24 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p24 + field::Vec4_y) > high {
            high = self.f32(p24 + field::Vec4_y);
        }
        if self.f32(q24 + field::Vec4_y) > high {
            high = self.f32(q24 + field::Vec4_y);
        }
        if self.f32(r24 + field::Vec4_y) > high {
            high = self.f32(r24 + field::Vec4_y);
        }
        if self.f32(p24 + field::Vec4_y) < low {
            low = self.f32(p24 + field::Vec4_y);
        }
        if self.f32(q24 + field::Vec4_y) < low {
            low = self.f32(q24 + field::Vec4_y);
        }
        if self.f32(r24 + field::Vec4_y) < low {
            low = self.f32(r24 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag24 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p24);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag24 + field::Local_value),
        );
        dest24 = face + field::Triangle_b;
        self.storeVector(dest24, q24);
        dest24 = face + field::Triangle_c;
        self.storeVector(dest24, r24);
        self.triangleNormal(face + field::Triangle_normal, p24, q24, r24);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p24),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildSplitSlabs(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(1552);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut roofMaterial: i32 = 0;
        let mut group: i32 = 0;
        let hidden = locals.at(0);
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(16);
        let q = locals.at(32);
        let r = locals.at(48);
        let tag = locals.at(64);
        let mut dest: i32 = 0;
        let p2 = locals.at(80);
        let q2 = locals.at(96);
        let r2 = locals.at(112);
        let tag2 = locals.at(128);
        let mut dest2: i32 = 0;
        let p3 = locals.at(144);
        let q3 = locals.at(160);
        let r3 = locals.at(176);
        let tag3 = locals.at(192);
        let mut dest3: i32 = 0;
        let p4 = locals.at(208);
        let q4 = locals.at(224);
        let r4 = locals.at(240);
        let tag4 = locals.at(256);
        let mut dest4: i32 = 0;
        let p5 = locals.at(272);
        let q5 = locals.at(288);
        let r5 = locals.at(304);
        let tag5 = locals.at(320);
        let mut dest5: i32 = 0;
        let p6 = locals.at(336);
        let q6 = locals.at(352);
        let r6 = locals.at(368);
        let tag6 = locals.at(384);
        let mut dest6: i32 = 0;
        let p7 = locals.at(400);
        let q7 = locals.at(416);
        let r7 = locals.at(432);
        let tag7 = locals.at(448);
        let mut dest7: i32 = 0;
        let p8 = locals.at(464);
        let q8 = locals.at(480);
        let r8 = locals.at(496);
        let tag8 = locals.at(512);
        let mut dest8: i32 = 0;
        let p9 = locals.at(528);
        let q9 = locals.at(544);
        let r9 = locals.at(560);
        let tag9 = locals.at(576);
        let mut dest9: i32 = 0;
        let p10 = locals.at(592);
        let q10 = locals.at(608);
        let r10 = locals.at(624);
        let tag10 = locals.at(640);
        let mut dest10: i32 = 0;
        let p11 = locals.at(656);
        let q11 = locals.at(672);
        let r11 = locals.at(688);
        let tag11 = locals.at(704);
        let mut dest11: i32 = 0;
        let p12 = locals.at(720);
        let q12 = locals.at(736);
        let r12 = locals.at(752);
        let tag12 = locals.at(768);
        let mut dest12: i32 = 0;
        let p13 = locals.at(784);
        let q13 = locals.at(800);
        let r13 = locals.at(816);
        let tag13 = locals.at(832);
        let mut dest13: i32 = 0;
        let p14 = locals.at(848);
        let q14 = locals.at(864);
        let r14 = locals.at(880);
        let tag14 = locals.at(896);
        let mut dest14: i32 = 0;
        let p15 = locals.at(912);
        let q15 = locals.at(928);
        let r15 = locals.at(944);
        let tag15 = locals.at(960);
        let mut dest15: i32 = 0;
        let p16 = locals.at(976);
        let q16 = locals.at(992);
        let r16 = locals.at(1008);
        let tag16 = locals.at(1024);
        let mut dest16: i32 = 0;
        let p17 = locals.at(1040);
        let q17 = locals.at(1056);
        let r17 = locals.at(1072);
        let tag17 = locals.at(1088);
        let mut dest17: i32 = 0;
        let p18 = locals.at(1104);
        let q18 = locals.at(1120);
        let r18 = locals.at(1136);
        let tag18 = locals.at(1152);
        let mut dest18: i32 = 0;
        let p19 = locals.at(1168);
        let q19 = locals.at(1184);
        let r19 = locals.at(1200);
        let tag19 = locals.at(1216);
        let mut dest19: i32 = 0;
        let p20 = locals.at(1232);
        let q20 = locals.at(1248);
        let r20 = locals.at(1264);
        let tag20 = locals.at(1280);
        let mut dest20: i32 = 0;
        let p21 = locals.at(1296);
        let q21 = locals.at(1312);
        let r21 = locals.at(1328);
        let tag21 = locals.at(1344);
        let mut dest21: i32 = 0;
        let p22 = locals.at(1360);
        let q22 = locals.at(1376);
        let r22 = locals.at(1392);
        let tag22 = locals.at(1408);
        let mut dest22: i32 = 0;
        let p23 = locals.at(1424);
        let q23 = locals.at(1440);
        let r23 = locals.at(1456);
        let tag23 = locals.at(1472);
        let mut dest23: i32 = 0;
        let p24 = locals.at(1488);
        let q24 = locals.at(1504);
        let r24 = locals.at(1520);
        let tag24 = locals.at(1536);
        let mut dest24: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        roofMaterial = (((flags as u32) & 0xff000000) as u32).wrapping_shr(16) as i32;
        group = 0;
        count = 0;
        self.clearBytes(hidden, 16);
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if (roofMaterial & 0xf000) != 0 {
            roofMaterial = roofMaterial & 4095;
            roofMaterial = roofMaterial | 0x4000000;
        }
        count = count + 8;
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count + 4;
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count + 4;
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count + 4;
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count + 4;
        }
        if (self.f32(sides + field::SideHeights_north) > 9000.0f32)
            && (self.f32(sides + field::SideHeights_north) < 9990.0f32)
        {
            count = count - 2;
            self.put_i32(hidden + field::HiddenSides_north, 1);
            {
                let place = sides + field::SideHeights_north;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if (self.f32(sides + field::SideHeights_east) > 9000.0f32)
            && (self.f32(sides + field::SideHeights_east) < 9990.0f32)
        {
            count = count - 2;
            self.put_i32(hidden + field::HiddenSides_east, 1);
            {
                let place = sides + field::SideHeights_east;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if (self.f32(sides + field::SideHeights_south) > 9000.0f32)
            && (self.f32(sides + field::SideHeights_south) < 9990.0f32)
        {
            count = count - 2;
            self.put_i32(hidden + field::HiddenSides_south, 1);
            {
                let place = sides + field::SideHeights_south;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if (self.f32(sides + field::SideHeights_west) > 9000.0f32)
            && (self.f32(sides + field::SideHeights_west) < 9990.0f32)
        {
            count = count - 2;
            self.put_i32(hidden + field::HiddenSides_west, 1);
            {
                let place = sides + field::SideHeights_west;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if (self.f32(sides + field::SideHeights_south) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_south) != 0)
        {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_south) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_south) != 0)
        {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(
                q2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q2 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r2 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_north) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_north) != 0)
        {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q3 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r3 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_north) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_north) != 0)
        {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q4 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(
                r4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r4 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_east) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_east) != 0)
        {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q5 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r5 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_east) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_east) != 0)
        {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q6 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r6 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_west) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_west) != 0)
        {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q7 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r7 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
            count = count.wrapping_add(1);
        }
        if (self.f32(sides + field::SideHeights_west) != 0.0f32)
            && !(self.i32(hidden + field::HiddenSides_west) != 0)
        {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q8 + field::Vec4_y,
                -100.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r8 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_i32(
                data::meshIndices + self.i32(data::meshIndexCount) * 4,
                count,
            );
            self.put_i32(
                data::meshIndexCount,
                self.i32(data::meshIndexCount).wrapping_add(1),
            );
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag9 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            -100.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag10 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r11 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag11 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(r12 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(
            data::meshIndices + self.i32(data::meshIndexCount) * 4,
            count,
        );
        self.put_i32(
            data::meshIndexCount,
            self.i32(data::meshIndexCount).wrapping_add(1),
        );
        self.put_u32(tag12 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        count = count.wrapping_add(1);
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p13, 16);
            self.put_f32(p13 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p13 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q13, 16);
            self.put_f32(
                q13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q13 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r13, 16);
            self.put_f32(
                r13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r13 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p13 + field::Vec4_y) > high {
                high = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) > high {
                high = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) > high {
                high = self.f32(r13 + field::Vec4_y);
            }
            if self.f32(p13 + field::Vec4_y) < low {
                low = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) < low {
                low = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) < low {
                low = self.f32(r13 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag13 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p13);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag13 + field::Local_value),
            );
            dest13 = face + field::Triangle_b;
            self.storeVector(dest13, q13);
            dest13 = face + field::Triangle_c;
            self.storeVector(dest13, r13);
            self.triangleNormal(face + field::Triangle_normal, p13, q13, r13);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p13),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p14, 16);
            self.put_f32(p14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p14 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q14, 16);
            self.put_f32(
                q14 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q14 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r14, 16);
            self.put_f32(r14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r14 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p14 + field::Vec4_y) > high {
                high = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) > high {
                high = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) > high {
                high = self.f32(r14 + field::Vec4_y);
            }
            if self.f32(p14 + field::Vec4_y) < low {
                low = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) < low {
                low = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) < low {
                low = self.f32(r14 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag14 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p14);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag14 + field::Local_value),
            );
            dest14 = face + field::Triangle_b;
            self.storeVector(dest14, q14);
            dest14 = face + field::Triangle_c;
            self.storeVector(dest14, r14);
            self.triangleNormal(face + field::Triangle_normal, p14, q14, r14);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p14),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p15, 16);
            self.put_f32(p15 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p15 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q15, 16);
            self.put_f32(
                q15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q15 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r15, 16);
            self.put_f32(
                r15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r15 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p15 + field::Vec4_y) > high {
                high = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) > high {
                high = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) > high {
                high = self.f32(r15 + field::Vec4_y);
            }
            if self.f32(p15 + field::Vec4_y) < low {
                low = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) < low {
                low = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) < low {
                low = self.f32(r15 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag15 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p15);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag15 + field::Local_value),
            );
            dest15 = face + field::Triangle_b;
            self.storeVector(dest15, q15);
            dest15 = face + field::Triangle_c;
            self.storeVector(dest15, r15);
            self.triangleNormal(face + field::Triangle_normal, p15, q15, r15);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p15),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p16, 16);
            self.put_f32(p16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p16 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q16, 16);
            self.put_f32(q16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q16 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r16, 16);
            self.put_f32(
                r16 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r16 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p16 + field::Vec4_y) > high {
                high = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) > high {
                high = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) > high {
                high = self.f32(r16 + field::Vec4_y);
            }
            if self.f32(p16 + field::Vec4_y) < low {
                low = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) < low {
                low = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) < low {
                low = self.f32(r16 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag16 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p16);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag16 + field::Local_value),
            );
            dest16 = face + field::Triangle_b;
            self.storeVector(dest16, q16);
            dest16 = face + field::Triangle_c;
            self.storeVector(dest16, r16);
            self.triangleNormal(face + field::Triangle_normal, p16, q16, r16);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p16),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p17, 16);
            self.put_f32(p17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p17 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p17 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q17, 16);
            self.put_f32(q17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q17 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r17, 16);
            self.put_f32(r17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r17 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p17 + field::Vec4_y) > high {
                high = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) > high {
                high = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) > high {
                high = self.f32(r17 + field::Vec4_y);
            }
            if self.f32(p17 + field::Vec4_y) < low {
                low = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) < low {
                low = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) < low {
                low = self.f32(r17 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag17 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p17);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag17 + field::Local_value),
            );
            dest17 = face + field::Triangle_b;
            self.storeVector(dest17, q17);
            dest17 = face + field::Triangle_c;
            self.storeVector(dest17, r17);
            self.triangleNormal(face + field::Triangle_normal, p17, q17, r17);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p17),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p18, 16);
            self.put_f32(p18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p18 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q18, 16);
            self.put_f32(q18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q18 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r18, 16);
            self.put_f32(r18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r18 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r18 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p18 + field::Vec4_y) > high {
                high = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) > high {
                high = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) > high {
                high = self.f32(r18 + field::Vec4_y);
            }
            if self.f32(p18 + field::Vec4_y) < low {
                low = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) < low {
                low = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) < low {
                low = self.f32(r18 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag18 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p18);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag18 + field::Local_value),
            );
            dest18 = face + field::Triangle_b;
            self.storeVector(dest18, q18);
            dest18 = face + field::Triangle_c;
            self.storeVector(dest18, r18);
            self.triangleNormal(face + field::Triangle_normal, p18, q18, r18);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p18),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p19, 16);
            self.put_f32(
                p19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p19 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p19 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q19, 16);
            self.put_f32(
                q19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q19 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r19, 16);
            self.put_f32(
                r19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r19 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p19 + field::Vec4_y) > high {
                high = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) > high {
                high = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) > high {
                high = self.f32(r19 + field::Vec4_y);
            }
            if self.f32(p19 + field::Vec4_y) < low {
                low = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) < low {
                low = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) < low {
                low = self.f32(r19 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag19 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p19);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag19 + field::Local_value),
            );
            dest19 = face + field::Triangle_b;
            self.storeVector(dest19, q19);
            dest19 = face + field::Triangle_c;
            self.storeVector(dest19, r19);
            self.triangleNormal(face + field::Triangle_normal, p19, q19, r19);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p19),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p20, 16);
            self.put_f32(
                p20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p20 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q20, 16);
            self.put_f32(
                q20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q20 + field::Vec4_y,
                -600.0f32 + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q20 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r20, 16);
            self.put_f32(
                r20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r20 + field::Vec4_y,
                ((-500) as f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p20 + field::Vec4_y) > high {
                high = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) > high {
                high = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) > high {
                high = self.f32(r20 + field::Vec4_y);
            }
            if self.f32(p20 + field::Vec4_y) < low {
                low = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) < low {
                low = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) < low {
                low = self.f32(r20 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag20 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p20);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag20 + field::Local_value),
            );
            dest20 = face + field::Triangle_b;
            self.storeVector(dest20, q20);
            dest20 = face + field::Triangle_c;
            self.storeVector(dest20, r20);
            self.triangleNormal(face + field::Triangle_normal, p20, q20, r20);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p20),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p21, 16);
        self.put_f32(p21 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q21, 16);
        self.put_f32(
            q21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q21 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r21, 16);
        self.put_f32(
            r21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r21 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p21 + field::Vec4_y) > high {
            high = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) > high {
            high = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) > high {
            high = self.f32(r21 + field::Vec4_y);
        }
        if self.f32(p21 + field::Vec4_y) < low {
            low = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) < low {
            low = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) < low {
            low = self.f32(r21 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag21 + field::Local_bits, (0x620000 | roofMaterial) as u32);
        self.storeVector(face + field::Triangle_a, p21);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag21 + field::Local_value),
        );
        dest21 = face + field::Triangle_b;
        self.storeVector(dest21, q21);
        dest21 = face + field::Triangle_c;
        self.storeVector(dest21, r21);
        self.triangleNormal(face + field::Triangle_normal, p21, q21, r21);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p21),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p22, 16);
        self.put_f32(p22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p22 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q22, 16);
        self.put_f32(q22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r22, 16);
        self.put_f32(
            r22 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r22 + field::Vec4_y,
            -600.0f32 + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p22 + field::Vec4_y) > high {
            high = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) > high {
            high = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) > high {
            high = self.f32(r22 + field::Vec4_y);
        }
        if self.f32(p22 + field::Vec4_y) < low {
            low = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) < low {
            low = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) < low {
            low = self.f32(r22 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag22 + field::Local_bits, (0x620000 | roofMaterial) as u32);
        self.storeVector(face + field::Triangle_a, p22);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag22 + field::Local_value),
        );
        dest22 = face + field::Triangle_b;
        self.storeVector(dest22, q22);
        dest22 = face + field::Triangle_c;
        self.storeVector(dest22, r22);
        self.triangleNormal(face + field::Triangle_normal, p22, q22, r22);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p22),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p23, 16);
        self.put_f32(p23 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p23 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p23 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q23, 16);
        self.put_f32(
            q23 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q23 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q23 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r23, 16);
        self.put_f32(
            r23 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r23 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r23 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p23 + field::Vec4_y) > high {
            high = self.f32(p23 + field::Vec4_y);
        }
        if self.f32(q23 + field::Vec4_y) > high {
            high = self.f32(q23 + field::Vec4_y);
        }
        if self.f32(r23 + field::Vec4_y) > high {
            high = self.f32(r23 + field::Vec4_y);
        }
        if self.f32(p23 + field::Vec4_y) < low {
            low = self.f32(p23 + field::Vec4_y);
        }
        if self.f32(q23 + field::Vec4_y) < low {
            low = self.f32(q23 + field::Vec4_y);
        }
        if self.f32(r23 + field::Vec4_y) < low {
            low = self.f32(r23 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag23 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p23);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag23 + field::Local_value),
        );
        dest23 = face + field::Triangle_b;
        self.storeVector(dest23, q23);
        dest23 = face + field::Triangle_c;
        self.storeVector(dest23, r23);
        self.triangleNormal(face + field::Triangle_normal, p23, q23, r23);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p23),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p24, 16);
        self.put_f32(p24 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p24 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p24 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q24, 16);
        self.put_f32(
            q24 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q24 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q24 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r24, 16);
        self.put_f32(r24 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r24 + field::Vec4_y,
            ((-500) as f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r24 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p24 + field::Vec4_y) > high {
            high = self.f32(p24 + field::Vec4_y);
        }
        if self.f32(q24 + field::Vec4_y) > high {
            high = self.f32(q24 + field::Vec4_y);
        }
        if self.f32(r24 + field::Vec4_y) > high {
            high = self.f32(r24 + field::Vec4_y);
        }
        if self.f32(p24 + field::Vec4_y) < low {
            low = self.f32(p24 + field::Vec4_y);
        }
        if self.f32(q24 + field::Vec4_y) < low {
            low = self.f32(q24 + field::Vec4_y);
        }
        if self.f32(r24 + field::Vec4_y) < low {
            low = self.f32(r24 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag24 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p24);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag24 + field::Local_value),
        );
        dest24 = face + field::Triangle_b;
        self.storeVector(dest24, q24);
        dest24 = face + field::Triangle_c;
        self.storeVector(dest24, r24);
        self.triangleNormal(face + field::Triangle_normal, p24, q24, r24);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p24),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildCappedBlock(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(1424);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let hidden = locals.at(0);
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(16);
        let q = locals.at(32);
        let r = locals.at(48);
        let tag = locals.at(64);
        let mut dest: i32 = 0;
        let p2 = locals.at(80);
        let q2 = locals.at(96);
        let r2 = locals.at(112);
        let tag2 = locals.at(128);
        let mut dest2: i32 = 0;
        let p3 = locals.at(144);
        let q3 = locals.at(160);
        let r3 = locals.at(176);
        let tag3 = locals.at(192);
        let mut dest3: i32 = 0;
        let p4 = locals.at(208);
        let q4 = locals.at(224);
        let r4 = locals.at(240);
        let tag4 = locals.at(256);
        let mut dest4: i32 = 0;
        let p5 = locals.at(272);
        let q5 = locals.at(288);
        let r5 = locals.at(304);
        let tag5 = locals.at(320);
        let mut dest5: i32 = 0;
        let p6 = locals.at(336);
        let q6 = locals.at(352);
        let r6 = locals.at(368);
        let tag6 = locals.at(384);
        let mut dest6: i32 = 0;
        let p7 = locals.at(400);
        let q7 = locals.at(416);
        let r7 = locals.at(432);
        let tag7 = locals.at(448);
        let mut dest7: i32 = 0;
        let p8 = locals.at(464);
        let q8 = locals.at(480);
        let r8 = locals.at(496);
        let tag8 = locals.at(512);
        let mut dest8: i32 = 0;
        let p9 = locals.at(528);
        let q9 = locals.at(544);
        let r9 = locals.at(560);
        let tag9 = locals.at(576);
        let mut dest9: i32 = 0;
        let p10 = locals.at(592);
        let q10 = locals.at(608);
        let r10 = locals.at(624);
        let tag10 = locals.at(640);
        let mut dest10: i32 = 0;
        let p11 = locals.at(656);
        let q11 = locals.at(672);
        let r11 = locals.at(688);
        let tag11 = locals.at(704);
        let mut dest11: i32 = 0;
        let p12 = locals.at(720);
        let q12 = locals.at(736);
        let r12 = locals.at(752);
        let tag12 = locals.at(768);
        let mut dest12: i32 = 0;
        let p13 = locals.at(784);
        let q13 = locals.at(800);
        let r13 = locals.at(816);
        let tag13 = locals.at(832);
        let mut dest13: i32 = 0;
        let p14 = locals.at(848);
        let q14 = locals.at(864);
        let r14 = locals.at(880);
        let tag14 = locals.at(896);
        let mut dest14: i32 = 0;
        let p15 = locals.at(912);
        let q15 = locals.at(928);
        let r15 = locals.at(944);
        let tag15 = locals.at(960);
        let mut dest15: i32 = 0;
        let p16 = locals.at(976);
        let q16 = locals.at(992);
        let r16 = locals.at(1008);
        let tag16 = locals.at(1024);
        let mut dest16: i32 = 0;
        let p17 = locals.at(1040);
        let q17 = locals.at(1056);
        let r17 = locals.at(1072);
        let tag17 = locals.at(1088);
        let mut dest17: i32 = 0;
        let p18 = locals.at(1104);
        let q18 = locals.at(1120);
        let r18 = locals.at(1136);
        let tag18 = locals.at(1152);
        let mut dest18: i32 = 0;
        let p19 = locals.at(1168);
        let q19 = locals.at(1184);
        let r19 = locals.at(1200);
        let tag19 = locals.at(1216);
        let mut dest19: i32 = 0;
        let p20 = locals.at(1232);
        let q20 = locals.at(1248);
        let r20 = locals.at(1264);
        let tag20 = locals.at(1280);
        let mut dest20: i32 = 0;
        let p21 = locals.at(1296);
        let q21 = locals.at(1312);
        let r21 = locals.at(1328);
        let tag21 = locals.at(1344);
        let mut dest21: i32 = 0;
        let p22 = locals.at(1360);
        let q22 = locals.at(1376);
        let r22 = locals.at(1392);
        let tag22 = locals.at(1408);
        let mut dest22: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        group = 0;
        self.clearBytes(hidden, 16);
        count = 12;
        if self.f32(sides + field::SideHeights_north) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_north, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_north;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_east) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_east, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_east;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_south) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_south, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_south;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_west) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_west, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_west;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count + 2;
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count + 2;
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count + 2;
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count + 2;
        }
        count = count + 2;
        count = count + 2;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if !(self.i32(hidden + field::HiddenSides_north) != 0) {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_north) != 0) {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(
                q2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q2 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r2 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_south) != 0) {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p3 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q3 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r3 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_south) != 0) {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q4 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(
                r4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r4 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_west) != 0) {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p5 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q5 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r5 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_west) != 0) {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q6 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r6 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_east) != 0) {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p7 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q7 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r7 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_east) != 0) {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q8 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r8 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_u32(tag9 + field::Local_bits, 0x620000);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_u32(tag10 + field::Local_bits, 0x620000);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_u32(tag11 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_u32(tag12 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p13, 16);
            self.put_f32(p13 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p13 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q13, 16);
            self.put_f32(
                q13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q13 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r13, 16);
            self.put_f32(
                r13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r13 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p13 + field::Vec4_y) > high {
                high = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) > high {
                high = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) > high {
                high = self.f32(r13 + field::Vec4_y);
            }
            if self.f32(p13 + field::Vec4_y) < low {
                low = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) < low {
                low = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) < low {
                low = self.f32(r13 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag13 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p13);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag13 + field::Local_value),
            );
            dest13 = face + field::Triangle_b;
            self.storeVector(dest13, q13);
            dest13 = face + field::Triangle_c;
            self.storeVector(dest13, r13);
            self.triangleNormal(face + field::Triangle_normal, p13, q13, r13);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p13),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p14, 16);
            self.put_f32(p14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p14 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q14, 16);
            self.put_f32(q14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q14 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r14, 16);
            self.put_f32(
                r14 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r14 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p14 + field::Vec4_y) > high {
                high = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) > high {
                high = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) > high {
                high = self.f32(r14 + field::Vec4_y);
            }
            if self.f32(p14 + field::Vec4_y) < low {
                low = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) < low {
                low = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) < low {
                low = self.f32(r14 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag14 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p14);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag14 + field::Local_value),
            );
            dest14 = face + field::Triangle_b;
            self.storeVector(dest14, q14);
            dest14 = face + field::Triangle_c;
            self.storeVector(dest14, r14);
            self.triangleNormal(face + field::Triangle_normal, p14, q14, r14);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p14),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p15, 16);
            self.put_f32(p15 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p15 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q15, 16);
            self.put_f32(
                q15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q15 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r15, 16);
            self.put_f32(
                r15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r15 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p15 + field::Vec4_y) > high {
                high = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) > high {
                high = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) > high {
                high = self.f32(r15 + field::Vec4_y);
            }
            if self.f32(p15 + field::Vec4_y) < low {
                low = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) < low {
                low = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) < low {
                low = self.f32(r15 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag15 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p15);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag15 + field::Local_value),
            );
            dest15 = face + field::Triangle_b;
            self.storeVector(dest15, q15);
            dest15 = face + field::Triangle_c;
            self.storeVector(dest15, r15);
            self.triangleNormal(face + field::Triangle_normal, p15, q15, r15);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p15),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p16, 16);
            self.put_f32(p16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p16 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q16, 16);
            self.put_f32(
                q16 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q16 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r16, 16);
            self.put_f32(r16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r16 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p16 + field::Vec4_y) > high {
                high = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) > high {
                high = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) > high {
                high = self.f32(r16 + field::Vec4_y);
            }
            if self.f32(p16 + field::Vec4_y) < low {
                low = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) < low {
                low = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) < low {
                low = self.f32(r16 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag16 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p16);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag16 + field::Local_value),
            );
            dest16 = face + field::Triangle_b;
            self.storeVector(dest16, q16);
            dest16 = face + field::Triangle_c;
            self.storeVector(dest16, r16);
            self.triangleNormal(face + field::Triangle_normal, p16, q16, r16);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p16),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p17, 16);
            self.put_f32(p17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p17 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p17 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q17, 16);
            self.put_f32(q17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q17 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r17, 16);
            self.put_f32(r17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r17 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p17 + field::Vec4_y) > high {
                high = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) > high {
                high = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) > high {
                high = self.f32(r17 + field::Vec4_y);
            }
            if self.f32(p17 + field::Vec4_y) < low {
                low = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) < low {
                low = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) < low {
                low = self.f32(r17 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag17 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p17);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag17 + field::Local_value),
            );
            dest17 = face + field::Triangle_b;
            self.storeVector(dest17, q17);
            dest17 = face + field::Triangle_c;
            self.storeVector(dest17, r17);
            self.triangleNormal(face + field::Triangle_normal, p17, q17, r17);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p17),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p18, 16);
            self.put_f32(p18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p18 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q18, 16);
            self.put_f32(q18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q18 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q18 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r18, 16);
            self.put_f32(r18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r18 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p18 + field::Vec4_y) > high {
                high = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) > high {
                high = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) > high {
                high = self.f32(r18 + field::Vec4_y);
            }
            if self.f32(p18 + field::Vec4_y) < low {
                low = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) < low {
                low = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) < low {
                low = self.f32(r18 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag18 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p18);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag18 + field::Local_value),
            );
            dest18 = face + field::Triangle_b;
            self.storeVector(dest18, q18);
            dest18 = face + field::Triangle_c;
            self.storeVector(dest18, r18);
            self.triangleNormal(face + field::Triangle_normal, p18, q18, r18);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p18),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p19, 16);
            self.put_f32(
                p19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p19 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p19 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q19, 16);
            self.put_f32(
                q19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q19 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r19, 16);
            self.put_f32(
                r19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r19 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p19 + field::Vec4_y) > high {
                high = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) > high {
                high = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) > high {
                high = self.f32(r19 + field::Vec4_y);
            }
            if self.f32(p19 + field::Vec4_y) < low {
                low = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) < low {
                low = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) < low {
                low = self.f32(r19 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag19 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p19);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag19 + field::Local_value),
            );
            dest19 = face + field::Triangle_b;
            self.storeVector(dest19, q19);
            dest19 = face + field::Triangle_c;
            self.storeVector(dest19, r19);
            self.triangleNormal(face + field::Triangle_normal, p19, q19, r19);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p19),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p20, 16);
            self.put_f32(
                p20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p20 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q20, 16);
            self.put_f32(
                q20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q20 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r20, 16);
            self.put_f32(
                r20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r20 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r20 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p20 + field::Vec4_y) > high {
                high = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) > high {
                high = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) > high {
                high = self.f32(r20 + field::Vec4_y);
            }
            if self.f32(p20 + field::Vec4_y) < low {
                low = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) < low {
                low = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) < low {
                low = self.f32(r20 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag20 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p20);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag20 + field::Local_value),
            );
            dest20 = face + field::Triangle_b;
            self.storeVector(dest20, q20);
            dest20 = face + field::Triangle_c;
            self.storeVector(dest20, r20);
            self.triangleNormal(face + field::Triangle_normal, p20, q20, r20);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p20),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p21, 16);
        self.put_f32(p21 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q21, 16);
        self.put_f32(
            q21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q21 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r21, 16);
        self.put_f32(
            r21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p21 + field::Vec4_y) > high {
            high = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) > high {
            high = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) > high {
            high = self.f32(r21 + field::Vec4_y);
        }
        if self.f32(p21 + field::Vec4_y) < low {
            low = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) < low {
            low = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) < low {
            low = self.f32(r21 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag21 + field::Local_bits, (0x6a0000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p21);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag21 + field::Local_value),
        );
        dest21 = face + field::Triangle_b;
        self.storeVector(dest21, q21);
        dest21 = face + field::Triangle_c;
        self.storeVector(dest21, r21);
        self.triangleNormal(face + field::Triangle_normal, p21, q21, r21);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p21),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p22, 16);
        self.put_f32(p22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p22 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q22, 16);
        self.put_f32(q22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r22, 16);
        self.put_f32(
            r22 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p22 + field::Vec4_y) > high {
            high = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) > high {
            high = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) > high {
            high = self.f32(r22 + field::Vec4_y);
        }
        if self.f32(p22 + field::Vec4_y) < low {
            low = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) < low {
            low = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) < low {
            low = self.f32(r22 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag22 + field::Local_bits, (0x6a0000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p22);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag22 + field::Local_value),
        );
        dest22 = face + field::Triangle_b;
        self.storeVector(dest22, q22);
        dest22 = face + field::Triangle_c;
        self.storeVector(dest22, r22);
        self.triangleNormal(face + field::Triangle_normal, p22, q22, r22);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p22),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
    pub(crate) fn buildIndexedCap(
        &self,
        bounds: i32,
        flags: i32,
        sides: i32,
        size: i32,
        origin: i32,
        out: i32,
    ) {
        let locals = self.locals(1424);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut material: i32 = 0;
        let mut group: i32 = 0;
        let hidden = locals.at(0);
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let p = locals.at(16);
        let q = locals.at(32);
        let r = locals.at(48);
        let tag = locals.at(64);
        let mut dest: i32 = 0;
        let p2 = locals.at(80);
        let q2 = locals.at(96);
        let r2 = locals.at(112);
        let tag2 = locals.at(128);
        let mut dest2: i32 = 0;
        let p3 = locals.at(144);
        let q3 = locals.at(160);
        let r3 = locals.at(176);
        let tag3 = locals.at(192);
        let mut dest3: i32 = 0;
        let p4 = locals.at(208);
        let q4 = locals.at(224);
        let r4 = locals.at(240);
        let tag4 = locals.at(256);
        let mut dest4: i32 = 0;
        let p5 = locals.at(272);
        let q5 = locals.at(288);
        let r5 = locals.at(304);
        let tag5 = locals.at(320);
        let mut dest5: i32 = 0;
        let p6 = locals.at(336);
        let q6 = locals.at(352);
        let r6 = locals.at(368);
        let tag6 = locals.at(384);
        let mut dest6: i32 = 0;
        let p7 = locals.at(400);
        let q7 = locals.at(416);
        let r7 = locals.at(432);
        let tag7 = locals.at(448);
        let mut dest7: i32 = 0;
        let p8 = locals.at(464);
        let q8 = locals.at(480);
        let r8 = locals.at(496);
        let tag8 = locals.at(512);
        let mut dest8: i32 = 0;
        let p9 = locals.at(528);
        let q9 = locals.at(544);
        let r9 = locals.at(560);
        let tag9 = locals.at(576);
        let mut dest9: i32 = 0;
        let p10 = locals.at(592);
        let q10 = locals.at(608);
        let r10 = locals.at(624);
        let tag10 = locals.at(640);
        let mut dest10: i32 = 0;
        let p11 = locals.at(656);
        let q11 = locals.at(672);
        let r11 = locals.at(688);
        let tag11 = locals.at(704);
        let mut dest11: i32 = 0;
        let p12 = locals.at(720);
        let q12 = locals.at(736);
        let r12 = locals.at(752);
        let tag12 = locals.at(768);
        let mut dest12: i32 = 0;
        let p13 = locals.at(784);
        let q13 = locals.at(800);
        let r13 = locals.at(816);
        let tag13 = locals.at(832);
        let mut dest13: i32 = 0;
        let p14 = locals.at(848);
        let q14 = locals.at(864);
        let r14 = locals.at(880);
        let tag14 = locals.at(896);
        let mut dest14: i32 = 0;
        let p15 = locals.at(912);
        let q15 = locals.at(928);
        let r15 = locals.at(944);
        let tag15 = locals.at(960);
        let mut dest15: i32 = 0;
        let p16 = locals.at(976);
        let q16 = locals.at(992);
        let r16 = locals.at(1008);
        let tag16 = locals.at(1024);
        let mut dest16: i32 = 0;
        let p17 = locals.at(1040);
        let q17 = locals.at(1056);
        let r17 = locals.at(1072);
        let tag17 = locals.at(1088);
        let mut dest17: i32 = 0;
        let p18 = locals.at(1104);
        let q18 = locals.at(1120);
        let r18 = locals.at(1136);
        let tag18 = locals.at(1152);
        let mut dest18: i32 = 0;
        let p19 = locals.at(1168);
        let q19 = locals.at(1184);
        let r19 = locals.at(1200);
        let tag19 = locals.at(1216);
        let mut dest19: i32 = 0;
        let p20 = locals.at(1232);
        let q20 = locals.at(1248);
        let r20 = locals.at(1264);
        let tag20 = locals.at(1280);
        let mut dest20: i32 = 0;
        let p21 = locals.at(1296);
        let q21 = locals.at(1312);
        let r21 = locals.at(1328);
        let tag21 = locals.at(1344);
        let mut dest21: i32 = 0;
        let p22 = locals.at(1360);
        let q22 = locals.at(1376);
        let r22 = locals.at(1392);
        let tag22 = locals.at(1408);
        let mut dest22: i32 = 0;
        high = -5000.0f32;
        low = 5000.0f32;
        material = flags & 0xff00;
        group = 0;
        self.clearBytes(hidden, 16);
        count = 12;
        if self.f32(sides + field::SideHeights_north) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_north, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_north;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_east) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_east, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_east;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_south) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_south, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_south;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if self.f32(sides + field::SideHeights_west) > 9000.0f32 {
            self.put_i32(hidden + field::HiddenSides_west, 1);
            count = count - 2;
            {
                let place = sides + field::SideHeights_west;
                self.put_f32(place, self.f32(place) - 10000.0f32);
            };
        }
        if (material & 0xf000) != 0 {
            group = ((material & 0xf000) as i32).wrapping_shr(12);
            material = material & 4095;
            material = material | 0x4000000;
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            count = count.wrapping_add(1);
            count = count.wrapping_add(1);
        }
        count = count.wrapping_add(1);
        count = count.wrapping_add(1);
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        count = 0;
        if !(self.i32(hidden + field::HiddenSides_north) != 0) {
            self.clearBytes(p, 16);
            self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q, 16);
            self.put_f32(
                q + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r, 16);
            self.put_f32(
                r + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p + field::Vec4_y) > high {
                high = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) > high {
                high = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) > high {
                high = self.f32(r + field::Vec4_y);
            }
            if self.f32(p + field::Vec4_y) < low {
                low = self.f32(p + field::Vec4_y);
            }
            if self.f32(q + field::Vec4_y) < low {
                low = self.f32(q + field::Vec4_y);
            }
            if self.f32(r + field::Vec4_y) < low {
                low = self.f32(r + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag + field::Local_value),
            );
            dest = face + field::Triangle_b;
            self.storeVector(dest, q);
            dest = face + field::Triangle_c;
            self.storeVector(dest, r);
            self.triangleNormal(face + field::Triangle_normal, p, q, r);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_north) != 0) {
            self.clearBytes(p2, 16);
            self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p2 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q2, 16);
            self.put_f32(
                q2 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q2 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r2, 16);
            self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r2 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p2 + field::Vec4_y) > high {
                high = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) > high {
                high = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) > high {
                high = self.f32(r2 + field::Vec4_y);
            }
            if self.f32(p2 + field::Vec4_y) < low {
                low = self.f32(p2 + field::Vec4_y);
            }
            if self.f32(q2 + field::Vec4_y) < low {
                low = self.f32(q2 + field::Vec4_y);
            }
            if self.f32(r2 + field::Vec4_y) < low {
                low = self.f32(r2 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag2 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p2);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag2 + field::Local_value),
            );
            dest2 = face + field::Triangle_b;
            self.storeVector(dest2, q2);
            dest2 = face + field::Triangle_c;
            self.storeVector(dest2, r2);
            self.triangleNormal(face + field::Triangle_normal, p2, q2, r2);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p2),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_south) != 0) {
            self.clearBytes(p3, 16);
            self.put_f32(p3 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p3 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q3, 16);
            self.put_f32(
                q3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q3 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r3, 16);
            self.put_f32(
                r3 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r3 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r3 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p3 + field::Vec4_y) > high {
                high = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) > high {
                high = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) > high {
                high = self.f32(r3 + field::Vec4_y);
            }
            if self.f32(p3 + field::Vec4_y) < low {
                low = self.f32(p3 + field::Vec4_y);
            }
            if self.f32(q3 + field::Vec4_y) < low {
                low = self.f32(q3 + field::Vec4_y);
            }
            if self.f32(r3 + field::Vec4_y) < low {
                low = self.f32(r3 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag3 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p3);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag3 + field::Local_value),
            );
            dest3 = face + field::Triangle_b;
            self.storeVector(dest3, q3);
            dest3 = face + field::Triangle_c;
            self.storeVector(dest3, r3);
            self.triangleNormal(face + field::Triangle_normal, p3, q3, r3);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p3),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_south) != 0) {
            self.clearBytes(p4, 16);
            self.put_f32(p4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p4 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q4, 16);
            self.put_f32(q4 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q4 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r4, 16);
            self.put_f32(
                r4 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r4 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r4 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p4 + field::Vec4_y) > high {
                high = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) > high {
                high = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) > high {
                high = self.f32(r4 + field::Vec4_y);
            }
            if self.f32(p4 + field::Vec4_y) < low {
                low = self.f32(p4 + field::Vec4_y);
            }
            if self.f32(q4 + field::Vec4_y) < low {
                low = self.f32(q4 + field::Vec4_y);
            }
            if self.f32(r4 + field::Vec4_y) < low {
                low = self.f32(r4 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag4 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p4);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag4 + field::Local_value),
            );
            dest4 = face + field::Triangle_b;
            self.storeVector(dest4, q4);
            dest4 = face + field::Triangle_c;
            self.storeVector(dest4, r4);
            self.triangleNormal(face + field::Triangle_normal, p4, q4, r4);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p4),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_west) != 0) {
            self.clearBytes(p5, 16);
            self.put_f32(p5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p5 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p5 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q5, 16);
            self.put_f32(q5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q5 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r5, 16);
            self.put_f32(r5 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r5 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r5 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p5 + field::Vec4_y) > high {
                high = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) > high {
                high = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) > high {
                high = self.f32(r5 + field::Vec4_y);
            }
            if self.f32(p5 + field::Vec4_y) < low {
                low = self.f32(p5 + field::Vec4_y);
            }
            if self.f32(q5 + field::Vec4_y) < low {
                low = self.f32(q5 + field::Vec4_y);
            }
            if self.f32(r5 + field::Vec4_y) < low {
                low = self.f32(r5 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag5 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p5);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag5 + field::Local_value),
            );
            dest5 = face + field::Triangle_b;
            self.storeVector(dest5, q5);
            dest5 = face + field::Triangle_c;
            self.storeVector(dest5, r5);
            self.triangleNormal(face + field::Triangle_normal, p5, q5, r5);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p5),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_west) != 0) {
            self.clearBytes(p6, 16);
            self.put_f32(p6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p6 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q6, 16);
            self.put_f32(q6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q6 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(q6 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r6, 16);
            self.put_f32(r6 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                r6 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r6 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p6 + field::Vec4_y) > high {
                high = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) > high {
                high = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) > high {
                high = self.f32(r6 + field::Vec4_y);
            }
            if self.f32(p6 + field::Vec4_y) < low {
                low = self.f32(p6 + field::Vec4_y);
            }
            if self.f32(q6 + field::Vec4_y) < low {
                low = self.f32(q6 + field::Vec4_y);
            }
            if self.f32(r6 + field::Vec4_y) < low {
                low = self.f32(r6 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag6 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p6);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag6 + field::Local_value),
            );
            dest6 = face + field::Triangle_b;
            self.storeVector(dest6, q6);
            dest6 = face + field::Triangle_c;
            self.storeVector(dest6, r6);
            self.triangleNormal(face + field::Triangle_normal, p6, q6, r6);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p6),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_east) != 0) {
            self.clearBytes(p7, 16);
            self.put_f32(
                p7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p7 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p7 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q7, 16);
            self.put_f32(
                q7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q7 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r7, 16);
            self.put_f32(
                r7 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r7 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r7 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p7 + field::Vec4_y) > high {
                high = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) > high {
                high = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) > high {
                high = self.f32(r7 + field::Vec4_y);
            }
            if self.f32(p7 + field::Vec4_y) < low {
                low = self.f32(p7 + field::Vec4_y);
            }
            if self.f32(q7 + field::Vec4_y) < low {
                low = self.f32(q7 + field::Vec4_y);
            }
            if self.f32(r7 + field::Vec4_y) < low {
                low = self.f32(r7 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag7 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p7);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag7 + field::Local_value),
            );
            dest7 = face + field::Triangle_b;
            self.storeVector(dest7, q7);
            dest7 = face + field::Triangle_c;
            self.storeVector(dest7, r7);
            self.triangleNormal(face + field::Triangle_normal, p7, q7, r7);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p7),
            );
        }
        if !(self.i32(hidden + field::HiddenSides_east) != 0) {
            self.clearBytes(p8, 16);
            self.put_f32(
                p8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p8 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q8, 16);
            self.put_f32(
                q8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q8 + field::Vec4_y,
                self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q8 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r8, 16);
            self.put_f32(
                r8 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r8 + field::Vec4_y,
                (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r8 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p8 + field::Vec4_y) > high {
                high = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) > high {
                high = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) > high {
                high = self.f32(r8 + field::Vec4_y);
            }
            if self.f32(p8 + field::Vec4_y) < low {
                low = self.f32(p8 + field::Vec4_y);
            }
            if self.f32(q8 + field::Vec4_y) < low {
                low = self.f32(q8 + field::Vec4_y);
            }
            if self.f32(r8 + field::Vec4_y) < low {
                low = self.f32(r8 + field::Vec4_y);
            }
            face = self.i32(out) + {
                let prior_value = count;
                count = prior_value.wrapping_add(1);
                prior_value
            } * 64;
            self.put_u32(tag8 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p8);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag8 + field::Local_value),
            );
            dest8 = face + field::Triangle_b;
            self.storeVector(dest8, q8);
            dest8 = face + field::Triangle_c;
            self.storeVector(dest8, r8);
            self.triangleNormal(face + field::Triangle_normal, p8, q8, r8);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p8),
            );
        }
        self.clearBytes(p9, 16);
        self.put_f32(p9 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q9, 16);
        self.put_f32(
            q9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q9 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r9, 16);
        self.put_f32(
            r9 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r9 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(r9 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p9 + field::Vec4_y) > high {
            high = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) > high {
            high = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) > high {
            high = self.f32(r9 + field::Vec4_y);
        }
        if self.f32(p9 + field::Vec4_y) < low {
            low = self.f32(p9 + field::Vec4_y);
        }
        if self.f32(q9 + field::Vec4_y) < low {
            low = self.f32(q9 + field::Vec4_y);
        }
        if self.f32(r9 + field::Vec4_y) < low {
            low = self.f32(r9 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_i32(data::meshIndices, count);
        self.put_u32(tag9 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p9);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag9 + field::Local_value),
        );
        dest9 = face + field::Triangle_b;
        self.storeVector(dest9, q9);
        dest9 = face + field::Triangle_c;
        self.storeVector(dest9, r9);
        self.triangleNormal(face + field::Triangle_normal, p9, q9, r9);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p9),
        );
        self.clearBytes(p10, 16);
        self.put_f32(p10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p10 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q10, 16);
        self.put_f32(q10 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r10, 16);
        self.put_f32(
            r10 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r10 + field::Vec4_y,
            self.f32(size + field::Vec4_y) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r10 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p10 + field::Vec4_y) > high {
            high = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) > high {
            high = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) > high {
            high = self.f32(r10 + field::Vec4_y);
        }
        if self.f32(p10 + field::Vec4_y) < low {
            low = self.f32(p10 + field::Vec4_y);
        }
        if self.f32(q10 + field::Vec4_y) < low {
            low = self.f32(q10 + field::Vec4_y);
        }
        if self.f32(r10 + field::Vec4_y) < low {
            low = self.f32(r10 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_i32(data::meshIndices + 4, count);
        self.put_u32(tag10 + field::Local_bits, (0x620000 | material) as u32);
        self.storeVector(face + field::Triangle_a, p10);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag10 + field::Local_value),
        );
        dest10 = face + field::Triangle_b;
        self.storeVector(dest10, q10);
        dest10 = face + field::Triangle_c;
        self.storeVector(dest10, r10);
        self.triangleNormal(face + field::Triangle_normal, p10, q10, r10);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p10),
        );
        self.clearBytes(p11, 16);
        self.put_f32(p11 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q11, 16);
        self.put_f32(
            q11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(q11 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(r11, 16);
        self.put_f32(
            r11 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            r11 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r11 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p11 + field::Vec4_y) > high {
            high = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) > high {
            high = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) > high {
            high = self.f32(r11 + field::Vec4_y);
        }
        if self.f32(p11 + field::Vec4_y) < low {
            low = self.f32(p11 + field::Vec4_y);
        }
        if self.f32(q11 + field::Vec4_y) < low {
            low = self.f32(q11 + field::Vec4_y);
        }
        if self.f32(r11 + field::Vec4_y) < low {
            low = self.f32(r11 + field::Vec4_y);
        }
        face = self.i32(out) + {
            let prior_value = count;
            count = prior_value.wrapping_add(1);
            prior_value
        } * 64;
        self.put_i32(data::meshIndices + 8, count);
        self.put_u32(tag11 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p11);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag11 + field::Local_value),
        );
        dest11 = face + field::Triangle_b;
        self.storeVector(dest11, q11);
        dest11 = face + field::Triangle_c;
        self.storeVector(dest11, r11);
        self.triangleNormal(face + field::Triangle_normal, p11, q11, r11);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p11),
        );
        self.clearBytes(p12, 16);
        self.put_f32(p12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(p12 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q12, 16);
        self.put_f32(
            q12 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            q12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r12, 16);
        self.put_f32(r12 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            r12 + field::Vec4_y,
            (self.f32(size + field::Vec4_y) - -50.0f32) + self.f32(origin + field::Vec4_y),
        );
        self.put_f32(
            r12 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p12 + field::Vec4_y) > high {
            high = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) > high {
            high = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) > high {
            high = self.f32(r12 + field::Vec4_y);
        }
        if self.f32(p12 + field::Vec4_y) < low {
            low = self.f32(p12 + field::Vec4_y);
        }
        if self.f32(q12 + field::Vec4_y) < low {
            low = self.f32(q12 + field::Vec4_y);
        }
        if self.f32(r12 + field::Vec4_y) < low {
            low = self.f32(r12 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_i32(data::meshIndices + 12, count);
        self.put_u32(tag12 + field::Local_bits, 0x8c0020);
        self.storeVector(face + field::Triangle_a, p12);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag12 + field::Local_value),
        );
        dest12 = face + field::Triangle_b;
        self.storeVector(dest12, q12);
        dest12 = face + field::Triangle_c;
        self.storeVector(dest12, r12);
        self.triangleNormal(face + field::Triangle_normal, p12, q12, r12);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p12),
        );
        count = count.wrapping_add(1);
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p13, 16);
            self.put_f32(p13 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p13 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q13, 16);
            self.put_f32(
                q13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q13 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r13, 16);
            self.put_f32(
                r13 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r13 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r13 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p13 + field::Vec4_y) > high {
                high = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) > high {
                high = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) > high {
                high = self.f32(r13 + field::Vec4_y);
            }
            if self.f32(p13 + field::Vec4_y) < low {
                low = self.f32(p13 + field::Vec4_y);
            }
            if self.f32(q13 + field::Vec4_y) < low {
                low = self.f32(q13 + field::Vec4_y);
            }
            if self.f32(r13 + field::Vec4_y) < low {
                low = self.f32(r13 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag13 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p13);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag13 + field::Local_value),
            );
            dest13 = face + field::Triangle_b;
            self.storeVector(dest13, q13);
            dest13 = face + field::Triangle_c;
            self.storeVector(dest13, r13);
            self.triangleNormal(face + field::Triangle_normal, p13, q13, r13);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p13),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_north) != 0.0f32 {
            self.clearBytes(p14, 16);
            self.put_f32(p14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p14 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q14, 16);
            self.put_f32(q14 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(q14 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r14, 16);
            self.put_f32(
                r14 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r14 + field::Vec4_y,
                self.f32(sides + field::SideHeights_north) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(r14 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p14 + field::Vec4_y) > high {
                high = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) > high {
                high = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) > high {
                high = self.f32(r14 + field::Vec4_y);
            }
            if self.f32(p14 + field::Vec4_y) < low {
                low = self.f32(p14 + field::Vec4_y);
            }
            if self.f32(q14 + field::Vec4_y) < low {
                low = self.f32(q14 + field::Vec4_y);
            }
            if self.f32(r14 + field::Vec4_y) < low {
                low = self.f32(r14 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag14 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p14);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag14 + field::Local_value),
            );
            dest14 = face + field::Triangle_b;
            self.storeVector(dest14, q14);
            dest14 = face + field::Triangle_c;
            self.storeVector(dest14, r14);
            self.triangleNormal(face + field::Triangle_normal, p14, q14, r14);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p14),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p15, 16);
            self.put_f32(p15 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p15 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                p15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q15, 16);
            self.put_f32(
                q15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q15 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r15, 16);
            self.put_f32(
                r15 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(r15 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r15 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p15 + field::Vec4_y) > high {
                high = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) > high {
                high = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) > high {
                high = self.f32(r15 + field::Vec4_y);
            }
            if self.f32(p15 + field::Vec4_y) < low {
                low = self.f32(p15 + field::Vec4_y);
            }
            if self.f32(q15 + field::Vec4_y) < low {
                low = self.f32(q15 + field::Vec4_y);
            }
            if self.f32(r15 + field::Vec4_y) < low {
                low = self.f32(r15 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag15 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p15);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag15 + field::Local_value),
            );
            dest15 = face + field::Triangle_b;
            self.storeVector(dest15, q15);
            dest15 = face + field::Triangle_c;
            self.storeVector(dest15, r15);
            self.triangleNormal(face + field::Triangle_normal, p15, q15, r15);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p15),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_south) != 0.0f32 {
            self.clearBytes(p16, 16);
            self.put_f32(p16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p16 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                p16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(q16, 16);
            self.put_f32(
                q16 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                q16 + field::Vec4_y,
                self.f32(sides + field::SideHeights_south) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r16, 16);
            self.put_f32(r16 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r16 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r16 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p16 + field::Vec4_y) > high {
                high = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) > high {
                high = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) > high {
                high = self.f32(r16 + field::Vec4_y);
            }
            if self.f32(p16 + field::Vec4_y) < low {
                low = self.f32(p16 + field::Vec4_y);
            }
            if self.f32(q16 + field::Vec4_y) < low {
                low = self.f32(q16 + field::Vec4_y);
            }
            if self.f32(r16 + field::Vec4_y) < low {
                low = self.f32(r16 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag16 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p16);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag16 + field::Local_value),
            );
            dest16 = face + field::Triangle_b;
            self.storeVector(dest16, q16);
            dest16 = face + field::Triangle_c;
            self.storeVector(dest16, r16);
            self.triangleNormal(face + field::Triangle_normal, p16, q16, r16);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p16),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p17, 16);
            self.put_f32(p17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(p17 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p17 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q17, 16);
            self.put_f32(q17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q17 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r17, 16);
            self.put_f32(r17 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r17 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                r17 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p17 + field::Vec4_y) > high {
                high = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) > high {
                high = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) > high {
                high = self.f32(r17 + field::Vec4_y);
            }
            if self.f32(p17 + field::Vec4_y) < low {
                low = self.f32(p17 + field::Vec4_y);
            }
            if self.f32(q17 + field::Vec4_y) < low {
                low = self.f32(q17 + field::Vec4_y);
            }
            if self.f32(r17 + field::Vec4_y) < low {
                low = self.f32(r17 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag17 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p17);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag17 + field::Local_value),
            );
            dest17 = face + field::Triangle_b;
            self.storeVector(dest17, q17);
            dest17 = face + field::Triangle_c;
            self.storeVector(dest17, r17);
            self.triangleNormal(face + field::Triangle_normal, p17, q17, r17);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p17),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_west) != 0.0f32 {
            self.clearBytes(p18, 16);
            self.put_f32(p18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                p18 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q18, 16);
            self.put_f32(q18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(
                q18 + field::Vec4_y,
                self.f32(sides + field::SideHeights_west) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                q18 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r18, 16);
            self.put_f32(r18 + field::Vec4_x, self.f32(origin + field::Vec4_x));
            self.put_f32(r18 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(r18 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            if self.f32(p18 + field::Vec4_y) > high {
                high = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) > high {
                high = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) > high {
                high = self.f32(r18 + field::Vec4_y);
            }
            if self.f32(p18 + field::Vec4_y) < low {
                low = self.f32(p18 + field::Vec4_y);
            }
            if self.f32(q18 + field::Vec4_y) < low {
                low = self.f32(q18 + field::Vec4_y);
            }
            if self.f32(r18 + field::Vec4_y) < low {
                low = self.f32(r18 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag18 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p18);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag18 + field::Local_value),
            );
            dest18 = face + field::Triangle_b;
            self.storeVector(dest18, q18);
            dest18 = face + field::Triangle_c;
            self.storeVector(dest18, r18);
            self.triangleNormal(face + field::Triangle_normal, p18, q18, r18);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p18),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p19, 16);
            self.put_f32(
                p19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(p19 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(p19 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q19, 16);
            self.put_f32(
                q19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q19 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(
                q19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            self.clearBytes(r19, 16);
            self.put_f32(
                r19 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r19 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r19 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p19 + field::Vec4_y) > high {
                high = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) > high {
                high = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) > high {
                high = self.f32(r19 + field::Vec4_y);
            }
            if self.f32(p19 + field::Vec4_y) < low {
                low = self.f32(p19 + field::Vec4_y);
            }
            if self.f32(q19 + field::Vec4_y) < low {
                low = self.f32(q19 + field::Vec4_y);
            }
            if self.f32(r19 + field::Vec4_y) < low {
                low = self.f32(r19 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag19 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p19);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag19 + field::Local_value),
            );
            dest19 = face + field::Triangle_b;
            self.storeVector(dest19, q19);
            dest19 = face + field::Triangle_c;
            self.storeVector(dest19, r19);
            self.triangleNormal(face + field::Triangle_normal, p19, q19, r19);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p19),
            );
            count = count.wrapping_add(1);
        }
        if self.f32(sides + field::SideHeights_east) != 0.0f32 {
            self.clearBytes(p20, 16);
            self.put_f32(
                p20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                p20 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(p20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(q20, 16);
            self.put_f32(
                q20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(q20 + field::Vec4_y, self.f32(origin + field::Vec4_y));
            self.put_f32(q20 + field::Vec4_z, self.f32(origin + field::Vec4_z));
            self.clearBytes(r20, 16);
            self.put_f32(
                r20 + field::Vec4_x,
                self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
            );
            self.put_f32(
                r20 + field::Vec4_y,
                self.f32(sides + field::SideHeights_east) + self.f32(origin + field::Vec4_y),
            );
            self.put_f32(
                r20 + field::Vec4_z,
                self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
            );
            if self.f32(p20 + field::Vec4_y) > high {
                high = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) > high {
                high = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) > high {
                high = self.f32(r20 + field::Vec4_y);
            }
            if self.f32(p20 + field::Vec4_y) < low {
                low = self.f32(p20 + field::Vec4_y);
            }
            if self.f32(q20 + field::Vec4_y) < low {
                low = self.f32(q20 + field::Vec4_y);
            }
            if self.f32(r20 + field::Vec4_y) < low {
                low = self.f32(r20 + field::Vec4_y);
            }
            face = self.i32(out) + count * 64;
            self.put_u32(tag20 + field::Local_bits, 0x840000);
            self.storeVector(face + field::Triangle_a, p20);
            self.put_f32(
                (face + field::Triangle_a) + field::Vec4_w,
                self.f32(tag20 + field::Local_value),
            );
            dest20 = face + field::Triangle_b;
            self.storeVector(dest20, q20);
            dest20 = face + field::Triangle_c;
            self.storeVector(dest20, r20);
            self.triangleNormal(face + field::Triangle_normal, p20, q20, r20);
            self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
            self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, p20),
            );
            count = count.wrapping_add(1);
        }
        self.clearBytes(p21, 16);
        self.put_f32(p21 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q21, 16);
        self.put_f32(
            q21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q21 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r21, 16);
        self.put_f32(
            r21 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r21 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(r21 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        if self.f32(p21 + field::Vec4_y) > high {
            high = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) > high {
            high = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) > high {
            high = self.f32(r21 + field::Vec4_y);
        }
        if self.f32(p21 + field::Vec4_y) < low {
            low = self.f32(p21 + field::Vec4_y);
        }
        if self.f32(q21 + field::Vec4_y) < low {
            low = self.f32(q21 + field::Vec4_y);
        }
        if self.f32(r21 + field::Vec4_y) < low {
            low = self.f32(r21 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag21 + field::Local_bits, 0x2700008);
        self.storeVector(face + field::Triangle_a, p21);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag21 + field::Local_value),
        );
        dest21 = face + field::Triangle_b;
        self.storeVector(dest21, q21);
        dest21 = face + field::Triangle_c;
        self.storeVector(dest21, r21);
        self.triangleNormal(face + field::Triangle_normal, p21, q21, r21);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p21),
        );
        count = count.wrapping_add(1);
        self.clearBytes(p22, 16);
        self.put_f32(p22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(p22 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q22, 16);
        self.put_f32(q22 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            q22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r22, 16);
        self.put_f32(
            r22 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(r22 + field::Vec4_y, self.f32(origin + field::Vec4_y));
        self.put_f32(
            r22 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        if self.f32(p22 + field::Vec4_y) > high {
            high = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) > high {
            high = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) > high {
            high = self.f32(r22 + field::Vec4_y);
        }
        if self.f32(p22 + field::Vec4_y) < low {
            low = self.f32(p22 + field::Vec4_y);
        }
        if self.f32(q22 + field::Vec4_y) < low {
            low = self.f32(q22 + field::Vec4_y);
        }
        if self.f32(r22 + field::Vec4_y) < low {
            low = self.f32(r22 + field::Vec4_y);
        }
        face = self.i32(out) + count * 64;
        self.put_u32(tag22 + field::Local_bits, 0x2700008);
        self.storeVector(face + field::Triangle_a, p22);
        self.put_f32(
            (face + field::Triangle_a) + field::Vec4_w,
            self.f32(tag22 + field::Local_value),
        );
        dest22 = face + field::Triangle_b;
        self.storeVector(dest22, q22);
        dest22 = face + field::Triangle_c;
        self.storeVector(dest22, r22);
        self.triangleNormal(face + field::Triangle_normal, p22, q22, r22);
        self.put_f32((face + field::Triangle_normal) + field::Vec4_w, 0.0f32);
        self.put_f32((face + field::Triangle_c) + field::Vec4_w, 1.0f32);
        self.put_f32(
            (face + field::Triangle_b) + field::Vec4_w,
            -self.dotXYZ(face + field::Triangle_normal, p22),
        );
        count = count.wrapping_add(1);
        self.put_u16(bounds + field::MeshBounds_count, count as u16);
        self.put_u8(bounds + field::MeshBounds_group, group as u8);
        self.finishMesh(bounds, size, origin, low, high, 0);
    }
}

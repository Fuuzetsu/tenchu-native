use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn appendWestEdge(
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
        count = self.u16(bounds + field::MeshBounds_count) as i32;
        {
            let place = bounds + field::MeshBounds_group;
            self.put_u8(place, ((self.u8(place) as i32) & !16) as u8);
        };
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.memset(q, 0, 16);
        self.put_f32(q + 0, 0.0f32);
        self.put_f32(q + 4, -2000.0f32);
        self.put_f32(q + 8, 0.0f32);
        self.put_f32(q + 12, 0.0f32);
        self.put_f32(q + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r, 16);
        self.put_f32(r + field::Vec4_x, self.f32(origin + field::Vec4_x));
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
        self.put_u32(tag + field::Local_bits, 0xf48008);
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
        self.memset(p2, 0, 16);
        self.put_f32(p2 + 0, 0.0f32);
        self.put_f32(p2 + 4, -2000.0f32);
        self.put_f32(p2 + 8, 0.0f32);
        self.put_f32(p2 + 12, 0.0f32);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.memset(q2, 0, 16);
        self.put_f32(q2 + 0, 0.0f32);
        self.put_f32(q2 + 4, -2000.0f32);
        self.put_f32(q2 + 8, 0.0f32);
        self.put_f32(q2 + 12, 0.0f32);
        self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            q2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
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
        self.put_u32(tag2 + field::Local_bits, 0xf48008);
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
        {
            let place = bounds + field::MeshBounds_count;
            self.put_u16(place, ((self.u16(place) as i32) + 2) as u16);
        };
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        if self.f32((bounds + field::MeshBounds_min) + field::Vec4_y) > low {
            self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, low);
        }
        if self.f32((bounds + field::MeshBounds_max) + field::Vec4_y) < high {
            self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_y, high);
        }
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_y,
            (self.f32((bounds + field::MeshBounds_max) + field::Vec4_y)
                + self.f32((bounds + field::MeshBounds_min) + field::Vec4_y))
                / 2.0f32,
        );
    }
    pub(crate) fn appendEastEdge(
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
        count = self.u16(bounds + field::MeshBounds_count) as i32;
        {
            let place = bounds + field::MeshBounds_group;
            self.put_u8(place, ((self.u8(place) as i32) & !16) as u8);
        };
        self.clearBytes(p, 16);
        self.put_f32(
            p + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.memset(r, 0, 16);
        self.put_f32(r + 0, 0.0f32);
        self.put_f32(r + 4, -2000.0f32);
        self.put_f32(r + 8, 0.0f32);
        self.put_f32(r + 12, 0.0f32);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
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
        self.put_u32(tag + field::Local_bits, 0xf48008);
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
        self.memset(p2, 0, 16);
        self.put_f32(p2 + 0, 0.0f32);
        self.put_f32(p2 + 4, -2000.0f32);
        self.put_f32(p2 + 8, 0.0f32);
        self.put_f32(p2 + 12, 0.0f32);
        self.put_f32(
            p2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.memset(r2, 0, 16);
        self.put_f32(r2 + 0, 0.0f32);
        self.put_f32(r2 + 4, -2000.0f32);
        self.put_f32(r2 + 8, 0.0f32);
        self.put_f32(r2 + 12, 0.0f32);
        self.put_f32(
            r2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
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
        self.put_u32(tag2 + field::Local_bits, 0xf48008);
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
        {
            let place = bounds + field::MeshBounds_count;
            self.put_u16(place, ((self.u16(place) as i32) + 2) as u16);
        };
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        if self.f32((bounds + field::MeshBounds_min) + field::Vec4_y) > low {
            self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, low);
        }
        if self.f32((bounds + field::MeshBounds_max) + field::Vec4_y) < high {
            self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_y, high);
        }
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_y,
            (self.f32((bounds + field::MeshBounds_max) + field::Vec4_y)
                + self.f32((bounds + field::MeshBounds_min) + field::Vec4_y))
                / 2.0f32,
        );
    }
    pub(crate) fn appendNorthEdge(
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
        count = self.u16(bounds + field::MeshBounds_count) as i32;
        {
            let place = bounds + field::MeshBounds_group;
            self.put_u8(place, ((self.u8(place) as i32) & !16) as u8);
        };
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q, 16);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(q + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.memset(r, 0, 16);
        self.put_f32(r + 0, 0.0f32);
        self.put_f32(r + 4, -2000.0f32);
        self.put_f32(r + 8, 0.0f32);
        self.put_f32(r + 12, 0.0f32);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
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
        self.put_u32(tag + field::Local_bits, 0xf48008);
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
        self.memset(p2, 0, 16);
        self.put_f32(p2 + 0, 0.0f32);
        self.put_f32(p2 + 4, -2000.0f32);
        self.put_f32(p2 + 8, 0.0f32);
        self.put_f32(p2 + 12, 0.0f32);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(p2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.clearBytes(q2, 16);
        self.put_f32(q2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(q2 + field::Vec4_z, self.f32(origin + field::Vec4_z));
        self.memset(r2, 0, 16);
        self.put_f32(r2 + 0, 0.0f32);
        self.put_f32(r2 + 4, -2000.0f32);
        self.put_f32(r2 + 8, 0.0f32);
        self.put_f32(r2 + 12, 0.0f32);
        self.put_f32(
            r2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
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
        self.put_u32(tag2 + field::Local_bits, 0xf48008);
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
        {
            let place = bounds + field::MeshBounds_count;
            self.put_u16(place, ((self.u16(place) as i32) + 2) as u16);
        };
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        if self.f32((bounds + field::MeshBounds_min) + field::Vec4_y) > low {
            self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, low);
        }
        if self.f32((bounds + field::MeshBounds_max) + field::Vec4_y) < high {
            self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_y, high);
        }
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_y,
            (self.f32((bounds + field::MeshBounds_max) + field::Vec4_y)
                + self.f32((bounds + field::MeshBounds_min) + field::Vec4_y))
                / 2.0f32,
        );
    }
    pub(crate) fn appendSouthEdge(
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
        count = self.u16(bounds + field::MeshBounds_count) as i32;
        {
            let place = bounds + field::MeshBounds_group;
            self.put_u8(place, ((self.u8(place) as i32) & !16) as u8);
        };
        self.clearBytes(p, 16);
        self.put_f32(p + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.memset(q, 0, 16);
        self.put_f32(q + 0, 0.0f32);
        self.put_f32(q + 4, -2000.0f32);
        self.put_f32(q + 8, 0.0f32);
        self.put_f32(q + 12, 0.0f32);
        self.put_f32(
            q + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r, 16);
        self.put_f32(
            r + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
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
        self.put_u32(tag + field::Local_bits, 0xf48008);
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
        self.memset(p2, 0, 16);
        self.put_f32(p2 + 0, 0.0f32);
        self.put_f32(p2 + 4, -2000.0f32);
        self.put_f32(p2 + 8, 0.0f32);
        self.put_f32(p2 + 12, 0.0f32);
        self.put_f32(p2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
        self.put_f32(
            p2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.memset(q2, 0, 16);
        self.put_f32(q2 + 0, 0.0f32);
        self.put_f32(q2 + 4, -2000.0f32);
        self.put_f32(q2 + 8, 0.0f32);
        self.put_f32(q2 + 12, 0.0f32);
        self.put_f32(
            q2 + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            q2 + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.clearBytes(r2, 16);
        self.put_f32(r2 + field::Vec4_x, self.f32(origin + field::Vec4_x));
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
        self.put_u32(tag2 + field::Local_bits, 0xf48008);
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
        {
            let place = bounds + field::MeshBounds_count;
            self.put_u16(place, ((self.u16(place) as i32) + 2) as u16);
        };
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        if self.f32((bounds + field::MeshBounds_min) + field::Vec4_y) > low {
            self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, low);
        }
        if self.f32((bounds + field::MeshBounds_max) + field::Vec4_y) < high {
            self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_y, high);
        }
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_y,
            (self.f32((bounds + field::MeshBounds_max) + field::Vec4_y)
                + self.f32((bounds + field::MeshBounds_min) + field::Vec4_y))
                / 2.0f32,
        );
    }
}

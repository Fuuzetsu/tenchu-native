use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn buildObjectMesh(
        &self,
        bounds: i32,
        data: i32,
        position: i32,
        rotation: i32,
        out: i32,
    ) {
        let locals = self.locals(64);
        let cosine = locals.at(0);
        let sine = locals.at(16);
        let point = locals.at(32);
        let vertex = locals.at(48);
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut face: i32 = 0;
        let mut src: i32 = 0;
        let mut dst: i32 = 0;
        let mut dst2: i32 = 0;
        let mut dst3: i32 = 0;
        let mut dst4: i32 = 0;
        self.memset(cosine, 0, 16);
        self.put_f32(cosine + 0, 1.0f32);
        self.put_f32(cosine + 4, 0.0f32);
        self.put_f32(cosine + 8, -1.0f32);
        self.put_f32(cosine + 12, 0.0f32);
        self.memset(sine, 0, 16);
        self.put_f32(sine + 0, 0.0f32);
        self.put_f32(sine + 4, 1.0f32);
        self.put_f32(sine + 8, 0.0f32);
        self.put_f32(sine + 12, -1.0f32);
        self.memcpy(
            bounds,
            data + self.i32(data + field::MeshPartHeader_boundsOffset) * 1,
            96,
        );
        self.accumulateVector(bounds + field::MeshBounds_min, position);
        self.accumulateVector(bounds + field::MeshBounds_max, position);
        self.accumulateVector(bounds + field::MeshBounds_center, position);
        self.accumulateVector(bounds + field::MeshBounds_origin, position);
        count = self.u16(bounds + field::MeshBounds_count) as i32;
        self.put_i32(
            out,
            self.gameAlloc(((count + 4) as u32).wrapping_mul(64) as i32, 0),
        );
        src = (data + self.i32(data + field::MeshPartHeader_boundsOffset) * 1) + 80;
        i = 0;
        'cycle1: while i < count {
            face = self.i32(out) + i * 64;
            self.memcpy(face, src, 64);
            'cycle2: loop {
                dst = point;
                self.storeVector(dst, face + field::Triangle_a);
                self.put_f32(
                    (face + field::Triangle_a) + field::Vec4_x,
                    (self.f32(point + field::Vec4_x) * self.f32(cosine + rotation * 4))
                        - (self.f32(point + field::Vec4_z) * self.f32(sine + rotation * 4)),
                );
                self.put_f32(
                    (face + field::Triangle_a) + field::Vec4_z,
                    (self.f32(point + field::Vec4_x) * self.f32(sine + rotation * 4))
                        + (self.f32(point + field::Vec4_z) * self.f32(cosine + rotation * 4)),
                );
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                dst2 = point;
                self.storeVector(dst2, face + field::Triangle_b);
                self.put_f32(
                    (face + field::Triangle_b) + field::Vec4_x,
                    (self.f32(point + field::Vec4_x) * self.f32(cosine + rotation * 4))
                        - (self.f32(point + field::Vec4_z) * self.f32(sine + rotation * 4)),
                );
                self.put_f32(
                    (face + field::Triangle_b) + field::Vec4_z,
                    (self.f32(point + field::Vec4_x) * self.f32(sine + rotation * 4))
                        + (self.f32(point + field::Vec4_z) * self.f32(cosine + rotation * 4)),
                );
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            'cycle4: loop {
                dst3 = point;
                self.storeVector(dst3, face + field::Triangle_c);
                self.put_f32(
                    (face + field::Triangle_c) + field::Vec4_x,
                    (self.f32(point + field::Vec4_x) * self.f32(cosine + rotation * 4))
                        - (self.f32(point + field::Vec4_z) * self.f32(sine + rotation * 4)),
                );
                self.put_f32(
                    (face + field::Triangle_c) + field::Vec4_z,
                    (self.f32(point + field::Vec4_x) * self.f32(sine + rotation * 4))
                        + (self.f32(point + field::Vec4_z) * self.f32(cosine + rotation * 4)),
                );
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
            'cycle5: loop {
                dst4 = point;
                self.storeVector(dst4, face + field::Triangle_normal);
                self.put_f32(
                    (face + field::Triangle_normal) + field::Vec4_x,
                    (self.f32(point + field::Vec4_x) * self.f32(cosine + rotation * 4))
                        - (self.f32(point + field::Vec4_z) * self.f32(sine + rotation * 4)),
                );
                self.put_f32(
                    (face + field::Triangle_normal) + field::Vec4_z,
                    (self.f32(point + field::Vec4_x) * self.f32(sine + rotation * 4))
                        + (self.f32(point + field::Vec4_z) * self.f32(cosine + rotation * 4)),
                );
                if !(0 != 0) {
                    break 'cycle5;
                }
            }
            {
                let place = (face + field::Triangle_a) + field::Vec4_x;
                self.put_f32(place, self.f32(place) + self.f32(position + field::Vec4_x));
            };
            {
                let place = (face + field::Triangle_a) + field::Vec4_y;
                self.put_f32(place, self.f32(place) + self.f32(position + field::Vec4_y));
            };
            {
                let place = (face + field::Triangle_a) + field::Vec4_z;
                self.put_f32(place, self.f32(place) + self.f32(position + field::Vec4_z));
            };
            self.accumulateVector(face + field::Triangle_b, position);
            self.accumulateVector(face + field::Triangle_c, position);
            self.storeVector(vertex, face + field::Triangle_a);
            self.put_f32(vertex + field::Vec4_w, 0.0f32);
            self.put_f32(
                (face + field::Triangle_b) + field::Vec4_w,
                -self.dotXYZ(face + field::Triangle_normal, vertex),
            );
            src = src + 80;
            i = i.wrapping_add(1);
        }
        self.put_i32(bounds + field::MeshBounds_next, 0);
    }
}

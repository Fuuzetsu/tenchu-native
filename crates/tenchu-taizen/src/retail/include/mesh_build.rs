use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn finishMesh(
        &self,
        bounds: i32,
        size: i32,
        origin: i32,
        low: f32,
        high: f32,
        keepHeight: i32,
    ) {
        self.put_u8(bounds + field::MeshBounds_flags, 0);
        self.put_u16(bounds + field::MeshBounds_surface, 255);
        self.put_f32(
            (bounds + field::MeshBounds_min) + field::Vec4_x,
            self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_y, low);
        self.put_f32(
            (bounds + field::MeshBounds_min) + field::Vec4_z,
            self.f32(origin + field::Vec4_z),
        );
        self.put_f32((bounds + field::MeshBounds_min) + field::Vec4_w, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_max) + field::Vec4_x,
            self.f32(size + field::Vec4_x) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_y, high);
        self.put_f32(
            (bounds + field::MeshBounds_max) + field::Vec4_z,
            self.f32(size + field::Vec4_z) + self.f32(origin + field::Vec4_z),
        );
        self.put_f32((bounds + field::MeshBounds_max) + field::Vec4_w, 0.0f32);
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_x,
            (self.f32(size + field::Vec4_x) / 2.0f32) + self.f32(origin + field::Vec4_x),
        );
        self.put_f32(
            (bounds + field::MeshBounds_center) + field::Vec4_y,
            (low + high) / 2.0f32,
        );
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
        self.put_f32(
            (bounds + field::MeshBounds_origin) + field::Vec4_y,
            if keepHeight != 0 {
                self.f32(origin + field::Vec4_y)
            } else {
                0.0f32
            },
        );
        self.put_f32(
            (bounds + field::MeshBounds_origin) + field::Vec4_z,
            self.f32(origin + field::Vec4_z),
        );
        self.put_f32((bounds + field::MeshBounds_origin) + field::Vec4_w, 0.0f32);
    }
}

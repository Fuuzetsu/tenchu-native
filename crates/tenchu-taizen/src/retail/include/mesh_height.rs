use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn meshCeilingHeight(&self, mesh: i32, trace: i32, height: i32, tags: i32) -> i32 {
        let locals = self.locals(16);
        let mut count: i32 = 0;
        let mut start: f32 = 0.0f32;
        let point = locals.at(0);
        let mut i: i32 = 0;
        let mut triangle: i32 = 0;
        let mut faceTags: i32 = 0;
        let mut dst: i32 = 0;
        count = 0;
        start = self.f32((trace + field::Trace_start) + field::Vec4_y);
        self.defaultVector(point);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        i = 0;
        'cycle1: while i < (self.u16(mesh + field::MeshBounds_count) as i32) {
            faceTags = triangle + field::Triangle_tags;
            if (self.u32(faceTags) & self.u32(trace + field::Trace_mask)) == 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u32(faceTags) & self.u32(trace + field::Trace_exclude)) != 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            self.put_u32(tags, self.u32(triangle + field::Triangle_tags));
            if self.dotXYZ(
                triangle + field::Triangle_normal,
                trace + field::Trace_direction,
            ) >= 0.0f32
            {
                dst = point;
                self.storeVector(dst, trace + field::Trace_start);
                if (0.0f32
                    != self.projectHeight(
                        point,
                        triangle + field::Triangle_a,
                        triangle + field::Triangle_b,
                        triangle + field::Triangle_c,
                    ))
                    && ((self.f32(height) < self.f32(point + field::Vec4_y))
                        && (start > self.f32(point + field::Vec4_y)))
                {
                    self.put_f32(height, self.f32(point + field::Vec4_y));
                    count = count.wrapping_add(1);
                }
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn meshFloorHeight(&self, mesh: i32, trace: i32, height: i32, tags: i32) -> i32 {
        let locals = self.locals(16);
        let mut count: i32 = 0;
        let mut start: f32 = 0.0f32;
        let point = locals.at(0);
        let mut i: i32 = 0;
        let mut triangle: i32 = 0;
        let mut faceTags: i32 = 0;
        let mut dst: i32 = 0;
        count = 0;
        start = self.f32((trace + field::Trace_start) + field::Vec4_y);
        self.defaultVector(point);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        i = 0;
        'cycle1: while i < (self.u16(mesh + field::MeshBounds_count) as i32) {
            faceTags = triangle + field::Triangle_tags;
            if (self.u32(faceTags) & self.u32(trace + field::Trace_mask)) == 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u32(faceTags) & self.u32(trace + field::Trace_exclude)) != 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            self.put_u32(tags, self.u32(triangle + field::Triangle_tags));
            if self.dotXYZ(
                triangle + field::Triangle_normal,
                trace + field::Trace_direction,
            ) >= 0.0f32
            {
                dst = point;
                self.storeVector(dst, trace + field::Trace_start);
                if (0.0f32
                    != self.projectHeight(
                        point,
                        triangle + field::Triangle_a,
                        triangle + field::Triangle_b,
                        triangle + field::Triangle_c,
                    ))
                    && ((self.f32(height) > self.f32(point + field::Vec4_y))
                        && (start < self.f32(point + field::Vec4_y)))
                {
                    self.put_f32(height, self.f32(point + field::Vec4_y));
                    count = count.wrapping_add(1);
                }
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        count
    }
}

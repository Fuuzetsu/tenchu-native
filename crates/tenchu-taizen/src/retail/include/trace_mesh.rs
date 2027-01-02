use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn traceMesh(&self, mesh: i32, trace: i32, mode: i32) -> i32 {
        let mut i: i32 = 0;
        let mut triangle: i32 = 0;
        let mut tags: i32 = 0;
        self.resetMeshHits(trace);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        i = 0;
        'cycle1: while i < (self.u16(mesh + field::MeshBounds_count) as i32) {
            tags = triangle + field::Triangle_tags;
            if (self.u32(tags) & self.u32(trace + field::Trace_mask)) == 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u32(tags) & self.u32(trace + field::Trace_exclude)) != 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.dotXYZ(
                triangle + field::Triangle_normal,
                trace + field::Trace_direction,
            ) >= 0.0f32
            {
                self.traceFace(trace, triangle, i);
                self.keepNearest(trace);
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        self.i32(trace + field::Trace_count)
    }
    pub(crate) fn traceMeshAlternate(&self, mesh: i32, trace: i32) -> i32 {
        let mut i: i32 = 0;
        let mut triangle: i32 = 0;
        let mut tags: i32 = 0;
        self.resetMeshHits(trace);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        i = 0;
        'cycle1: while i < (self.u16(mesh + field::MeshBounds_count) as i32) {
            tags = triangle + field::Triangle_tags;
            if (self.u32(tags) & self.u32(trace + field::Trace_mask)) == 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u32(tags) & self.u32(trace + field::Trace_exclude)) != 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if self.dotXYZ(
                triangle + field::Triangle_normal,
                trace + field::Trace_direction,
            ) >= 0.0f32
            {
                self.traceFace(trace, triangle, i);
                self.keepNearest(trace);
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        self.i32(trace + field::Trace_count)
    }
}

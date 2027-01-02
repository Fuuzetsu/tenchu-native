use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn roundContact(&self, dst: i32, src: i32) {
        let out: i32 = dst;
        let in_: i32 = src;
        self.round_contact(out, in_);
    }
    pub(crate) fn triangleBounds(&self, min: i32, max: i32, a: i32, b: i32, c: i32) {
        let lo: i32 = min;
        let hi: i32 = max;
        let first: i32 = a;
        let second: i32 = b;
        let third: i32 = c;
        self.triangle_bounds(lo, hi, first, second, third);
    }
    pub(crate) fn storeUnitW(&self, dst: i32, src: i32) {
        let out: i32 = dst;
        let in_: i32 = src;
        self.write4(out, self.vec3(in_).extend(1.));
    }
    pub(crate) fn resolveMesh(
        &self,
        mesh: i32,
        position: i32,
        radius: f32,
        hit: i32,
        min: i32,
        max: i32,
        mask: u32,
        exclude: u32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut trace: i32 = 0;
        let mut triangle: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let mut tags: i32 = 0;
        let mut dst: i32 = 0;
        let mut dst2: i32 = 0;
        let mut dst3: i32 = 0;
        let mut dst4: i32 = 0;
        let mut dst5: i32 = 0;
        let mut normal: i32 = 0;
        let ab = locals.at(0);
        let ac = locals.at(16);
        count = 0;
        trace = self.i32(data::terrainTrace);
        self.put_f32((trace + field::Trace_scale) + field::Vec4_w, 1.0f32);
        self.put_i16(hit + field::TerrainHit_count, 0);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        self.put_f32(hit + field::TerrainHit_distance, 10000.0f32);
        i = 0;
        'cycle1: while i < (self.u16(mesh + field::MeshBounds_count) as i32) {
            tags = triangle + field::Triangle_tags;
            if (self.u32(tags) & mask) == 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if (self.u32(tags) & exclude) != 0 {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            self.storeVector(trace + field::Trace_a, triangle + field::Triangle_a);
            dst = trace + field::Trace_b;
            self.storeVector(dst, triangle + field::Triangle_b);
            dst = trace + field::Trace_c;
            self.storeVector(dst, triangle + field::Triangle_c);
            self.triangleBounds(
                trace + field::Trace_end,
                trace + field::Trace_faceMax,
                trace + field::Trace_a,
                trace + field::Trace_b,
                trace + field::Trace_c,
            );
            if !((self.f32((trace + field::Trace_faceMax) + field::Vec4_y)
                > self.f32(min + field::Vec4_y))
                && (self.f32((trace + field::Trace_end) + field::Vec4_y)
                    < self.f32(max + field::Vec4_y)))
            {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.f32((trace + field::Trace_faceMax) + field::Vec4_x)
                > self.f32(min + field::Vec4_x))
                && (self.f32((trace + field::Trace_end) + field::Vec4_x)
                    < self.f32(max + field::Vec4_x)))
            {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.f32((trace + field::Trace_faceMax) + field::Vec4_z)
                > self.f32(min + field::Vec4_z))
                && (self.f32((trace + field::Trace_end) + field::Vec4_z)
                    < self.f32(max + field::Vec4_z)))
            {
                {
                    let prior_value = triangle;
                    triangle = prior_value.wrapping_add(64);
                };
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dst2 = trace + field::Trace_base;
            self.storeVector(dst2, trace + field::Trace_a);
            self.storeUnitW(
                trace + field::Trace_scale,
                triangle + field::Triangle_normal,
            );
            distance = self.planeIntersection(
                position,
                triangle + field::Triangle_normal,
                triangle + field::Triangle_normal,
                self.f32((triangle + field::Triangle_b) + field::Vec4_w),
            );
            dst3 = trace + field::Trace_intersection;
            self.scaleXYZ(dst3, distance, trace + field::Trace_scale);
            self.roundContact(
                trace + field::Trace_rounded,
                trace + field::Trace_intersection,
            );
            dst4 = trace + field::Trace_projection;
            self.addXYZ(dst4, position, trace + field::Trace_rounded);
            dst4 = trace + field::Trace_candidate;
            self.storeVector(dst4, trace + field::Trace_projection);
            self.put_i32(
                trace + field::Trace_found,
                self.pointInTriangle(
                    trace + field::Trace_candidate,
                    triangle + field::Triangle_a,
                    triangle + field::Triangle_b,
                    triangle + field::Triangle_c,
                ),
            );
            if (self.i32(trace + field::Trace_found) != 0) && (distance < radius) {
                dst5 = trace + field::Trace_end;
                normal = trace + field::Trace_scale;
                self.scaleXYZ(dst5, -(radius - distance), normal);
                self.addXYZ(position, position, trace + field::Trace_end);
                self.addXYZ(min, min, trace + field::Trace_end);
                self.addXYZ(max, max, trace + field::Trace_end);
                self.storeVector(hit + field::TerrainHit_point, position);
                self.put_f32(hit + field::TerrainHit_distance, distance);
                self.put_i32(hit + field::TerrainHit_index, i);
                count = count.wrapping_add(1);
                self.initFaceVector(ab);
                self.initFaceVector(ac);
                self.copyFaceVector(
                    (hit + field::TerrainHit_face) + field::TerrainFace_a,
                    triangle + field::Triangle_a,
                );
                self.copyFaceVector(
                    (hit + field::TerrainHit_face) + field::TerrainFace_b,
                    triangle + field::Triangle_b,
                );
                self.copyFaceVector(
                    (hit + field::TerrainHit_face) + field::TerrainFace_c,
                    triangle + field::Triangle_c,
                );
                self.copyFaceVector(
                    (hit + field::TerrainHit_face) + field::TerrainFace_plane,
                    triangle + field::Triangle_normal,
                );
                self.faceEdge(
                    ab,
                    triangle + field::Triangle_b,
                    triangle + field::Triangle_a,
                );
                self.faceEdge(
                    ac,
                    triangle + field::Triangle_c,
                    triangle + field::Triangle_a,
                );
                self.crossFaceEdges(
                    (hit + field::TerrainHit_face) + field::TerrainFace_normal,
                    ac,
                    ab,
                );
                self.normalizeFaceVector(
                    (hit + field::TerrainHit_face) + field::TerrainFace_normal,
                );
                self.put_u32(
                    (hit + field::TerrainHit_face) + field::TerrainFace_tags,
                    self.u32(triangle + field::Triangle_tags),
                );
                self.put_i16(
                    hit + field::TerrainHit_count,
                    self.i16(hit + field::TerrainHit_count).wrapping_add(1),
                );
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn normalizeFaceVector(&self, v: i32) {
        self.normalizeInPlace(v);
    }
    pub(crate) fn crossFaceEdges(&self, dst: i32, a: i32, b: i32) {
        self.crossProduct(dst, a, b);
    }
    pub(crate) fn faceEdge(&self, dst: i32, to: i32, from: i32) {
        self.subtractXYZ(dst, to, from);
    }
    pub(crate) fn copyFaceVector(&self, dst: i32, src: i32) {
        self.storeVector(dst, src);
    }
    pub(crate) fn initFaceVector(&self, dst: i32) {
        self.defaultVector(dst);
    }
    pub(crate) fn setTerrainFace(&self, face: i32, triangle: i32) {
        let locals = self.locals(32);
        let ab = locals.at(0);
        let ac = locals.at(16);
        let mut dst: i32 = 0;
        let mut normal: i32 = 0;
        let mut first: i32 = 0;
        self.initFaceVector(ab);
        self.initFaceVector(ac);
        self.copyFaceVector(face + field::TerrainFace_a, triangle + field::Triangle_a);
        dst = face + field::TerrainFace_b;
        self.copyFaceVector(dst, triangle + field::Triangle_b);
        dst = face + field::TerrainFace_c;
        self.copyFaceVector(dst, triangle + field::Triangle_c);
        dst = face + field::TerrainFace_plane;
        self.copyFaceVector(dst, triangle + field::Triangle_normal);
        dst = ab;
        self.faceEdge(
            dst,
            triangle + field::Triangle_b,
            triangle + field::Triangle_a,
        );
        dst = ac;
        self.faceEdge(
            dst,
            triangle + field::Triangle_c,
            triangle + field::Triangle_a,
        );
        normal = face + field::TerrainFace_normal;
        first = ac;
        self.crossFaceEdges(normal, first, ab);
        self.normalizeFaceVector(face + field::TerrainFace_normal);
        self.put_u32(
            face + field::TerrainFace_tags,
            self.u32(triangle + field::Triangle_tags),
        );
    }
    pub(crate) fn copyTerrainFace(&self, face: i32, triangle: i32) {
        self.setTerrainFace(face, triangle);
    }
    pub(crate) fn finishTerrainHit(&self, hit: i32, trace: i32) {
        let mut point: i32 = 0;
        if self.i32(((trace + 1152) + field::Trace_nearest) + field::Contact_triangle) != 0 {
            point = hit + field::TerrainHit_point;
            self.copyFaceVector(
                point,
                ((trace + 1152) + field::Trace_nearest) + field::Contact_point,
            );
            self.put_f32(
                hit + field::TerrainHit_distance,
                self.f32(((trace + 1152) + field::Trace_nearest) + field::Contact_distance),
            );
            self.setTerrainFace(
                hit + field::TerrainHit_face,
                self.i32(((trace + 1152) + field::Trace_nearest) + field::Contact_triangle),
            );
            self.put_i16(hit + field::TerrainHit_count, 1);
            self.put_i32(
                hit + field::TerrainHit_index,
                self.i32(((trace + 1152) + field::Trace_nearest) + field::Contact_index),
            );
        } else {
            self.put_i16(hit + field::TerrainHit_count, 0);
        }
        if self.i32(((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle) != 0 {
            self.copyFaceVector(
                hit + field::TerrainHit_otherPoint,
                ((trace + 1152) + field::Trace_otherNearest) + field::Contact_point,
            );
            self.put_f32(
                hit + field::TerrainHit_otherDistance,
                self.f32(((trace + 1152) + field::Trace_otherNearest) + field::Contact_distance),
            );
            self.setTerrainFace(
                hit + field::TerrainHit_otherFace,
                self.i32(((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle),
            );
            self.put_i16(hit + field::TerrainHit_otherCount, 1);
        } else {
            self.put_i16(hit + field::TerrainHit_otherCount, 0);
        }
    }
    pub(crate) fn resetMeshHits(&self, trace: i32) {
        self.put_i32(trace + field::Trace_count, 0);
        self.put_i32(trace + field::Trace_otherCount, 0);
        self.put_f32((trace + field::Trace_scale) + field::Vec4_w, 1.0f32);
        self.put_f32(
            ((trace + 1024) + field::Trace_otherHit) + field::Contact_distance,
            0.0f32,
        );
        self.put_f32(
            ((trace + 1024) + field::Trace_hit) + field::Contact_distance,
            0.0f32,
        );
        self.put_i32(
            ((trace + 1024) + field::Trace_otherHit) + field::Contact_triangle,
            0,
        );
        self.put_i32(
            ((trace + 1024) + field::Trace_hit) + field::Contact_triangle,
            0,
        );
    }
    pub(crate) fn pointOnRay(&self, dst: i32, start: i32, dir: i32, distance: f32) {
        let out: i32 = dst;
        let origin: i32 = start;
        let direction: i32 = dir;
        self.offsetPoint(out, origin, direction, distance);
    }
    pub(crate) fn traceFace(&self, trace: i32, triangle: i32, index: i32) {
        self.put_i32(trace + field::Trace_triangle, triangle);
        self.put_i32(trace + field::Trace_index, index);
        self.put_i32(
            trace + field::Trace_found,
            self.intersectTriangle(
                trace + field::Trace_start,
                trace + field::Trace_direction,
                triangle + field::Triangle_a,
                triangle + field::Triangle_b,
                triangle + field::Triangle_c,
                trace + field::Trace_distance,
                0,
                0,
            ),
        );
        self.pointOnRay(
            trace + field::Trace_intersection,
            trace + field::Trace_start,
            trace + field::Trace_direction,
            self.f32(trace + field::Trace_distance),
        );
        self.roundContact(
            trace + field::Trace_point,
            trace + field::Trace_intersection,
        );
    }
    pub(crate) fn keepNearest(&self, trace: i32) {
        let mut point: i32 = 0;
        if (((self.i32(trace + field::Trace_found) != 0)
            && (self.f32(trace + field::Trace_distance) > 0.0f32))
            && (self.f32(trace + field::Trace_distance) <= self.f32(trace + field::Trace_length)))
            && ((self.i32(trace + field::Trace_count) == 0)
                || (self.f32(trace + field::Trace_distance)
                    < self.f32(((trace + 1024) + field::Trace_hit) + field::Contact_distance)))
        {
            point = ((trace + 1024) + field::Trace_hit) + field::Contact_point;
            self.storeVector(point, trace + field::Trace_point);
            self.put_f32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_distance,
                self.f32(trace + field::Trace_distance),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_index,
                self.i32(trace + field::Trace_index),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_triangle,
                self.i32(trace + field::Trace_triangle),
            );
            self.put_i32(
                trace + field::Trace_count,
                self.i32(trace + field::Trace_count).wrapping_add(1),
            );
        }
    }
    pub(crate) fn traceMeshWithNormal(&self, mesh: i32, trace: i32, mode: i32) -> i32 {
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
                self.put_i32(
                    trace + field::Trace_foundOther,
                    self.intersectTriangle(
                        trace + field::Trace_start,
                        triangle + field::Triangle_normal,
                        triangle + field::Triangle_a,
                        triangle + field::Triangle_b,
                        triangle + field::Triangle_c,
                        trace + field::Trace_otherDistance,
                        0,
                        0,
                    ),
                );
                self.pointOnRay(
                    trace + field::Trace_intersection,
                    trace + field::Trace_start,
                    triangle + field::Triangle_normal,
                    self.f32(trace + field::Trace_otherDistance),
                );
                self.roundContact(
                    trace + field::Trace_projection,
                    trace + field::Trace_intersection,
                );
                self.keepNearestHits(trace);
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        self.i32(trace + field::Trace_count) + self.i32(trace + field::Trace_otherCount)
    }
    pub(crate) fn traceMeshContacts(&self, mesh: i32, trace: i32, mode: i32) -> i32 {
        let locals = self.locals(16);
        let unused = locals.at(0);
        let mut contact: i32 = 0;
        let mut i: i32 = 0;
        let mut triangle: i32 = 0;
        let mut tags: i32 = 0;
        let mut point: i32 = 0;
        self.resetMeshHits(trace);
        triangle = self.i32(mesh + field::MeshBounds_triangles);
        self.put_f32(unused + field::Vec4_w, 0.0f32);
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
                self.put_i32(
                    trace + field::Trace_foundOther,
                    self.intersectTriangle(
                        trace + field::Trace_start,
                        triangle + field::Triangle_normal,
                        triangle + field::Triangle_a,
                        triangle + field::Triangle_b,
                        triangle + field::Triangle_c,
                        trace + field::Trace_otherDistance,
                        0,
                        0,
                    ),
                );
                self.pointOnRay(
                    trace + field::Trace_intersection,
                    trace + field::Trace_start,
                    triangle + field::Triangle_normal,
                    self.f32(trace + field::Trace_otherDistance),
                );
                self.roundContact(
                    trace + field::Trace_otherPoint,
                    trace + field::Trace_intersection,
                );
                if (((self.i32(trace + field::Trace_foundOther) != 0)
                    && (self.f32(trace + field::Trace_otherDistance) > 0.0f32))
                    && (self.f32(trace + field::Trace_otherDistance)
                        <= self.f32(trace + field::Trace_length)))
                    && (self.i32(trace + field::Trace_capacity)
                        > self.i32(trace + field::Trace_used))
                {
                    contact = self.i32(trace + field::Trace_contacts);
                    contact = contact + self.i32(trace + field::Trace_used) * 48;
                    point = contact + field::Contact_point;
                    self.storeVector(point, trace + field::Trace_otherPoint);
                    self.put_f32(
                        contact + field::Contact_distance,
                        self.f32(trace + field::Trace_otherDistance),
                    );
                    self.put_i32(
                        contact + field::Contact_index,
                        self.i32(trace + field::Trace_index),
                    );
                    self.put_i32(
                        contact + field::Contact_triangle,
                        self.i32(trace + field::Trace_triangle),
                    );
                    self.put_i32(
                        trace + field::Trace_used,
                        self.i32(trace + field::Trace_used).wrapping_add(1),
                    );
                }
            }
            {
                let prior_value = triangle;
                triangle = prior_value.wrapping_add(64);
            };
            i = i.wrapping_add(1);
        }
        self.i32(trace + field::Trace_count)
    }
    pub(crate) fn keepNearestHits(&self, trace: i32) {
        let mut point: i32 = 0;
        if (((self.i32(trace + field::Trace_found) != 0)
            && (self.f32(trace + field::Trace_distance) > 0.0f32))
            && (self.f32(trace + field::Trace_distance) <= self.f32(trace + field::Trace_length)))
            && ((self.i32(trace + field::Trace_count) == 0)
                || (self.f32(trace + field::Trace_distance)
                    < self.f32(((trace + 1024) + field::Trace_hit) + field::Contact_distance)))
        {
            point = ((trace + 1024) + field::Trace_hit) + field::Contact_point;
            self.storeVector(point, trace + field::Trace_point);
            self.put_f32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_distance,
                self.f32(trace + field::Trace_distance),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_index,
                self.i32(trace + field::Trace_index),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_hit) + field::Contact_triangle,
                self.i32(trace + field::Trace_triangle),
            );
            self.put_i32(
                trace + field::Trace_count,
                self.i32(trace + field::Trace_count).wrapping_add(1),
            );
        }
        if (((self.i32(trace + field::Trace_foundOther) != 0)
            && (self.f32(trace + field::Trace_otherDistance) > 0.0f32))
            && (self.f32(trace + field::Trace_otherDistance)
                <= self.f32(trace + field::Trace_length)))
            && ((self.i32(trace + field::Trace_otherCount) == 0)
                || (self.f32(trace + field::Trace_otherDistance)
                    < self.f32(((trace + 1024) + field::Trace_otherHit) + field::Contact_distance)))
        {
            point = ((trace + 1024) + field::Trace_otherHit) + field::Contact_point;
            self.storeVector(point, trace + field::Trace_otherPoint);
            self.put_f32(
                ((trace + 1024) + field::Trace_otherHit) + field::Contact_distance,
                self.f32(trace + field::Trace_otherDistance),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_otherHit) + field::Contact_index,
                self.i32(trace + field::Trace_index),
            );
            self.put_i32(
                ((trace + 1024) + field::Trace_otherHit) + field::Contact_triangle,
                self.i32(trace + field::Trace_triangle),
            );
            self.put_i32(
                trace + field::Trace_otherCount,
                self.i32(trace + field::Trace_otherCount).wrapping_add(1),
            );
        }
    }
    pub(crate) fn intersectTriangle(
        &self,
        origin: i32,
        direction: i32,
        a: i32,
        b: i32,
        c: i32,
        distance: i32,
        outU: i32,
        outV: i32,
    ) -> i32 {
        let locals = self.locals(80);
        let ab = locals.at(0);
        let ac = locals.at(16);
        let p = locals.at(32);
        let offset = locals.at(48);
        let q = locals.at(64);
        let mut det: f32 = 0.0f32;
        let mut u: f32 = 0.0f32;
        let mut v: f32 = 0.0f32;
        let mut inv: f32 = 0.0f32;
        let mut t: f32 = 0.0f32;
        let mut cross: i32 = 0;
        let mut cross2: i32 = 0;
        let mut left: i32 = 0;
        let mut cross3: i32 = 0;
        let mut left2: i32 = 0;
        let epsilon: f32 = 9.999999747378752e-06f32;
        self.subtractVector(ab, b, a);
        self.subtractVector(ac, c, a);
        cross = p;
        self.crossFaceEdges(cross, direction, ac);
        det = self.dotXYZ(ab, p);
        if det > epsilon {
            self.subtractVector(offset, origin, a);
            u = self.dotXYZ(offset, p);
            if (u < 0.0f32) || (u > (det + 800.0f32)) {
                return 0;
            }
            cross2 = q;
            left = offset;
            self.crossFaceEdges(cross2, left, ab);
            v = self.dotXYZ(direction, q);
            if (v < 0.0f32) || ((u + v) > (det + 800.0f32)) {
                return 0;
            }
        } else if det < -epsilon {
            self.subtractVector(offset, origin, a);
            u = self.dotXYZ(offset, p);
            if (u > 0.0f32) || (u < (det - 800.0f32)) {
                return 0;
            }
            cross3 = q;
            left2 = offset;
            self.crossFaceEdges(cross3, left2, ab);
            v = self.dotXYZ(direction, q);
            if (v > 0.0f32) || ((u + v) < (det - 800.0f32)) {
                return 0;
            }
        } else {
            return 0;
        }
        inv = 1.0f32 / det;
        t = self.dotXYZ(ac, q);
        t = t * inv;
        u = u * inv;
        v = v * inv;
        if distance != 0 {
            self.put_f32(distance, t);
        }
        if outU != 0 {
            self.put_f32(outU, u);
        }
        if outV != 0 {
            self.put_f32(outV, v);
        }
        1
    }
    pub(crate) fn planeIntersection(
        &self,
        point: i32,
        direction: i32,
        normal: i32,
        offset: f32,
    ) -> f32 {
        let distance: f32 = offset + self.dotXYZ(normal, point);
        let slope: f32 = self.dotXYZ(normal, direction);
        if (slope as f32).abs() < 0.0010000000474974513f32 {
            return -1.0f32;
        }
        -(distance / slope)
    }
    pub(crate) fn pointInTriangle(&self, point: i32, a: i32, b: i32, c: i32) -> i32 {
        let locals = self.locals(80);
        let dots = locals.at(0);
        let ab = locals.at(32);
        let ac = locals.at(48);
        let ap = locals.at(64);
        let mut u: f32 = 0.0f32;
        let mut v: f32 = 0.0f32;
        let mut det: f32 = 0.0f32;
        self.subtractVector(ab, b, a);
        self.subtractVector(ac, c, a);
        self.subtractVector(ap, point, a);
        self.put_f32(ab + field::Vec4_w, 1.0f32);
        self.put_f32(ac + field::Vec4_w, 1.0f32);
        self.put_f32(ap + field::Vec4_w, 1.0f32);
        self.put_f32(dots + 0, self.dotXYZ(ap, ab));
        self.put_f32(dots + 4, self.dotXYZ(ac, ac));
        self.put_f32(dots + 8, self.dotXYZ(ap, ac));
        self.put_f32(dots + 12, self.dotXYZ(ac, ab));
        self.put_f32(dots + 16, self.dotXYZ(ab, ab));
        u = (self.f32(dots + 0) * self.f32(dots + 4)) - (self.f32(dots + 8) * self.f32(dots + 12));
        if u < 0.0f32 {
            return 0;
        }
        v = (self.f32(dots + 8) * self.f32(dots + 16)) - (self.f32(dots + 0) * self.f32(dots + 12));
        if v < 0.0f32 {
            return 0;
        }
        det = (self.f32(dots + 16) * self.f32(dots + 4))
            - (self.f32(dots + 12) * self.f32(dots + 12));
        !(((u + v) - det) > 0.0f32) as i32
    }
}

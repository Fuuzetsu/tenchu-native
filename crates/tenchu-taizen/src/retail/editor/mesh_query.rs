use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getFaceNormal(&self, normal: i32, face: i32) {
        let src: i32 = face + field::TerrainFace_normal;
        self.write4(normal, self.vec3(src).extend(0.));
    }
    pub(crate) fn releaseTerrain(&self) {
        self.put_i32(data::cells, 0);
        self.put_i16(data::cellCount, 0);
        self.put_i16(data::cellWidth, 0);
        self.put_i16(data::cellDepth, 0);
        self.put_i16(data::cellLayers, 0);
        self.put_i16(data::cellSize, 0);
        self.releaseMapMeshes();
    }
    pub(crate) fn initTerrain(&self, finished: i32) -> i32 {
        self.startMeshBuild(finished);
        self.put_i16(
            data::cellWidth,
            self.u8(data::stageMap + field::MapData_width) as i16,
        );
        self.put_i16(
            data::cellDepth,
            self.u8(data::stageMap + field::MapData_depth) as i16,
        );
        self.put_i16(
            data::cellLayers,
            (if (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 12 {
                self.u8(data::stageMap + field::MapData_layers) as i32
            } else {
                (self.u8(data::stageMap + field::MapData_layers) as i32) + 1
            }) as i16,
        );
        self.put_i16(data::cellSize, 200);
        self.put_f32(data::terrainCellSize, 200.0f32);
        1
    }
    pub(crate) fn enableMesh(&self, mesh: i32, enabled: i32) {
        if enabled == 1 {
            {
                let place = mesh + field::MeshBounds_group;
                self.put_u8(place, ((self.u8(place) as i32) & !16) as u8);
            };
        } else {
            {
                let place = mesh + field::MeshBounds_group;
                self.put_u8(place, ((self.u8(place) as i32) | 16) as u8);
            };
        }
    }
    pub(crate) fn findObjectMesh(&self, cell: i32, id: u32) -> i32 {
        let mut mesh: i32 = 0;
        if cell >= (self.i16(data::cellCount) as i32) {
            return 0;
        }
        mesh = self.i32(self.i32(data::cells) + cell * 4);
        'cycle1: while mesh != 0 {
            if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                mesh = self.i32(mesh + field::MeshBounds_next);
                continue 'cycle1;
            }
            if (((self.u8(mesh + field::MeshBounds_group) as i32) & 64) != 0)
                && (id == (self.u16(mesh + field::MeshBounds_surface) as u32))
            {
                return mesh;
            }
            mesh = self.i32(mesh + field::MeshBounds_next);
        }
        0
    }
    pub(crate) fn cellIndex(&self, pos: i32) -> i32 {
        let halfSize: f32 = ((self.i16(data::cellSize) as i32) / 2) as f32;
        let mut x: i32 = ((self.f32(pos + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32;
        let mut z: i32 = ((self.f32(pos + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32;
        x = if x < (self.i16(data::cellWidth) as i32) {
            x
        } else {
            self.i16(data::cellWidth) as i32
        };
        z = if z < (self.i16(data::cellDepth) as i32) {
            z
        } else {
            self.i16(data::cellDepth) as i32
        };
        x = if 0 > x { 0 } else { x };
        z = if 0 > z { 0 } else { z };
        x + (z * (self.i16(data::cellWidth) as i32))
    }
    pub(crate) fn touchNearbySurfaces(&self, pos: i32) {
        let mut mesh: i32 = 0;
        let cell: i32 = self.cellIndex(pos);
        if cell < (self.i16(data::cellCount) as i32) {
            mesh = self.i32(self.i32(data::cells) + cell * 4);
            'cycle1: while mesh != 0 {
                if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                    mesh = self.i32(mesh + field::MeshBounds_next);
                    continue 'cycle1;
                }
                if (self.f32((mesh + field::MeshBounds_min) + field::Vec4_y)
                    >= (self.f32(pos + field::Vec4_y) + ((self.i16(data::cellSize) as i32) as f32)))
                    || (self.f32((mesh + field::MeshBounds_max) + field::Vec4_y)
                        <= (self.f32(pos + field::Vec4_y)
                            - ((self.i16(data::cellSize) as i32) as f32)))
                {
                    mesh = self.i32(mesh + field::MeshBounds_next);
                    continue 'cycle1;
                }
                self.touchSurface(self.u16(mesh + field::MeshBounds_surface) as i32, pos);
                mesh = self.i32(mesh + field::MeshBounds_next);
            }
        }
    }
    pub(crate) fn cellHasSurface(&self, cell: i32, layer: i32, mask: i32) -> i32 {
        let mut mesh: i32 = 0;
        if cell >= (self.i16(data::cellCount) as i32) {
            return 0;
        }
        mesh = self.i32(self.i32(data::cells) + cell * 4);
        'cycle1: while mesh != 0 {
            if ((self.u8(mesh + field::MeshBounds_layer) as i32) != layer)
                || (((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0)
            {
                mesh = self.i32(mesh + field::MeshBounds_next);
                continue 'cycle1;
            }
            if self.surfaceFlags(self.u16(mesh + field::MeshBounds_surface) as i32, mask) != 0 {
                return 1;
            }
            mesh = self.i32(mesh + field::MeshBounds_next);
        }
        0
    }
    pub(crate) fn projectHeight(&self, point: i32, a: i32, b: i32, c: i32) -> f32 {
        let out: i32 = point;
        let first: i32 = a;
        let second: i32 = b;
        let third: i32 = c;
        let normalY: f32 = self.project_height(out, first, second, third);
        normalY
    }
    pub(crate) fn unitDirection(&self, dst: i32, delta: i32) -> f32 {
        let mut length: f32 = 0.0f32;
        let out: i32 = dst;
        let in_: i32 = delta;
        length = self.vec3(in_).length();
        self.write3(out, self.vec3(in_) * length.recip());
        length
    }
    pub(crate) fn traceBounds(&self, trace: i32, start: i32, delta: i32) {
        let mut dst: i32 = 0;
        let end: i32 = trace + field::Trace_end;
        self.addXYZ(end, delta, start);
        self.put_f32((trace + field::Trace_end) + field::Vec4_w, 0.0f32);
        dst = trace + field::Trace_min;
        self.minVector(dst, trace + field::Trace_end, start);
        dst = trace + field::Trace_max;
        self.maxVector(dst, trace + field::Trace_end, start);
    }
    pub(crate) fn overlapsTraceY(&self, mesh: i32, trace: i32) -> i32 {
        if self.f32((mesh + field::MeshBounds_min) + field::Vec4_y)
            > self.f32((trace + field::Trace_max) + field::Vec4_y)
        {
            return 0;
        }
        if self.f32((mesh + field::MeshBounds_max) + field::Vec4_y)
            < self.f32((trace + field::Trace_min) + field::Vec4_y)
        {
            return 0;
        }
        1
    }
    pub(crate) fn traceTerrain(
        &self,
        start: i32,
        delta: i32,
        hit: i32,
        mask: u32,
        flags: i32,
        mode: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut zEnd: i32 = 0;
        let mut xEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let mut x: i32 = 0;
        let first = locals.at(0);
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut cell: i32 = 0;
        let mut dst: i32 = 0;
        count = 0;
        self.memset(first, 0, 8);
        self.put_i32(first + 0, -1);
        self.put_i32(first + 4, -1);
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.put_i32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
            0,
        );
        self.put_i32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
            100000.0f32,
        );
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, flags as u32);
        self.storeVector(trace + field::Trace_delta, delta);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.traceBounds(trace, start, delta);
        self.storeVector(trace + field::Trace_start, start);
        xEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        xEnd = xEnd.wrapping_add(1);
        zEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        zEnd = zEnd.wrapping_add(1);
        self.put_i32(
            first + 0,
            ((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        self.put_i32(
            first + 4,
            ((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        xEnd = xEnd + self.i32(first + 0);
        xEnd = if xEnd < (self.i16(data::cellWidth) as i32) {
            xEnd
        } else {
            self.i16(data::cellWidth) as i32
        };
        zEnd = zEnd + self.i32(first + 4);
        zEnd = if zEnd < (self.i16(data::cellDepth) as i32) {
            zEnd
        } else {
            self.i16(data::cellDepth) as i32
        };
        self.put_i32(
            first + 0,
            if 0 > self.i32(first + 0) {
                0
            } else {
                self.i32(first + 0)
            },
        );
        self.put_i32(
            first + 4,
            if 0 > self.i32(first + 4) {
                0
            } else {
                self.i32(first + 4)
            },
        );
        xEnd = if 0 > xEnd { 0 } else { xEnd };
        zEnd = if 0 > zEnd { 0 } else { zEnd };
        z = self.i32(first + 4);
        'cycle1: while z < zEnd {
            x = self.i32(first + 0);
            'cycle2: while x < xEnd {
                cell = x + (z * (self.i16(data::cellWidth) as i32));
                if cell >= (self.i16(data::cellCount) as i32) {
                    x = x.wrapping_add(1);
                    continue 'cycle2;
                }
                mesh = self.i32(self.i32(data::cells) + cell * 4);
                'cycle3: while mesh != 0 {
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.traceMesh(mesh, trace, mode) != 0 {
                        count = count.wrapping_add(1);
                        if ((self.f32(
                            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
                        ) >= self
                            .f32(((trace + 1024) + field::Trace_hit) + field::Contact_distance))
                            || (self.i32(
                                ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
                            ) == 0))
                            && (self
                                .i32(((trace + 1024) + field::Trace_hit) + field::Contact_triangle)
                                != 0)
                        {
                            dst = ((trace + 1152) + field::Trace_nearest) + field::Contact_point;
                            self.storeVector(
                                dst,
                                ((trace + 1024) + field::Trace_hit) + field::Contact_point,
                            );
                            self.put_i32(
                                ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
                                self.i32(
                                    ((trace + 1024) + field::Trace_hit) + field::Contact_triangle,
                                ),
                            );
                            self.put_f32(
                                ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
                                self.f32(
                                    ((trace + 1024) + field::Trace_hit) + field::Contact_distance,
                                ),
                            );
                        }
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if hit != 0 {
            self.finishTerrainHit(hit, trace);
        }
        count
    }
    pub(crate) fn traceLastTerrain(
        &self,
        start: i32,
        delta: i32,
        hit: i32,
        mask: u32,
        flags: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut zEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut xEnd: i32 = 0;
        let first = locals.at(0);
        let mut cell: i32 = 0;
        count = 0;
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.put_i32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
            100000.0f32,
        );
        self.put_i32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_distance,
            100000.0f32,
        );
        self.storeVector(trace + field::Trace_start, start);
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, flags as u32);
        self.storeVector(trace + field::Trace_delta, delta);
        self.traceBounds(trace, start, delta);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.memset(first, 0, 8);
        self.put_i32(first + 0, -1);
        self.put_i32(first + 4, -1);
        xEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        xEnd = xEnd.wrapping_add(1);
        zEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        zEnd = zEnd.wrapping_add(1);
        self.put_i32(
            first + 0,
            ((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        self.put_i32(
            first + 4,
            ((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        xEnd = xEnd + self.i32(first + 0);
        xEnd = if xEnd < (self.i16(data::cellWidth) as i32) {
            xEnd
        } else {
            self.i16(data::cellWidth) as i32
        };
        zEnd = zEnd + self.i32(first + 4);
        zEnd = if zEnd < (self.i16(data::cellDepth) as i32) {
            zEnd
        } else {
            self.i16(data::cellDepth) as i32
        };
        self.put_i32(
            first + 0,
            if 0 > self.i32(first + 0) {
                0
            } else {
                self.i32(first + 0)
            },
        );
        self.put_i32(
            first + 4,
            if 0 > self.i32(first + 4) {
                0
            } else {
                self.i32(first + 4)
            },
        );
        xEnd = if 0 > xEnd { 0 } else { xEnd };
        zEnd = if 0 > zEnd { 0 } else { zEnd };
        z = self.i32(first + 4);
        'cycle1: while z < zEnd {
            x = self.i32(first + 0);
            'cycle2: while x < xEnd {
                cell = x + (z * (self.i16(data::cellWidth) as i32));
                if cell >= (self.i16(data::cellCount) as i32) {
                    x = x.wrapping_add(1);
                    continue 'cycle2;
                }
                mesh = self.i32(self.i32(data::cells) + cell * 4);
                'cycle3: while mesh != 0 {
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.traceMeshAlternate(mesh, trace) != 0 {
                        count = count.wrapping_add(1);
                        if self.i32(((trace + 1024) + field::Trace_hit) + field::Contact_triangle)
                            != 0
                        {
                            self.memcpy(
                                (trace + 1152) + field::Trace_nearest,
                                (trace + 1024) + field::Trace_hit,
                                48,
                            );
                        }
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if hit != 0 {
            if count != 0 {
                self.finishTerrainHit(hit, trace);
            } else {
                self.put_i16(hit + field::TerrainHit_count, 0);
                self.put_i16(hit + field::TerrainHit_otherCount, 0);
            }
        }
        count
    }
    pub(crate) fn offsetBounds(&self, dst: i32, src: i32, amount: f32) {
        self.write3(dst, self.vec3(src) + glam::Vec3::splat(amount));
    }
    pub(crate) fn expandedTraceBounds(&self, trace: i32, start: i32, delta: i32, radius: f32) {
        let locals = self.locals(16);
        let end = locals.at(0);
        let mut dst: i32 = 0;
        let mut src: i32 = 0;
        self.addXYZ(end, start, delta);
        self.put_f32(end + field::Vec4_w, 0.0f32);
        dst = trace + field::Trace_min;
        self.minVector(dst, end, start);
        dst = trace + field::Trace_max;
        self.maxVector(dst, end, start);
        dst = trace + field::Trace_min;
        src = trace + field::Trace_min;
        self.offsetBounds(dst, src, -radius);
        dst = trace + field::Trace_max;
        src = trace + field::Trace_max;
        self.offsetBounds(dst, src, radius);
    }
    pub(crate) fn traceTerrainWithNormal(
        &self,
        start: i32,
        radius: f32,
        delta: i32,
        hit: i32,
        mask: u32,
        flags: i32,
        mode: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut zEnd: i32 = 0;
        let mut xEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let mut trace: i32 = 0;
        let first = locals.at(0);
        let mut halfSize: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut cell: i32 = 0;
        let mut i: i32 = 0;
        count = 0;
        trace = self.i32(data::terrainTrace);
        self.memset(first, 0, 8);
        self.put_i32(first + 0, -1);
        self.put_i32(first + 4, -1);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.put_i32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
            100000.0f32,
        );
        self.put_i32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_distance,
            100000.0f32,
        );
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, flags as u32);
        self.storeVector(trace + field::Trace_delta, delta);
        self.expandedTraceBounds(trace, start, delta, radius);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.storeVector(trace + field::Trace_start, start);
        xEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        xEnd = xEnd.wrapping_add(1);
        zEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        zEnd = zEnd.wrapping_add(1);
        self.put_i32(
            first + 0,
            ((self.f32((trace + field::Trace_min) + field::Vec4_x) + 100.0f32)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        self.put_i32(
            first + 4,
            ((self.f32((trace + field::Trace_min) + field::Vec4_z) + 100.0f32)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        xEnd = xEnd + self.i32(first + 0);
        xEnd = if xEnd < (self.i16(data::cellWidth) as i32) {
            xEnd
        } else {
            self.i16(data::cellWidth) as i32
        };
        zEnd = zEnd + self.i32(first + 4);
        zEnd = if zEnd < (self.i16(data::cellDepth) as i32) {
            zEnd
        } else {
            self.i16(data::cellDepth) as i32
        };
        self.put_i32(
            first + 0,
            if 0 > self.i32(first + 0) {
                0
            } else {
                self.i32(first + 0)
            },
        );
        self.put_i32(
            first + 4,
            if 0 > self.i32(first + 4) {
                0
            } else {
                self.i32(first + 4)
            },
        );
        xEnd = if 0 > xEnd { 0 } else { xEnd };
        zEnd = if 0 > zEnd { 0 } else { zEnd };
        if zEnd == self.i32(first + 4) {
            {
                let place = first + 4;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        }
        if xEnd == self.i32(first + 0) {
            {
                let place = first + 0;
                self.put_i32(place, self.i32(place).wrapping_add(1));
            };
        }
        z = self.i32(first + 4);
        'cycle1: while z < zEnd {
            x = self.i32(first + 0);
            'cycle2: while x < xEnd {
                cell = x + (z * (self.i16(data::cellWidth) as i32));
                if cell >= (self.i16(data::cellCount) as i32) {
                    x = x.wrapping_add(1);
                    continue 'cycle2;
                }
                mesh = self.i32(self.i32(data::cells) + cell * 4);
                'cycle3: while mesh != 0 {
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.traceMeshWithNormal(mesh, trace, mode) != 0 {
                        count = count.wrapping_add(1);
                        i = 0;
                        'cycle4: while i < 2 {
                            if ((self.f32(
                                ((trace + field::Trace_closest) + i * 48) + field::Contact_distance,
                            ) >= self.f32(
                                ((trace + field::Trace_hits) + i * 48) + field::Contact_distance,
                            )) || (self.i32(
                                ((trace + field::Trace_closest) + i * 48) + field::Contact_triangle,
                            ) == 0))
                                && (self.i32(
                                    ((trace + field::Trace_hits) + i * 48)
                                        + field::Contact_triangle,
                                ) != 0)
                            {
                                self.memcpy(
                                    (trace + field::Trace_closest) + i * 48,
                                    (trace + field::Trace_hits) + i * 48,
                                    48,
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if hit != 0 {
            if count != 0 {
                self.finishTerrainHit(hit, trace);
            } else {
                self.put_i16(hit + field::TerrainHit_count, 0);
                self.put_i16(hit + field::TerrainHit_otherCount, 0);
            }
        }
        count
    }
    pub(crate) fn traceTerrainContacts(
        &self,
        start: i32,
        radius: f32,
        delta: i32,
        hit: i32,
        mask: u32,
        flags: i32,
        contacts: i32,
        capacity: i32,
        used: i32,
        mode: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut zEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut xEnd: i32 = 0;
        let first = locals.at(0);
        let mut cell: i32 = 0;
        count = 0;
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.put_i32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
            0,
        );
        self.put_f32(
            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
            100000.0f32,
        );
        self.put_i32(
            ((trace + 1152) + field::Trace_otherNearest) + field::Contact_triangle,
            0,
        );
        self.put_i32(trace + field::Trace_contacts, contacts);
        self.put_i32(trace + field::Trace_capacity, capacity);
        self.put_i32(trace + field::Trace_used, 0);
        self.expandedTraceBounds(trace, start, delta, radius);
        self.storeVector(trace + field::Trace_start, start);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, flags as u32);
        self.memset(first, 0, 8);
        self.put_i32(first + 0, -1);
        self.put_i32(first + 4, -1);
        xEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        xEnd = xEnd.wrapping_add(1);
        zEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        zEnd = zEnd.wrapping_add(1);
        self.put_i32(
            first + 0,
            ((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        self.put_i32(
            first + 4,
            ((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        xEnd = xEnd + self.i32(first + 0);
        xEnd = if xEnd < (self.i16(data::cellWidth) as i32) {
            xEnd
        } else {
            self.i16(data::cellWidth) as i32
        };
        zEnd = zEnd + self.i32(first + 4);
        zEnd = if zEnd < (self.i16(data::cellDepth) as i32) {
            zEnd
        } else {
            self.i16(data::cellDepth) as i32
        };
        self.put_i32(
            first + 0,
            if 0 > self.i32(first + 0) {
                0
            } else {
                self.i32(first + 0)
            },
        );
        self.put_i32(
            first + 4,
            if 0 > self.i32(first + 4) {
                0
            } else {
                self.i32(first + 4)
            },
        );
        xEnd = if 0 > xEnd { 0 } else { xEnd };
        zEnd = if 0 > zEnd { 0 } else { zEnd };
        z = self.i32(first + 4);
        'cycle1: while z < zEnd {
            x = self.i32(first + 0);
            'cycle2: while x < xEnd {
                cell = x + (z * (self.i16(data::cellWidth) as i32));
                if cell >= (self.i16(data::cellCount) as i32) {
                    x = x.wrapping_add(1);
                    continue 'cycle2;
                }
                mesh = self.i32(self.i32(data::cells) + cell * 4);
                'cycle3: while mesh != 0 {
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.traceMeshContacts(mesh, trace, mode) != 0 {
                        count = count.wrapping_add(1);
                        if ((self.f32(
                            ((trace + 1152) + field::Trace_nearest) + field::Contact_distance,
                        ) >= self
                            .f32(((trace + 1024) + field::Trace_hit) + field::Contact_distance))
                            || (self.i32(
                                ((trace + 1152) + field::Trace_nearest) + field::Contact_triangle,
                            ) == 0))
                            && (self
                                .i32(((trace + 1024) + field::Trace_hit) + field::Contact_triangle)
                                != 0)
                        {
                            self.memcpy(
                                (trace + 1152) + field::Trace_nearest,
                                (trace + 1024) + field::Trace_hit,
                                48,
                            );
                        }
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if hit != 0 {
            if count != 0 {
                self.finishTerrainHit(hit, trace);
            } else {
                self.put_i16(hit + field::TerrainHit_count, 0);
                self.put_i16(hit + field::TerrainHit_otherCount, 0);
            }
            if self.put_i32(used, self.i32(trace + field::Trace_used)) != 0 {
                count = count.wrapping_add(1);
            }
        }
        count
    }
    pub(crate) fn resolveTerrain(
        &self,
        position: i32,
        motion: i32,
        margin: f32,
        radius: f32,
        hit: i32,
        mask: u32,
        exclude: u32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut xEnd: i32 = 0;
        let mut zEnd: i32 = 0;
        let mut min: i32 = 0;
        let mut max: i32 = 0;
        let first = locals.at(0);
        let mut cell: i32 = 0;
        count = 0;
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        min = trace + field::Trace_min;
        self.offsetBounds(min, position, -margin - radius);
        max = trace + field::Trace_max;
        self.offsetBounds(max, position, margin + radius);
        self.memset(first, 0, 8);
        self.put_i32(first + 0, -1);
        self.put_i32(first + 4, -1);
        xEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_x) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        xEnd = xEnd.wrapping_add(1);
        zEnd = (((self.f32((trace + field::Trace_max) + field::Vec4_z) + halfSize)
            / ((self.i16(data::cellSize) as i32) as f32)) as i32)
            - (((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32);
        zEnd = zEnd.wrapping_add(1);
        self.put_i32(
            first + 0,
            ((self.f32((trace + field::Trace_min) + field::Vec4_x) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        self.put_i32(
            first + 4,
            ((self.f32((trace + field::Trace_min) + field::Vec4_z) + halfSize)
                / ((self.i16(data::cellSize) as i32) as f32)) as i32,
        );
        xEnd = xEnd + self.i32(first + 0);
        xEnd = if xEnd < (self.i16(data::cellWidth) as i32) {
            xEnd
        } else {
            self.i16(data::cellWidth) as i32
        };
        zEnd = zEnd + self.i32(first + 4);
        zEnd = if zEnd < (self.i16(data::cellDepth) as i32) {
            zEnd
        } else {
            self.i16(data::cellDepth) as i32
        };
        self.put_i32(
            first + 0,
            if 0 > self.i32(first + 0) {
                0
            } else {
                self.i32(first + 0)
            },
        );
        self.put_i32(
            first + 4,
            if 0 > self.i32(first + 4) {
                0
            } else {
                self.i32(first + 4)
            },
        );
        xEnd = if 0 > xEnd { 0 } else { xEnd };
        zEnd = if 0 > zEnd { 0 } else { zEnd };
        z = self.i32(first + 4);
        'cycle1: while z < zEnd {
            x = self.i32(first + 0);
            'cycle2: while x < xEnd {
                cell = x + (z * (self.i16(data::cellWidth) as i32));
                if cell >= (self.i16(data::cellCount) as i32) {
                    x = x.wrapping_add(1);
                    continue 'cycle2;
                }
                mesh = self.i32(self.i32(data::cells) + cell * 4);
                'cycle3: while mesh != 0 {
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.resolveMesh(
                        mesh,
                        position,
                        radius,
                        trace + field::Trace_resolved,
                        trace + field::Trace_min,
                        trace + field::Trace_max,
                        mask,
                        exclude,
                    ) != 0
                    {
                        self.memcpy(hit, trace + field::Trace_resolved, 240);
                        self.put_i16(
                            hit + field::TerrainHit_count,
                            self.i16((trace + field::Trace_resolved) + field::TerrainHit_count),
                        );
                        count = count.wrapping_add(1);
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        count
    }
    pub(crate) fn pushOutOfTerrain(&self, position: i32, radius: f32, out: i32) -> i32 {
        let locals = self.locals(240);
        let hit = locals.at(0);
        self.put_i16(hit + field::TerrainHit_count, 0);
        self.storeVector(out, position);
        if (self.resolveTerrain(position, 0, 0.0f32, radius, hit, 0xfffffff, 8272) != 0)
            && ((self.i16(hit + field::TerrainHit_count) as i32) != 0)
        {
            self.storeVector(out, hit + field::TerrainHit_point);
            return 1;
        }
        0
    }
}

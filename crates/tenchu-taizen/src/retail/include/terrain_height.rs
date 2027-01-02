use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn ceilingHeight(
        &self,
        position: i32,
        surface: i32,
        mask: u32,
        exclude: i32,
    ) -> f32 {
        let locals = self.locals(64);
        let mut zEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let height = locals.at(0);
        let tags = locals.at(16);
        let delta = locals.at(32);
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut xEnd: i32 = 0;
        let first = locals.at(48);
        let mut cell: i32 = 0;
        count = 0;
        self.put_f32(height, -10000.0f32);
        self.memset(delta, 0, 16);
        self.put_f32(delta + 0, 0.0f32);
        self.put_f32(delta + 4, -10000.0f32);
        self.put_f32(delta + 8, 0.0f32);
        self.put_f32(delta + 12, 0.0f32);
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.traceBounds(trace, position, delta);
        self.storeVector(trace + field::Trace_start, position);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, exclude as u32);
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
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 24) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.meshCeilingHeight(mesh, trace, height, tags) != 0 {
                        count = count.wrapping_add(1);
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if (surface != 0) && (count != 0) {
            self.put_u8(surface, (self.u32(tags).wrapping_shr(8) & 7) as u8);
        }
        if count != 0 {
            return self.f32(height);
        }
        -10000.0f32
    }
    pub(crate) fn terrainHeight(
        &self,
        position: i32,
        surface: i32,
        mask: u32,
        exclude: i32,
    ) -> f32 {
        let locals = self.locals(64);
        let mut zEnd: i32 = 0;
        let mut z: i32 = 0;
        let mut count: i32 = 0;
        let mut mesh: i32 = 0;
        let height = locals.at(0);
        let tags = locals.at(16);
        let delta = locals.at(32);
        let mut trace: i32 = 0;
        let mut halfSize: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut xEnd: i32 = 0;
        let first = locals.at(48);
        let mut cell: i32 = 0;
        count = 0;
        self.put_f32(height, 10000.0f32);
        self.memset(delta, 0, 16);
        self.put_f32(delta + 0, 0.0f32);
        self.put_f32(delta + 4, 10000.0f32);
        self.put_f32(delta + 8, 0.0f32);
        self.put_f32(delta + 12, 0.0f32);
        trace = self.i32(data::terrainTrace);
        halfSize = self.f32(data::terrainCellSize) / 2.0f32;
        self.traceBounds(trace, position, delta);
        self.storeVector(trace + field::Trace_start, position);
        self.put_f32(
            trace + field::Trace_length,
            self.unitDirection(trace + field::Trace_direction, delta),
        );
        self.put_u32(trace + field::Trace_mask, mask);
        self.put_u32(trace + field::Trace_exclude, exclude as u32);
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
                    if ((self.u8(mesh + field::MeshBounds_group) as i32) & 24) != 0 {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if !(self.overlapsTraceY(mesh, trace) != 0) {
                        mesh = self.i32(mesh + field::MeshBounds_next);
                        continue 'cycle3;
                    }
                    if self.meshFloorHeight(mesh, trace, height, tags) != 0 {
                        count = count.wrapping_add(1);
                    }
                    mesh = self.i32(mesh + field::MeshBounds_next);
                }
                x = x.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        if (surface != 0) && (count != 0) {
            self.put_u8(surface, (self.u32(tags).wrapping_shr(8) & 7) as u8);
        }
        if count != 0 {
            return self.f32(height);
        }
        10000.0f32
    }
}

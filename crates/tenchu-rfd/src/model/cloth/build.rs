//! Loaded attachments already contain the spring table. The two camouflage
//! cloths instead start as rectangular grids and build their own.
use super::*;

impl Cloth {
    pub(super) const FILE_SIZE: u32 = std::mem::offset_of!(Cloth, reserved) as u32 + 16;

    pub(super) fn load(&mut self, ram: &Memory<'_>, data: u32) -> Result<u32> {
        // The file starts with the in-memory layout up through the palette slot.
        const END: usize = std::mem::offset_of!(Cloth, reserved);
        bytemuck::bytes_of_mut(self)[..END].copy_from_slice(&ram.bytes(data, END)?);
        let [rows, columns, width, height]: [u32; 4] = ram.read(data + END as u32)?;
        self.rows = rows as i8;
        self.columns = columns as i8;
        self.width = f32::from_bits(width);
        self.height = f32::from_bits(height);
        if self.grid == 0 && i32::from(self.columns) * i32::from(self.rows) == self.count {
            self.grid = 1;
        }
        self.len()?;
        self.index_len()?;
        Ok(Self::FILE_SIZE)
    }

    pub(super) fn index_len(&self) -> Result<usize> {
        if !(0..=768).contains(&self.index_count) || self.index_count % 3 != 0 {
            return Err("Invalid RFD cloth indices".into());
        }
        Ok(self.index_count as usize)
    }

    pub(super) fn grid(&mut self, columns: usize, rows: usize, [dx, dy]: [f32; 2]) -> Result<()> {
        if columns < 2 || rows < 2 || columns.saturating_mul(rows) > self.mesh.len() {
            return Err("Invalid RFD camouflage grid".into());
        }
        self.grid = 1;
        self.count = (columns * rows) as i32;
        self.columns = columns as i8;
        self.rows = rows as i8;
        self.width = dx;
        self.height = dy;
        self.points[0].pinned = 1;
        self.points[columns - 1].pinned = 1;
        self.index_count = 0;
        for row in 0..rows {
            for col in 0..columns {
                let i = row * columns + col;
                self.mesh[i] = Vertex {
                    position: [col as f32 * dx, row as f32 * (0. - dy), 0.],
                    color: u32::MAX,
                    uv: [
                        col as f32 / (columns - 1) as f32,
                        row as f32 / (rows - 1) as f32,
                    ],
                };
                if self.points[i].pinned != 0 {
                    self.points[i].velocity = self.mesh[i].position;
                }
                if row + 1 < rows && col + 1 < columns {
                    let a = i as u16;
                    let b = (i + columns) as u16;
                    let first = self.index_count as usize;
                    self.indices[first..first + 6].copy_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
                    self.index_count += 6;
                }
            }
        }
        Ok(())
    }

    pub(super) fn init(&mut self, device: u32) -> Result<()> {
        self.device = device;
        self.damping = 0.5;
        self.gravity = 0.5;
        self.reserved2 = 0.5f32.to_bits();
        let n = self.len()?;
        let indices = &self.indices[..self.index_len()?];
        if indices.iter().any(|&i| usize::from(i) >= n) {
            return Err("Invalid RFD cloth vertex".into());
        }
        for current in 0..n {
            let mut ids = [u16::MAX; 9];
            let mut distances = [0.; 9];
            let mut used = 0;
            for face in indices.chunks_exact(3) {
                for (i, &index) in face.iter().enumerate() {
                    if usize::from(index) != current {
                        continue;
                    }
                    for (j, &other) in face.iter().enumerate() {
                        if j == i || used == 9 || ids[..used].contains(&other) {
                            continue;
                        }
                        ids[used] = other;
                        distances[used] =
                            (self.position(usize::from(other)) - self.position(current)).length();
                        used += 1;
                    }
                }
            }
            // Equal distances keep the first occurrence in the triangle stream.
            let point = &mut self.points[current];
            point.adjacent.fill(u16::MAX);
            for slot in 0..6 {
                let mut shortest = 10000.;
                let mut next = None;
                for i in 0..used {
                    if ids[i] != u16::MAX && distances[i] < shortest {
                        shortest = distances[i];
                        next = Some(i);
                    }
                }
                let Some(i) = next else {
                    break;
                };
                point.adjacent[slot] = ids[i];
                point.rest[slot] = shortest;
                ids[i] = u16::MAX;
            }
            if point.pinned != 0 {
                self.pins = self.pins.wrapping_add(1);
            }
        }
        Ok(())
    }
}

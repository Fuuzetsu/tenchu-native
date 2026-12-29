//! VIF1 streams consumed by the skin and legacy VU1 programs.
use super::{Batch, Corner, Mesh, Point, at};
use crate::{
    Result,
    darkness::{collision::point, float},
    i16_le, short3, slice, u16_le, u32_le,
};

struct Packet<'a>(&'a [u8]);

impl<'a> Packet<'a> {
    fn new(tag: &'a [u8], legacy: bool) -> Result<Self> {
        let count = u32_le(tag, 0)? & 0xfffff;
        let data = tag.get(16..).ok_or("Missing Kurenai draw packet")?;
        // vu1ObjectMapping relocates the pointer relative to the end of
        // the header. modelDataMappingSkin always replaces it with zero.
        let offset = if legacy { u32_le(tag, 4)? as usize } else { 0 };
        Ok(Self(slice(data, offset, count as usize * 16)?))
    }

    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let data = slice(self.0, 0, size)?;
        self.0 = &self.0[size..];
        Ok(data)
    }

    fn word(&mut self) -> Result<u32> {
        u32_le(self.take(4)?, 0)
    }

    fn expect(&mut self, code: u32) -> Result<()> {
        let actual = self.word()?;
        if actual != code {
            return Err(format!("Expected Kurenai VIF {code:#x}, got {actual:#x}"));
        }
        Ok(())
    }

    fn unpack(&mut self, code: u32) -> Result<usize> {
        let actual = self.word()?;
        if actual & 0xff00ffff != code {
            return Err(format!(
                "Invalid Kurenai VIF unpack {actual:#x}, expected {code:#x}"
            ));
        }
        Ok((actual >> 16 & 255) as usize)
    }

    fn more(&mut self) -> Result<bool> {
        while !self.0.is_empty() && u32_le(self.0, 0)? == 0 {
            self.take(4)?;
        }
        Ok(!self.0.is_empty())
    }
}

fn bone(offset: u32) -> Result<u8> {
    if offset >= 29 * 4 || offset & 3 != 0 {
        return Err(format!("Invalid Kurenai VU1 matrix offset {offset}"));
    }
    Ok((offset / 4) as u8)
}

fn packed(data: &[u8], weights: Option<&[u8]>) -> Result<Point> {
    let mut p = Point {
        position: short3(data, 0)?.map(|n| f32::from(n) / 16.),
        normal: short3(data, 8)?.map(|n| f32::from(n) / 4096.),
        bones: [bone(u16_le(data, 6)?.into())?, 0],
        weights: [4096, 0],
    };
    if let Some(w) = weights {
        p.bones[1] = bone(u16_le(data, 14)?.into())?;
        p.weights = [i16_le(w, 0)?, i16_le(w, 2)?];
    }
    Ok(p)
}

pub(super) fn skin(data: &[u8], shape: bool, slots: usize) -> Result<Mesh> {
    let (magic, field) = if shape { (b"KMDp", 12) } else { (b"KMDs", 24) };
    if slice(data, 0, 4)? != magic {
        return Err("Invalid Kurenai skin packet file".into());
    }
    let mut packet = Packet::new(at(data, u32_le(data, field)?)?, false)?;
    let mut mesh = Vec::new();
    while packet.more()? {
        let (num, weighted, rigid, entries, texture) = if shape {
            let num = packet.unpack(0x7c008000)?;
            packet.expect(u32::MAX)?;
            (
                num,
                0,
                packet.word()? as usize,
                packet.word()? as usize,
                packet.word()? as usize,
            )
        } else {
            let num = packet.unpack(0x7d008000)?;
            let header = packet.take(8)?;
            let [a, b, c, d] = [
                u16_le(header, 0)?,
                u16_le(header, 2)?,
                u16_le(header, 4)?,
                u16_le(header, 6)?,
            ]
            .map(usize::from);
            (num, a, b, c, d)
        };
        let count = weighted + rigid;
        if !(1..=40).contains(&count)
            || num != count * 2 + 1
            || !(3..=64).contains(&entries)
            || texture >= slots
        {
            return Err("Invalid Kurenai skin batch dimensions".into());
        }
        let stride = if shape { 32 } else { 16 };
        let data = packet.take(stride * count)?;
        let mut weights = None;
        if weighted > 0 {
            // Six batches in the retail files upload an unused trailing pair.
            let pairs = packet.unpack(0x75008051)?;
            if pairs < weighted || pairs > 40 {
                return Err("Invalid Kurenai skin weights".into());
            }
            weights = Some(packet.take(pairs * 4)?[..weighted * 4].chunks_exact(4));
        }
        let mut points = Vec::with_capacity(count);
        for row in data.chunks_exact(stride) {
            points.push(if shape {
                Point {
                    position: point(row, 0)?,
                    normal: point(row, 16)?,
                    bones: [bone(u32_le(row, 12)?)?, 0],
                    weights: [4096, 0],
                }
            } else {
                packed(row, weights.as_mut().and_then(Iterator::next))?
            });
        }
        packet.expect(0x7d008079 | (entries as u32) << 16)?;
        let mut corners = Vec::with_capacity(entries);
        for record in packet.take(entries * 8)?.chunks_exact(8) {
            let index = usize::from(u16_le(record, 4)?);
            if index & 1 == 0 || index / 2 >= count {
                return Err("Invalid Kurenai skin strip index".into());
            }
            corners.push(Corner {
                index: (index / 2) as u8,
                uv: [i16_le(record, 0)?, i16_le(record, 2)?].map(|v| f32::from(v) / 4096.),
                skip: u16_le(record, 6)? & 0x8000 != 0,
            });
        }
        packet.expect(0x17000000)?;
        mesh.push(Batch {
            points,
            corners,
            colors: None,
            texture,
            primitive: 0x25c,
            scissor: false,
        });
    }
    super::check_triangles(mesh, u32_le(data, 4)?)
}

pub(super) fn legacy(object: &[u8], slots: usize, mesh: &mut Mesh) -> Result<()> {
    let mode = u32_le(object, 0)? & 30;
    let capacity = match mode {
        10 | 12 => 72,
        18 => 63,
        _ => return Err("Unexpected Kurenai legacy draw mode".into()),
    };
    let mut packet = Packet::new(at(object, 16)?, true)?;
    let mut start = true;
    while packet.more()? {
        packet.expect(0x6c018000)?;
        let count = (packet.word()? & 0x7fff) as usize;
        let primitive = ((packet.word()? >> 15) & 0x7ff) as u16;
        packet.expect(0x412)?;
        let texture = packet.word()? as usize;
        if !(3..=capacity).contains(&count) || texture >= slots || !matches!(primitive & 7, 3 | 4) {
            return Err("Invalid Kurenai legacy batch".into());
        }
        let num = (count as u32) << 16;
        packet.expect(0x78008003 | num)?;
        let positions = packet.take(count * 12)?;
        packet.expect((0x78008003 + capacity as u32) | num)?;
        let attributes = packet.take(count * 12)?;
        packet.expect(0x20000000)?;
        packet.expect(0x50505050)?;
        packet.expect((0x74008003 + capacity as u32 * 2) | num)?;
        let uv = packet.take(count * 8)?;
        packet.expect(0x20000000)?;
        packet.expect(0x40404040)?;
        packet.expect(mode | if start { 0x14000000 } else { 0x17000000 })?;
        start = false;
        let mut points = Vec::with_capacity(count);
        let mut corners = Vec::with_capacity(count);
        let mut colors = (mode != 10).then(|| Vec::with_capacity(count));
        for i in 0..count {
            let value = point(attributes, i * 12)?;
            let normal = if let Some(ref mut colors) = colors {
                colors.push(value);
                [0.; 3]
            } else {
                value
            };
            points.push(Point {
                position: point(positions, i * 12)?,
                normal,
                bones: [0; 2],
                weights: [4096, 0],
            });
            corners.push(Corner {
                index: i as u8,
                uv: [float(uv, i * 8)?, float(uv, i * 8 + 4)?],
                skip: false,
            });
        }
        mesh.push(Batch {
            points,
            corners,
            colors,
            texture,
            primitive,
            scissor: mode == 18,
        });
    }
    Ok(())
}

#[test]
fn strip_checks_matrix_slots_padding_and_vertex_offsets() {
    let header: [u32; 12] = [
        u32::from_le_bytes(*b"KMDs"),
        1,
        3,
        0,
        0,
        0,
        32,
        0,
        0x30000006,
        0,
        0,
        0,
    ];
    let mut data: Vec<_> = header.into_iter().flat_map(u32::to_le_bytes).collect();
    data.extend(0x7d078000u32.to_le_bytes());
    data.extend([0, 3, 3, 0].into_iter().flat_map(u16::to_le_bytes));
    data.resize(data.len() + 3 * 16, 0);
    data.extend(0x7d038079u32.to_le_bytes());
    for i in 0..3 {
        data.extend(
            [0, 0, 1 + i * 2, if i < 2 { 0x8000 } else { 0 }]
                .into_iter()
                .flat_map(u16::to_le_bytes),
        );
    }
    data.extend(0x17000000u32.to_le_bytes());
    data.resize(48 + 6 * 16, 0);
    assert_eq!(skin(&data, false, 1).unwrap()[0].points.len(), 3);
    assert!(skin(&data[..data.len() - 1], false, 1).is_err());
    data[66] = 116;
    assert!(skin(&data, false, 1).is_err());
    data[66] = 112;
    data[116] = 7;
    assert!(skin(&data, false, 1).is_err());
}

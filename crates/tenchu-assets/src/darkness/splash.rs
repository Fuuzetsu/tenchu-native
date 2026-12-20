//! Stage water emitters in DEFAULT.XBE. The fourth stage has independent
//! pool and stream lists with a gap between them.
use super::{data_offset, float};
use crate::{Result, u32_le};

#[derive(Default)]
pub struct Style {
    pub radius: f32,
    pub growth: f32,
    pub scatter: u8,
    pub speed: u8,
    pub variation: u8,
    pub color: u32,
    pub slots: u8,
    pub interval: u8,
    pub lifetime: u8,
}

pub struct Site {
    pub position: [f32; 4],
    pub direction: u8,
    pub style: u8,
}

pub struct Tables {
    pub styles: [Style; 12],
    pub groups: [Vec<Site>; 9],
    pub bursts: [[f32; 4]; 12],
    pub crystals: [[f32; 4]; 30],
    pub falls: [([f32; 4], f32); 45],
}

fn point(exe: &[u8], at: usize) -> Result<[f32; 4]> {
    Ok([
        float(exe, at)?,
        float(exe, at + 4)?,
        float(exe, at + 8)?,
        float(exe, at + 12)?,
    ])
}

impl Tables {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut styles: [Style; 12] = Default::default();
        for (i, style) in styles.iter_mut().enumerate() {
            let at = data_offset(0x4fa9f8)? + i * 20;
            let row = exe.get(at..at + 20).ok_or("Missing RFD splash style")?;
            *style = Style {
                radius: float(row, 0)?,
                growth: float(row, 4)?,
                scatter: row[8],
                speed: row[10],
                variation: row[11],
                color: u32_le(row, 12)?,
                slots: row[17],
                interval: row[18],
                lifetime: row[19],
            };
            if style.slots > 8 {
                return Err("Invalid RFD splash capacity".into());
            }
        }
        let mut groups: [Vec<Site>; 9] = Default::default();
        let lists = [
            (0x4faae8, 4),
            (0x4fab38, 2),
            (0x4fab60, 4),
            (0x4fabb0, 12),
            (0x4faca0, 12),
            (0x4fad90, 8),
            (0x4fae30, 12),
            (0x4fafe0, 10),
            (0x4fb0b8, 12),
        ];
        for (group, (address, count)) in groups.iter_mut().zip(lists) {
            let base = data_offset(address)?;
            for i in 0..count {
                let at = base + i * 20;
                let row = exe.get(at..at + 20).ok_or("Missing RFD splash site")?;
                if usize::from(row[17]) >= styles.len() {
                    return Err("Invalid RFD splash style".into());
                }
                group.push(Site {
                    position: point(row, 0)?,
                    direction: row[16],
                    style: row[17],
                });
            }
        }
        let mut bursts = [[0.; 4]; 12];
        for (i, center) in bursts.iter_mut().enumerate() {
            *center = point(exe, data_offset(0x4faf20)? + 16 * i)?;
        }
        let mut crystals = [[0.; 4]; 30];
        for (i, center) in crystals.iter_mut().enumerate() {
            *center = point(exe, data_offset(0x4811f8)? + 16 * i)?;
        }
        let mut falls = [([0.; 4], 0.); 45];
        for (i, (center, height)) in falls.iter_mut().enumerate() {
            *center = point(exe, data_offset(0x4813d8)? + 16 * i)?;
            *height = float(exe, data_offset(0x4816a8)? + 4 * i)?;
        }
        Ok(Self {
            styles,
            groups,
            bursts,
            crystals,
            falls,
        })
    }
}

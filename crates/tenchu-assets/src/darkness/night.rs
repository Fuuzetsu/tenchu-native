//! Placement, wing geometry, particle rates and lighting sites in DEFAULT.XBE.
use super::{data_offset, float, positions};
use crate::{Result, u16_le, u32_le};

type Point = [f32; 4];
pub type Tile = [[f32; 2]; 4];

pub struct Wings {
    pub vertices: [Point; 8],
    pub uv: Tile,
}
pub struct Flock<const N: usize> {
    pub targets: [Point; N],
    pub counts: [u8; N],
}
#[derive(Default)]
pub struct Beam {
    pub position: Point,
    pub tilt: f32,
    pub heading: u8,
    pub reverse: bool,
}
#[derive(Default)]
pub struct Cloud {
    pub center: Point,
    pub rate: f32,
    pub inner: f32,
    pub outer: f32,
}
pub struct Tables {
    pub moths: Flock<6>,
    pub bats: Flock<10>,
    pub fireflies: Flock<6>,
    pub mosquitoes: Flock<3>,
    pub moth: Wings,
    pub bat: Wings,
    pub firefly: Tile,
    pub clouds: [Cloud; 31],
    pub lamps: [Point; 36],
    pub count: [usize; 3],
    pub blinking: [(Point, bool); 25],
    pub beams: [Beam; 18],
}

fn tile(exe: &[u8], address: u32) -> Result<Tile> {
    let mut values = [[0.; 2]; 4];
    for (i, v) in values.iter_mut().flatten().enumerate() {
        *v = f32::from(u16_le(exe, data_offset(address)? + i * 2)?) / 4096.;
    }
    Ok(values)
}
fn flock<const N: usize>(exe: &[u8], address: u32) -> Result<Flock<N>> {
    let start = data_offset(address)? + N * 16;
    let counts: [u8; N] = exe
        .get(start..start + N)
        .ok_or("Missing RFD flock")?
        .try_into()
        .map_err(|_| "Incomplete RFD flock")?;
    if counts.iter().any(|&n| n > 127) {
        return Err("Invalid RFD flock count".into());
    }
    Ok(Flock {
        targets: positions(exe, address)?,
        counts,
    })
}

impl Tables {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut clouds: [Cloud; 31] = Default::default();
        for (i, c) in clouds.iter_mut().enumerate() {
            c.center = positions::<1>(exe, 0x4801b8 + 16 * i as u32)?[0];
            c.rate = float(exe, data_offset(0x4803a8)? + 4 * i)?;
            c.inner = float(exe, data_offset(0x480428)? + 4 * i)?;
            c.outer = float(exe, data_offset(0x4804a8)? + 4 * i)?;
            if c.outer <= 0. || c.inner > c.outer {
                return Err("Invalid RFD firefly orbit".into());
            }
        }
        let mut count = [0; 3];
        for (i, n) in count.iter_mut().enumerate() {
            *n = usize::from(u16_le(exe, data_offset(0x48069c)? + 2 * i)?);
            if *n > 20 {
                return Err("Invalid RFD glow count".into());
            }
        }
        let mut blinking = [([0.; 4], false); 25];
        for (i, light) in blinking.iter_mut().enumerate() {
            let address = 0x482488 + 20 * i as u32;
            *light = (
                positions::<1>(exe, address)?[0],
                u32_le(exe, data_offset(address)? + 16)? != 0,
            );
        }
        let mut beams: [Beam; 18] = Default::default();
        for (i, b) in beams.iter_mut().enumerate() {
            let address = 0x482680 + 24 * i as u32;
            let at = data_offset(address)?;
            b.position = positions::<1>(exe, address)?[0];
            b.tilt = float(exe, at + 16)?;
            let flags = u16_le(exe, at + 20)?;
            b.heading = flags as u8;
            b.reverse = flags >> 8 != 0;
        }
        Ok(Self {
            moths: flock(exe, 0x480048)?,
            bats: flock(exe, 0x480528)?,
            fireflies: flock(exe, 0x480140)?,
            mosquitoes: flock(exe, 0x480668)?,
            moth: Wings {
                vertices: positions(exe, 0x4800b0)?,
                uv: tile(exe, 0x480130)?,
            },
            bat: Wings {
                vertices: positions(exe, 0x4805d8)?,
                uv: tile(exe, 0x480658)?,
            },
            firefly: tile(exe, 0x4801a8)?,
            clouds,
            lamps: positions(exe, 0x4806a8)?,
            count,
            blinking,
            beams,
        })
    }
}

//! Stage and menu depth, blend and fog settings. The Xbox renderer clears
//! both fog colors even for stages that pass a nonzero color.
use crate::{
    campaign::process::bits,
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const FOG_OVERRIDE: u32 = 0x20;
const BLEND_MASK: u32 = 7;

#[derive(Clone, Copy)]
struct Environment {
    fog: [f32; 2],
    scale: f32,
    depth: f32,
    distance: i32,
    intensity: i32,
    margins: [f32; 2],
    blend: Option<u32>,
    override_fog: bool,
}

impl Environment {
    fn stage(id: u32) -> Self {
        let (start, end, depth, distance) = match id {
            0 | 16 | 28 => (2500, 8000, 64, 56),
            1 => (600, 5000, 64, 48),
            2 => (3000, 7000, 108, 64),
            3 => (4000, 5000, 150, 80),
            4 => (3000, 5000, 80, 72),
            5 => (5000, 7500, 128, 0),
            6 => (500, 15000, 200, 38),
            7 => (3000, 7000, 45, 64),
            8 | 9 => (3000, 7000, 64, 64),
            10 | 11 | 20 | 21 => (3000, 5000, 128, 80),
            12 | 22 => (3000, 5000, 270, 20),
            13 | 23 => (0, 12000, 100, 60),
            14 | 24 => (0, 6000, 109, 78),
            15 | 25 => (0, 10000, 120, 50),
            17 => (0, 10000, 200, 0),
            26 | 151 => (500, 9000, 90, 110),
            100 | 101 => (0, 2800, 230, 0),
            102 => (9000, 15000, 600, 32),
            150 => (0, 20000, 230, 0),
            152 => (0, 50000, 1000, 90),
            200 => (4000, 5000, 10, 0),
            201 => (4000, 5000, 600, 0),
            250 => (9000, 15000, 41, 37),
            _ => (7000, 10000, 230, 0),
        };
        Self {
            fog: [start as f32, end as f32],
            scale: match id {
                1 => 0.78,
                6 => 0.7,
                _ => 1.,
            },
            depth: (depth * 1000000) as f32,
            distance,
            intensity: if matches!(id, 1 | 2 | 6) { 16 } else { 0 },
            margins: match id {
                26 | 151 => [400., -1.],
                100 => [10., 60.],
                101 => [1600., 1200.],
                102 => [0.1, 0.6],
                _ => [-1.; 2],
            },
            blend: match id {
                100..=102 => Some(72),
                250 => Some(0),
                _ => None,
            },
            override_fog: matches!(id, 200 | 201),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Registers {
    device: u32,
    start: u32,
    end: u32,
    squared: u32,
    limit: u32,
    scale: u32,
    color: u32,
    saved: u32,
    effects: u32,
    blend: u32,
    intensity: u32,
    depth: u32,
    distance: u32,
    far: u32,
    near: u32,
}

impl Registers {
    fn fog(self, ram: &mut Memory<'_>, [start, end]: [f32; 2], scale: f32) -> Result<()> {
        let squared = (end * end + 1000000.) / scale;
        ram.write(self.start, bytes_of(&start))?;
        ram.write(self.end, bytes_of(&end))?;
        ram.write(self.squared, bytes_of(&squared))?;
        ram.write(self.limit, bytes_of(&(squared as i32)))?;
        ram.write(self.scale, bytes_of(&scale))?;
        ram.write(self.color, &[0; 4])?;
        ram.write(self.saved, &[0; 4])?;
        bits(ram, self.effects, FOG_OVERRIDE, 0)?;
        ram.write(self.device + 138 * 4, &[0; 4])?;
        ram.write(self.device + 94 * 4, bytes_of(&[start / 2., end * 2.]))
    }
    fn blend(self, ram: &mut Memory<'_>, amount: Option<u32>) -> Result<()> {
        bits(ram, self.effects, BLEND_MASK, u32::from(amount.is_some()))?;
        ram.write(self.blend, bytes_of(&amount.unwrap_or(0)))
    }
    pub(crate) fn roll(self, ram: &mut Memory<'_>, open: bool) -> Result<()> {
        if open {
            self.fog(ram, [7000., 10000.], 1.)?;
            ram.write(self.depth, bytes_of(&230000000f32))?;
            ram.write(self.distance, &[0; 4])?;
        }
        ram.write(self.intensity, bytes_of(&(if open { 24i32 } else { 0 })))?;
        self.blend(ram, open.then_some(56))
    }
    fn apply(self, ram: &mut Memory<'_>, stage: u32) -> Result<()> {
        let p = Environment::stage(stage);
        ram.write(self.intensity, bytes_of(&p.intensity))?;
        ram.write(self.depth, bytes_of(&p.depth))?;
        ram.write(self.distance, bytes_of(&p.distance))?;
        ram.write(self.far, bytes_of(&p.margins[0]))?;
        ram.write(self.near, bytes_of(&p.margins[1]))?;
        self.fog(ram, p.fog, p.scale)?;
        self.blend(ram, p.blend)?;
        if p.override_fog {
            bits(ram, self.effects, 0, FOG_OVERRIDE)?;
        }
        Ok(())
    }
}

pub(crate) fn request(ram: &mut Memory<'_>, service: u32, [ptr, a, b, c]: [u32; 4]) -> Result<u32> {
    let regs: Registers = ram.read(ptr)?;
    if service == op::StageEnvironment {
        regs.apply(ram, a)?;
    } else {
        regs.fog(
            ram,
            [f32::from_bits(a), f32::from_bits(b)],
            f32::from_bits(c),
        )?;
    }
    Ok(0)
}

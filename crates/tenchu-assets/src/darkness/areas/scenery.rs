//! Stationary props and the shutters that move during a room change.
use super::super::{data_offset, float};
use crate::{Result, slice, u32_le};

#[derive(Clone, Copy, Default)]
pub struct Model {
    pub file: u32,
    pub at: [f32; 4],
    pub mask: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Shutter {
    pub model: Model,
    pub area: u8,
    pub floor: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Gear {
    pub model: Model,
    pub axis: usize,
    pub reverse: bool,
    pub speed: f32,
    pub stop: f32,
}

#[derive(Clone, Copy, Default)]
pub struct SealGate {
    pub file: u32,
    pub start: [f32; 4],
    pub end: [f32; 4],
}

#[derive(Clone, Copy, Default)]
pub struct Tree {
    pub model: u32,
    pub position: [f32; 4],
    pub heading: f32,
}

pub enum Windows {
    Panes(Vec<[[f32; 3]; 4]>),
    Beams(Vec<[[f32; 3]; 8]>),
}

pub struct Scenery {
    pub windows: Vec<(u32, Windows)>,
    pub spot_axes: [[f32; 4]; 10],
    pub spot_radii: [[f32; 2]; 5],
    pub stage4_trees: [Tree; 2],
    pub stage5_trees: [Tree; 3],
    pub body3: [f32; 4],
    pub bodies4: [[f32; 4]; 2],
    pub mask4: [f32; 4],
    pub body5: [f32; 4],
    pub kiku: [[f32; 4]; 8],
    pub hanging: [([f32; 4], u32); 22],
    pub lamps3: [Model; 9],
    pub lamps6: [Model; 10],
    pub lamps29: [Model; 7],
    pub backgrounds: [[u32; 2]; 5],
    pub stage3_panels: [[f32; 4]; 8],
    pub stage6_fixture: Model,
    pub area_moons: [[f32; 4]; 2],
    pub hives: [[f32; 4]; 3],
    pub wall_strips: [[f32; 12]; 5],
    pub posts: [[f32; 4]; 2],
    pub ceiling: [f32; 4],
    pub hand_zones: [[f32; 4]; 2],
    pub seals: [[f32; 4]; 5],
    pub seal_gates: [SealGate; 8],
    /// Contiguous stage 7 spike, cannon, blast, gas and magma tables.
    pub traps: [[f32; 4]; 69],
    pub gears: [Model; 4],
    pub moving: [Gear; 5],
    pub large: [Gear; 10],
    pub lifts: [[f32; 4]; 2],
    pub blades: [[f32; 4]; 2],
    pub port: [Model; 4],
    pub castle: [Model; 2],
    pub ornaments: [Model; 2],
    pub screens: [Model; 4],
    pub lock: Model,
    pub fences: [Model; 3],
    pub grass: [Model; 6],
    pub shutters: [Shutter; 2],
    pub gates: [[f32; 3]; 3],
    pub stone: [[f32; 3]; 2],
    pub prison: [[f32; 3]; 2],
}

impl Scenery {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        fn points<const N: usize, const D: usize>(
            exe: &[u8],
            address: u32,
        ) -> Result<[[f32; D]; N]> {
            let mut out = [[0.; D]; N];
            let start = data_offset(address)?;
            for (i, f) in out.iter_mut().flatten().enumerate() {
                *f = float(exe, start + 4 * i)?;
            }
            Ok(out)
        }
        fn models<const N: usize>(
            exe: &[u8],
            files: u32,
            address: u32,
            stride: usize,
        ) -> Result<[Model; N]> {
            let mut row = [Model::default(); N];
            for (i, model) in row.iter_mut().enumerate() {
                model.file = if files < 543 {
                    files + i as u32
                } else {
                    u32_le(exe, data_offset(files)? + 4 * i)?
                };
                let start = data_offset(address)? + stride * i;
                let pos = start + if matches!(stride, 16 | 48) { 0 } else { 4 };
                for (j, v) in model.at.iter_mut().enumerate() {
                    *v = float(exe, pos + 4 * j)?;
                }
                if stride == 24 {
                    model.mask = u32_le(exe, start + 20)?;
                }
            }
            Ok(row)
        }
        let mut moving = [Gear::default(); 5];
        for (i, model) in models::<5>(exe, 0x4bdcf0, 0x4bdd58, 36)?
            .into_iter()
            .enumerate()
        {
            let path = data_offset(0x4bdd58)? + 36 * i;
            let dir = u32_le(exe, path + 32)?;
            if dir > 3 {
                return Err("Invalid RFD gear direction".into());
            }
            moving[i] = Gear {
                model,
                axis: if dir < 2 { 0 } else { 2 },
                reverse: dir & 1 != 0,
                speed: float(exe, path + 24)? + float(exe, path + 28)?,
                stop: float(exe, path + 20)?,
            };
        }
        let mut large = [Gear::default(); 10];
        for (i, mut model) in models::<10>(exe, 0x4be2f8, 0x4be320, 28)?
            .into_iter()
            .enumerate()
        {
            let p = data_offset(0x4be320)? + 28 * i;
            let axis = usize::from(exe[p + 20]);
            if axis > 2 {
                return Err("Invalid RFD gear axis".into());
            }
            model.mask = u32_le(exe, p + 24)?;
            large[i] = Gear {
                model,
                axis,
                reverse: exe[p + 21] != 0,
                ..Default::default()
            };
        }
        let mut seal_gates = [SealGate::default(); 8];
        for (i, gate) in seal_gates.iter_mut().enumerate() {
            let [start, end] = points(exe, 0x4bbad0 + 48 * i as u32)?;
            *gate = SealGate {
                file: u32_le(exe, data_offset(0x4bbaac)? + 4 * i)?,
                start,
                end,
            };
        }
        let mut shutters = [Shutter::default(); 2];
        for (i, model) in models::<2>(exe, 0x4b7e18, 0x4b7e20, 48)?
            .into_iter()
            .enumerate()
        {
            let start = data_offset(0x4b7e20)? + 48 * i;
            shutters[i] = Shutter {
                model,
                area: slice(exe, start + 44, 1)?[0],
                floor: float(exe, start + 20)?,
            };
        }
        fn trees<const N: usize>(exe: &[u8], base: u32) -> Result<[Tree; N]> {
            let mut entries = [Tree::default(); N];
            for (i, tree) in entries.iter_mut().enumerate() {
                let row = base + 24 * i as u32;
                tree.model = u32_le(exe, data_offset(row)?)?;
                [tree.position] = points(exe, row + 4)?;
                tree.heading = float(exe, data_offset(row + 20)?)?;
            }
            Ok(entries)
        }
        let mut hanging = [([0.; 4], 0); 22];
        for (i, (position, option)) in hanging.iter_mut().enumerate() {
            let base = 0x4c0258 + i as u32 * 24;
            [*position] = points(exe, base + 4)?;
            *option = u32_le(exe, data_offset(base + 20)?)?;
        }
        let mut stage3_panels = [[0.; 4]; 8];
        for (i, position) in stage3_panels[..7].iter_mut().enumerate() {
            [*position] = points(exe, 0x4b95bc + 20 * i as u32)?;
        }
        [stage3_panels[7]] = points(exe, 0x4b9648)?;
        let [stage6_fixture] = models(exe, 0x4bd1b8, 0x4bd1bc, 24)?;
        let [castle] = points(exe, 0x4b8270)?;
        let [mountain] = points(exe, 0x4bd130)?;
        let panes = |base: u32, count: u32| -> Result<Windows> {
            Ok(Windows::Panes(
                (0..count)
                    .map(|i| Ok(points::<4, 4>(exe, base + i * 64)?.map(|[x, y, z, _]| [x, y, z])))
                    .collect::<Result<_>>()?,
            ))
        };
        let beams = |base: u32, count: u32| -> Result<Windows> {
            Ok(Windows::Beams(
                (0..count)
                    .map(|i| points(exe, base + i * 96))
                    .collect::<Result<_>>()?,
            ))
        };
        let mut backgrounds = [[0; 2]; 5];
        for (masks, base) in backgrounds
            .iter_mut()
            .zip([0x4b60b8, 0x4b6ba8, 0x4b9a38, 0x4bd140, 0x4be2d8])
        {
            for (i, mask) in masks.iter_mut().enumerate() {
                *mask = u32_le(exe, data_offset(base)? + i * 16 + 12)?;
            }
        }
        Ok(Self {
            lamps3: models(exe, 0x4b9770, 0x4b9798, 24)?,
            lamps6: models(exe, 0x4bd040, 0x4bd068, 20)?,
            lamps29: models(exe, 0x4bfc40, 0x4bfc60, 24)?,
            backgrounds,
            windows: vec![
                (0, beams(0x47fb08, 10)?),
                (1, panes(0x47c960, 9)?),
                (2, beams(0x47cba0, 41)?),
                (3, beams(0x47db00, 1)?),
                (4, panes(0x47dc28, 8)?),
                (5, beams(0x47de28, 26)?),
                (6, beams(0x47e7e8, 16)?),
                (7, beams(0x47ede8, 28)?),
                (10, beams(0x47f868, 1)?),
                (26, beams(0x47f8c8, 6)?),
            ],
            spot_axes: points(exe, 0x47db60)?,
            spot_radii: points(exe, 0x47dc00)?,
            stage4_trees: trees(exe, 0x4ba088)?,
            stage5_trees: trees(exe, 0x4bbdc8)?,
            stage3_panels,
            body3: points::<1, 4>(exe, 0x4b9db8)?[0],
            bodies4: points(exe, 0x4ba318)?,
            mask4: points::<1, 4>(exe, 0x4ba33c)?[0],
            body5: points::<1, 4>(exe, 0x4bbe10)?[0],
            kiku: points(exe, 0x4bde48)?,
            hanging,
            stage6_fixture,
            area_moons: [castle, mountain],
            gears: models(exe, 0x4bdce0, 0x4bdd08, 20)?,
            moving,
            large,
            hives: points(exe, 0x4f9060)?,
            wall_strips: points(exe, 0x4f8f30)?,
            posts: points(exe, 0x4f9020)?,
            ceiling: points::<1, 4>(exe, 0x4be630)?[0],
            hand_zones: points(exe, 0x4f9040)?,
            seals: points(exe, 0x480ad0)?,
            seal_gates,
            traps: points(exe, 0x4f8ae0)?,
            lifts: points(exe, 0x4bdec8)?,
            blades: points(exe, 0x4bdee8)?,
            port: models(exe, 0x4b6ab8, 0x4b6ac8, 20)?,
            castle: models(exe, 0x4b7de8, 0x4b7df0, 20)?,
            ornaments: models(exe, 0x4b8280, 0x4b828c, 20)?,
            screens: models(exe, 0x4b9870, 0x4b9880, 24)?,
            lock: models::<1>(exe, 325, 0x4ba1e4, 20)?[0],
            fences: models(exe, 425, 0x4bebc4, 16)?,
            grass: models(exe, 0x4bf698, 0x4bf6b0, 20)?,
            shutters,
            gates: points(exe, 0x4b9dc8)?,
            stone: points(exe, 0x4bfe10)?,
            prison: points(exe, 0x4c01e4)?,
        })
    }
}

//! Per-stage tables in the Xbox executable's data section.
pub mod breakage;
pub mod doors;
pub mod maps;
pub mod scenery;
use super::{data_offset, events::Bounds, float};
use crate::{Result, u16_le, u32_le};

#[derive(Clone, Copy, Debug, Default)]
pub struct RevolvingWall {
    pub zone: Bounds,
    pub camera: u32,
    pub file: u32,
    pub offset: u32,
    pub position: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Trapdoor {
    pub zone: Bounds,
    pub index: u32,
    pub file: u32,
    pub offset: u32,
    pub position: [f32; 4],
    pub delay: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StageIntro {
    pub fade: bool,
    pub frames: i32,
    pub mode: u32,
    pub track: Option<u16>,
}

pub struct Regions {
    pub intros: [StageIntro; 55],
    pub breakables: breakage::Breakables,
    pub scenery: scenery::Scenery,
    pub doors: doors::Doors,
    pub keys: [Bounds; 3],
    pub trapdoors: [Trapdoor; 16],
    pub gears: [Bounds; 2],
    pub revolving: [RevolvingWall; 10],
    pub pairs: [[[f32; 4]; 2]; 5],
    pub alignment: [Vec<Bounds>; 30],
    pub stage9_scenes: [u32; 6],
    pub stage9_remove: [[i32; 7]; 2],
    pub stage17_draw: [u32; 6],
    pub stage26_exit: Bounds,
    pub stage1_draw_box: Bounds,
    pub stage3_draw: [u32; 9],
    pub stage3_shifts: [u32; 3],
    pub garden_draw: [u32; 18],
    pub garden: [u32; 19],
    pub passages: [[f32; 6]; 2],
    pub shallows: [[f32; 4]; 2],
}

impl Regions {
    pub fn read(executable: &[u8]) -> Result<Self> {
        // The story, bonus and extra stage tables are consecutive in the XBE.
        let mut intros = [StageIntro::default(); 55];
        let base = data_offset(0x4c04f0)?;
        for (index, intro) in intros.iter_mut().enumerate() {
            let offset = base + index * 16;
            *intro = StageIntro {
                fade: u32_le(executable, offset)? != 0,
                frames: u32_le(executable, offset + 4)? as i32,
                mode: u32_le(executable, offset + 8)?,
                track: (u16_le(executable, offset + 14)? != 0)
                    .then_some(u16_le(executable, offset + 12)?),
            };
        }
        let mut stage9_remove = [[0; 7]; 2];
        for (i, v) in stage9_remove.iter_mut().flatten().enumerate() {
            *v = u32_le(executable, data_offset(0x4746b0)? + 4 * i)? as i32;
        }
        let mask_table = |table| -> Result<[u32; 6]> {
            let mut masks = [0; 6];
            for (i, v) in masks.iter_mut().enumerate() {
                *v = u32_le(executable, data_offset(table)? + 4 * i)?;
            }
            Ok(masks)
        };
        let mut stage3_draw = [0; 9];
        for (i, v) in stage3_draw.iter_mut().enumerate() {
            *v = u32_le(executable, data_offset(0x4b96c8)? + 4 * i)?;
        }
        let mut stage3_shifts = [0; 3];
        for (i, v) in stage3_shifts.iter_mut().enumerate() {
            *v = u32_le(executable, data_offset(0x4b8548)? + 36 * i)?;
            if !(1..=8).contains(v) {
                return Err("Invalid RFD binding shift".into());
            }
        }
        // The signed map value -1 selects the last word of the preceding
        // stage 5 draw mask table.
        let mut garden = [0; 19];
        let masks = data_offset(0x4bbc98)?;
        for (index, value) in garden.iter_mut().enumerate() {
            *value = u32_le(executable, masks - 4 + 4 * index)?;
        }
        let mut garden_draw = [0; 18];
        for (i, v) in garden_draw.iter_mut().enumerate() {
            *v = u32_le(executable, data_offset(0x4bbc50)? + 4 * i)?;
        }
        let mut passages = [[0.; 6]; 2];
        let boxes = data_offset(0x4be288)?;
        for (index, value) in passages.iter_mut().flatten().enumerate() {
            *value = float(executable, boxes + index * 4)?;
        }
        let mut shallows = [[0.; 4]; 2];
        let boxes = data_offset(0x479b78)?;
        for (i, v) in shallows.iter_mut().flatten().enumerate() {
            *v = float(executable, boxes + i * 4)?;
        }
        let mut alignment: [Vec<Bounds>; 30] = std::array::from_fn(|_| Vec::new());
        // Stage 0 shares the last part of its wind table with these boxes.
        for (stage, start, count) in [
            (0, 0x4b6028, 4),
            (1, 0x4b6690, 8),
            (2, 0x4b7f30, 2),
            (3, 0x4b87f8, 16),
            (4, 0x4ba138, 6),
            (6, 0x4bceb0, 6),
            (17, 0x4bf3f8, 6),
            (29, 0x4bfea8, 4),
        ] {
            for i in 0..count {
                alignment[stage].push(Bounds::read(executable, start + 24 * i)?);
            }
        }
        let mut revolving = [RevolvingWall::default(); 10];
        for (i, wall) in revolving.iter_mut().enumerate() {
            let zone = 0x4bdad8 + 28 * i as u32;
            wall.zone = Bounds::read(executable, zone)?;
            wall.camera = u32_le(executable, data_offset(zone + 24)?)?;
            wall.file = u32_le(executable, data_offset(0x4bdbf0)? + i * 4)?;
            let record = data_offset(0x4bdc18)? + 20 * i;
            wall.offset = u32_le(executable, record)?;
            for (axis, word) in wall.position.iter_mut().enumerate() {
                *word = float(executable, record + 4 + axis * 4)?;
            }
        }
        let mut trapdoors = [Trapdoor::default(); 16];
        for (i, lid) in trapdoors.iter_mut().enumerate() {
            let zone = 0x4be0c8 + 28 * i as u32;
            lid.index = u32_le(executable, data_offset(zone)?)?;
            if lid.index >= 16 {
                return Err("Invalid RFD trapdoor trigger index".into());
            }
            lid.zone = Bounds::read(executable, zone + 4)?;
            lid.file = u32_le(executable, data_offset(0x4bdf08)? + i * 4)?;
            let record = data_offset(0x4bdf48)? + 24 * i;
            lid.offset = u32_le(executable, record)?;
            for (axis, word) in lid.position.iter_mut().enumerate() {
                *word = float(executable, record + 4 + axis * 4)?;
            }
            lid.delay = u16_le(executable, record + 20)?;
        }
        let gears = [
            Bounds::read(executable, 0x4bde0c + 4)?,
            Bounds::read(executable, 0x4bde0c + 28 + 4)?,
        ];
        let mut pairs = [[[0.; 4]; 2]; 5];
        let starts = data_offset(0x4d97b0)?;
        for (i, value) in pairs.iter_mut().flatten().flatten().enumerate() {
            *value = float(executable, starts + 4 * i)?;
        }
        Ok(Self {
            intros,
            keys: [
                Bounds::read(executable, 0x4b8324)?,
                Bounds::read(executable, 0x4b8990)?,
                Bounds::read(executable, 0x4b8990 + 24)?,
            ],
            scenery: scenery::Scenery::read(executable)?,
            breakables: breakage::Breakables::read(executable)?,
            trapdoors,
            doors: doors::Doors::read(executable)?,
            gears,
            revolving,
            pairs,
            alignment,
            stage9_scenes: mask_table(0x4bf094)?,
            stage9_remove,
            stage17_draw: mask_table(0x4bf3d0)?,
            stage26_exit: Bounds::read(executable, 0x4bf9f8)?,
            stage1_draw_box: Bounds::read(executable, 0x4b7630)?,
            stage3_draw,
            stage3_shifts,
            garden,
            garden_draw,
            passages,
            shallows,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Geometry {
    pub slot: usize,
    pub offset: u32,
    pub mesh: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destination {
    pub slot: usize,
    pub mesh: u8,
}

pub struct Layout {
    pub first: usize,
    pub flags: Vec<u32>,
}

pub struct Stage {
    pub maps: maps::Maps,
    pub directory: String,
    pub files: Vec<String>,
    pub geometry: Vec<Geometry>,
    pub destinations: Vec<Destination>,
    pub layouts: Vec<Layout>,
    pub first: i8,
    pub last: i8,
    pub extra: u8,
}

// f01592ee area_tables.cpp and area_files.cpp. The directories are
// pointer tables. Destination lists and the mesh runs have no terminators.
const DESTINATIONS: [(u32, usize); 9] = [
    (0x4b6490, 15),
    (0x4b7860, 14),
    (0x4b86b8, 15),
    (0x4b9f70, 10),
    (0x4bba58, 11),
    (0x4bcd7c, 11),
    (0x4bd878, 14),
    (0x4bea70, 9),
    (0x4bf018, 5),
];

fn counts(stage: usize) -> (usize, usize) {
    match stage {
        0 => (4, 15),
        1 => (20, 15),
        2 => (18, 14),
        3 => (16, 15),
        4 => (18, 10),
        5 => (19, 11),
        6 => (17, 11),
        7 => (18, 14),
        8 => (8, 9),
        9 => (6, 12),
        16 => (1, 0),
        17 => (3, 6),
        26 => (3, 3),
        28 => (1, 5),
        29 => (2, 2),
        30 => (4, 5),
        _ => (1, 1),
    }
}

fn slot(index: u32) -> Result<usize> {
    if index >= 8 {
        return Err("Invalid RFD mesh slot".into());
    }
    Ok(index as usize)
}

fn name(executable: &[u8], pointer: u32) -> Result<String> {
    if pointer == 0 {
        return Ok(String::new());
    }
    let data = super::xbox_address(executable, pointer as usize, 64)?;
    if !data.contains(&0) {
        return Err("Unterminated stage mesh name".into());
    }
    crate::text(data)
}

impl Stage {
    pub fn read(exe: &[u8], stage: u8) -> Result<Option<Self>> {
        let i = usize::from(stage);
        if i >= 31 {
            return Err("Invalid RFD stage directory".into());
        }
        let column = |base| u32_le(exe, data_offset(base)? + i * 4);
        let layouts = column(0x4c0b18)?;
        if layouts == 0 {
            return Ok(None);
        }
        let directory = name(exe, column(0x4b5610)?)?;
        let (mesh_count, file_count) = counts(i);
        let mut files = Vec::with_capacity(file_count);
        if file_count != 0 {
            let table = data_offset(column(0x4b5590)?)?;
            for j in 0..file_count {
                files.push(name(exe, u32_le(exe, table + 4 * j)?)?);
            }
        }
        let table = data_offset(layouts)?;
        let mut layouts = Vec::with_capacity(3);
        let mut geometry = Vec::with_capacity(mesh_count);
        let source = u32_le(exe, table + 8)?;
        let records = data_offset(source)?;
        for j in 0..mesh_count {
            let at = records + 16 * j;
            geometry.push(Geometry {
                slot: slot(u32_le(exe, at)?)?,
                offset: u32_le(exe, at + 4)?,
                mesh: u32_le(exe, at + 12)?
                    .try_into()
                    .map_err(|_| "Invalid RFD mesh ID")?,
            });
        }
        for j in 0..3 {
            let at = table + 16 * j;
            let count = u32_le(exe, at)? as usize;
            let first = u32_le(exe, at + 4)? as usize;
            if !(1..=8).contains(&count)
                || first > mesh_count
                || count > mesh_count - first
                || u32_le(exe, at + 8)? != source
            {
                return Err(format!("Invalid RFD area layout {stage}/{j}"));
            }
            let slots = data_offset(u32_le(exe, at + 12)?)?;
            let flags = (0..count)
                .map(|k| u32_le(exe, slots + 12 * k + 8))
                .collect::<Result<_>>()?;
            layouts.push(Layout { first, flags });
        }
        let mut destinations = Vec::new();
        if (1..=9).contains(&i) {
            let (address, len) = DESTINATIONS[i - 1];
            for pair in crate::slice(exe, data_offset(address)?, len * 2)?.chunks_exact(2) {
                destinations.push(Destination {
                    slot: slot(pair[0].into())?,
                    mesh: pair[1],
                });
            }
        }
        let range = crate::slice(exe, data_offset(0x4c0c90)? + i * 2, 2)?;
        let extra = u32_le(exe, data_offset(0x4c0b98)? + i * 8)?
            .try_into()
            .map_err(|_| "Invalid extra area count")?;
        Ok(Some(Stage {
            maps: maps::Maps::read(exe, i)?,
            directory,
            files,
            layouts,
            geometry,
            destinations,
            first: range[0] as i8,
            last: range[1] as i8,
            extra,
        }))
    }
}

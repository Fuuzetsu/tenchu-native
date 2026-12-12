use super::{address, float};
use crate::{ReadAt, Result, disc::Disc, i16_le, slice, u16_le, u32_le};
use std::collections::BTreeMap;

pub struct Rig {
    pub parents: [Option<usize>; 31],
    pub translations: [[f32; 3]; 31],
    pub inverse_bind: [[f32; 16]; 31],
}

pub struct Frame {
    pub rotations: [[f32; 4]; 31],
    pub translations: [[f32; 3]; 31],
}

pub struct Motion {
    pub action: u16,
    pub frames: Vec<Frame>,
    pub hit: Option<Hit>,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub start: i16,
    pub end: i16,
    pub power: i16,
    pub parts: u32,
    pub combo: Option<[i16; 2]>,
}

pub struct Hero {
    pub index: usize,
    pub model: u32,
    pub rig: Rig,
    pub motions: Vec<Motion>,
    pub walk: f32,
    pub run: f32,
    pub turn: f32,
}

// USA player definitions and their normal melee dispatchers. Read motion,
// damage and frame data from the owned executable, not a bundled asset table.
const DEFINITIONS: [usize; 3] = [0x41aa20, 0x41c880, 0x41e2a0];
const COMBOS: [usize; 3] = [0x418950, 0x41ba90, 0x41d8e0];
const ATTACKS: [&[(u16, usize)]; 3] = [
    &[
        (0x74, 0x4193e0),
        (0x76, 0x419470),
        (0x78, 0x419500),
        (0x73, 0x41a020),
        (0x8d, 0x41a230),
    ],
    &[
        (0x74, 0x41bc30),
        (0x76, 0x41bcc0),
        (0x78, 0x41bdf0),
        (0x73, 0x41c0c0),
        (0x8d, 0x41c210),
    ],
    &[(0x74, 0x41d990), (0x75, 0x41da00), (0x8d, 0x41dd00)],
];

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Hero>> {
    let executable = super::executable(disc)?;
    let entry = disc.find("ARC/CHARA.BIN")?;
    let file = disc.file(&entry);
    let mut archives = BTreeMap::new();
    let resource = |kind: usize| -> Result<[u32; 6]> {
        if kind >= 101 {
            return Err("Invalid WoH motion bank".into());
        }
        let row = address(&executable, 0x433040 + kind * 24, 24)?;
        let mut out = [0; 6];
        for (i, value) in out.iter_mut().enumerate() {
            *value = u32_le(row, i * 4)?;
        }
        Ok(out)
    };
    let read = |at: u32, size: u32| -> Result<Vec<u8>> {
        if size == 0
            || size > 8 * 1024 * 1024
            || at.checked_add(size).is_none_or(|end| end > entry.size)
        {
            return Err("WoH motion resource exceeds its archive".into());
        }
        file.read(u64::from(at), size as usize)
    };
    let mut heroes = Vec::new();
    for (index, definition) in DEFINITIONS.into_iter().enumerate() {
        let definition = address(&executable, definition, 0x50)?;
        let model = resource(usize::from(definition[1]))?;
        let model_bytes = read(model[0], model[1])?;
        let body = u32_le(&model_bytes, 4)? as usize;
        let rig = rig(model_bytes
            .get(body..)
            .ok_or("Invalid WoH motion rig offset")?)?;
        let table = u32_le(definition, 0x1c)? as usize;
        let mut actions = vec![0, 2, 3, 4, 6, 8, 0x87];
        actions.extend(ATTACKS[index].iter().map(|&(action, _)| action));
        let mut motions = Vec::new();
        for action in actions {
            let row = address(&executable, table + usize::from(action) * 6, 6)?;
            let clip = usize::from(u16_le(row, 0)?);
            let bank = u16_le(row, 2)?;
            if let std::collections::btree_map::Entry::Vacant(e) = archives.entry(bank) {
                let bank = resource(usize::from(bank))?;
                e.insert(read(bank[4], bank[5])?);
            }
            let bank = &archives[&bank];
            let count = u32_le(bank, 4)? as usize;
            if slice(bank, 0, 4)? != b"MTLt" || count > 512 || !(2..count + 2).contains(&clip) {
                return Err("Invalid WoH motion archive/index".into());
            }
            let start = u32_le(bank, clip * 4)? as usize;
            let frames = decode(bank.get(start..).ok_or("Invalid WoH motion offset")?, &rig)
                .map_err(|e| format!("WoH hero {index} action {action:x}: {e}"))?;
            let hit = ATTACKS[index]
                .iter()
                .position(|&(a, _)| a == action)
                .map(|i| {
                    let combo = if i + 1 < if index == 2 { 2 } else { 3 } {
                        let window = address(&executable, COMBOS[index] + i * 6, 6)?;
                        Some([(i16_le(window, 0)? + 1) / 2, (i16_le(window, 2)? - 1) / 2])
                    } else {
                        None
                    };
                    hit(&executable, ATTACKS[index][i].1, combo)
                })
                .transpose()?;
            if hit.is_some_and(|h| h.end >= frames.len() as i16) {
                return Err("WoH attack extends past its motion".into());
            }
            motions.push(Motion {
                action,
                frames,
                hit,
            });
        }
        heroes.push(Hero {
            index,
            model: model[0],
            rig,
            motions,
            walk: float(definition, 0x38)?,
            run: float(definition, 0x40)?,
            turn: float(definition, 0x48)?,
        });
    }
    Ok(heroes)
}

fn rig(data: &[u8]) -> Result<Rig> {
    if slice(data, 0, 4)? != b"KMDs" {
        return Err("Invalid WoH motion rig".into());
    }
    let hierarchy = u32_le(data, 12)? as usize;
    let translations = u32_le(data, 16)? as usize;
    let matrices = u32_le(data, 20)? as usize;
    if translations.checked_sub(hierarchy) != Some(31 * 4) {
        return Err("Unsupported WoH motion rig".into());
    }
    let mut rig = Rig {
        parents: [None; 31],
        translations: [[0.; 3]; 31],
        inverse_bind: [[0.; 16]; 31],
    };
    for i in 0..31 {
        let parent = i16_le(data, hierarchy + i * 4 + 2)?;
        if u16_le(data, hierarchy + i * 4)? != i as u16
            || !(-1..31).contains(&parent)
            || parent == i as i16
        {
            return Err("Invalid WoH motion hierarchy".into());
        }
        rig.parents[i] = (parent >= 0).then_some(parent as usize);
        for j in 0..3 {
            rig.translations[i][j] = float(data, translations + i * 12 + j * 4)?;
        }
        for j in 0..16 {
            rig.inverse_bind[i][j] = float(data, matrices + i * 64 + j * 4)?;
        }
    }
    for i in 0..31 {
        let mut parent = Some(i);
        for depth in 0..=31 {
            let Some(p) = parent else { break };
            if depth == 31 {
                return Err("Cyclic WoH motion hierarchy".into());
            }
            parent = rig.parents[p];
        }
    }
    Ok(rig)
}

pub fn decode(data: &[u8], rig: &Rig) -> Result<Vec<Frame>> {
    if slice(data, 0, 4)? != b"KMTv" {
        return Err("Invalid KMTv motion".into());
    }
    let padded = usize::from(u16_le(data, 6)?);
    if !(2..=4096).contains(&padded) || usize::from(u16_le(data, 4)?) + 2 != padded {
        return Err("Invalid KMTv duration".into());
    }
    let count = padded.div_ceil(2);
    let keys = slice(data, 16, count * 30 * 8)?;
    let mut frames = Vec::with_capacity(count);
    for keys in keys.chunks_exact(30 * 8) {
        let mut frame = Frame {
            rotations: [[0., 0., 0., 1.]; 31],
            translations: rig.translations,
        };
        let mut at = 0;
        for joint in 0..31 {
            if matches!(joint, 2 | 3) {
                continue;
            }
            if matches!(joint, 1 | 4 | 6) {
                for axis in 0..3 {
                    frame.translations[joint][axis] = f32::from(i16_le(keys, at + axis * 2)?) / 32.;
                }
                at += 8;
                if joint != 1 {
                    continue;
                }
            }
            let mut length = 0.;
            for axis in 0..4 {
                let value = f32::from(i16_le(keys, at + axis * 2)?) / 4096.;
                frame.rotations[joint][axis] = value;
                length += value * value;
            }
            if !(0.98..=1.02).contains(&length) {
                return Err("Invalid KMTv quaternion".into());
            }
            at += 8;
        }
        frames.push(frame);
    }
    Ok(frames)
}

fn hit(executable: &[u8], start: usize, combo: Option<[i16; 2]>) -> Result<Hit> {
    let mut power = 0;
    let mut hit = None;
    for i in 0..256 {
        let event = address(executable, start + i * 12, 12)?;
        let frame = i16_le(event, 0)?;
        if frame < 0 {
            break;
        }
        match u16_le(event, 2)? {
            14 => {
                power = i16::try_from(u32_le(event, 4)?).map_err(|_| "WoH damage out of range")?
            }
            15 => {
                if hit.is_some() || power <= 0 {
                    return Err("Unsupported WoH multiple-hit event".into());
                }
                hit = Some(Hit {
                    start: (frame + 1) / 2,
                    end: 0,
                    power,
                    parts: u32_le(event, 8)?,
                    combo,
                });
            }
            16 => {
                if let Some(hit) = &mut hit {
                    hit.end = (frame + 1) / 2;
                    break;
                }
            }
            _ => {}
        }
    }
    hit.filter(|hit| hit.end > hit.start && hit.parts & 0xf0000 != 0)
        .ok_or_else(|| "Incomplete WoH melee event".into())
}

//! BIN/TC.BIN (character-relative shots) and BIN/EC.BIN (world-space shots).
use super::{Offset, Result, float, vector};
use crate::{i16_le, u16_le};
use std::ops::Range;

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub start: Offset,
    pub end: Offset,
    pub radius_delta: f32,
    pub field_of_view: f32,
    pub damping: f32,
    pub move_frames: i16,
    pub movement: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Pattern {
    pub shot: Shot,
    pub weight: i32,
    pub anchor: u8,
}

#[derive(Debug)]
pub struct Cut {
    pub frames: i16,
    pub patterns: Range<usize>,
    pub weight: i32,
}

#[derive(Debug)]
pub struct Techniques {
    pub patterns: Vec<Pattern>,
    pub cuts: Vec<Cut>,
    pub scenes: Vec<Range<usize>>,
}

fn range(data: &[u8], limit: usize) -> Result<Range<usize>> {
    let start = usize::from(u16_le(data, 0)?);
    let end = start + usize::from(u16_le(data, 2)?);
    if start == end || end > limit {
        return Err("Invalid Kurenai camera range".into());
    }
    Ok(start..end)
}

fn pose(data: &[u8]) -> Result<Offset> {
    Ok(Offset {
        eye: vector(data)?,
        target: vector(&data[16..])?,
    })
}

#[derive(Debug)]
pub struct Events {
    pub cuts: Vec<(i16, Shot)>,
    pub scenes: Vec<Range<usize>>,
}

fn shot(row: &[u8], move_frames: i16, movement: u8) -> Result<Shot> {
    let field_of_view = float(row, 64)?;
    if field_of_view <= 0. || field_of_view >= 180. || move_frames < 0 || movement > 5 {
        return Err("Invalid Kurenai scripted camera shot".into());
    }
    Ok(Shot {
        start: pose(row)?,
        end: pose(&row[32..])?,
        radius_delta: float(row, 44)?,
        field_of_view,
        damping: float(row, 68)?,
        move_frames,
        movement,
    })
}

impl Events {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        let scenes = usize::from(u16_le(bytes, 0)?);
        let count = usize::from(u16_le(bytes, 2)?);
        let scene_start = 16 + count * 80;
        if scenes == 0 || bytes.len() != scene_start + scenes * 4 {
            return Err("Invalid Kurenai event camera size".into());
        }
        let cuts = bytes[16..scene_start]
            .chunks_exact(80)
            .map(|row| {
                let frames = i16_le(row, 72)?;
                if frames <= 0 {
                    return Err("Invalid Kurenai event camera duration".into());
                }
                Ok((frames, shot(row, i16_le(row, 74)?, row[76])?))
            })
            .collect::<Result<_>>()?;
        let scenes = bytes[scene_start..]
            .chunks_exact(4)
            .map(|row| range(row, count))
            .collect::<Result<_>>()?;
        Ok(Self { cuts, scenes })
    }
}

impl Techniques {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        let scenes = usize::from(u16_le(bytes, 0)?);
        let cuts = usize::from(u16_le(bytes, 2)?);
        let patterns = usize::from(u16_le(bytes, 4)?);
        let cut_start = 16 + patterns * 80;
        let scene_start = cut_start + cuts * 8;
        if scenes == 0 || bytes.len() != scene_start + scenes * 4 {
            return Err("Invalid Kurenai technique camera size".into());
        }
        let patterns = bytes[16..cut_start]
            .chunks_exact(80)
            .map(|row| {
                if row[74] > 127 || row[76] > 3 {
                    return Err("Invalid Kurenai technique pattern".into());
                }
                Ok(Pattern {
                    shot: shot(row, i16_le(row, 72)?, row[75])?,
                    weight: i32::from(row[74]),
                    anchor: row[76],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let cuts = bytes[cut_start..scene_start]
            .chunks_exact(8)
            .map(|row| {
                let frames = i16_le(row, 0)?;
                let indices = range(&row[2..], patterns.len())?;
                let weight = patterns[indices.clone()]
                    .iter()
                    .map(|p| p.weight)
                    .sum::<i32>();
                if frames <= 0 || !(1..=32767).contains(&weight) {
                    return Err("Invalid Kurenai technique cut".into());
                }
                Ok(Cut {
                    frames,
                    patterns: indices,
                    weight,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let scenes = bytes[scene_start..]
            .chunks_exact(4)
            .map(|row| range(row, cuts.len()))
            .collect::<Result<_>>()?;
        Ok(Self {
            patterns,
            cuts,
            scenes,
        })
    }
}

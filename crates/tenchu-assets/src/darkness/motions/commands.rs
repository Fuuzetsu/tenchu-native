//! Input command lists are divided into groups for movement, X, A and
//! low stances. A null entry ends the search even if later slots are set.
use super::{Result, data_offset, float, slice, u32_le};
use std::f32::consts::TAU;

pub const DIGITAL: u32 = 0x4a9288;
pub const ALTERNATE: u32 = 0x4a93a8;
pub const STANDARD: u32 = 0x4a9428;

type Groups<T> = [Vec<T>; 4];

pub struct ButtonCommand {
    pub frames: u8,
    pub keys: Vec<u8>,
}

pub struct StickCommand {
    pub trigger: bool,
    pub frames: u8,
    pub tolerance: f32,
    pub headings: Vec<f32>,
}

pub struct Commands {
    pub buttons: Groups<ButtonCommand>,
    pub alternate: Groups<StickCommand>,
    pub standard: Groups<StickCommand>,
}

fn groups<T>(exe: &[u8], address: u32, parse: fn(&[u8], usize) -> Result<T>) -> Result<Groups<T>> {
    let start = data_offset(address)?;
    let mut lists: Groups<T> = Default::default();
    for (index, list) in lists.iter_mut().enumerate() {
        for slot in 0..8 {
            let entry = u32_le(exe, start + index * 32 + slot * 4)?;
            if entry == 0 {
                break;
            }
            list.push(parse(exe, data_offset(entry)?)?);
        }
    }
    Ok(lists)
}

fn digital(exe: &[u8], at: usize) -> Result<ButtonCommand> {
    let frames = slice(exe, at, 1)?[0];
    let values = slice(exe, at + 1, 65)?;
    let count = values
        .iter()
        .position(|&key| key == 255)
        .ok_or("Missing RFD button sequence terminator")?;
    if count == 0 || frames > 64 {
        return Err("Invalid RFD button sequence".into());
    }
    Ok(ButtonCommand {
        frames,
        keys: values[..count].to_vec(),
    })
}

fn stick(exe: &[u8], mut at: usize) -> Result<StickCommand> {
    let trigger = float(exe, at)? == -1.;
    if trigger {
        at += 4;
    }
    let frames = float(exe, at)?;
    if !(0.0..=60.).contains(&frames) || frames.fract() != 0. {
        return Err("Invalid RFD stick window".into());
    }
    let tolerance = float(exe, at + 4)?;
    let mut headings = Vec::new();
    for i in 0..=60 {
        let angle = float(exe, at + 8 + i * 4)?;
        if angle == 3. * TAU && !headings.is_empty() {
            return Ok(StickCommand {
                trigger,
                frames: frames as u8,
                tolerance,
                headings,
            });
        }
        headings.push(angle);
    }
    Err("Missing RFD stick sequence terminator".into())
}

impl Commands {
    pub fn read(exe: &[u8]) -> Result<Self> {
        Ok(Self {
            buttons: groups(exe, DIGITAL, digital)?,
            alternate: groups(exe, ALTERNATE, stick)?,
            standard: groups(exe, STANDARD, stick)?,
        })
    }
}

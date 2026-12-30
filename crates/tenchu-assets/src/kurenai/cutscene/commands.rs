use super::{Result, float, slice, u32_le};
use crate::kurenai::{camera::Offset, motion::Clip};

pub struct Command {
    pub frame: u16,
    pub word: u32,
    pub payload: Payload,
}

pub enum Payload {
    Words(Box<[u32]>),
    Camera(Vec<Offset>),
    Motion { position: [f32; 3], clip: Clip },
}

impl Command {
    pub fn opcode(&self) -> u8 {
        (self.word >> 24) as u8
    }
    pub fn argument(&self) -> u32 {
        self.word & 0xffffff
    }
}

fn xyz(d: &[u8]) -> Result<[f32; 3]> {
    Ok([float(d, 0)?, float(d, 4)?, float(d, 8)?])
}

fn camera(bytes: &[u8]) -> Result<Payload> {
    if !bytes.starts_with(b"CAMv")
        || bytes.len() < 8
        || (bytes.len() - 8) as u64 != 24 * u64::from(u32_le(bytes, 4)?)
    {
        return Err("Invalid camera samples".into());
    }
    let frames = bytes[8..]
        .chunks_exact(24)
        .map(|s| {
            Ok(Offset {
                eye: xyz(s)?,
                target: xyz(&s[12..])?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Payload::Camera(frames))
}

fn words(bytes: &[u8]) -> Payload {
    Payload::Words(
        bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect(),
    )
}

fn system_words(op: u8, arg: usize, last: bool) -> usize {
    match op {
        0 => arg / 4,
        5 => 1 + (arg & 0xffff) / 4,
        7 => 7,
        0x45 => 4,
        0x48 | 0x55 | 0x58 | 0x80 | 0x82..=0x84 => 3,
        0x5a | 0x74 | 0x7d | 0x7e | 0x81 => 1,
        0x65 => arg * 8,
        0x88 => usize::from(!last),
        0x89 => 2,
        _ => 0,
    }
}

fn character_words(op: u8, arg: usize) -> Result<usize> {
    Ok(match op {
        0x10 | 0x11 => 3 + arg / 4,
        0x16 | 0x78 => 3,
        0x40 | 0x45 => 4,
        0x54 => 2,
        0x75 => 7,
        0x79 => arg.checked_sub(4).ok_or("Invalid mouth command")? / 4,
        _ => 0,
    })
}

pub(super) fn read(
    bytes: &[u8],
    length: usize,
    system: bool,
    last: bool,
    duration: u16,
) -> Result<Vec<Command>> {
    let mut commands = Vec::new();
    let mut at = 0;
    let mut frame = 0;
    let mut waiting = false;
    while at < length || !waiting || frame < duration {
        let word = u32_le(bytes, at)?;
        at += 4;
        let op = (word >> 24) as u8;
        let arg = (word & 0xffffff) as usize;
        if op == 0x98 {
            if word as u16 <= frame {
                return Err("Non-increasing command time".into());
            }
            frame = word as u16;
            waiting = true;
            if frame >= duration && at >= length {
                break;
            }
            continue;
        }
        // Episode 17 and 18 scene 3 track 9 resumes at 202 and runs through
        // the padding into track 10. Unknown opcodes there consume one word.
        if word == u32::MAX && waiting {
            if frame >= duration {
                break;
            }
            continue;
        }
        waiting = false;
        let n = if system {
            system_words(op, arg, last)
        } else {
            character_words(op, arg)?
        };
        let data = slice(bytes, at, n * 4)?;
        let payload = match (system, op) {
            (true, 0) => camera(data)?,
            (false, 0x10 | 0x11) => Payload::Motion {
                position: xyz(data)?,
                clip: Clip::parse(&data[12..], &bytes[at + 12..])?,
            },
            _ => words(data),
        };
        commands.push(Command {
            frame,
            word,
            payload,
        });
        at += n * 4;
    }
    Ok(commands)
}

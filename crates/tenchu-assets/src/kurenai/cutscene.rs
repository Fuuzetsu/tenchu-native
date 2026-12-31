//! SLPS-25384 scene definitions, EVDv cut directories and TCDt glyph arrays.
use super::{Assets, ReadAt, Result, float, motion::SLOTS};
use crate::{i16_le, slice, u16_le, u32_le};
mod cast;
mod commands;
pub mod fatal_shadows;
mod selection;
pub use cast::{Member, PropDefinition};
pub use commands::{Command, Payload};
pub use selection::Selection;

pub const TRACKS: usize = 16;

#[derive(Default)]
pub struct Program {
    /// Track 0 runs the system, track 1 controls the player, and the rest use these slots.
    pub cast: Vec<Member>,
    pub props: Vec<PropDefinition>,
    pub scenes: Vec<Scene>,
}

#[derive(Debug, Clone, Copy)]
pub struct Definition {
    pub id: i16,
    pub next: i16,
    pub fade: i8,
    pub cut_sound: i8,
    pub stage_sound: i8,
    pub mission_skip: i8,
    pub gallery_index: u16,
    pub judgment: i16,
    pub music: u32,
}

pub struct Scene {
    pub definition: Definition,
    pub origin: [f32; 3],
    pub branching: bool,
    pub skip_cut: u8,
    pub ends: [u8; 2],
    pub sound_reuse: u8,
    pub cuts: Vec<Cut>,
    pub captions: Vec<Vec<u16>>,
}

pub struct Cut {
    pub duration: i16,
    pub tracks: [Vec<Command>; TRACKS],
}

impl<S: ReadAt> Assets<S> {
    pub fn cutscenes(&self, episode: u8) -> Result<Program> {
        if episode >= 18 {
            return Err(format!("No Kurenai story cutscenes for episode {episode}"));
        }
        let entry = 0x34a590 + usize::from(episode) * 8;
        let mut cast = Vec::new();
        for row in self.object(self.pointer(entry + 4)?, 4)? {
            let id = u32_le(row, 0)?;
            if id == u32::MAX {
                break;
            }
            if id >= u32::from(SLOTS) || cast.len() >= TRACKS - 2 {
                return Err("Invalid Kurenai cutscene cast".into());
            }
            cast.push(self.cast_member(episode, cast.len() + 2, id as u16)?);
        }
        let titles = self.pointer(0x349c60)? + usize::from(episode) * 8;
        let captions = self
            .disc
            .file(&self.disc.find("CSBIN/T00TD.TCD")?)
            .read(self.pointer(titles)? as u64, self.pointer(titles + 4)?)?;
        if !captions.starts_with(b"TCDt") {
            return Err("Invalid Kurenai cutscene title file".into());
        }
        let archive = self.disc.find("CSBIN/C00SNE.BIN")?;
        let mut scenes = Vec::new();
        for row in self.object(self.pointer(entry)?, 20)? {
            let id = i16_le(row, 0)?;
            if id == -1 {
                break;
            }
            if id as usize != scenes.len() {
                return Err("Invalid Kurenai scene index".into());
            }
            let range = u32_le(row, 4)? as usize;
            let bytes = self
                .disc
                .file(&archive)
                .read(self.pointer(range)? as u64, self.pointer(range + 4)?)?;
            let definition = Definition {
                id,
                next: i16_le(row, 2)?,
                fade: row[8] as i8,
                cut_sound: row[9] as i8,
                stage_sound: row[10] as i8,
                mission_skip: row[11] as i8,
                gallery_index: u16_le(row, 12)?,
                judgment: i16_le(row, 14)?,
                music: u32_le(row, 16)?,
            };
            scenes.push(Scene::parse(
                &bytes,
                definition,
                caption_group(&captions, id as usize)?,
            )?);
        }
        if scenes.is_empty()
            || scenes
                .iter()
                .any(|s| s.definition.next != -1 && s.definition.next as usize >= scenes.len())
        {
            return Err("Invalid Kurenai scene link".into());
        }
        Ok(Program {
            cast,
            scenes,
            props: self.scene_props(episode)?,
        })
    }
}

fn caption_group(bytes: &[u8], id: usize) -> Result<Vec<Vec<u16>>> {
    // The six additional variants in episode 15 have no caption group.
    if id >= u32_le(bytes, 4)? as usize {
        return Ok(Vec::new());
    }
    let start = u32_le(bytes, 16 + id * 4)? as usize;
    let group = bytes.get(start..).ok_or("Invalid Kurenai caption group")?;
    let count = u32_le(group, 0)? as usize;
    if count > group.len() / 4 {
        return Err("Invalid Kurenai caption count".into());
    }
    let mut lines = Vec::new();
    for i in 0..count {
        let mut at = u32_le(group, 4 + i * 4)? as usize;
        let mut line = Vec::new();
        loop {
            let glyph = u16_le(group, at)?;
            if glyph == 0xffff {
                break;
            }
            line.push(glyph);
            at += 2;
        }
        lines.push(line);
    }
    Ok(lines)
}

impl Scene {
    fn parse(bytes: &[u8], definition: Definition, captions: Vec<Vec<u16>>) -> Result<Self> {
        let cuts = Self::read_cuts(bytes, definition.id, false)?;
        Ok(Self {
            definition,
            origin: [float(bytes, 4)?, float(bytes, 8)?, float(bytes, 12)?],
            branching: bytes[24] != 0,
            skip_cut: bytes[25],
            ends: [bytes[26], bytes[27]],
            sound_reuse: bytes[28],
            cuts,
            captions,
        })
    }

    fn read_cuts(bytes: &[u8], id: i16, system_only: bool) -> Result<Vec<Cut>> {
        if bytes.len() < 32 || !bytes.starts_with(b"EVDv") {
            return Err("Invalid Kurenai EVDv header".into());
        }
        let count = u32_le(bytes, 20)? as usize;
        if count == 0
            || count > i16::MAX as usize
            || bytes[25..28].iter().any(|i| usize::from(*i) >= count)
        {
            return Err("Invalid Kurenai cut count or branch".into());
        }
        let body = &bytes[32..];
        let directory = slice(body, 0, count * 8)?;
        let mut cuts = Vec::with_capacity(count);
        for i in 0..count {
            let at = u32_le(directory, i * 8)? as usize;
            let end = if i + 1 < count {
                u32_le(directory, (i + 1) * 8)? as usize
            } else {
                body.len()
            };
            let frames = u32_le(directory, i * 8 + 4)?;
            if at < count * 8 || frames == 0 || frames > i16::MAX as u32 {
                return Err("Invalid Kurenai cut directory".into());
            }
            let block = body.get(at..end).ok_or("Invalid Kurenai cut range")?;
            let mut last = block.len();
            let mut tracks = std::array::from_fn(|_| Vec::new());
            for (j, stream) in tracks.iter_mut().enumerate().rev() {
                let offset = u32_le(block, j * 4)? as usize;
                if offset == 0 {
                    continue;
                }
                if offset < TRACKS * 4 || offset >= last || !offset.is_multiple_of(4) {
                    return Err("Invalid Kurenai track offset".into());
                }
                if system_only && j != 0 {
                    last = offset;
                    continue;
                }
                *stream = commands::read(
                    &block[offset..],
                    last - offset,
                    j == 0,
                    i == usize::from(bytes[26].max(bytes[27])),
                    frames as u16,
                )
                .map_err(|e| format!("Kurenai scene {id} cut {i} track {j}: {e}"))?;
                last = offset;
            }
            cuts.push(Cut {
                duration: frames as i16,
                tracks,
            });
        }
        Ok(cuts)
    }

    pub fn track(&self, cut: usize, index: usize) -> Result<&[Command]> {
        self.cuts
            .get(cut)
            .and_then(|c| c.tracks.get(index))
            .map(Vec::as_slice)
            .ok_or_else(|| "Invalid Kurenai cut or track index".into())
    }
}

//! Cutscene directories, per-language resource sizes and spatial triggers
//! in the Return from Darkness executable.
use super::{data_offset, float};
use crate::{Result, slice, text, u16_le, u32_le};

pub struct Scene {
    pub voice_bank: Option<u8>,
    pub flags: u32,
    pub name: String,
    pub bytes: [u32; 6],
}

pub struct Scenes {
    pub directory: u16,
    pub files: Vec<Scene>,
}

impl Scenes {
    fn read(data: &[u8], address: u32, bank: u32) -> Result<Self> {
        let at = data_offset(address)?;
        let count = match address {
            // The unused Ayame and Tesshu entries for stage 16 report five
            // clips but point to Rikimaru's four-entry list.
            0x476448 | 0x4767e8 => 4,
            _ => usize::from(u16_le(data, at)?),
        };
        if count > 127 {
            return Err("Invalid RFD scene count".into());
        }
        let directory = u16_le(data, at + 2)?;
        let mut files = Vec::with_capacity(count);
        if count > 0 {
            let voices = match u32_le(data, data_offset(bank)?)? {
                0 => &[][..],
                p => slice(data, data_offset(p)?, count)?,
            };
            let pointers = data_offset(u32_le(data, at + 4)?)?;
            for i in 0..count {
                let file = data_offset(u32_le(data, pointers + i * 4)?)?;
                let name = text(slice(data, file + 4, 8)?)?;
                if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    return Err("Invalid RFD scene name".into());
                }
                let mut bytes = [0; 6];
                for (i, size) in bytes.iter_mut().enumerate() {
                    *size = u32_le(data, file + 12 + 4 * i)?;
                }
                files.push(Scene {
                    voice_bank: voices.get(i).copied(),
                    flags: u32_le(data, file)?,
                    name,
                    bytes,
                });
            }
        }
        Ok(Self { directory, files })
    }
}

#[derive(Clone, Copy, Default)]
pub struct Captions {
    pub offset: u32,
    pub bytes: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds {
    pub low: [f32; 3],
    pub high: [f32; 3],
}

impl Bounds {
    pub(super) fn read(data: &[u8], address: u32) -> Result<Self> {
        let at = data_offset(address)?;
        let mut record = [0.; 6];
        for (i, v) in record.iter_mut().enumerate() {
            *v = float(data, at + 4 * i)?;
        }
        Ok(Self::from_record(record))
    }

    pub fn from_record([x0, x1, y1, y0, z1, z0]: [f32; 6]) -> Self {
        Self {
            low: [x0, y0, z0],
            high: [x1, y1, z1],
        }
    }

    pub fn contains(&self, p: [f32; 3]) -> bool {
        (0..3).all(|i| p[i] >= self.low[i] && p[i] <= self.high[i])
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Door {
    pub axis: u32,
    pub max_x: f32,
    pub min_z: f32,
    pub min_x: f32,
    pub max_z: f32,
    pub margin: f32,
}

impl Door {
    pub(crate) fn read(data: &[u8], address: u32) -> Result<Self> {
        let at = data_offset(address)?;
        Ok(Self {
            axis: u32_le(data, at)?,
            max_x: float(data, at + 4)?,
            min_z: float(data, at + 8)?,
            min_x: float(data, at + 12)?,
            max_z: float(data, at + 16)?,
            margin: float(data, at + 20)?,
        })
    }
}

#[derive(Default)]
pub struct Triggers {
    pub stage3: Bounds,
    pub stage6: [Bounds; 2],
    pub estate: Door,
    pub bonus: Door,
}

/// Prop lists share entries between routes and characters. Read up to
/// the next distinct list address, ignoring alignment padding.
struct Props {
    selected: [u8; 93],
    lists: Vec<Vec<Prop>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    None,
    Equipped,
    Attached,
    Layered,
    Actor,
}
#[derive(Clone, Copy)]
pub struct Prop {
    pub placement: Placement,
    pub file: u32,
    pub effect: u32,
}

impl Props {
    fn read(data: &[u8]) -> Result<Self> {
        let base = 0x4784e0;
        let at = data_offset(base)?;
        let mut offsets = [0; 93];
        for (i, offset) in offsets.iter_mut().enumerate() {
            *offset = u32_le(data, at + i * 4)?;
            if *offset != 0 && !(0x477b04..base).contains(offset) {
                return Err("Invalid RFD prop table".into());
            }
        }
        let mut starts = offsets
            .iter()
            .copied()
            .filter(|&v| v != 0)
            .collect::<Vec<_>>();
        starts.sort_unstable();
        starts.dedup();
        starts.push(base);
        let mut selected = [0; 93];
        for (slot, offset) in selected.iter_mut().zip(offsets) {
            if offset != 0 {
                *slot = 1 + starts.binary_search(&offset).unwrap() as u8;
            }
        }
        let mut lists = vec![Vec::new()];
        for range in starts.windows(2) {
            let mut list = Vec::new();
            for entry in slice(data, data_offset(range[0])?, (range[1] - range[0]) as usize)?
                .chunks_exact(12)
            {
                let placement = match u32_le(entry, 0)? {
                    0 => Placement::None,
                    0xbe070 => Placement::Equipped,
                    0xbe1f0 => Placement::Attached,
                    0xbe380 => Placement::Layered,
                    0xbe510 => Placement::Actor,
                    _ => return Err("Unknown RFD scene prop".into()),
                };
                list.push(Prop {
                    placement,
                    file: u32_le(entry, 4)?,
                    effect: u32_le(entry, 8)?,
                });
            }
            lists.push(list);
        }
        Ok(Self { selected, lists })
    }
}

impl Events {
    pub fn props(&self, stage: usize, layout: usize) -> &[Prop] {
        if stage >= 31 || layout >= 3 {
            return &[];
        }
        &self.props.lists[usize::from(self.props.selected[stage * 3 + layout])]
    }
}

pub struct Events {
    props: Props,
    resume: Vec<Option<Vec<u8>>>,
    pub triggers: Triggers,
    lists: Vec<Scenes>,
    captions: Vec<[[Captions; 3]; 17]>,
}

impl Events {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut lists = Vec::new();
        for (layout, base) in [0x475d50, 0x4763c8, 0x476768].into_iter().enumerate() {
            for stage in 0..31 {
                lists.push(Scenes::read(
                    data,
                    base + stage * 8,
                    0x478720 + 12 * stage + 4 * layout as u32,
                )?);
            }
        }
        // The alternate list directories are grouped by character,
        // but their bank pointers are grouped by route, then stage.
        for (address, slot) in [
            (0x475bdc, 0),
            (0x475c10, 4),
            (0x475d28, 2),
            (0x475d44, 6),
            (0x4762a8, 1),
            (0x4762dc, 5),
            (0x476384, 3),
            (0x4763bc, 7),
        ] {
            lists.push(Scenes::read(data, address, 0x478700 + 4 * slot)?);
        }
        let mut resume = Vec::new();
        let at = data_offset(0x478918)?;
        for i in 0..15 * 3 {
            let p = u32_le(data, at + i * 4)?;
            resume.push(if p == 0 {
                None
            } else {
                let slots = slice(data, data_offset(p)?, 6)?;
                let end = slots
                    .iter()
                    .position(|&v| v == 0xff)
                    .ok_or("Invalid RFD stage bank list")?;
                Some(slots[..end].to_vec())
            });
        }
        let mut captions = Vec::new();
        let languages = data_offset(0x4755f8)?;
        for language in 0..7 {
            let table = data_offset(u32_le(data, languages + 4 * language)?)?;
            let mut rows = [[Captions::default(); 3]; 17];
            for (i, entry) in rows.iter_mut().flatten().enumerate() {
                entry.offset = u32_le(data, table + 8 * i)?;
                entry.bytes = u32_le(data, table + 8 * i + 4)?;
            }
            captions.push(rows);
        }
        Ok(Self {
            lists,
            props: Props::read(data)?,
            resume,
            captions,
            triggers: Triggers {
                stage3: Bounds::read(data, 0x4b8978)?,
                stage6: [Bounds::read(data, 0x4bd1d4)?, Bounds::read(data, 0x4bd1ec)?],
                estate: Door::read(data, 0x4b5c70 + 4 * 24)?,
                bonus: Door::read(data, 0x4bf488)?,
            },
        })
    }

    /// Route-dependent lists exist only for stages 8 and 9. None selects
    /// the default directory, also used by the death check on both routes.
    pub fn scenes(&self, stage: usize, layout: usize, route: Option<u8>) -> Result<&Scenes> {
        if stage >= 31 || layout >= 3 {
            return Err("Invalid RFD scene selection".into());
        }
        let index = match (stage, layout, route) {
            (8 | 9, 0 | 1, Some(value)) => {
                93 + 4 * layout + 2 * (stage - 8) + usize::from(value != 1)
            }
            _ => 31 * layout + stage,
        };
        Ok(&self.lists[index])
    }

    /// A null list keeps the current bank. A list terminator or a
    /// jump back to the first clip loads the level's default sounds.
    pub fn resume_bank(&self, stage: usize, layout: usize, next: usize) -> Option<u8> {
        let row = match stage {
            0..=9 => stage,
            16 => 10,
            17 => 11,
            26 => 12,
            29 => 13,
            30 => 14,
            _ => return None,
        };
        if layout >= 3 {
            return None;
        }
        let variants = self.resume[row * 3 + layout].as_ref()?;
        Some(
            next.checked_sub(1)
                .and_then(|i| variants.get(i).copied())
                .unwrap_or(0),
        )
    }

    pub fn captions(&self, language: usize, row: usize, layout: usize) -> Result<Captions> {
        self.captions
            .get(language)
            .and_then(|rows| rows.get(row))
            .and_then(|actors| actors.get(layout))
            .copied()
            .ok_or_else(|| "Invalid RFD caption selection".into())
    }
}

/// Caption tracks present in the Xbox story archive. The scene's own
/// language and voices remain independent of this display preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum Subtitles {
    #[default]
    Original,
    English,
    French,
    German,
    Spanish,
    Italian,
    Off,
}

impl Subtitles {
    pub const ALL: [Self; 7] = [
        Self::Original,
        Self::English,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
        Self::Off,
    ];
    pub const fn language(self) -> Option<usize> {
        match self {
            Self::English => Some(1),
            Self::French => Some(2),
            Self::German => Some(3),
            Self::Spanish => Some(4),
            Self::Italian => Some(5),
            Self::Original | Self::Off => None,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Original => "Follow game language",
            Self::English => "English",
            Self::French => "French",
            Self::German => "German",
            Self::Spanish => "Spanish",
            Self::Italian => "Italian",
            Self::Off => "Off",
        }
    }
}

/// A TCD block has a directory of scenes. Each scene has a second
/// directory relative to its own start. Glyph indices are single bytes.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct CaptionGroup {
    data: Vec<u8>,
    lines: Vec<std::ops::Range<usize>>,
}
impl CaptionGroup {
    pub fn read(data: Vec<u8>, scene: usize) -> Result<Option<Self>> {
        if !data.starts_with(b"TCDt") {
            return Err("Invalid RFD subtitle block".into());
        }
        let count = u32_le(&data, 4)? as usize;
        if count > data.len().saturating_sub(16) / 4 {
            return Err("Invalid RFD subtitle scene count".into());
        }
        if scene >= count {
            return Ok(None);
        }
        let at = u32_le(&data, 16 + 4 * scene)? as usize;
        let group = data.get(at..).ok_or("Invalid RFD subtitle group")?;
        let n = u32_le(group, 0)? as usize;
        if n > group.len().saturating_sub(4) / 4 {
            return Err("Invalid RFD subtitle line count".into());
        }
        let mut lines = Vec::with_capacity(n);
        for id in 0..n {
            let start = u32_le(group, 4 + id * 4)? as usize;
            let len = group
                .get(start..)
                .and_then(|s| s.iter().position(|&b| b == 0))
                .ok_or("Unterminated RFD subtitle")?;
            lines.push(at + start..at + start + len);
        }
        Ok(Some(Self { data, lines }))
    }
    pub fn line(&self, id: usize) -> Option<&[u8]> {
        self.data.get(self.lines.get(id)?.clone())
    }
}

#[test]
fn captions_distinguish_blanks_from_missing_lines_and_reject_truncation() -> Result<()> {
    let mut data = b"TCDt".to_vec();
    for n in [1_u32, 0, 0, 20, 2, 12, 13] {
        data.extend(n.to_le_bytes());
    }
    data.extend([0, 0xe1, 0]);
    let group = CaptionGroup::read(data.clone(), 0)?.unwrap();
    assert_eq!(group.line(0), Some(&[][..]));
    assert_eq!(group.line(1), Some(&[0xe1][..]));
    assert_eq!(group.line(2), None);
    assert!(CaptionGroup::read(data.clone(), 1)?.is_none());
    data.pop();
    assert!(CaptionGroup::read(data.clone(), 0).is_err());
    data[4..8].fill(0xff);
    assert!(CaptionGroup::read(data, usize::MAX - 1).is_err());
    Ok(())
}

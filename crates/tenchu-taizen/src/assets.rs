use sha2::{Digest, Sha256};
use std::rc::Rc;
use tenchu_assets::{ReadAt, Result, disc::Disc};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Language {
    #[default]
    Japanese,
    English,
    French,
    German,
    Spanish,
    Italian,
}
impl Language {
    pub const ALL: [Self; 6] = [
        Self::Japanese,
        Self::English,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
    ];
    pub fn folder(self) -> &'static str {
        match self {
            Self::Japanese => "",
            Self::English => "EN/",
            Self::French => "FR/",
            Self::German => "GE/",
            Self::Spanish => "SP/",
            Self::Italian => "IT/",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Japanese => "Japanese",
            Self::English => "English",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
        }
    }
}
trait Resources {
    fn read(&self, path: &str, offset: u64, out: &mut [u8]) -> Result<()>;
    fn size(&self, path: &str) -> Result<u32>;
}
impl<S: ReadAt> Resources for Disc<S> {
    fn size(&self, path: &str) -> Result<u32> {
        Ok(self.find(path)?.size)
    }
    fn read(&self, path: &str, offset: u64, out: &mut [u8]) -> Result<()> {
        let entry = self.find(path)?;
        if offset + out.len() as u64 > u64::from(entry.size)
            && offset + out.len() as u64 <= u64::from(entry.size).next_multiple_of(2048)
        {
            return self.read_exact_at(u64::from(entry.sector) * 2048 + offset, out);
        }
        self.file(&entry).read_exact_at(offset, out)
    }
}

#[derive(Clone)]
pub struct Assets {
    source: Rc<dyn Resources>,
    data: Rc<[u8]>,
    europe: Option<Localization>,
}
#[derive(Clone)]
pub struct Localization {
    source: Rc<dyn Resources>,
    font: Rc<[u8]>,
    metrics: Rc<[u8]>,
    names: [[u8; 16]; 4],
    keys: Rc<[u8]>,
    editor: Rc<[u8]>,
}

pub const JP_HASH: &str = "f756290d5e03013eff09e8602f81a4bf7615076adde08ab533c258fe9ffa3bda";
const EU_HASH: &str = "d3fe03311f36d1aed6c221e3c91391f2892b907afd84bfeab290724cac83d405";
const DIRECTORY: &str = "PSP_GAME/USRDIR/";
const BOOT: &str = "PSP_GAME/SYSDIR/BOOT.BIN";
pub(crate) const DATA_START: usize = 0x1fdfb8;
const FONT: usize = 0x202500;
const FONT_LEN: usize = 0xe4a80;

fn verify(source: &dyn Resources, id: &str, len: u32, hash: &str) -> Result<Vec<u8>> {
    let mut identity = [0; 10];
    source.read("UMD_DATA.BIN", 0, &mut identity)?;
    if identity != id.as_bytes() || source.size(BOOT)? != len {
        return Err(format!("Select the original PSP {id} UMD image"));
    }
    let mut b = vec![0; len as usize];
    source.read(BOOT, 0, &mut b)?;
    if format!("{:x}", Sha256::digest(&b)) != hash {
        return Err(format!("Unsupported {id} BOOT.BIN"));
    }
    Ok(b)
}
fn check_arc(source: &dyn Resources, language: Language) -> Result<()> {
    for (name, size) in [
        ("ALWAYS", 919552),
        ("TITLE", 731136),
        ("IS", 102400),
        ("CSE", 2867200),
        ("NCHARA", 31330304),
        ("MSEL", 1454080),
        ("OPTION", 2162688),
    ] {
        let path = format!("{DIRECTORY}{}ARC/{name}.BIN", language.folder());
        if source.size(&path)? != size {
            return Err(format!("Damaged Taizen archive {path}"));
        }
    }
    Ok(())
}

impl Localization {
    pub fn recognizes<S: ReadAt>(disc: &Disc<S>) -> bool {
        let mut id = [0; 10];
        Resources::read(disc, "UMD_DATA.BIN", 0, &mut id).is_ok() && &id == b"ULES-00277"
    }
    pub fn open<S: ReadAt + 'static>(disc: Disc<S>) -> Result<Self> {
        let b = verify(&disc, "ULES-00277", 4255966, EU_HASH)?;
        for &language in &Language::ALL[1..] {
            check_arc(&disc, language)?;
        }
        Ok(Self {
            source: Rc::new(disc),
            font: b[0x1ae8a0..0x1ae8a0 + FONT_LEN].into(),
            metrics: b[0x295cfc..0x295cfc + 0x9e0].into(),
            // European keyboard and per-language editor text, lengths and speaker names.
            keys: b[0x2d6e14..][..260].into(),
            editor: b[0x2eae28..0x2eaf38 + 160 * 5].into(),
            names: std::array::from_fn(|i| b[0x2dc810 + 16 * i..][..16].try_into().unwrap()),
        })
    }
}
impl Assets {
    pub fn open<S: ReadAt + 'static>(disc: Disc<S>) -> Result<Self> {
        let b = verify(&disc, "ULJS-00018", 4554896, JP_HASH)?;
        check_arc(&disc, Language::Japanese)?;
        if disc.find("PSP_GAME/USRDIR/BIN/S_MAP.BIN")?.size != 1_556_000 {
            return Err("Damaged Taizen map archive".into());
        }
        Ok(Self {
            source: Rc::new(disc),
            data: b[0x54 + DATA_START..0x3d2084].into(),
            europe: None,
        })
    }
    pub fn connect(&mut self, eu: Localization) {
        self.europe = Some(eu);
    }
    pub fn languages(&self) -> &'static [Language] {
        if self.europe.is_some() {
            &Language::ALL
        } else {
            &Language::ALL[..1]
        }
    }
    pub(crate) fn initialize(&self, mem: &mut [u8], language: Language) -> Result<()> {
        mem[DATA_START..DATA_START + self.data.len()].copy_from_slice(&self.data);
        if language != Language::Japanese {
            let eu = self
                .europe
                .as_ref()
                .ok_or("Connect Time of the Assassins ULES-00277 for this language")?;
            mem[FONT..FONT + FONT_LEN].copy_from_slice(&eu.font);
            let p = crate::data::glyphTrim as usize;
            mem[p..p + eu.metrics.len()].copy_from_slice(&eu.metrics);
            use crate::data;
            // The ten Latin rows also occupy the two unused rows in the next
            // Japanese key table. Page navigation uses only Latin and clipboard.
            let keys = data::latinKeys as usize;
            mem[keys..keys + eu.keys.len()].copy_from_slice(&eu.keys);
            let rows = data::keyboardRows as usize + 8;
            mem[rows..rows + 4].copy_from_slice(&10i32.to_le_bytes());
            let i = language.text_index().unwrap();
            let dst = data::initialSpeakerLengths as usize;
            mem[dst..dst + 20].copy_from_slice(&eu.editor[0x110 - 100 + i * 20..][..20]);
            let dst = data::defaultSpeakerNames as usize;
            mem[dst..dst + 160].copy_from_slice(&eu.editor[0x110 + i * 160..][..160]);
        }
        Ok(())
    }
    fn resource(&self, language: Language, name: &str) -> Result<(&dyn Resources, String)> {
        let name = name.replace('\\', "/").to_ascii_uppercase();
        if language != Language::Japanese && name.starts_with("ARC/") && name != "ARC/JTEX.BIN" {
            let eu = self
                .europe
                .as_ref()
                .ok_or("Missing Time of the Assassins disc")?;
            return Ok((
                &*eu.source,
                format!("{DIRECTORY}{}{name}", language.folder()),
            ));
        }
        Ok((&*self.source, format!("{DIRECTORY}{name}")))
    }
    pub(crate) fn file_size(&self, language: Language, name: &str) -> Result<u32> {
        let (source, path) = self.resource(language, name)?;
        source.size(&path)
    }
    pub fn file(&self, language: Language, name: &str) -> Result<Vec<u8>> {
        let (source, path) = self.resource(language, name)?;
        let n = source.size(&path)?;
        if n > 64 * 1024 * 1024 {
            return Err(format!("Oversized Taizen resource {path}"));
        }
        let mut bytes = vec![0; n as usize];
        source.read(&path, 0, &mut bytes)?;
        Ok(bytes)
    }
    pub(crate) fn read(
        &self,
        lang: Language,
        name: &str,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        let (source, path) = self.resource(lang, name)?;
        source
            .read(&path, offset, out)
            .map_err(|e| format!("{path} at {offset:#x} ({} bytes) {e}", out.len()))
    }
}
impl crate::Game {
    pub(crate) fn localized_name(&self, index: i32) {
        use crate::retail::{data, field};
        if self.language != Language::Japanese
            && let Some(eu) = &self.assets.europe
        {
            let name = &eu.names[index as usize];
            let len = name.chunks_exact(2).take_while(|b| **b != [0, 0]).count();
            let p = (data::profileData + field::SaveProfile_name) as usize;
            self.memory.borrow_mut()[p..p + 16].copy_from_slice(name);
            self.put_u16(
                data::profileData + field::SaveProfile_nameLength,
                len as u16,
            );
        }
    }
}

impl Language {
    fn text_index(self) -> Option<usize> {
        Some(match self {
            Self::Japanese => return None,
            Self::English => 0,
            Self::French => 1,
            Self::German => 2,
            Self::Italian => 3,
            Self::Spanish => 4,
        })
    }
}
impl crate::Game {
    pub(crate) fn editor_defaults(&self, story: i32, scenes: i32) {
        use crate::retail::field;
        let Some(i) = self.language.text_index() else {
            return;
        };
        let table = &self.assets.europe.as_ref().unwrap().editor;
        let p = 160 + i * 2;
        let n = u16::from_le_bytes([table[p], table[p + 1]]);
        let text = &table[i * 32..][..usize::from(n) * 2];
        let set = |addr: i32, offset: i32, len: i32| {
            self.put_u16(addr + len, n);
            self.memory.borrow_mut()[(addr + offset) as usize..][..text.len()]
                .copy_from_slice(text);
        };
        set(story, field::Narration_text, field::Narration_length);
        for line in 0..3 {
            set(
                scenes + field::MissionScenes_lines + 18432 * line,
                field::SceneLine_text,
                field::SceneLine_length,
            );
        }
    }
    pub(crate) fn edit_page(&self, step: i32) -> i32 {
        let page = self.i32(crate::data::keyboardPage);
        if self.language == Language::Japanese {
            return (page + step).rem_euclid(14);
        }
        // Page 2 is the Latin grid. The remaining pages are the shared
        // selection, clipboard and paste controls.
        match page + step {
            1 => 13,
            3 => 11,
            10 | 14 => 2,
            next => next,
        }
    }
}

impl crate::Game {
    /// European scripts have horizontal lines separated by glyph 0x256.
    /// Use the same glyph atlas and metrics in the editor preview and in play.
    pub(crate) fn draw_localized_narration(
        &self,
        story: i32,
        [x, y]: [f32; 2],
        scale: f32,
        scroll: f32,
        [r, g, b, shadow]: [u32; 4],
    ) -> i32 {
        use crate::retail::{data, field};
        let length = i32::from(self.u16(story + field::Narration_length));
        let mut cursor = 0;
        let mut line_y = 224. * scale - scroll;
        let font = self.f32(data::fontScale);
        while cursor < length {
            let text = story + field::Narration_text + cursor * 2;
            let mut count = 0;
            let mut width = 0.;
            let mut space = None;
            while cursor + count < length {
                let glyph = i32::from(self.u16(text + count * 2));
                if glyph == 0x256 {
                    break;
                }
                if glyph == 0 {
                    space = Some((count, width));
                }
                let advance =
                    font * (16. - f32::from(self.i8(data::glyphTrim + glyph.min(631)))) * scale;
                if width + advance > 448. * scale && count > 0 {
                    if let Some((n, w)) = space {
                        count = n;
                        width = w;
                    }
                    break;
                }
                width += advance;
                count += 1;
            }
            if count > 0 && line_y > 0. && line_y < 224. * scale {
                let fade = line_y.min(224. * scale - line_y) / (48. * scale);
                let alpha = (fade.min(1.) * 255.) as u32;
                let left = x + 240. * scale - width * 0.5;
                if self.i8(story + field::Narration_shadow) != 0 {
                    self.setFontColor(alpha, shadow, shadow, shadow);
                    self.drawText(left + 1., y + line_y + 1., text, count, 0, 0);
                }
                self.setFontColor(alpha, b, g, r);
                self.drawText(left, y + line_y, text, count, 0, 0);
            }
            cursor += count;
            if cursor < length && matches!(self.u16(text + count * 2), 0x256 | 0) {
                cursor += 1;
            }
            line_y += 24. * scale;
        }
        i32::from(line_y < 0.)
    }
}

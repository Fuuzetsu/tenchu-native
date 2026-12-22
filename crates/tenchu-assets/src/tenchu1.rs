use crate::{
    ReadAt, Result,
    afs::Afs,
    disc::{Disc, Entry},
    executable::{Character, Executable},
    model,
    texture::{Image, Vram},
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Edition {
    Demo,
    Rittai,
    StealthAssassinsUs,
    StealthAssassinsEurope,
}

impl Edition {
    pub const ALL: [Self; 4] = [
        Self::Demo,
        Self::Rittai,
        Self::StealthAssassinsUs,
        Self::StealthAssassinsEurope,
    ];
    pub fn detect(disc: &Disc<impl ReadAt>) -> Result<Self> {
        [
            ("PAPX_900.29", Self::Demo),
            ("SLPS_012.72", Self::Rittai),
            ("SLUS_007.06", Self::StealthAssassinsUs),
            ("SLES_013.74", Self::StealthAssassinsEurope),
        ]
        .into_iter()
        .find_map(|(path, edition)| disc.find(path).is_ok().then_some(edition))
        .ok_or_else(|| "Not a supported Tenchu 1 resource disc".into())
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Demo => "Rittai Ninja Katsugeki demo (PAPX-90029)",
            Self::Rittai => "Rittai Ninja Katsugeki (Japan)",
            Self::StealthAssassinsUs => "Stealth Assassins (USA)",
            Self::StealthAssassinsEurope => "Stealth Assassins (Europe)",
        }
    }

    pub fn supports_patrols(self, mission: usize, layout: usize) -> bool {
        if !(1..=10).contains(&mission) || layout > 3 {
            return false;
        }
        match self {
            Self::Demo => false,
            Self::StealthAssassinsUs | Self::StealthAssassinsEurope => true,
            Self::Rittai => match mission {
                4 | 5 => false,
                // Temple layouts 1 and 3 each spawn an actor above a gap in Gaisen.
                6 => layout == 2,
                _ => true,
            },
        }
    }

    pub fn original_japanese(self) -> bool {
        matches!(self, Self::Demo | Self::Rittai)
    }
}

pub struct Resources<'a, S> {
    pub edition: Edition,
    disc: &'a Disc<S>,
    volume: Entry,
    archive: Afs,
}

pub struct Hud {
    pub vram: Vram,
    pub images: Vec<Image>,
}

pub struct DemoBody {
    pub character: Character,
    pub parts: Vec<model::Part>,
    pub clips: Arc<Vec<crate::motion::Clip>>,
    pub vram: Arc<Vram>,
    pub think: i16,
}

impl<'a, S: ReadAt> Resources<'a, S> {
    pub fn open(disc: &'a Disc<S>) -> Result<Self> {
        let edition = Edition::detect(disc)?;
        let volume = disc.find(if edition.original_japanese() {
            "TENCHU.VOL"
        } else {
            "TENCHU/DATA.VOL"
        })?;
        let archive = Afs::read(&disc.file(&volume))?;
        Ok(Self {
            edition,
            disc,
            volume,
            archive,
        })
    }

    pub fn asset(&self, name: &str) -> Result<Vec<u8>> {
        let entry = self.archive.get(name)?;
        if entry.size > 16 * 1024 * 1024 {
            return Err("Excessive resource asset size".into());
        }
        self.disc
            .file(&self.volume)
            .read(entry.offset, entry.size as usize)
    }

    pub fn executable(&self) -> Result<Vec<u8>> {
        let entry = self.disc.find(if self.edition.original_japanese() {
            "GAME.EXE"
        } else {
            "TENCHU/MAIN.EXE"
        })?;
        if entry.size > 2 * 1024 * 1024 {
            return Err("Excessive resource executable size".into());
        }
        self.disc.file(&entry).read(0, entry.size as usize)
    }

    pub fn hud(&self) -> Result<Hud> {
        let mut vram = Vram::default();
        let images = if self.edition.original_japanese() {
            let images = vram.upload_tpd_images(&self.asset("IMAGE/IMAGES.TPD")?)?;
            if images.len() != 52 {
                return Err("Unsupported Japanese HUD image bank".into());
            }
            images
        } else {
            let data = self.asset("IMAGE/IMAGES.ARC")?;
            (0..62)
                .map(|i| vram.upload_tim(model::arc_entry(&data, i)?))
                .collect::<Result<_>>()?
        };
        Ok(Hud { vram, images })
    }

    pub fn demo_characters(&self) -> Result<Vec<Character>> {
        if self.edition != Edition::Demo {
            return Err("Demo character data needs PAPX-90029".into());
        }
        Executable::new(&self.executable()?)?.characters_at(0x8007f8cc)
    }

    pub fn demo_models(&self) -> impl Iterator<Item = &str> {
        self.archive.files.keys().filter_map(|path| {
            path.strip_prefix("K:/WORK/CDIMAGE/HUMAN/")?
                .strip_suffix(".MAD")
        })
    }

    pub fn demo_bodies(&self) -> Result<Vec<DemoBody>> {
        let characters = self.demo_characters()?;
        let executable = self.executable()?;
        let common = Executable::new(&executable)?.motion_registry(0x8007dedc)?;
        let mut vram = Vram::default();
        vram.upload_tpd(&self.asset("IMAGE/TIM.TPD")?)?;
        let vram = Arc::new(vram);
        let mut out = Vec::new();
        for (kind, stage, bank) in [
            (0x82, "JOUKA", 2),
            (0x60, "CASTLE", 7),
            (0x61, "CASTLE", 7),
            (0x62, "CASTLE", 7),
        ] {
            let mut clips = BTreeMap::new();
            for file in [
                "COMMON".to_owned(),
                "RIKIMARU".to_owned(),
                format!("STAGE{bank}"),
            ] {
                for clip in crate::motion::parse(&self.asset(&format!("HUMAN/{file}.AMD"))?)? {
                    clips.entry(clip.id).or_insert(clip);
                }
            }
            let mut character = characters
                .iter()
                .find(|c| c.kind == kind)
                .ok_or("Missing demo character")?
                .clone();
            for registration in &common {
                if !character
                    .motions
                    .iter()
                    .any(|m| m.action == registration.action)
                {
                    character.motions.push(registration.clone());
                }
            }
            let parts = model::archive(&self.asset(&format!("HUMAN/{}.MAD", character.model))?)?;
            let selected = character
                .motions
                .iter()
                .map(|m| m.clip)
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .map(|id| {
                    clips
                        .get(&id)
                        .cloned()
                        .ok_or_else(|| format!("Missing demo motion {id}"))
                })
                .collect::<Result<Vec<_>>>()?;
            let layout = self.asset(&format!("STAGE/{stage}/IE_1"))?;
            let think = layout
                .chunks_exact(136)
                .take(30)
                .find(|row| crate::i16_le(row, 0).ok() == Some(kind))
                .ok_or_else(|| "Missing demo enemy placement".to_owned())
                .and_then(|row| crate::i16_le(row, 2))?;
            out.push(DemoBody {
                character,
                parts,
                clips: Arc::new(selected),
                vram: vram.clone(),
                think,
            });
        }
        Ok(out)
    }
}

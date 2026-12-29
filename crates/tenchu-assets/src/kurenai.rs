//! Japanese Tenchu Kurenai. Only read data from the verified SLPS-25384 image.
use crate::{
    ReadAt, Result,
    darkness::{address, float, read},
    disc::Disc,
    text, u32_le,
};
use sha2::{Digest, Sha256};

pub mod animal;
pub mod audio;
pub mod camera;
pub mod character;
pub mod collision;
mod crawl;
pub mod cutscene;
pub mod effects;
pub mod hud;
pub use crawl::CrawlRegion;
pub mod input;
pub mod items;
pub mod menu;
pub mod messages;
pub mod minimap;
pub mod motion;
pub mod movie;
pub mod patrol;
mod pitfall;
pub mod player;
pub mod save;
pub mod scenery;
pub mod sequence;
pub mod skin;
pub use pitfall::Pitfall;
mod stage;
pub mod stealth;
pub mod streaming;
pub mod tutorial;
pub mod ui;
pub use stage::{BackgroundBlock, GroundBank, Stage, stage_number};

pub const EXECUTABLE: &str = "b9d169af53426566862111b8d73e06c68ff1d310c7320cc4c9a69348490683d4";

pub struct Assets<S> {
    disc: Disc<S>,
    executable: Vec<u8>,
    object_sizes: std::collections::BTreeMap<u32, u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Start {
    pub position: [f32; 3],
    pub yaw: f32,
}

fn vector(data: &[u8], at: usize) -> Result<[f32; 3]> {
    Ok([float(data, at)?, float(data, at + 4)?, float(data, at + 8)?])
}

impl<S: ReadAt> Assets<S> {
    pub fn open(disc: Disc<S>) -> Result<Self> {
        let mut executable = read(&disc, "SLPS_253.84", 8 * 1024 * 1024)?;
        let actual = format!("{:x}", Sha256::digest(&executable));
        if actual != EXECUTABLE {
            return Err(format!(
                "Unsupported SLPS_253.84 ({actual}). Select the original Japanese Tenchu Kurenai disc."
            ));
        }
        // The verified ELF retains its symbol table. Some arrays include
        // scripted spawns beyond the initial count and have no terminator.
        let mut object_sizes = std::collections::BTreeMap::new();
        for symbol in crate::slice(&executable, 0x38a720, 0x28da0)?.chunks_exact(16) {
            let size = u32_le(symbol, 8)?;
            if symbol[12] & 15 == 1 && size != 0 {
                object_sizes.insert(u32_le(symbol, 4)?, size);
            }
        }
        // Keep the mapped segment only. The zero-filled tail includes
        // STG01DlCHECK_TBL and peers, whose file offsets would land in .strtab.
        executable.truncate(0x80 + 0x364200);
        executable.resize(0x80 + 0x576f00, 0);
        Ok(Self {
            disc,
            executable,
            object_sizes,
        })
    }

    pub fn disc(&self) -> &Disc<S> {
        &self.disc
    }

    fn table(&self, at: usize, len: usize) -> Result<&[u8]> {
        address(&self.executable, at, len)
    }

    fn object(&self, address: usize, stride: usize) -> Result<std::slice::ChunksExact<'_, u8>> {
        let size = *self
            .object_sizes
            .get(&(address as u32))
            .ok_or_else(|| format!("Missing Kurenai data symbol at {address:#x}"))?
            as usize;
        if !size.is_multiple_of(stride) {
            return Err(format!("Invalid Kurenai array size {size} at {address:#x}"));
        }
        Ok(self.table(address, size)?.chunks_exact(stride))
    }

    fn pointer(&self, at: usize) -> Result<usize> {
        Ok(u32_le(self.table(at, 4)?, 0)? as usize)
    }

    fn path(&self, at: usize) -> Result<String> {
        let path = text(self.table(self.pointer(at)?, 96)?)?;
        Ok(path
            .trim_start_matches('\\')
            .trim_end_matches(";1")
            .replace('\\', "/"))
    }

    pub fn start(&self, episode: u8) -> Result<Start> {
        let index = episode_index(episode)?;
        let data = self.table(0x347190 + index * 16, 16)?;
        Ok(Start {
            position: [float(data, 0)?, float(data, 4)?, float(data, 8)?],
            yaw: float(data, 12)?,
        })
    }
}

pub fn episode_index(episode: u8) -> Result<usize> {
    match episode {
        20 => Ok(18),
        99..=120 => Ok(usize::from(episode - 80)),
        0..=40 => Ok(usize::from(episode)),
        _ => Err(format!("No Kurenai index for episode {episode}")),
    }
}

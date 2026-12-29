//! Japanese Tenchu Kurenai. Only read data from the verified SLPS-25384 image.
use crate::{
    ReadAt, Result,
    darkness::{address, float, read},
    disc::Disc,
    text, u32_le,
};
use sha2::{Digest, Sha256};

pub mod collision;
mod crawl;
pub use crawl::CrawlRegion;
pub mod input;
pub mod items;
pub mod motion;
pub mod player;
pub mod sequence;
mod stage;
pub use stage::{BackgroundBlock, GroundBank, Stage, stage_number};

pub const EXECUTABLE: &str = "b9d169af53426566862111b8d73e06c68ff1d310c7320cc4c9a69348490683d4";

pub struct Assets<S> {
    disc: Disc<S>,
    executable: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub position: [f32; 3],
    pub yaw: f32,
}

impl<S: ReadAt> Assets<S> {
    pub fn open(disc: Disc<S>) -> Result<Self> {
        let executable = read(&disc, "SLPS_253.84", 8 * 1024 * 1024)?;
        let actual = format!("{:x}", Sha256::digest(&executable));
        if actual != EXECUTABLE {
            return Err(format!(
                "Unsupported SLPS_253.84 ({actual}). Select the original Japanese Tenchu Kurenai disc."
            ));
        }
        Ok(Self { disc, executable })
    }

    pub fn disc(&self) -> &Disc<S> {
        &self.disc
    }

    fn table(&self, at: usize, len: usize) -> Result<&[u8]> {
        address(&self.executable, at, len)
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
        let index = match episode {
            20 => 18,
            99..=120 => episode - 80,
            0..=40 => episode,
            _ => return Err(format!("No Kurenai start for episode {episode}")),
        };
        let data = self.table(0x347190 + usize::from(index) * 16, 16)?;
        Ok(Start {
            position: [float(data, 0)?, float(data, 4)?, float(data, 8)?],
            yaw: float(data, 12)?,
        })
    }
}

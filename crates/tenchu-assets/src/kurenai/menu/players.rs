use crate::{
    ReadAt, Result,
    darkness::float,
    kurenai::{
        Assets,
        motion::{Bank, Rig},
    },
    slice, u32_le,
};

pub struct PlayerGraphics {
    pub motions: Bank,
    pub rigs: [Rig; 2],
    pub camera: [Vec<[[f32; 3]; 2]>; 2],
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn player_graphics(&self) -> Result<PlayerGraphics> {
        let entry = self.disc.find("ARC/PLSEL.BIN")?;
        let file = self.disc.file(&entry);
        let motions = Bank::parse(&file.read(0xb6000, 0xa800)?, None)?;
        if motions.clips.len() != 8 {
            return Err("Invalid Kurenai player selector bank".into());
        }
        let rig = |slot| -> Result<Rig> {
            self.rigs(slot)?[0]
                .take()
                .ok_or_else(|| "Missing Kurenai player selector rig".into())
        };
        let camera = |offset| -> Result<Vec<_>> {
            let d = file.read(offset, 0x1000)?;
            let count = u32_le(&d, 0)? as usize;
            if !(1..=128).contains(&count) {
                return Err("Invalid Kurenai player camera".into());
            }
            let eye = slice(&d, u32_le(&d, 4)? as usize, count * 16)?;
            let target = slice(&d, u32_le(&d, 8)? as usize, count * 16)?;
            let vector = |v: &[u8], i| -> Result<_> {
                Ok([float(v, i)?, float(v, i + 4)?, float(v, i + 8)?])
            };
            (0..count)
                .map(|i| Ok([vector(eye, i * 16)?, vector(target, i * 16)?]))
                .collect()
        };
        Ok(PlayerGraphics {
            motions,
            rigs: [rig(0)?, rig(5)?],
            camera: [camera(0xb4000)?, camera(0xb5000)?],
        })
    }
}

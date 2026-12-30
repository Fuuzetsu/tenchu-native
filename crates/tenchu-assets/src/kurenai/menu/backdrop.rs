use super::{Art, Assets, Hero, ReadAt, Result, Screen};
use crate::kurenai::{
    motion::{Bank, Clip, Rig},
    player::costume_archive,
    scenery::{Batch, Light, Strip},
    skin::{Geometry, Skin},
};
use std::sync::Arc;

/// Draw in file submission order. Batch texture indices address Art::pages.
pub struct Backdrop {
    pub follow_eye: bool,
    pub strips: Vec<Strip>,
    pub batches: Vec<Batch>,
}

#[derive(Clone, Copy)]
pub struct Illumination {
    pub ambient: [f32; 3],
    pub lights: [Light; 3],
}

fn light(position: [f32; 3], color: [f32; 3], radius: f32) -> Light {
    Light {
        position,
        color,
        radius,
        enabled: true,
        mode: 0,
        flags: 0,
    }
}

pub struct Cast {
    /// Character slot used for part masks. Skin::resource identifies the archive.
    pub slot: u16,
    pub lighting: Illumination,
    pub skin: Arc<Skin>,
    pub clip: Option<Clip>,
}

impl Cast {
    pub fn rig(&self) -> &Rig {
        let Geometry::Character(actor) = &self.skin.geometry else {
            unreachable!()
        };
        &actor.level(0).unwrap().rig
    }
}

impl<S: ReadAt> Assets<S> {
    fn result_lighting(&self, kaiden: bool) -> Result<Illumination> {
        use crate::darkness::float;
        let vec3 = |address| -> Result<_> {
            let bytes = self.table(address, 12)?;
            Ok([float(bytes, 0)?, float(bytes, 4)?, float(bytes, 8)?])
        };
        let first = if kaiden { 0x367170 } else { 0x367220 };
        let source = |id: usize| -> Result<_> {
            let base = first + id * 48;
            Ok(light(
                vec3(base)?,
                vec3(base + 16)?,
                float(self.table(base + 32, 4)?, 0)?,
            ))
        };
        // The result screens keep the skin initializer's light IDs [0,0,1].
        let left = source(0)?;
        Ok(Illumination {
            lights: [left, left, if kaiden { left } else { source(1)? }],
            ambient: vec3(if kaiden { 0x3671a0 } else { 0x3672b0 })?,
        })
    }

    fn cast(
        &self,
        slot: u16,
        costume: u8,
        clip: Option<Clip>,
        lighting: Illumination,
    ) -> Result<Cast> {
        let skin = self
            .skin(costume_archive(slot, costume))?
            .ok_or("Missing Kurenai menu model")?;
        if !matches!(&skin.geometry,Geometry::Character(actor) if actor.level(0).is_some()) {
            return Err("Invalid Kurenai menu character".into());
        }
        Ok(Cast {
            slot,
            skin: Arc::new(skin),
            clip,
            lighting,
        })
    }

    pub(super) fn menu_models(&self, art: &mut Art, costumes: [u8; 2]) -> Result<()> {
        let mut pixels = 0;
        let mut backgrounds = |file: &dyn ReadAt, rows: [(u64, usize, bool); 2]| -> Result<()> {
            for (offset, size, follow_eye) in rows {
                let bytes = file.read(offset, size)?;
                let mut strips = Vec::new();
                let (batches, _) =
                    Batch::read_model(&bytes, &mut art.pages, &mut pixels, &mut strips)?;
                art.backdrops.push(Backdrop {
                    follow_eye,
                    strips,
                    batches,
                });
            }
            Ok(())
        };
        match art.screen {
            Screen::Players => {
                let entry = self.disc.find("ARC/PLSEL.BIN")?;
                let file = self.disc.file(&entry);
                backgrounds(&file, [(0x70800, 0x43800, true), (0x21000, 0x4f800, false)])?;
                let lighting = Illumination {
                    ambient: [0.2; 3],
                    lights: [
                        light([1., -74.15, -43.55], [1.5; 3], 40.),
                        light([-41., 1.2, -40.], [0.7; 3], 90.),
                        light([41., 1.2, -40.], [0.5; 3], 90.),
                    ],
                };
                art.cast.push(self.cast(0, costumes[0], None, lighting)?);
                art.cast.push(self.cast(5, costumes[1], None, lighting)?);
            }
            Screen::Results {
                hero,
                rank: 0,
                costume,
            } => {
                let entry = self.disc.find("ARC/RESULTS.BIN")?;
                let file = self.disc.file(&entry);
                backgrounds(&file, [(0x12f000, 0x12000, false), (0, 0x12f000, false)])?;
                let mut bank = Bank::parse(&file.read(0x141000, 0x7000)?, None)?;
                if bank.clips.len() != 3 {
                    return Err("Invalid Kurenai Monzen motion count".into());
                }
                let second = bank.clips.pop().unwrap();
                let first = bank.clips.swap_remove(usize::from(hero == Hero::Rin));
                let lighting = self.result_lighting(false)?;
                art.cast
                    .push(self.cast(5 * hero as u16, costume, Some(first), lighting)?);
                art.cast.push(self.cast(50, 0, Some(second), lighting)?);
            }
            Screen::Results {
                hero,
                rank: 4,
                costume,
            } => {
                // The game keeps scene 2 (the ordinary hero motion bank)
                // resident through these results even on a costume change.
                let slot = 5 * hero as u16;
                let id = if hero == Hero::Ayame { 45 } else { 15 };
                let mut bank = self
                    .motions(slot)?
                    .ok_or("Missing Kurenai Kaiden motions")?;
                if bank.clip(id).is_none() {
                    return Err("Invalid Kurenai Kaiden motion".into());
                }
                let clip = bank.clips.swap_remove(usize::from(id - 2));
                art.cast
                    .push(self.cast(slot, costume, Some(clip), self.result_lighting(true)?)?);
            }
            _ => (),
        }
        Ok(())
    }
}

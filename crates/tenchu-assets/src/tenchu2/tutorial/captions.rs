use super::super::{Edition, volume::Volume};
use crate::{ReadAt, Result, disc::Disc, frontend::Image, slice};

pub struct Captions {
    pub edition: Edition,
    pub images: [Image; 3],
    rows: Vec<[u8; 3]>,
    main_rows: usize,
    row_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caption {
    pub sheet: usize,
    pub top: usize,
    pub height: usize,
    pub pivot: usize,
}

impl Captions {
    pub fn load(disc: &Disc<impl ReadAt>) -> Result<Self> {
        let volume = Volume::open(disc)?;
        let module = volume.game_module()?;
        let (offset, main_rows, hero_rows, row_height) = match volume.edition {
            Edition::Japan => (0x8758, 18, 7, 13),
            Edition::Europe => (0x818c, 23, 9, 10),
        };
        let image =
            |name| super::super::texture::image(&volume.read(r"o:\cdimage\game\image", name)?);
        let images = [
            image("tuto1.tim")?,
            image("tuto2r.tim")?,
            image("tuto2a.tim")?,
        ];
        if images.iter().enumerate().any(|(i, image)| {
            image.size != [256, if i == 0 { main_rows } else { hero_rows } * row_height]
        }) {
            return Err("Invalid Tenchu 2 training caption sheets".into());
        }
        let rows: Vec<_> = slice(&module, offset, 27 * 16)?
            .chunks_exact(16)
            .map(|row| [row[8], row[9], row[10]])
            .collect();
        if rows.iter().any(|&[image, lines, _]| {
            let image = usize::from(image);
            image % main_rows + usize::from(lines)
                > if image < main_rows {
                    main_rows
                } else {
                    hero_rows
                }
        }) {
            return Err("Invalid Tenchu 2 training caption region".into());
        }
        Ok(Self {
            edition: volume.edition,
            images,
            rows,
            main_rows,
            row_height,
        })
    }

    // Spoken identity is the JP lesson cue; European audio aliases are independent.
    pub fn caption(&self, cue: u16, hero: usize) -> Option<Caption> {
        let &[image, lines, _] = self.rows.iter().find(|row| u16::from(row[2]) + 7 == cue)?;
        (lines != 0).then(|| Caption {
            sheet: if usize::from(image) < self.main_rows {
                0
            } else {
                1 + usize::from(hero != 0)
            },
            top: usize::from(image) % self.main_rows * self.row_height,
            height: usize::from(lines) * self.row_height,
            pivot: self.row_height / 2,
        })
    }
}

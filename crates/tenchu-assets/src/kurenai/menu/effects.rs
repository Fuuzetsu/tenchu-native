//! Particle presets and lens elements used by the rotating character
//! selector, option pages and Monzen ranking ceremony.
use super::{Art, Assets, ReadAt, Result, Screen, float, i16_le, u32_le};

#[derive(Debug)]
pub struct Flare {
    pub radius: f32,
    pub color: [u8; 4],
    pub distance: f32,
    pub uv: [f32; 4],
    pub subtract: bool,
    pub scale: f32,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn menu_effects(&self, art: &mut Art) -> Result<()> {
        let (slots, lens): (&[usize], _) = match art.screen {
            Screen::Options => (&[273], None),
            Screen::Players => (&[61, 220, 221, 222, 223], Some(1)),
            Screen::Results { rank: 0, .. } => (&[62, 118, 214], Some(0)),
            _ => return Ok(()),
        };
        art.effects = self.effects()?;
        for &slot in slots {
            let recipe = &art.effects[slot];
            if !(1..=16).contains(&recipe.count)
                || art
                    .mapping
                    .get(usize::from(recipe.environment))
                    .is_none_or(Option::is_none)
            {
                return Err("Invalid Kurenai menu effect".into());
            }
        }
        let Some(kind) = lens else { return Ok(()) };
        let definition = 0x353d00 + kind * 8;
        let count = u32_le(self.table(definition, 8)?, 4)? as usize;
        if count != [13, 3][kind] || art.mapping[4].is_none() {
            return Err("Invalid Kurenai lens flare".into());
        }
        let scale = float(self.table(0x3dd518, 8)?, kind * 4)?;
        let elements = self.table(self.pointer(definition)?, count * 20)?;
        for row in elements.chunks_exact(20) {
            let texture = usize::from(row[12]);
            if texture >= 4 {
                return Err("Invalid Kurenai lens texture".into());
            }
            let uv = self.table(0x353d10 + texture * 8, 8)?;
            let coord = |i| -> Result<f32> { Ok(f32::from(i16_le(uv, i)?) / 16.) };
            art.flares.push(Flare {
                radius: u32_le(row, 0)? as i32 as f32,
                color: row[4..8].try_into().unwrap(),
                distance: float(row, 8)?,
                uv: [coord(0)?, coord(2)?, coord(4)?, coord(6)?],
                subtract: row[13] == 1,
                scale,
            });
        }
        Ok(())
    }
}

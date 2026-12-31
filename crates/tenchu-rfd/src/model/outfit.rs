//! Each player can wear another disc mesh. The gameplay model continues
//! to drive joints, collisions, animation events, equipment and cloth RNG.
use super::*;
use crate::{Game, graphics::Graphics, random::Random};
use tenchu_assets::{ReadAt, darkness::characters};
pub(crate) mod imported;
pub(crate) mod playstation;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Outfit {
    pub(super) weapon: usize,
    name: String,
    pending: Option<Vec<u8>>,
    buffer: u32,
    rng: u32,
}

impl<S: ReadAt> Game<S> {
    pub fn player_weapon(&self, player: usize) -> usize {
        self.host
            .outfits
            .get(player)
            .map_or(0, |outfit| outfit.weapon)
    }
    /// Applies to both hands. Attack traces keep their authored dimensions.
    pub fn set_player_weapon(&mut self, player: usize, choice: usize) -> Result<()> {
        if choice >= characters::WEAPON_CHOICES {
            return Err("Invalid RFD weapon model".into());
        }
        let outfit = self
            .host
            .outfits
            .get_mut(player)
            .ok_or("Invalid RFD player")?;
        outfit.weapon = choice;
        Ok(())
    }

    pub fn body_names(&self) -> Result<Vec<String>> {
        characters::bodies(self.host.files.disc())
    }
    pub fn player_body(&self, player: usize) -> Option<&str> {
        self.host
            .outfits
            .get(player)
            .map(|o| o.name.as_str())
            .filter(|id| !id.is_empty())
    }
    /// Empty selects the mission's normal body, including disguises.
    pub fn set_player_body(&mut self, player: usize, id: &str) -> Result<()> {
        let outfit = self
            .host
            .outfits
            .get_mut(player)
            .ok_or("Invalid RFD player")?;
        if outfit.name != id {
            let data = if id.is_empty() {
                Vec::new()
            } else {
                characters::body(self.host.files.disc(), id)?
            };
            outfit.pending = Some(data);
            outfit.name = id.to_owned();
        }
        Ok(())
    }
}

impl Outfit {
    /// Use a separate pool in the graphics heap. No character slots, cache
    /// entries, mission files or asynchronous loader phases are borrowed.
    pub(crate) fn prepare(&mut self, ram: &mut Memory<'_>, graphics: &mut Graphics) -> Result<()> {
        let Some(data) = self.pending.take() else {
            return Ok(());
        };
        if self.buffer != 0 {
            pool::release_buffers(ram, graphics, self.buffer + 24)?;
            graphics.release(ram, self.buffer)?;
            self.buffer = 0;
        }
        if data.is_empty() {
            return Ok(());
        }
        self.buffer = graphics.buffer(ram, pool::PROPS)?;
        let model = self.buffer + 24;
        ram.fill(model, pool::PROPS as usize, |d| {
            d.fill(0);
            Ok(())
        })?;
        cache::setup(ram, model, 0)?;
        if self.name == characters::BLUE_JONIN {
            // Match slot 39's texture folder before resolving material names.
            ram.write(model + 0x319, b"tex2\0")?;
            ram.write(model + 0x329, &[2])?;
        }
        let size = u32::try_from(data.len()).map_err(|_| "Oversized RFD outfit")?;
        let file = graphics.buffer(ram, size)?;
        ram.write(file + 24, &data)?;
        let mut rig = Rig::default();
        let mut loader = mesh::Loader::default();
        while loader.step(ram, graphics, &mut rig, [model, file + 24, size, model])? == 0 {}
        graphics.release(ram, file)?;
        self.rng = 1;
        Ok(())
    }

    pub(in crate::model) fn wear(
        &mut self,
        ram: &mut Memory<'_>,
        source: u32,
        scratch: u32,
        wind: Vec3,
        paused: bool,
    ) -> Result<u32> {
        let model = self.buffer + 24;
        if self.buffer == 0 || !motion::dress(ram, source, model)? {
            return Ok(source);
        }
        // World transform, depth, visibility, lighting and floor.
        for (at, len) in [
            (16, 68),
            (0x59, 8),
            (0x64, 1),
            (0x68, 1),
            (0x84, 4),
            (0x90, 4),
            (0x18b0, 12),
        ] {
            let bytes = ram.bytes(source + at, len)?.into_owned();
            ram.write(model + at, &bytes)?;
        }
        let mut rng = Random(self.rng);
        cloth::character_wind(ram, &mut rng, model, scratch, wind, paused)?;
        self.rng = rng.0;
        Ok(model)
    }

    pub(in crate::model) fn active(&self) -> bool {
        self.buffer != 0
    }
}

//! Mid-mission state, kept separate from the player's profile and editor files.
//! Host media decoders and connected discs are never part of a checkpoint.
use crate::{
    Assets, Game, Language, Saves, data, display::Display, sound::Mixer, vector::EffectRng,
};
use glam::{Mat4, Vec4};
use tenchu_assets::Result;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Checkpoint {
    language: Language,
    map_sphere: Vec4,
    transform: Mat4,
    bounds: Mat4,
    particles: EffectRng,
    rng: u64,
    display: Display,
    music: Option<String>,
    volume: u8,
    looping: bool,
    mixer: Mixer,
    memory: Vec<u8>,
}

impl Game {
    pub fn player_character(&self) -> Option<u8> {
        let id = self.getPlayerCharacter(0);
        (self.playing() && (0..33).contains(&id)).then_some(id as u8)
    }

    pub fn checkpoint(&self) -> Result<Checkpoint> {
        let mut state = self.header()?;
        state.memory = self.mission_memory().to_vec();
        Ok(state)
    }

    /// The page recorder compares slices before copying. Assets and empty
    /// regions usually remain shared throughout a mission.
    pub fn mission_memory(&self) -> std::cell::Ref<'_, [u8]> {
        std::cell::Ref::map(self.memory.borrow(), |mem| {
            &mem[..crate::wardrobe::FIRST as usize]
        })
    }

    pub fn header(&self) -> Result<Checkpoint> {
        if !self.playing()
            || self.u32(data::missionRules) & 4 != 0
            || self.dialog.get().is_some()
            || self.movie.get().is_some()
        {
            return Err("Save a state during a solo mission.".into());
        }
        Ok(Checkpoint {
            language: self.language,
            map_sphere: self.map_sphere.get(),
            transform: self.transform.get(),
            bounds: self.bounds.get(),
            particles: self.particles.get(),
            rng: self.rng.get(),
            display: self.display.clone(),
            music: self.music(),
            volume: self.volume.get(),
            looping: self.looping.get(),
            mixer: self.mixer.borrow().clone(),
            memory: Vec::new(),
        })
    }

    pub fn restore(assets: Assets, state: Checkpoint, saves: Saves) -> Result<Self> {
        if state.memory.len() != crate::wardrobe::FIRST as usize {
            return Err("Invalid Taizen mission state size".into());
        }
        let mut game = Self::new(assets, state.language)?;
        game.load_saves(saves)?;
        game.restore_frame(state)?;
        Ok(game)
    }

    pub fn restore_frame(&mut self, mut state: Checkpoint) -> Result<()> {
        if state.language != self.language || state.memory.len() != crate::wardrobe::FIRST as usize
        {
            return Err("Wrong language or size for Taizen frame".into());
        }
        let game = self;
        state
            .memory
            .extend_from_slice(&game.memory.get_mut()[crate::wardrobe::FIRST as usize..]);
        std::mem::swap(game.memory.get_mut(), &mut state.memory);
        if !game.playing() || game.u32(data::missionRules) & 4 != 0 {
            std::mem::swap(game.memory.get_mut(), &mut state.memory);
            return Err("Expected a solo Taizen mission".into());
        }
        game.dialog.set(None);
        game.movie.set(None);
        game.map_sphere.set(state.map_sphere);
        game.transform.set(state.transform);
        game.bounds.set(state.bounds);
        game.particles.set(state.particles);
        game.rng.set(state.rng);
        game.display = state.display;
        game.music.replace(state.music);
        game.volume.set(state.volume);
        game.looping.set(state.looping);
        game.mixer.replace(state.mixer);
        Ok(())
    }
}

impl Checkpoint {
    pub fn language(&self) -> Language {
        self.language
    }
    pub fn load_pages(&mut self, pages: impl Iterator<Item = impl AsRef<[u8]>>) -> Result<()> {
        let size = crate::wardrobe::FIRST as usize;
        self.memory.clear();
        self.memory.reserve(size);
        for page in pages {
            if page.as_ref().len() > size - self.memory.len() {
                return Err("Oversized PSP snapshot".into());
            }
            self.memory.extend_from_slice(page.as_ref());
        }
        if self.memory.len() != size {
            return Err("Incomplete PSP snapshot".into());
        }
        Ok(())
    }
}

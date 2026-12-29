use super::{
    Assets, Audio, ReadAt, Result,
    ambient::Ambient,
    effects::Effects,
    spatial::Spatial,
    stream::{Controller, Cursor},
};
use tenchu_assets::checkpoint::Capture;

/// A voice records its original bank and sample number, and a music stream
/// records source offsets for every live block. No PCM is stored here.
#[derive(serde::Deserialize)]
pub struct AudioSnapshot {
    effects: Effects,
    ambient: Ambient,
    spatial: Spatial,
    scene_voices: u32,
    music: Controller,
    cursor: Option<Cursor>,
    effects_max: u16,
    music_max: u16,
    paused: bool,
    pending_cue: Option<u16>,
    surround: bool,
}

impl Audio {
    pub fn capture(&self, out: &mut impl Capture<Error = String>) -> Result<()> {
        out.value(&self.effects)?;
        out.value(&self.ambient)?;
        out.value(&self.spatial)?;
        out.value(&self.scene_voices)?;
        out.value(&self.music)?;
        out.value(&self.music.cursor())?;
        out.value(&self.effects_max)?;
        out.value(&self.music_max)?;
        out.value(&self.paused)?;
        out.value(&self.pending_cue)?;
        out.value(&self.surround)
    }

    pub fn restore(
        &mut self,
        assets: &Assets<impl ReadAt>,
        mut state: AudioSnapshot,
    ) -> Result<()> {
        state.spatial.validate()?;
        state.ambient.reload(assets, &self.ambient)?;
        state.effects.reload(assets, &self.effects)?;
        state.music.reload(assets, state.cursor, &mut self.music)?;
        state.music.custom = std::mem::take(&mut self.music.custom);
        state.music.fallback = self.music.fallback.take();
        state.music.episode = self.music.episode;
        state.effects.reuse(&mut self.effects);
        state.ambient.reuse(&mut self.ambient);
        *self = Self {
            effects: state.effects,
            ambient: state.ambient,
            spatial: state.spatial,
            scene_voices: state.scene_voices,
            music: state.music,
            effects_max: state.effects_max,
            music_max: state.music_max,
            paused: state.paused,
            pending_cue: state.pending_cue,
            surround: state.surround,
        };
        self.refresh_library();
        Ok(())
    }
}

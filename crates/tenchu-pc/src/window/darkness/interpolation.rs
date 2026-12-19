//! Display interpolation uses the final two logic ticks, including when
//! several steps ran before the window could acquire its next surface.
use super::{Game, Settings};
use crate::visuals::interpolation::blend_affine;
use tenchu_rfd::gpu::{DisplayPose, Poses};

#[derive(Default)]
pub(super) struct History {
    tick: Option<(i32, u32)>,
    previous: Option<Poses>,
    current: Poses,
    pub alpha: f32,
}

impl History {
    pub(super) fn advance(&mut self, game: &Game, settings: &Settings) {
        let state = game.state();
        if !settings.graphics.interpolation
            || settings.retro
            || !state.playing()
            || state.mission_flags & 1 != 0
        {
            if self.tick.is_some() {
                *self = Self::default();
            }
            return;
        }
        let key = (state.stage, state.unpaused);
        if self.tick == Some(key) {
            return;
        }
        let previous = std::mem::replace(&mut self.current, Poses::capture(game));
        self.previous = (self.tick == Some((key.0, key.1.wrapping_sub(1)))).then_some(previous);
        self.tick = Some(key);
    }

    pub(super) fn sample(&self, game: &Game, settings: &Settings) -> Option<DisplayPose> {
        if !settings.graphics.interpolation
            || settings.retro
            || !(0.0..1.0).contains(&self.alpha)
            || self.tick != Some((game.state().stage, game.state().unpaused))
        {
            return None;
        }
        Some(
            self.current
                .sample(self.previous.as_ref()?, self.alpha, blend_affine),
        )
    }
}

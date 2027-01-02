use super::{Named, Settings, Visual};
use crate::settings::runtime::Runtime;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeMap};

/// Only opted-in games have entries. The top-level graphics stay available to
/// the launcher and to older clients as the shared settings.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profiles {
    games: BTreeMap<Runtime, Named>,
    #[serde(skip)]
    shared: Option<Box<(Runtime, Named)>>,
}

impl Profiles {
    pub fn empty(&self) -> bool {
        self.games.is_empty() && self.shared.is_none()
    }

    pub fn separate(&self, game: Runtime) -> bool {
        self.shared.as_ref().is_some_and(|s| s.0 == game)
    }
}

impl Settings {
    pub(super) fn snapshot(&self) -> Named {
        Named {
            name: self.visual_preset.clone(),
            visual: Visual::capture(self),
        }
    }

    fn restore_graphics(&mut self, snapshot: Named) {
        self.visual_preset = snapshot.name;
        self.graphics = snapshot.visual.graphics;
        self.sharp_text = snapshot.visual.sharp_text;
    }

    fn leave_graphics(&mut self) {
        if let Some(saved) = self.graphics_profiles.shared.take() {
            let (game, shared) = *saved;
            self.graphics_profiles.games.insert(game, self.snapshot());
            self.restore_graphics(shared);
        }
    }

    pub(crate) fn enter_graphics(&mut self, game: Runtime) {
        self.leave_graphics();
        if let Some(own) = self.graphics_profiles.games.remove(&game) {
            self.graphics_profiles.shared = Some(Box::new((game, self.snapshot())));
            self.restore_graphics(own);
            self.graphics.validate();
        }
    }

    pub(super) fn toggle_graphics(&mut self, game: Runtime) {
        if self.graphics_profiles.separate(game) {
            self.leave_graphics();
            self.graphics_profiles.games.remove(&game);
        } else {
            self.leave_graphics();
            self.graphics_profiles.shared = Some(Box::new((game, self.snapshot())));
        }
    }

    pub(crate) fn for_storage(&self) -> Cow<'_, Self> {
        if self.graphics_profiles.shared.is_none() {
            return Cow::Borrowed(self);
        }
        let mut saved = self.clone();
        saved.leave_graphics();
        Cow::Owned(saved)
    }

    pub(crate) fn reset_current(&self) -> Self {
        Self {
            graphics_profiles: self.graphics_profiles.clone(),
            ..Self::default()
        }
    }
}

mod catalog;
mod editor;
use super::Settings;
pub(crate) use editor::Editor;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub base: String,
    pub moves: BTreeMap<i16, String>,
}

impl Settings {
    pub(crate) fn preset(&self, id: &str) -> Option<&Preset> {
        self.mixed_styles.iter().find(|p| p.id == id)
    }

    pub fn moveset_id(&self) -> Option<&str> {
        let id = self.style_id()?;
        Some(self.preset(id).map_or(id, |p| p.base.as_str()))
    }

    pub(crate) fn move_overrides(&self) -> &BTreeMap<i16, String> {
        static EMPTY: BTreeMap<i16, String> = BTreeMap::new();
        self.style_id()
            .and_then(|id| self.preset(id))
            .map_or(&EMPTY, |p| &p.moves)
    }

    pub(crate) fn selected_moves(&self) -> std::borrow::Cow<'_, BTreeMap<i16, String>> {
        use tenchu_core::ids::{MOT_STATE_DRAW, MOT_STATE_SHEATHE};
        if self.model_transitions
            && !self.model_moveset
            && !self.player_model.is_empty()
            && !self.player_model.starts_with("pack:")
        {
            return std::borrow::Cow::Owned(
                [MOT_STATE_DRAW, MOT_STATE_SHEATHE]
                    .into_iter()
                    .map(|action| (action, self.player_model.clone()))
                    .collect(),
            );
        }
        std::borrow::Cow::Borrowed(self.move_overrides())
    }

    pub(crate) fn save_style(&mut self, mut style: Preset) {
        style.name = style.name.trim().to_owned();
        if style.name.is_empty()
            || style.base.is_empty()
            || self
                .mixed_styles
                .iter()
                .any(|p| p.id != style.id && p.name.to_lowercase() == style.name.to_lowercase())
        {
            return;
        }
        if let Some(old) = self.mixed_styles.iter_mut().find(|p| p.id == style.id) {
            self.moveset_model.clone_from(&style.id);
            *old = style;
        } else {
            style.id = (1..)
                .map(|n| format!("mix:{n}"))
                .find(|id| self.preset(id).is_none())
                .unwrap();
            self.moveset_model.clone_from(&style.id);
            self.mixed_styles.push(style);
        }
        self.model_moveset = true;
    }

    pub(super) fn delete_style(&mut self, id: &str) {
        if self.preset(id).is_none() {
            return;
        }
        self.mixed_styles.retain(|p| p.id != id);
        for slot in &mut self.combat_styles {
            if slot.as_deref() == Some(id) {
                *slot = None;
            }
        }
        if self.moveset_model == id {
            self.model_moveset = false;
            self.moveset_model.clear();
        }
    }

    pub(crate) fn include_mixes(&self, models: &mut Vec<(String, String)>) {
        models.retain(|(id, _)| !id.starts_with("mix:"));
        let index = usize::from(models.first().is_some_and(|(id, _)| id.is_empty()));
        models.splice(
            index..index,
            self.mixed_styles
                .iter()
                .map(|p| (p.id.clone(), format!("Mix · {}", p.name))),
        );
    }
}

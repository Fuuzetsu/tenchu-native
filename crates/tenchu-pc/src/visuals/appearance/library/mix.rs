use super::{Body, Library};
use std::collections::BTreeMap;
use tenchu_assets::weapon::kind;
use tenchu_core::game::moveset::{Mix, Move, T2_ACTIONS, placeholder_idle, stance_yaw};

impl Library {
    // Both the picker and the two hosts resolve through this filter. A
    // registration with no track or attack data is not a usable replacement.
    pub(crate) fn pick_move<'a>(&self, body: &'a Body, action: i16) -> Option<Move<'a>> {
        let &(_, native) = T2_ACTIONS.iter().find(|&&(id, _)| id == action)?;
        let character = body.moveset_character()?;
        if placeholder_idle(character.kind, action) {
            return None;
        }
        let id = character.motions.iter().find(|m| m.action == action)?.clip;
        let imported = body.imported_moveset.as_deref();
        let clips = imported.map_or(body.clips.as_slice(), |m| m.clips.as_slice());
        let clip = clips.iter().find(|c| c.id == id)?;
        if matches!(native, 0x700 | 0x701) && (clip.duration <= 0 || clip.bones.is_empty()) {
            return None;
        }
        let weapon = character.weapon;
        let hitboxes = self
            .melee_hitboxes
            .get(&weapon)
            .copied()
            .unwrap_or_default();
        if (0x900..0x916).contains(&native) && native != 0x912 {
            if let Some(source) = imported {
                if !source.attacks.iter().any(|(attack, meta)| {
                    attack.clip == id
                        && attack.start > 0
                        && meta.contacts.iter().any(Option::is_some)
                }) {
                    return None;
                }
            } else if !self.melee_clips.contains_key(&id)
                || hitboxes.iter().all(Option::is_none)
                || matches!(
                    weapon,
                    kind::YUMI | kind::TEPPO | kind::GUN | kind::KATAYUMI | kind::SEVEN
                )
                || matches!(id, 0xaa | 0xab | 0xac | 0x1a4 | 0xf5 | 0xe9)
            {
                return None;
            }
        }
        Some(Move {
            clip,
            imported,
            weapon,
            hitboxes,
            stance_yaw: stance_yaw(character, clips),
        })
    }

    pub(crate) fn resolve_mix(&self, choices: &BTreeMap<i16, String>) -> Mix<'_> {
        choices
            .iter()
            .filter_map(|(&action, id)| {
                let body = self.style(id)?;
                Some((action, self.pick_move(body, action)?))
            })
            .collect()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

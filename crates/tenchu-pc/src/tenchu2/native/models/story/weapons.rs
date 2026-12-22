use super::{Attachment, Override, Resources};
use crate::tenchu2::native::story::Story;
use std::collections::{BTreeMap, BTreeSet};
use tenchu_assets::{Result, tenchu2::BONES, weapon::Equipment};
use tenchu_core::math::{Matrix, Position};

pub(super) fn visible(gear: &Equipment, drawn: bool) -> Vec<Attachment> {
    let mut slots = [0, 1, 2, 3, 4];
    if drawn {
        gear.draw.swap(&mut slots);
    }
    gear.attachments
        .iter()
        .filter(|a| [slots[0], slots[1], slots[4]].contains(&a.slot))
        .map(|a| Attachment {
            bone: BONES[a.part],
            position: a.position,
            model: a.model.clone(),
        })
        .collect()
}

// A few scripts animate the weapon as an actor. The same model can also be a
// loose prop, so its name alone doesn't establish that the hero is wearing it.
struct Track {
    slot: usize,
    bones: &'static [usize],
    kind: Kind,
}

#[derive(PartialEq, Eq)]
enum Kind {
    Blade,
    Grip,
    Sheath,
}

fn tracks(resources: &Resources, hero: usize) -> impl Iterator<Item = Track> + '_ {
    resources
        .script
        .actors
        .iter()
        .enumerate()
        .filter_map(move |(slot, track)| {
            if !(106..=231).contains(&track.model) {
                return None;
            }
            let name = resources.models.get(&track.model)?.name.as_str();
            let (bones, kind): (&[usize], _) = match (hero, name) {
                (0, "nina") | (2, "izaa" | "izaf_2") => (&[5], Kind::Blade),
                (1, "ayaa" | "ayaa2") => (&[5, 11], Kind::Blade),
                (0, "ninb") => (&[1], Kind::Grip),
                (0, "ninc") => (&[1], Kind::Sheath),
                (1, "ayab") | (2, "izab") => (&[0, 1], Kind::Grip),
                (1, "ayac") | (2, "izac") => (&[0, 1], Kind::Sheath),
                _ => return None,
            };
            if kind == Kind::Blade && track.duration <= 1 {
                return None;
            }
            Some(Track { slot, bones, kind })
        })
}

// Store one complete drawn set under the first blade track. Both hands share
// this set even when the selected weapon and the original have different counts.
pub(super) fn blade_slot(resources: &Resources, hero: usize) -> Option<usize> {
    tracks(resources, hero)
        .find(|track| track.kind == Kind::Blade)
        .map(|track| track.slot)
}

#[derive(Default)]
pub(in crate::tenchu2::native) struct WeaponFrame {
    pub hidden: BTreeSet<usize>,
    pub equipment: BTreeMap<usize, usize>,
}

impl Override {
    pub(super) fn valid_equipment(&self, resources: &Resources) -> bool {
        if self.equipment.is_empty() {
            return true;
        }
        let blade = blade_slot(resources, self.hero);
        let mut has_owner = false;
        for &slot in self.equipment.keys() {
            if Some(slot) == blade {
                continue;
            }
            has_owner = true;
            let Some(actor) = resources
                .script
                .actors
                .get(slot)
                .and_then(|track| resources.models.get(&track.model))
            else {
                return false;
            };
            if tenchu_assets::tenchu2::characters::hero(&actor.name) != Some(self.hero)
                || actor.parts.len() < BONES.len()
            {
                return false;
            }
        }
        has_owner
            && self
                .equipment
                .values()
                .flatten()
                .all(|part| part.bone < BONES.len() && part.model.vram.words.len() == 1024 * 512)
    }

    pub(in crate::tenchu2::native) fn weapon_frame(&self, story: &Story) -> Result<WeaponFrame> {
        let mut frame = WeaponFrame::default();
        if self.equipment.is_empty() {
            return Ok(frame);
        }
        let blade = blade_slot(&story.resources, self.hero);
        let mut tracks = tracks(&story.resources, self.hero).collect::<Vec<_>>();
        // Match against the source skeleton before interpolation or a body swap.
        let mut owners = Vec::new();
        for &slot in self.equipment.keys() {
            if Some(slot) == blade {
                continue;
            }
            frame.equipment.insert(slot, slot);
            if !tracks.is_empty()
                && let Some(pose) = story.matrices(slot)?
            {
                owners.push((slot, pose));
            }
        }
        // A hilt still on the belt rules out a blade passing nearby. Once
        // drawn, PAL sword swings can lag the hand by almost a full arm.
        tracks.sort_by_key(|track| track.kind == Kind::Blade);
        let mut stowed = BTreeSet::new();
        for track in tracks {
            let root = story.state.actors[track.slot].position;
            let Some((distance, owner)) = owners
                .iter()
                .filter_map(|(slot, pose)| Some((track.distance_squared(root, pose)?, *slot)))
                .min()
            else {
                continue;
            };
            if track.kind == Kind::Blade {
                let Some(slot) = blade.filter(|slot| self.equipment.contains_key(slot)) else {
                    continue;
                };
                let reach = if stowed.contains(&owner) { 256 } else { 800 };
                if distance > reach * reach {
                    continue;
                }
                frame.equipment.insert(owner, slot);
            } else if distance > 512 * 512 {
                continue;
            } else if track.kind == Kind::Grip {
                stowed.insert(owner);
            }
            frame.hidden.insert(track.slot);
        }
        Ok(frame)
    }
}

impl Track {
    fn distance_squared(&self, root: Position, pose: &[Matrix]) -> Option<u64> {
        self.bones
            .iter()
            .filter_map(|&bone| pose.get(bone))
            .map(|joint| {
                joint
                    .translation
                    .wrapping_sub(root)
                    .into_iter()
                    .map(|n| u64::from(n.unsigned_abs()).pow(2))
                    .sum()
            })
            .min()
    }
}

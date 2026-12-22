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
    Released,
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
                // The _2 actors also appear already at rest. Ayame picks up
                // Tatsumaru's thrown sword as izaE in the following shot.
                (0, "nina_2") | (1, "ayaa_2") | (2, "izaa_2" | "izae") => (&[], Kind::Released),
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

// Keep the original key for saved scenes with a held blade. Scenes that
// start after the throw need the drawn set too.
pub(super) fn blade_slot(resources: &Resources, hero: usize) -> Option<usize> {
    tracks(resources, hero)
        .filter(|track| matches!(track.kind, Kind::Blade | Kind::Released))
        .min_by_key(|track| track.kind == Kind::Released)
        .map(|track| track.slot)
}

#[derive(Default)]
pub(in crate::tenchu2::native) struct WeaponFrame {
    pub hidden: BTreeSet<usize>,
    pub equipment: BTreeMap<usize, usize>,
    pub released: BTreeMap<usize, (usize, usize)>,
    disarmed: BTreeSet<usize>,
}

fn hand(bone: usize) -> bool {
    matches!(bone, 5 | 11)
}

impl WeaponFrame {
    pub fn wears(&self, slot: usize, bone: usize) -> bool {
        !hand(bone) || !self.disarmed.contains(&slot)
    }

    fn release(&mut self, slot: usize, set: usize, parts: &[Attachment], index: usize) {
        if let Some((part, _)) = parts
            .iter()
            .enumerate()
            .filter(|(_, a)| hand(a.bone))
            .nth(index)
        {
            self.released.insert(slot, (set, part));
        } else {
            self.hidden.insert(slot);
        }
    }
}

impl Override {
    pub(in crate::tenchu2::native) fn released_set(&self, resources: &Resources) -> Option<usize> {
        if !self.equipment.is_empty()
            && tracks(resources, self.hero).any(|track| track.kind == Kind::Released)
        {
            blade_slot(resources, self.hero)
        } else {
            None
        }
    }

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
        let thrown = tracks.iter().any(|track| track.kind == Kind::Released);
        let drawn = blade.filter(|slot| self.equipment.contains_key(slot));
        let mut index = 0;
        for track in tracks {
            if track.kind == Kind::Released {
                if let Some(set) = drawn {
                    frame.release(track.slot, set, &self.equipment[&set], index);
                    // Only Ayame has two separate drops. Consecutive actors
                    // for the same sword must keep the same selected blade.
                    if self.hero == 1 {
                        index += 1;
                    }
                }
                continue;
            }
            let root = story.state.actors[track.slot].position;
            let Some((distance, owner)) = owners
                .iter()
                .filter_map(|(slot, pose)| Some((track.distance_squared(root, pose)?, *slot)))
                .min()
            else {
                continue;
            };
            if track.kind == Kind::Blade {
                let Some(slot) = drawn else {
                    continue;
                };
                let reach = if stowed.contains(&owner) { 256 } else { 800 };
                if distance > reach * reach {
                    // Tatsumaru's blade leaves his hand before the script
                    // switches to the dedicated flying model.
                    if thrown && !stowed.contains(&owner) {
                        frame.release(track.slot, slot, &self.equipment[&slot], 0);
                    }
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
        if thrown && let Some(set) = drawn {
            for (&owner, key) in &mut frame.equipment {
                // A sheath alone stays empty after the throw. Other copies
                // of the hero may still have a fixed blade or hilt.
                if *key == owner
                    && !stowed.contains(&owner)
                    && !story
                        .resources
                        .attachments
                        .iter()
                        .any(|a| a.actor == owner && a.slot != 2)
                {
                    *key = set;
                    frame.disarmed.insert(owner);
                }
            }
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

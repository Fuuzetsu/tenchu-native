//! The PS2 and PSP games share the 27-track skeleton and sequence layout.
//! Clip numbers and equipment IDs remain local to the owning game.
use super::{Assets, Clip, Rig};
use crate::{ReadAt, Result, kurenai::player::Hero};
use std::collections::BTreeMap;

// TgMD lacks the two hip helpers and toe bones of the 31-joint rig.
// Attachment slots 27 and 28 repeat the chest and head.
pub const JOINTS: [usize; 31] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 20, 21, 22, 23, 23,
    20, 24, 25, 26, 26,
];
pub const TO_S4: [u8; 29] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 23, 24, 27, 28,
    29, 10, 11,
];

pub struct Fighter {
    pub rig: Rig,
    pub weapon: u16,
    pub run: f32,
    pub walk: f32,
    pub turn: f32,
    pub clips: BTreeMap<u16, Clip>,
    pub combo: BTreeMap<u16, [i16; 2]>,
}

// Idle, walk, run, reverse, battle stance, basic combo, special strike and crouch.
pub const ACTIONS: [u16; 10] = [0, 1, 3, 4, 14, 84, 85, 86, 92, 106];

impl<S: ReadAt> Assets<S> {
    pub fn fighter(&self, hero: Hero) -> Result<Fighter> {
        let def = self.player(hero)?;
        let rig = self
            .rigs(def.model)?
            .into_iter()
            .flatten()
            .next()
            .ok_or("Missing fighter rig")?;
        let mut banks = BTreeMap::new();
        let mut clips = BTreeMap::new();
        for action in ACTIONS {
            let Ok(entry) = def.motion(i32::from(action), false) else {
                continue;
            };
            if let std::collections::btree_map::Entry::Vacant(slot) = banks.entry(entry.resource) {
                slot.insert(
                    self.motions(entry.resource)?
                        .ok_or("Missing fighter motions")?,
                );
            }
            let clip = banks[&entry.resource]
                .clip(entry.id)
                .ok_or("Missing fighter clip")?;
            clips.insert(action, clip.clone());
        }
        let combo = def
            .combo
            .iter()
            .filter(|s| s.cancel <= s.end)
            .map(|s| (s.id as u16, [s.cancel as i16, s.end as i16]))
            .collect();
        Ok(Fighter {
            rig,
            weapon: def.weapon,
            run: def.run,
            walk: def.walk,
            turn: def.turn,
            clips,
            combo,
        })
    }
}

impl Fighter {
    /// Only use an authored contact when adapting to a melee-only host.
    /// Shou starts with a setup, and Echigoya has a ranged opener.
    pub fn strike(&self) -> Option<u16> {
        [84, 85, 92]
            .into_iter()
            .find(|action| self.clips.get(action).is_some_and(|c| contact(c).is_some()))
    }
}

pub fn contact(clip: &Clip) -> Option<(i16, i16, i16, u32)> {
    use crate::kurenai::sequence::Event;
    let commands = &clip.sequence.as_ref()?.commands;
    let (i, first) = commands
        .iter()
        .enumerate()
        .find(|(_, c)| matches!(c.event,Event::AttackOn(a) if a.damage > 0))?;
    let Event::AttackOn(hit) = first.event else {
        unreachable!()
    };
    let mut parts = 0;
    let mut end = clip.end as i16;
    for command in &commands[i..] {
        match command.event {
            Event::AttackOn(a) if command.frame == first.frame => {
                for bone in a.bones {
                    if let Some(&joint) = TO_S4.get(bone as usize) {
                        parts |= 1 << joint;
                    }
                }
            }
            Event::AttackOff(_) => {
                end = command.frame;
                break;
            }
            _ => {}
        }
    }
    Some((first.frame, end.max(first.frame), hit.damage, parts))
}

//! Enemy activity, awareness and dispatch to the current behavior.
use crate::{Pad, random::Random};
use bytemuck::{Pod, Zeroable};

mod area;
pub(crate) use area::layer;
mod attention;
pub(crate) use attention::facing;
mod bridge;
mod decision;
mod defeat;
pub(crate) mod encounters;
mod engage;
pub(crate) mod exit;
mod fight;
mod focus;
mod master;
pub(crate) mod noise;
pub(crate) mod notice;
pub(crate) mod profiles;
mod reinforcements;
mod roster;
pub(crate) use roster::Placement;
mod route;
pub(crate) use route::steer as route_turn;
pub(crate) mod sight;
mod tactics;
mod target;
mod threat;
mod tick;

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
struct Clash {
    phase: u16,
    attempt: u16,
    behavior: u16,
    minimum: u16,
    range: u16,
    follow: i16,
    frame: i16,
    reserved: u16,
    presses: i32,
    buttons: u32,
}

impl Clash {
    fn choose(&mut self, rng: &mut Random) {
        match self.phase {
            1 => {
                self.behavior = 0;
                self.attempt = 0;
            }
            2 if self.behavior == 0 => {
                self.presses = i32::from(self.minimum) + rng.below(i32::from(self.range));
                self.behavior = 1;
            }
            3 if self.attempt == 0 && i32::from(self.frame) >= i32::from(self.follow) + 3 => {
                if rng.below(3) != 0 {
                    self.buttons = Pad::X.into();
                }
                self.attempt = 1;
            }
            _ => {}
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Roster<const N: usize> {
    count: i32,
    #[serde(with = "serde_big_array::BigArray")]
    actors: [u32; N],
}

impl<const N: usize> Default for Roster<N> {
    fn default() -> Self {
        Self {
            count: 0,
            actors: [0; N],
        }
    }
}

impl<const N: usize> Roster<N> {
    pub(crate) fn register(&mut self, actor: u32) -> bool {
        let Some(place) = self.actors.get_mut(self.count as usize) else {
            return false;
        };
        *place = actor;
        self.count += 1;
        true
    }

    pub(crate) fn unregister(&mut self, actor: u32) {
        // The original scans the full array and doesn't clear the final
        // element after shifting. Even a reset changes only the count.
        for i in 0..self.actors.len() {
            if self.actors[i] == actor {
                self.actors[i] = 0;
                self.count -= 1;
                self.actors.copy_within(i + 1.., i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_roster_retains_the_tail_after_a_middle_removal() {
        let mut list = Roster::<64>::default();
        for i in 1..=64 {
            assert!(list.register(i));
        }
        assert!(!list.register(65));
        list.unregister(9);
        assert_eq!(list.count, 63);
        assert_eq!(list.actors[8], 10);
        assert_eq!(&list.actors[61..], &[63, 64, 64]);
        list.unregister(64);
        assert_eq!(list.count, 61);
    }
}

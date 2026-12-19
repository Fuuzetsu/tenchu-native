//! Read-only access to the marks in the original 32 slots and pool tasks.
//! Each corner uses game coordinates, including the original surface lift.
use super::{Effect, Vec3};
use crate::Game;
use tenchu_assets::ReadAt;

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct BloodPatch {
    pub id: u32,
    pub age: u16,
    pub corners: [Vec3; 4],
    pub tile: u8,
    pub pool: bool,
}

/// The first emission of a cut, in game coordinates.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wound {
    pub model: usize,
    pub position: Vec3,
}

impl<S: ReadAt> Game<S> {
    pub fn wounds(&self) -> &[Wound] {
        &self.host.blood.wounds
    }

    pub fn blood_patches(&self, patches: &mut Vec<BloodPatch>) {
        patches.clear();
        let blood = &self.host.blood;
        if let Some(active) = &blood.marks {
            for mark in &active.marks {
                if !(1..2500).contains(&mark.life) {
                    continue;
                }
                patches.extend(mark.stains.iter().enumerate().map(|(i, stain)| BloodPatch {
                    id: super::patch_id(mark.serial, i),
                    age: 2500 - mark.life,
                    corners: stain.corners,
                    tile: stain.tile as u8,
                    pool: false,
                }));
            }
        }
        for effect in blood.effects.values() {
            match effect {
                Effect::Pool(pool) => pool.patches(patches),
                Effect::Spots(spots) => spots.append(patches),
                Effect::SceneMarks(marks) => marks.append(patches),
                _ => {}
            }
        }
        patches.sort_unstable_by_key(|patch| patch.id);
    }

    pub fn blood_uv(&self, tile: u8) -> [[f32; 2]; 4] {
        match tile {
            0..=11 => self.host.files.blood.uv(usize::from(tile)),
            12..=15 => super::pools::uv(i32::from(tile) - 12),
            16..=27 => super::boss::uv(&self.host.files.blood, tile - 16),
            28..=29 => super::hya::uv(tile - 28),
            _ => [[0.; 2]; 4],
        }
    }
}

#[cfg(feature = "fixtures")]
impl<S: ReadAt> Game<S> {
    /// Start a floor contact in the same ring used by a landed spray.
    pub fn land_blood(&mut self, position: Vec3) {
        let blood = &mut self.host.blood;
        let marks = blood.marks.as_mut().expect("no active stage");
        marks.add(
            &mut blood.serial,
            super::spray::Contact {
                position: position.extend(1.).to_array(),
                normal: -Vec3::Y,
                ground: position.y + 3.,
                wall: false,
            },
        );
    }
}

//! A strip can cover several trees and its file bounds often extend
//! to the map origin. Keep local extents from the indexed branches.
use super::{Memory, Part, label};
use crate::{Game, Texture};
use glam::Vec3;
use std::collections::BTreeMap;
use tenchu_assets::{ReadAt, Result};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Foliage {
    revision: u32,
    groups: BTreeMap<(u32, u32), Branches>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Branches {
    pub blossom: bool,
    cells: BTreeMap<[i32; 2], Patch>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Patch {
    min: Vec3,
    max: Vec3,
    diffuse: Vec3,
    samples: u32,
}

impl Branches {
    /// Bounds in the player coordinate system, with baked vertex lighting.
    pub fn patches(&self) -> impl Iterator<Item = ([Vec3; 2], Vec3)> + '_ {
        self.cells
            .values()
            .filter(|p| p.min != p.max)
            .map(|p| ([p.min, p.max], p.diffuse / (p.samples as f32 * 255.)))
    }

    fn include(&mut self, point: Vec3, [b, g, r, _]: [u8; 4]) {
        let p = point * Vec3::new(1., -1., 1.);
        let cell = [(p.x / 1000.).floor() as i32, (p.z / 1000.).floor() as i32];
        let patch = self.cells.entry(cell).or_insert(Patch {
            min: p,
            max: p,
            diffuse: Vec3::ZERO,
            samples: 0,
        });
        patch.min = patch.min.min(p);
        patch.max = patch.max.max(p);
        patch.diffuse += Vec3::new(f32::from(r), f32::from(g), f32::from(b));
        patch.samples += 1;
    }
}

impl Foliage {
    pub(super) fn collect(
        &mut self,
        ram: &Memory<'_>,
        mesh: u32,
        offset: u32,
        part: &Part,
        texture: u32,
    ) -> Result<()> {
        let blossom = match label(&part.name) {
            b"zmoon13" => true,
            b"z_1kareha1" | b"z_1kareha2" | b"z_1kareha3" | b"z_2kareha1" | b"z_2kareha2"
            | b"z_2kareha3" => false,
            _ => return Ok(()),
        };
        let start = part.first as u32;
        let end = start.saturating_add(part.indices as u32);
        if part.indices < 3 || end > ram.read::<u32>(mesh + 0x253c + offset)? {
            return Ok(());
        }
        let count = ram.read::<u32>(mesh + 0x2524 + offset)?;
        let vertices = ram.read::<u32>(mesh + 0x1c8 + offset)? + 24;
        let indices = ram.read::<u32>(mesh + 0x1e0 + offset)? + 24;
        let branches = self.groups.entry((mesh, texture)).or_default();
        branches.blossom = blossom;
        for at in start..end {
            let index = u32::from(ram.read::<u16>(indices + at * 2)?);
            if index < count {
                let vertex = vertices + index * 24;
                branches.include(Vec3::from_array(ram.read(vertex)?), ram.read(vertex + 12)?);
            }
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    pub(super) fn release(&mut self, mesh: u32) {
        let count = self.groups.len();
        self.groups.retain(|&(owner, _), _| owner != mesh);
        if count != self.groups.len() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
}

impl<S: ReadAt> Game<S> {
    pub fn foliage_revision(&self) -> u32 {
        self.host.scenery.foliage.revision
    }

    pub fn foliage(&self) -> impl Iterator<Item = (&Texture, &Branches)> {
        self.host
            .scenery
            .foliage
            .groups
            .iter()
            .filter_map(|(&(_, id), branches)| {
                Some((self.host.graphics.textures.get(&id)?, branches))
            })
    }
}

//! A remote co-op camera can have its own SMP room. Keep the partner
//! visible through open connections and over geometry shared by the two
//! rooms, including repeated floors stored in different model slots.
use super::{super::Mode, StageDraw};
use crate::visuals::surfaces::intersect_points;
use glam::Vec3;
use tenchu_assets::kurenai::scenery::{Residency, Scenery};
use tenchu_kurenai::{
    camera::surface,
    character::Character,
    skin,
    world::{SkinActor, World},
};

impl StageDraw<'_> {
    pub fn occluded_hero(
        &self,
        world: &World,
        scene: &Scenery,
        (slots, mask): &(Residency, u32),
        index: usize,
        eye: Vec3,
    ) -> Option<SkinActor> {
        let partner = world
            .partner
            .as_deref()
            .filter(|p| p.separate_view(&world.mission))?;
        let (owner, local, remote, archive) = if index == 0 {
            (
                SkinActor::Partner,
                &world.player,
                &partner.player,
                partner.archive(),
            )
        } else {
            (
                SkinActor::Player,
                &partner.player,
                &world.player,
                world.display.archive(world.player.actor.model_resource),
            )
        };
        let a = &local.actor;
        let b = &remote.actor;
        let stage = &world.stage;
        let chunks = || scene.visible_mask(slots, *mask);
        if self.preview
            || self.visible.is_empty()
            || stage.object_visible(a.position.into(), b.position.into())
            || stage.object_visible(b.position.into(), a.position.into())
            // A hidden model can still have active effects in its room.
            || !skin::in_range(
                world.display.skins.get(&archive)?,
                eye.distance_squared(remote.model.position),
                false,
            )
            || chunks().any(|i| self.visible.contains(&i))
        {
            return None;
        }

        // A collision grid exit does not count as a wall. Check both
        // viewpoints, since the follow camera can be behind a doorway
        // while the two actors stand together on the threshold.
        let center = |p: &Character| p.position + p.body_offset + Vec3::Y * (p.height * 0.5);
        let target = center(b);
        let head = b.position + b.body_offset + Vec3::Y * b.height;
        for from in [center(a), eye] {
            let side = (target - from).cross(Vec3::Y).normalize_or_zero() * b.radius;
            if [target, head, target + side, target - side]
                .into_iter()
                .any(|to| surface(stage, from, to).is_none())
            {
                return None;
            }
        }

        // Only suppress a body with scenery at its feet exclusively in
        // the other room. A missing floor on both sides proves nothing.
        let near = |i| self.floor_contact(i, b.position, b.radius);
        (!self.visible.iter().copied().any(near) && chunks().any(near)).then_some(owner)
    }

    fn floor_contact(&self, chunk: usize, point: Vec3, radius: f32) -> bool {
        let offset = Vec3::Y * radius;
        for batch in &self.batches[self.chunks[chunk].clone()] {
            if !matches!(batch.mode, Mode::Opaque) {
                continue;
            }
            let range = &batch.indices;
            let first = self
                .strips
                .partition_point(|s| s.indices.end <= range.start);
            for strip in &self.strips[first..] {
                if strip.indices.start >= range.end {
                    break;
                }
                let [low, high] = strip.bounds.map(Vec3::from);
                if point.cmplt(low - offset).any() || point.cmpgt(high + offset).any() {
                    continue;
                }
                let indices = strip.indices.start as usize..strip.indices.end as usize;
                for tri in self.source.indices[indices].chunks_exact(3) {
                    let vertices = [0, 1, 2].map(|i| {
                        let [x, y, z, _] = self.source.vertices[tri[i] as usize].position;
                        Vec3::new(x, y, z)
                    });
                    if intersect_points(vertices, point - offset, point + offset, 0).is_some() {
                        return true;
                    }
                }
            }
        }
        false
    }
}

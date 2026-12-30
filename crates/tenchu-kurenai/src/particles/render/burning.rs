use super::{Blend, Draw, Primitive, Texture, vertices};
use crate::{particles::Burning, skin, world::World};
use glam::Vec4;

impl Draw<'_> {
    fn burning_visible(&self, world: &World, id: usize) -> bool {
        let player = &world.player;
        let cast = world.mission.game.cutscene_status & 1 != 0;
        let (actor, archive) = if player.actor.id == id {
            if cast && !world.story.as_ref().is_some_and(|s| s.cast.player.visible) {
                return false;
            }
            (player, world.display.archive(player.actor.model_resource))
        } else if cast {
            return false;
        } else if let Some(p) = world
            .partner
            .as_deref()
            .filter(|p| p.separate_view(&world.mission) && p.player.actor.id == id)
        {
            (&p.player, p.archive())
        } else {
            let Some(enemy) = world
                .roster
                .semimaru
                .as_deref()
                .into_iter()
                .chain((0..world.roster.slot_count()).filter_map(|i| world.roster.get(i)))
                .find(|e| !e.state.sleep && e.unit.actor.id == id)
            else {
                return false;
            };
            (&enemy.unit, enemy.unit.actor.model_resource)
        };
        world
            .display
            .skins
            .get(&archive)
            .is_some_and(|s| skin::visible(s, &actor.model, self.view.eye, cast))
    }

    pub(super) fn burning(&mut self, world: &World, b: &Burning) {
        if (!b.active && !world.mission.game.paused) || !self.burning_visible(world, b.owner) {
            return;
        }
        for bone in &b.bones {
            for p in bone.flames.iter().filter(|p| p.alpha != 0) {
                let Some(projected) = self.project(p.position) else {
                    continue;
                };
                let extent = (p.size * projected.w * self.view.focal_length * 16.) as i32;
                if extent > 8192 {
                    continue;
                }
                let x = Vec4::X * (extent as f32 / 16.);
                let y = Vec4::Y * ((extent >> 1) as f32 / 16.);
                let center = projected.with_w(1.);
                let mut q = vertices(
                    [
                        center - x - y,
                        center + x - y,
                        center - x + y,
                        center + x + y,
                    ],
                    [32.5, 96.5],
                    [31.; 2],
                    [128, 128, 128, p.alpha],
                );
                q[0].color = [112, 112, 112, 0];
                q[1].color = q[0].color;
                (self.emit)(Texture::Page(5), Blend::Add, Primitive::Quad(q));
            }
        }
    }
}

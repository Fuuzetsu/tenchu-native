use super::{Blend, Draw, Primitive, Texture, Vertex, World, quad};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::Ground,
};
use glam::Vec3;

impl Draw<'_> {
    fn rope(&mut self, points: impl Iterator<Item = (Vec3, u8)>, hidden: usize, cord: bool) {
        let blend = if cord { Blend::Alpha } else { Blend::Copy };
        let mut previous = None;
        for (index, (p, a)) in points.enumerate() {
            let Some((screen, visible)) = self.projected(p) else {
                previous = None;
                continue;
            };
            let vertex = Vertex {
                position: screen.with_w(1.),
                uv: [
                    if (index + hidden).is_multiple_of(2) {
                        32.
                    } else {
                        8.
                    },
                    200.,
                ],
                color: [255, 255, 255, a],
            };
            // XYZ3 advances the previous point without drawing this segment.
            if let Some(start) = previous
                && visible
            {
                (self.emit)(Texture::Page(3), blend, Primitive::Line([start, vertex]));
            }
            if visible || previous.is_some() {
                previous = Some(vertex);
            }
        }
    }

    fn spear_shadow(&mut self, corners: [Vec3; 4], alpha: f32) {
        let mut positions = [glam::Vec4::ZERO; 4];
        for (position, p) in positions.iter_mut().zip(corners) {
            let Some((point, true)) = self.projected(p) else {
                return;
            };
            *position = point.with_w(1.);
        }
        (self.emit)(
            Texture::Solid,
            Blend::Alpha,
            quad(positions, [0.; 2], [0.; 2], [0, 0, 0, (alpha / 4.) as u8]),
        );
    }

    pub(super) fn items(
        &mut self,
        world: &World,
        viewer: Vec3,
        room: super::Room,
        replaced_ropes: &[usize],
    ) {
        let manager = &world.mission.items;
        for item in &manager.items {
            if item.rope.is_some() && !replaced_ropes.contains(&item.id) {
                self.rope(
                    item.display_rope(world).into_iter().map(|p| (p, 128)),
                    0,
                    false,
                );
            }
        }
        let partner = world
            .partner
            .as_deref()
            .filter(|p| p.visible)
            .map(|p| &p.player);
        let enemies =
            (0..world.roster.slot_count()).filter_map(|i| world.roster.get(i).map(|e| &e.unit));
        for player in std::iter::once(&world.player).chain(partner).chain(enemies) {
            if let Some(cord) = &player.cord
                && room.owner(world, player.actor.id)
            {
                self.rope(cord.points(), usize::from(cord.hidden), true);
            }
        }
        if world.mission.game.paused {
            return;
        }
        if world.stage.spear.is_some() {
            for item in &manager.items {
                if let Some(corners) = item.spear_shadow(world, viewer) {
                    self.spear_shadow(corners, item.alpha);
                }
            }
        }
        // The two slopes accumulate on the same X edge for every queued item.
        let mut offsets = [-6.; 4];
        let shadows = manager
            .items
            .iter()
            .filter(|item| item.projects_shadow(world, self.view.eye, viewer))
            .filter_map(|item| shadow(&world.stage, item.body.position))
            .take(24);
        for (origin, slope) in shadows {
            let mut positions = [glam::Vec4::ZERO; 4];
            let mut count = 0;
            for i in 0..4 {
                let dx = if i < 2 { -5. } else { 5. };
                let dz = if i & 1 == 0 { -5. } else { 5. };
                offsets[i] += if i & 1 == 0 { -slope } else { slope };
                if let Some((point, visible)) =
                    self.projected(origin + Vec3::new(dx, offsets[i], dz))
                {
                    positions[i] = point.with_w(1.);
                    count += usize::from(visible);
                }
            }
            if count >= 3 && positions.iter().all(|p| p.w != 0.) {
                (self.emit)(
                    Texture::Page(4),
                    Blend::Alpha,
                    quad(positions, [128., 32.], [16., 16.], [0, 0, 0, 64]),
                );
            }
        }
    }
}

fn slope(vertices: [Vec3; 3], axis: usize) -> f32 {
    let mut low = 0;
    let mut high = 0;
    if vertices[1][axis] < vertices[low][axis] {
        low = 1;
    } else if vertices[1][axis] > vertices[high][axis] {
        high = 1;
    }
    if vertices[2][axis] < vertices[low][axis] {
        low = 2;
    } else if vertices[2][axis] < vertices[high][axis] {
        // MoveItem_ShadowDisp replaces the maximum with a smaller third vertex.
        high = 2;
    }
    let d = vertices[high] - vertices[low];
    if d[axis] == 0. {
        0.
    } else {
        5. * d.y / d[axis]
    }
}

fn shadow(stage: &Stage, origin: Vec3) -> Option<(Vec3, f32)> {
    let hits = Query {
        mask: 0x20000,
        exclude: 0,
        player: false,
    }
    .search(&stage.groups, origin, Vec3::Y * 300., Search::Line);
    let (p, vertices) = if let Some(hit) = hits.line {
        (
            hit.position,
            hit.surface(&stage.groups).vertices.map(Vec3::from),
        )
    } else {
        let ground = Ground::new(stage);
        let height = ground.height(origin).y;
        if origin.y - height < -300. {
            return None;
        }
        (origin.with_y(height), ground.triangle(origin)?)
    };
    let x = slope(vertices, 0);
    let z = slope(vertices, 2);
    (x.abs() <= 20. && z.abs() <= 20.).then_some((p, x + z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, projection::Projection};

    #[test]
    fn rope_clip_advances_the_strip_and_keeps_the_original_uv_phase() {
        let view = Projection::player(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let mut strips = Vec::new();
        let mut draw = Draw {
            view,
            emit: &mut |page, blend, primitive| strips.push((page, blend, primitive)),
        };
        let base = Vec3::Z * 450.;
        draw.rope(
            [
                (base, 120),
                (base + Vec3::X * 999., 112),
                (base + Vec3::X * 90., 104),
                (base + Vec3::X * 180., 96),
            ]
            .into_iter(),
            1,
            true,
        );
        assert_eq!(strips.len(), 2);
        let (Texture::Page(3), Blend::Alpha, Primitive::Line([a, b])) = strips[0] else {
            panic!()
        };
        assert_eq!((a.position.x, b.position.x), (3047., 2138.));
        assert_eq!((a.uv, b.uv), ([32., 200.], [8., 200.]));
        assert_eq!((a.color[3], b.color[3]), (112, 104));
    }

    #[test]
    fn smaller_third_coordinate_replaces_the_shadow_maximum() {
        let vertices = [Vec3::ZERO, Vec3::new(10., 8., 0.), Vec3::new(2., 1., 8.)];
        assert_eq!(slope(vertices, 0), 2.5);
        assert_eq!(slope(vertices, 2), 0.);
    }
}

//! weaponSplineDisp draws the outer and inner ends of a clamped cubic
//! spline. The two player models use a second additive band on each side.
use super::{Blend, Draw, Primitive, Texture, Vertex, World, spline, vertices};
use crate::{
    combat::weapon::{Segment, Weapons},
    math::normalized,
};
use glam::Vec3;

fn curve(points: &[Segment; 8], step: usize, subdivisions: usize) -> (f32, [Vec3; 2]) {
    let i = step / subdivisions;
    let t = (step % subdivisions) as f32 / subdivisions as f32;
    let knots = [i.saturating_sub(1), i, i + 1, (i + 2).min(7)].map(|j| points[j]);
    (
        t,
        [
            spline::sample(knots.map(|p| p.end), t),
            spline::sample(knots.map(|p| p.start), t),
        ],
    )
}

fn band([outer, inner]: [Vec3; 2], normal: Vec3) -> [Vec3; 2] {
    let across = (outer + normal - inner) * 0.7;
    [across + inner, across * 0.3 + inner]
}

impl Draw<'_> {
    pub(super) fn weapons(&mut self, world: &World, room: super::Room) {
        let game = &world.mission.game;
        let paused = game.paused || game.player_pauses != 0;
        let mut request = |weapons: &Weapons, resource: u16| {
            for mount in weapons
                .secondary
                .iter()
                .chain(std::iter::once(&weapons.primary))
            {
                let Some((count, points)) = mount.trail(resource, paused) else {
                    continue;
                };
                match resource {
                    0..=9 => self.layered(&points, mount.kind, count),
                    15 => self.crossed(&points),
                    _ => self.strip(&points),
                }
            }
        };
        if game.cutscene_status & 1 == 0 {
            if let Some(p) = world.partner.as_deref().filter(|p| p.visible)
                && room.includes(world, super::SkinActor::Partner)
            {
                request(&p.player.weapons, p.player.actor.model_resource);
            }
            for e in (0..world.roster.slot_count())
                .filter_map(|i| world.roster.get(i))
                .chain(world.roster.semimaru.as_deref())
            {
                if !e.state.sleep && room.owner(world, e.unit.actor.id) {
                    request(&e.unit.weapons, e.unit.actor.model_resource);
                }
            }
        }
        if room.includes(world, super::SkinActor::Player) {
            request(&world.player.weapons, world.player.actor.model_resource);
        }
        if let Some(story) = &world.story {
            for actor in story.cast.members.iter().rev().filter(|a| a.track.active) {
                if let Some(weapons) = &actor.weapons {
                    request(weapons, actor.resource);
                }
            }
        }
    }

    fn trail_quad(
        &mut self,
        points: [Vec3; 4],
        uv: [f32; 4],
        alpha: [f32; 2],
        rgb: [u8; 3],
        blend: Blend,
    ) {
        let Some(points) = self.corners(points) else {
            return;
        };
        let [r, g, b] = rgb;
        let [u, v, w, h] = uv;
        let mut q = vertices(points, [u, v], [w, h], [r, g, b, 0]);
        for (i, vertex) in q.iter_mut().enumerate() {
            vertex.color[3] = (alpha[i / 2] * 255.) as i32 as u8;
        }
        (self.emit)(Texture::Page(4), blend, Primitive::Quad(q));
    }

    fn layered(&mut self, history: &[Segment; 8], kind: u16, count: i16) {
        let (edge, glow) = if kind == 4 {
            ([48, 96, 48], [64, 128, 64])
        } else {
            ([96; 3], [128; 3])
        };
        let mut alpha = 0.1 * (f32::from(count) / 7.);
        let decay = alpha / 41.;
        let mut previous_alpha = 0.;
        let mut previous = [Vec3::ZERO; 2];
        let mut normal = Vec3::ZERO;
        for step in 0..42 {
            let (t, p) = curve(history, step, 6);
            if step > 0 {
                let uv = [192., 177. + t * 14., 31., 14. / 6.];
                self.trail_quad(
                    [p[0], p[1], previous[0], previous[1]],
                    uv,
                    [0.9 * previous_alpha, 1.8 * alpha],
                    edge,
                    Blend::Alpha,
                );
                let across = normalized(p[1] - p[0]);
                let tangent = normalized(p[1] - previous[1]);
                let next = across.cross(tangent) * 5.;
                if step >= 2 {
                    for (here, last) in [(next, normal), (-next, -normal)] {
                        let [a, b] = band(p, here);
                        let [c, d] = band(previous, last);
                        self.trail_quad(
                            [a, b, c, d],
                            uv,
                            [previous_alpha, alpha],
                            glow,
                            Blend::Add,
                        );
                    }
                }
                normal = next;
            }
            previous = p;
            previous_alpha = alpha;
            alpha -= decay;
        }
    }

    fn crossed(&mut self, history: &[Segment; 8]) {
        let mut alpha = 0.1;
        let decay = alpha / 27.;
        let mut previous_alpha = 0.;
        let mut previous = [Vec3::ZERO; 2];
        let mut normal = Vec3::ZERO;
        for step in 0..28 {
            let (t, mut p) = curve(history, step, 4);
            if step > 0 {
                let tangent = normalized(p[0] - previous[0]);
                let across = normalized(p[0] - p[1]);
                let next = tangent.cross(across) * 8.;
                if step >= 2 {
                    let a = [previous_alpha, alpha];
                    let mut points = [previous[0], p[0], previous[1], p[1]];
                    let shift = [normal, next, normal, next];
                    points = std::array::from_fn(|i| points[i] + shift[i]);
                    self.trail_quad(
                        points,
                        [192. + 64. * t, 128., 16., -64.],
                        a,
                        [64; 3],
                        Blend::Alpha,
                    );
                    points = std::array::from_fn(|i| points[i] - shift[i] - shift[i]);
                    self.trail_quad(
                        points,
                        [192. + 32. * t, 128., 16., -64.],
                        a,
                        [64; 3],
                        Blend::Alpha,
                    );
                    // The next tangent uses the restored points, including
                    // the rounding of all four add and subtract operations.
                    p = [points[1] + next, points[3] + next];
                }
                normal = next;
            }
            previous = p;
            previous_alpha = alpha;
            alpha -= decay;
        }
    }

    fn strip(&mut self, history: &[Segment; 8]) {
        let mut strip = Vec::with_capacity(56);
        for step in 0..28 {
            let (_, pair) = curve(history, step, 4);
            for (side, point) in pair.into_iter().enumerate() {
                let Some(position) = self.project(point) else {
                    continue;
                };
                let index = step % 4 * 2 + step / 4 * 16;
                let alpha = if side == 0 {
                    (26. - 26. * index as f32 / 128.) as u8
                } else {
                    0
                };
                strip.push(Vertex {
                    position: position.with_w(1.),
                    color: [112, 112, 128, alpha],
                    uv: [0.; 2],
                });
            }
        }
        for i in 2..strip.len() {
            let a = i - 2 + (i & 1);
            let b = i - 1 - (i & 1);
            (self.emit)(
                Texture::Solid,
                Blend::Alpha,
                Primitive::Triangle([strip[a], strip[b], strip[i]]),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, projection::Projection};

    #[test]
    fn crossed_trails_step_through_two_widths_and_generic_strip_fades_in_pairs() {
        let points = std::array::from_fn(|i| {
            let start = Vec3::new(i as f32 * 12., 0., 450.);
            Segment {
                start,
                end: start + Vec3::Y * 48.,
            }
        });
        let view = Projection::player(
            View {
                eye: Vec3::ZERO,
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let mut calls = Vec::new();
        {
            let mut draw = Draw {
                view,
                emit: &mut |image, blend, primitive| calls.push((image, blend, primitive)),
            };
            draw.crossed(&points);
            draw.strip(&points);
            draw.layered(&points, 4, 7);
        }
        assert_eq!(calls.len(), 52 + 54 + 121);
        for (i, u, z) in [(0, 224., 458.), (1, 208., 442.)] {
            let (Texture::Page(4), Blend::Alpha, Primitive::Quad(q)) = calls[i] else {
                panic!()
            };
            assert_eq!(q[0].uv, [u, 128.]);
            assert_eq!(q[3].uv, [u + 16., 64.]);
            assert!((q[0].position.w * z - 1.).abs() < 1e-5);
        }
        let (Texture::Solid, Blend::Alpha, Primitive::Triangle(tri)) = calls[52] else {
            panic!()
        };
        assert_eq!(tri.map(|v| v.color[3]), [26, 0, 25]);
        let (_, Blend::Alpha, Primitive::Quad(edge)) = calls[106] else {
            panic!()
        };
        let (_, Blend::Add, Primitive::Quad(band)) = calls[108] else {
            panic!()
        };
        assert_eq!(edge[0].color, [48, 96, 48, 22]);
        assert_eq!(&band[0].color[..3], &[64, 128, 64]);
    }
}

use super::{
    Map, Player, World,
    area::{self, Goal},
};
use crate::math;
use tenchu_assets::kurenai::{
    minimap::{Layout, Transform},
    ui::{Blend, Quad, RELOADED},
};

fn fixed(v: f32) -> f32 {
    (v * 16.).trunc() / 16.
}

fn sprite(page: usize, [x, y]: [f32; 2], r: f32, uv: [f32; 4], color: [u8; 4]) -> Quad {
    let rect = [x - r, (y - r) * 0.5, x + r, (y + r) * 0.5];
    Quad::rect(page, rect.map(fixed), uv, color, Blend::Alpha)
}

fn exit(t: Transform, position: [f32; 2], alpha: u8) -> Quad {
    sprite(
        4,
        t.project(position),
        14.,
        [224., 32., 255.5, 63.5],
        [128, 128, 128, alpha],
    )
}

enum Arrow {
    Player,
    Pulse,
    Partner(f32),
}

impl Map {
    fn ring(&self, [x, y]: [f32; 2], alpha: u8) -> Quad {
        let (sin, cos) = math::sin_cos(self.frame.angle);
        let c = 0.4 * self.frame.radius * cos;
        let s = 0.5 * self.frame.radius * sin;
        Quad {
            glyph: false,
            clamp: false,
            reciprocal_w: None,
            page: 4,
            xy: [
                [x - c, y - s],
                [x + s, y - c],
                [x - s, y + c],
                [x + c, y + s],
            ]
            .map(|[x, y]| [fixed(x), fixed(y * 0.5)]),
            uv: [[192.5, 192.5], [255., 192.5], [192.5, 255.], [255., 255.]],
            color: [[255, 255, 255, alpha]; 4],
            blend: Blend::Add,
        }
    }

    fn wave(&self, [x, y]: [f32; 2]) -> Quad {
        let r = 4100. * self.previous.scale[0];
        let offset = f32::from(self.frame.wave) * 0.25;
        let rect = [
            fixed(x - 0.48 * r) + offset,
            fixed((y - 0.5 * r) * 0.5) + offset * 0.5,
            fixed(x + 0.48 * r) - offset,
            fixed((y + 0.5 * r) * 0.5) - offset * 0.5,
        ];
        Quad::rect(
            4,
            rect,
            [160.5, 64.5, 191.5, 95.5],
            [96, 96, 32, 32 - self.frame.wave / 2],
            Blend::Alpha,
        )
    }

    fn arrow(&self, layout: &Layout, [x, y]: [f32; 2], alpha: u8, arrow: Arrow) -> Quad {
        let (heading, first, color, blend) = match arrow {
            Arrow::Pulse => (
                self.frame.heading,
                3,
                [128, 128, 32, (self.frame.pulse * f32::from(alpha)) as u8],
                Blend::Add,
            ),
            Arrow::Player => (self.frame.heading, 0, [128, 32, 32, alpha], Blend::Alpha),
            Arrow::Partner(yaw) => (yaw, 0, [32, 192, 255, alpha], Blend::Alpha),
        };
        let (s, c) = crate::math::trig::sin_cos(heading);
        let xy = [0, 1, 2, 2].map(|v| {
            let [dx, dz] = layout.cursor[first + v];
            [
                fixed(0.8 * (c * dx + s * dz) + x),
                fixed(0.5 * (-(-s * dx + c * dz) + y)),
            ]
        });
        Quad {
            glyph: false,
            clamp: false,
            reciprocal_w: None,
            page: 5,
            xy,
            color: [color; 4],
            blend,
            uv: [[200.5, 64.], [192., 79.5], [207., 79.5], [207., 79.5]],
        }
    }

    fn teammate(&self, world: &World, layout: &Layout, other: &Player, alpha: u8) -> Option<Quad> {
        let actor = &other.actor;
        let part = area::part(&world.stage, &world.mission, actor.stage_position);
        let sheet = area::background(
            layout.transform,
            &world.mission,
            part,
            world.streaming.markers_left == 0,
            alpha,
        );
        // The other hero need not have their map open. Suppress a marker
        // during a page change, while the cursor still uses the old scale.
        if sheet.transform != self.transform || self.previous != self.transform {
            return None;
        }
        let point = self.previous.project([actor.position.x, actor.position.z]);
        Some(self.arrow(layout, point, alpha, Arrow::Partner(actor.rotation.y)))
    }

    pub(super) fn draw(
        &self,
        world: &World,
        layout: &Layout,
        part: u8,
        other: Option<&Player>,
    ) -> Vec<Quad> {
        let m = &world.mission;
        let alpha = if m.game.paused { 64 } else { self.alpha };
        let background = area::background(
            layout.transform,
            m,
            part,
            world.streaming.markers_left == 0,
            alpha,
        );
        let t = background.transform;
        let mut quads = Vec::with_capacity(layout.pieces.len() + 10);
        for (piece, a) in layout.pieces.iter().zip(background.alpha) {
            if a == 0 {
                continue;
            }
            let x = piece.offset[0] + t.offset[0];
            let y = piece.offset[1] + t.offset[1];
            let [w, h] = piece.size;
            quads.push(Quad::rect(
                RELOADED + piece.slot,
                [x, y * 0.5, x + w, (y + h) * 0.5],
                piece.uv,
                [128, 128, 128, a],
                Blend::Alpha,
            ));
        }
        let cursor = self.previous.project(self.frame.position);
        quads.push(self.ring(cursor, alpha));
        if let Some(goal) = background.goal {
            quads.push(match goal {
                Goal::Exit(point) => exit(t, point, alpha),
                Goal::Point(point) => sprite(
                    4,
                    t.project(point),
                    8.,
                    [160., 96., 191.5, 127.5],
                    [96, 16, 16, alpha],
                ),
            });
            if m.episode == 11 {
                quads.push(exit(t, [1350., -5750.], alpha));
            }
        }
        for item in m
            .items
            .items
            .iter()
            .filter(|item| item.code == 10008 && item.body.flags & 4 != 0)
            .take(5)
        {
            if let Some([r, g, b]) = item.rice_color {
                let p = item.body.position;
                quads.push(sprite(
                    5,
                    self.previous.project([p.x, p.z]),
                    8.,
                    [208., 64., 223.5, 79.5],
                    [r, g, b, 128],
                ));
            }
        }
        if self.frame.search {
            for marker in &self.contacts {
                if marker.found || marker.fading {
                    quads.push(sprite(
                        5,
                        self.previous.project(marker.position),
                        8.,
                        [224.5, 64.5, 255.5, 95.5],
                        [32, 128, 32, marker.alpha],
                    ));
                }
            }
            quads.push(self.wave(cursor));
        }
        if m.episode == 14 {
            for position in world.objects.remaining_markers() {
                quads.push(sprite(
                    5,
                    t.project(position),
                    8.,
                    [224., 64., 255.5, 95.5],
                    [96, 16, 16, alpha],
                ));
            }
        }
        if let Some(marker) = other.and_then(|p| self.teammate(world, layout, p, alpha)) {
            quads.push(marker);
        }
        quads.push(self.arrow(layout, cursor, alpha, Arrow::Pulse));
        quads.push(self.arrow(layout, cursor, alpha, Arrow::Player));
        quads
    }
}

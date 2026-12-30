use super::{NEXT_LINE, PLAY, Tutorial};
use crate::{menu::sprite, projection::Projection};
use glam::Vec3;
use tenchu_assets::kurenai::{
    tutorial::COMMON,
    ui::{Blend, Quad, SOLID},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Line {
    page: usize,
    v: f32,
    scroll: u16,
}

impl Line {
    pub(super) fn new(page: usize, index: usize) -> Self {
        Self {
            page: page + index / 12,
            v: (index % 12 * 20) as f32,
            scroll: 0,
        }
    }
}

impl Tutorial {
    pub(super) fn tile(&mut self, page: usize, tile: usize) {
        let s = self.tables.menu[tile];
        let q = sprite(COMMON + page, s, s.pos, [128; 4]);
        // Row titles, descriptions and lesson headings.
        self.quads.push(if (3..=30).contains(&tile) {
            q.glyph()
        } else {
            q
        });
    }

    pub(super) fn background(&mut self) {
        self.quads.push(Quad::rect(
            SOLID,
            [0., 0., 512., 224.],
            [0.; 4],
            [128, 0, 0, 128],
            Blend::Opaque,
        ));
        for i in 0..2 {
            let s = self.tables.menu[36 + i];
            let mut q = sprite(COMMON, s, s.pos, [128; 4]);
            for point in &mut q.xy {
                point[0] += (self.offsets[i] * 16.).trunc() / 16.;
            }
            self.quads.push(q);
        }
    }

    pub(super) fn title(&mut self) {
        for tile in 0..3 {
            self.tile(2, tile);
        }
        for row in 0..8 {
            if self.progress.tutorial[row] == 1 {
                let s = self.tables.menu[35];
                self.quads.push(sprite(
                    COMMON + 2,
                    s,
                    [s.pos[0], s.pos[1] + 32 * row as i16],
                    [128; 4],
                ));
            }
            self.tile(2, row * 2 + 3 + usize::from(row == self.lesson));
        }
        let s = self.tables.menu[42];
        let mut q = sprite(COMMON + 6, s, s.pos, [128; 4]);
        let right = q.xy[0][0] + (1.12 * f32::from(s.size[0])).trunc();
        q.xy[1][0] = right;
        q.xy[3][0] = right;
        self.quads.push(q);
        self.tile(3 + self.lesson / 4, 19 + self.lesson % 4);
    }

    pub(super) fn lesson_page(&mut self) {
        self.tile(1, self.lesson + 23);
        for tile in 31..34 {
            self.tile(2, tile);
        }
        let s = self.tables.explanation;
        self.quads.push(
            sprite(
                self.tables.lessons[self.lesson].first + self.page,
                s,
                s.pos,
                [128; 4],
            )
            .glyph(),
        );
    }

    pub(super) fn prompt(&mut self) {
        self.pulse_alpha += if self.pulse_falling { -2 } else { 2 };
        if !(38..=127).contains(&self.pulse_alpha) {
            self.pulse_alpha = if self.pulse_falling { 38 } else { 128 };
            self.pulse_falling = !self.pulse_falling;
        }
        let mut text = |x: f32, u: f32| {
            self.quads.push(
                Quad::rect(
                    COMMON + 2,
                    [x, 8., x + 127., 24.],
                    [u, 276., u + 127., 307.],
                    [128, 128, 128, self.pulse_alpha as u8],
                    Blend::Alpha,
                )
                .glyph(),
            )
        };
        text(371., 128.);
        if self.lesson == 3 {
            text(243., 0.);
        }
    }

    pub(super) fn scroll(&mut self, shift: bool, paused: bool) {
        let playing = self.status & PLAY != 0;
        self.lines.retain_mut(|line| {
            let keep = playing && line.scroll < 1024;
            if shift {
                let x = 512.
                    - f32::from(if paused {
                        line.scroll.saturating_sub(1)
                    } else {
                        line.scroll
                    });
                self.quads.push(
                    Quad::rect(
                        line.page,
                        [x, 31., x + 255., 41.],
                        [0.5, line.v + 0.5, 255.5, line.v + 19.5],
                        [128; 4],
                        Blend::Alpha,
                    )
                    .glyph(),
                );
                if !paused {
                    line.scroll += 1;
                    if line.scroll == 256 {
                        self.status |= NEXT_LINE;
                    }
                }
            }
            keep
        });
    }

    pub(super) fn crawl(&mut self, projection: Projection, crawling: bool, coop: bool) {
        self.marker_bounce -= 0.5;
        if self.marker_bounce <= 0. {
            self.marker_bounce = 12.;
        }
        if !crawling && !coop {
            Self::markers(
                &self.tables,
                self.marker_bounce,
                projection,
                &mut self.quads,
            );
        }
    }

    pub(crate) fn coop_markers(
        &self,
        world: &crate::world::World,
        index: usize,
        out: &mut Vec<Quad>,
    ) {
        if self.lesson != 1 || !self.in_area() {
            return;
        }
        let Some(p) = world.partner.as_deref().filter(|p| p.visible) else {
            return;
        };
        let actor = if index == 1 {
            &p.player.actor
        } else {
            &world.player.actor
        };
        if actor.action_flags & 0x40000 == 0 {
            Self::markers(
                &self.tables,
                self.marker_bounce,
                world.projection_for(index),
                out,
            );
        }
    }

    fn markers(tables: &super::Tables, bounce: f32, projection: Projection, out: &mut Vec<Quad>) {
        for p in tables.crawl_markers {
            let Some(point) = projection.project(Vec3::from(p) + Vec3::Y * bounce) else {
                continue;
            };
            let x = (point.x * 16.) as i32 - 0x7000;
            let y = (point.y * 16.) as i32 - 0x7900;
            let w = ((50. * projection.focal_length * point.w * 16.) as i32) >> 1;
            let h = ((60. * projection.focal_length * point.w * 16.) as i32) >> 2;
            let xy = [x - w, y - h, x + w, y + h].map(|n| n as f32 / 16.);
            out.push(Quad::rect(
                COMMON + 2,
                xy,
                [350., 244., 374., 273.],
                [128; 4],
                Blend::Alpha,
            ));
        }
    }

    pub(super) fn target_hit(&mut self) {
        self.quads.push(Quad::rect(
            COMMON + 2,
            [216., 44., 296., 68.],
            [375., 244., 454., 291.],
            [128, 128, 128, self.marker_alpha],
            Blend::Alpha,
        ));
        if self.marker_alpha != 0 {
            if self.effect_timer != 0 {
                self.effect_timer -= 1
            } else {
                self.marker_alpha = self.marker_alpha.saturating_sub(8)
            }
        }
    }
}

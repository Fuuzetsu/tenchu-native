use super::*;
use crate::effects::{
    Material, Vertex, View,
    impact::{Cloud, Style},
    tag,
};

fn u(tile: i16) -> f32 {
    (f32::from(tile) * 32. + 0.5) / 256.
}

impl Flash {
    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..10 {
            let left = u(self.tile[i]);
            let x = self.radius[i] * self.angle[i].cos();
            let y = self.radius[i] * self.angle[i].sin();
            let vertices = std::array::from_fn(|j| Vertex {
                x: [-x, x][j % 2],
                y: [-y, y][j / 2],
                u: [left, left + 31. / 256.][j % 2],
                v: [96.5, 127.5][j / 2] / 256.,
            });
            let material = if i < 5 {
                Material::Alpha(6)
            } else {
                Material::Add(6)
            };
            view.billboard(
                Vec3::from_slice(&self.point[i]),
                vertices,
                (u32::from(self.alpha[i]) << 24) | 0x605050,
                material,
            );
        }
    }
}

impl Cloud10 {
    pub(super) fn draw_smoke(&self, view: &mut View) {
        Cloud {
            point: &self.point,
            radius: &self.radius,
            tile: &self.tile,
            alpha: &self.alpha,
            phase: &self.phase,
            life: &self.life,
        }
        .draw(view, Style::GunSmoke)
    }
}

fn trail(view: &mut View, point: Vector, r: f32, tile: i16, alpha: u8, top: f32) {
    let left = u(tile);
    let vertices = std::array::from_fn(|i| Vertex {
        x: [r, 0., 0., -r][i],
        y: [0., r, -r, 0.][i],
        u: [left, left + 31. / 256.][i % 2],
        v: [top, top + 31.][i / 2] / 256.,
    });
    view.billboard(
        Vec3::from_slice(&point),
        vertices,
        (u32::from(alpha) << 24) | 0x606060,
        Material::Add(6),
    );
}

impl Cloud5 {
    pub(super) fn draw_trail(&self, view: &mut View) {
        for i in 0..5 {
            if self.phase[i] != 0 && self.alpha[i] != 0 {
                trail(
                    view,
                    self.point[i],
                    self.radius[i],
                    self.tile[i],
                    self.alpha[i],
                    96.5,
                );
            }
        }
    }
}

impl SmokeTrail {
    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..20 {
            if self.phase[i] != 0 && self.alpha[i] != 0 {
                trail(
                    view,
                    self.point[i],
                    self.radius[i],
                    self.tile[i],
                    self.alpha[i] / 2,
                    32.5,
                );
            }
        }
    }
}

impl Sparks {
    pub(super) fn draw(&self, view: &mut View) {
        let (depth, rejected) = view.test_point([0., 0., 0., 1.]);
        if rejected {
            return;
        }
        let start = view.solid_header(tag::LINES_ADD, depth);
        for i in 0..10 {
            let [x, y, z, _] = self.point[i];
            let [a, b, c, _] = self.anchor[i];
            view.words.extend([
                x.to_bits(),
                (-y).to_bits(),
                z.to_bits(),
                0x20ff9000,
                a.to_bits(),
                (-b).to_bits(),
                c.to_bits(),
                0x80ff9000,
            ]);
        }
        view.words.push(10);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

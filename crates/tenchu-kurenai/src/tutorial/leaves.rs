//! The selector's Momiji task shares the gameplay RNG.
use crate::{
    math::wrap,
    motion::{product, transform},
    random::Random,
};
use glam::{Vec2, Vec4};
use std::f32::consts::PI;
use tenchu_assets::kurenai::{
    tutorial::COMMON,
    ui::{Blend, Quad},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Leaves(Vec<Leaf>);

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Leaf {
    delay: i32,
    position: Vec2,
    velocity: Vec2,
    angle: Vec2,
    spin: Vec2,
    scale: f32,
}

impl Leaves {
    pub(super) fn tick(
        &mut self,
        rng: &mut Random,
        timer: &mut impl FnMut() -> u16,
        quads: &mut Vec<Quad>,
    ) {
        if self.0.is_empty() {
            self.0.resize_with(60, || Leaf {
                delay: rng.integer(180, timer()) + 1,
                ..Default::default()
            });
            return;
        }
        for leaf in &mut self.0 {
            let mut next = || rng.fraction(timer());
            if leaf.delay > 0 {
                leaf.delay -= 1;
                if leaf.delay == 0 {
                    leaf.position = Vec2::new(128. * next() - 64., -20. * next() - 10.);
                    leaf.velocity = Vec2::new(0.3 + 1.5 * next(), 0.5 + next());
                    leaf.angle = Vec2::new(0., PI * (2. * next()));
                    leaf.spin = Vec2::new(
                        2. * ((PI / 180.) * (next() - 0.5)),
                        4. * ((PI / 180.) * (next() - 0.5)),
                    );
                    leaf.scale = 1. + 1.5 * next();
                }
                continue;
            }
            leaf.position += leaf.velocity;
            leaf.velocity.y += 0.004;
            leaf.velocity.x += 0.02 * next();
            if leaf.position.x > 640. || leaf.position.y > 576. {
                leaf.delay = rng.integer(60, timer());
                continue;
            }
            leaf.angle = (leaf.angle + leaf.spin).map(wrap);
            quads.push(leaf.quad());
        }
    }
}

impl Leaf {
    fn quad(&self) -> Quad {
        let mut mat = product(
            crate::math::rotation::z(self.angle.y),
            crate::math::rotation::y(self.angle.x),
        );
        mat.w_axis = self.position.extend(0.).extend(1.);
        mat.x_axis *= self.scale;
        mat.y_axis *= self.scale;
        let mut q = Quad::rect(
            COMMON + 5,
            [-7., -7., 7., 7.],
            [0.5, 0.5, 63., 63.],
            [128; 4],
            Blend::Alpha,
        );
        for [x, y] in &mut q.xy {
            let corner = transform(mat, Vec4::new(*x, *y, 0., 1.));
            *x = ((corner.x * 0.8 + 1792.) * 16.).trunc() / 16. - 1792.;
            *y = ((corner.y * 0.5 + 1936.) * 16.).trunc() / 16. - 1936.;
        }
        q
    }
}

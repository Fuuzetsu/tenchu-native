//! Six apparitions share the cut clock but pick independent floor tiles.
//! The rim traces the same sixteen segments twice, then closes the strip.
use super::schedule;
use crate::{
    effects::{Frame, Material, Point, Vertex, View, tag},
    host::{Host, Memory, op},
    math::{self, wrap},
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cloud {
    radius: f32,
    speed: f32,
    size: f32,
    angle: f32,
    spin: f32,
    alpha: u8,
    active: u8,
    pad: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Appearance {
    origin: Vec3,
    life: i16,
    cut: i16,
    cloud: [Cloud; 20],
}

pub(crate) fn group<S>(host: &mut Host<S>, ram: &mut Memory<'_>, cut: i16) -> Result<()> {
    for [x, z] in [
        [6096.6465, -4413.132],
        [6022.489, -4319.958],
        [5845.6987, -4265.0503],
        [5898.795, -4453.4126],
        [5817.479, -4491.1377],
        [5979.8833, -4600.851],
    ] {
        let id = schedule(host, ram, *b"appe", 592, op::StepAppear, op::DrawAppear)?;
        let effect = Appearance {
            origin: Vec3::new(x, -1200., z),
            life: 400,
            cut,
            ..Appearance::zeroed()
        };
        ram.write(id + 32, bytes_of(&effect))?;
    }
    Ok(())
}

impl Cloud {
    fn step(&mut self, rng: &mut Random) {
        if self.active == 0 {
            self.angle = (rng.unit() - 0.5) * TAU;
            self.radius = rng.unit() * 140. + 100.;
            self.spin = -0.062_831_86;
            self.speed = -(rng.unit() * 5. + 5.);
            self.size = rng.unit() * 20. + 20.;
            self.alpha = 0;
            self.active = 1;
        } else {
            self.spin *= 0.96;
            self.angle = wrap(self.angle + self.spin);
            self.radius += self.speed;
            if self.radius > 30. {
                if self.alpha < 200 {
                    self.alpha += 4;
                }
            } else if self.alpha >= 10 {
                self.alpha -= 10;
                self.size += 0.4;
            }
            if self.radius < 10. {
                self.active = 0;
            }
        }
    }
}
impl Appearance {
    fn draw(&self, view: &mut View, rng: &mut Random) {
        let p = self.origin;
        let mut world = math::IDENTITY;
        world[3] = [p.x, -p.y, p.z, 1.];
        let u = rng.below(4) as f32 * 0.125;
        let (z, out) = view.test_point(world[3]);
        if !out {
            let alpha = if self.life >= 399 {
                0
            } else {
                120 + ((398 - self.life) % 30) * 2
            };
            let points = [0, 1, 2, 3].map(|i| Point {
                position: [[-150., 150.][i % 2], p.y - 1., [-150., 150.][i / 2]],
                color: (alpha as u32) << 24,
                uv: [[u, u + 0.125][i % 2], [0., 0.125][i / 2]],
            });
            view.enqueue(z, Material::Alpha(6), world, points);
        }
        let start = view.header(0., tag::STRIP, Some(2), world);
        for j in 0..33 {
            let a = wrap(j as f32 * TAU / 16.);
            let spin = wrap((j % 16 - (self.life + 1) / 2) as f32 / PI).sin();
            let height = if self.life == 399 {
                spin * 50. - 120.
            } else {
                spin * 30. - 100.
            };
            for (y, v, color) in [(-0., 127.5, 0xa0000000), (-height, 64.5, 0)] {
                let point = Point {
                    position: [a.sin() * 80., y, a.cos() * 80.],
                    color,
                    uv: [((j % 2) as f32 * 31. + 192.5) / 256., v / 256.],
                };
                view.words
                    .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&point)));
            }
        }
        view.words.push(66);
        view.words[start] = (view.words.len() - start) as u32;
        for c in &self.cloud {
            if c.active == 0 || c.alpha == 0 {
                continue;
            }
            let point = Vec3::new(c.angle.sin() * c.radius, -10., c.angle.cos() * c.radius) + p;
            view.billboard(
                point,
                Vertex::square(c.size, [0.5, 224.5, 31.5, 255.5].map(|x| x / 256.)),
                (c.alpha as u32 >> 1) << 24,
                Material::Add(6),
            );
        }
    }
}
pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    frame: Frame,
    end: bool,
    advance: bool,
) -> Result<()> {
    let mut effect = ram.read::<Appearance>(id + 32)?;
    if advance {
        if end || effect.life == 0 || effect.cut != ram.read::<i16>(host.sky_data.cut)? {
            return Tasks::destroy(ram, id);
        }
        for cloud in &mut effect.cloud {
            cloud.step(&mut host.rng);
        }
        effect.life -= 1;
        ram.write(id + 32, bytes_of(&effect))?;
    }
    frame.primary(ram, |v| effect.draw(v, &mut host.rng))
}

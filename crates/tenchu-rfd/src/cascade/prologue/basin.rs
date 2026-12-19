//! The prologue simulates all particles but submits only the first half of each pool.
use super::{Droplet, POOL};
use crate::{
    effects::{Material, View},
    math::wrap,
    random::Random,
};
use glam::Vec3;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Cloud {
    droplet: Droplet,
    radius: f32,
    angle: f32,
    spin: f32,
}

#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Mist,
    Haze,
    Foam,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(in crate::cascade) struct Basin {
    mist: Vec<Cloud>,
    haze: Vec<Cloud>,
    foam: Vec<Cloud>,
    pub ending: bool,
}

impl Default for Basin {
    fn default() -> Self {
        Self {
            mist: vec![Cloud::default(); 200],
            haze: vec![Cloud::default(); 600],
            foam: vec![Cloud::default(); 100],
            ending: false,
        }
    }
}

impl Cloud {
    fn tick(&mut self, kind: Kind, rng: &mut Random) {
        let d = &mut self.droplet;
        if !d.active {
            let (span, height) = match kind {
                Kind::Mist => (3000., 300.),
                Kind::Haze => (8000., 400.),
                Kind::Foam => (900., 0.),
            };
            d.p = POOL + Vec3::new((rng.unit() - 0.5) * span, height, (rng.unit() - 0.5) * span);
            let dx = POOL.x - d.p.x;
            let dz = POOL.z - d.p.z;
            let squared = dx * dx + dz * dz;
            match kind {
                Kind::Mist => {
                    self.radius = squared.sqrt();
                    if self.radius > 1600. {
                        return;
                    }
                    d.v = Vec3::new(0., -rng.unit() * 5. - 3., 0.);
                    d.size = rng.unit() * 200. + 200.;
                    d.timer = rng.below(400) as u16;
                }
                Kind::Haze => {
                    self.radius = squared.sqrt();
                    if self.radius > 4200. {
                        return;
                    }
                    d.v = Vec3::new(rng.unit() - 0.5, -rng.unit() * 2. - 1., rng.unit() - 0.5);
                    self.angle = (rng.unit() - 0.5) * std::f32::consts::TAU;
                    self.spin = (rng.unit() - 0.5) * 0.01;
                    d.size = rng.unit() * 100. + 500.;
                    d.timer = rng.below(1600) as u16;
                }
                Kind::Foam => {
                    if squared > 360000. {
                        return;
                    }
                    d.v = Vec3::new(0., -rng.unit() * 3. - 3., 0.);
                    d.size = rng.unit() * 200. + 300.;
                    d.timer = rng.below(80) as u16;
                }
            }
            d.active = true;
            return;
        }
        if kind == Kind::Foam {
            d.v.y += 0.5;
        }
        d.p += d.v;
        if kind == Kind::Haze {
            self.angle = wrap(self.angle + self.spin);
            d.size += 0.5;
        } else {
            d.size -= 0.1;
        }
        if d.timer != 0 {
            d.timer -= 1;
        } else {
            d.active = false;
        }
        let t = f32::from(d.timer);
        d.alpha = match kind {
            Kind::Mist => (t / 5. * ((1800. - self.radius) / 1800.)) as u8,
            Kind::Haze => (t / 16. * ((4400. - self.radius) / 4400.)) as u8,
            Kind::Foam => (d.timer / 4) as u8,
        };
    }

    fn draw(&self, kind: Kind, view: &mut View, i: usize, cut: i32) {
        let d = &self.droplet;
        if !d.visible() {
            return;
        }
        let a = u32::from(d.alpha) << 24;
        if kind == Kind::Foam {
            if cut >= 9 && d.p.y > 15080. {
                return;
            }
            // The right U coordinate starts at the top V coordinate.
            let u = (i % 4 * 32) as f32 + 0.5;
            let vertices = d.square([u, 192.5, 223.5, 223.5]);
            view.billboard(d.p, vertices, a | 0x646464, Material::Add(6));
            return;
        }
        if cut >= 9 && (d.p.z < -6500. || d.p.y < 13700. || kind == Kind::Haze && d.p.z > -4200.) {
            return;
        }
        if (cut == 2 || cut >= 9) && !i.is_multiple_of(2) {
            return;
        }
        let v = (i % 3 * 64) as f32 + 0.5;
        let (vertices, color) = if kind == Kind::Mist {
            (d.square([80.5, v, 143.5, v + 63.5]), 0x666678)
        } else {
            let s = self.angle.sin() * d.size;
            let c = self.angle.cos() * d.size;
            let mut vertices = d.square([80.5, v, 143.5, v + 63.]);
            for (p, [x, y]) in vertices
                .iter_mut()
                .zip([[-s, -c], [c, -s], [-c, s], [s, c]])
            {
                p.x = x;
                p.y = y;
            }
            (vertices, 0x646464)
        };
        view.billboard(d.p, vertices, a | color, Material::Add(235));
    }
}

impl Basin {
    pub(in crate::cascade) fn run(
        &mut self,
        view: &mut View,
        cut: i32,
        advance: bool,
        rng: &mut Random,
    ) {
        for (kind, pool) in [
            (Kind::Mist, &mut self.mist),
            (Kind::Haze, &mut self.haze),
            (Kind::Foam, &mut self.foam),
        ] {
            if advance {
                for particle in pool.iter_mut() {
                    particle.tick(kind, rng);
                }
            }
            if (kind == Kind::Mist && cut == 2) || (kind == Kind::Foam && self.ending) {
                continue;
            }
            for (i, particle) in pool[..pool.len() / 2].iter().enumerate() {
                particle.draw(kind, view, i, cut);
            }
        }
    }
}

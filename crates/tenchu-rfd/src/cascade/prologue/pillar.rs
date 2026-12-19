use super::Droplet;
use crate::{
    effects::{Material, View},
    random::Random,
};
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Jet {
    drop: Droplet,
    base: Vec3,
}

impl Jet {
    fn tick(&mut self, origin: Vec3, life: u8, rng: &mut Random) {
        let d = &mut self.drop;
        if !d.active {
            let range = rng.unit() * 200.;
            let angle = (rng.unit() - 0.5) * TAU;
            self.base = Vec3::new(angle.sin() * range, 50., angle.cos() * range) + origin;
            d.p = self.base;
            d.v = Vec3::new(0., -(400. - range) * 0.07, 0.);
            d.tile = rng.below(4) as u8;
            d.size = rng.unit() * 20. + 60.;
            d.timer = rng.below(50) as u16;
            d.active = true;
        } else {
            if d.v.y < -0.6 {
                d.v.y += 0.6;
            }
            d.p += d.v;
            d.p.y -= 4.;
            d.size += 2.;
            d.alpha = (d.timer * 2) as u8;
            if d.timer != 0 {
                d.timer -= 1;
            } else if life > 50 {
                d.active = false;
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let d = &self.drop;
        if !d.visible() {
            return;
        }
        let mid = (d.p + self.base) * 0.5;
        let mut vertices = d.square([80.5, 0.5, 143.5, 63.5]);
        for (i, v) in vertices.iter_mut().enumerate() {
            let point = if i < 2 { d.p } else { self.base };
            v.y += (mid.y - point.y) * 2.;
        }
        let color = (u32::from(d.alpha) << 24) | 0x808080;
        view.offset_billboard(mid, vertices, color, Material::Add(235));
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(in crate::cascade) struct Pillar {
    pub life: u8,
    jets: Vec<Jet>,
    spray: Vec<Droplet>,
}

impl Default for Pillar {
    fn default() -> Self {
        Self {
            life: 80,
            jets: vec![Jet::default(); 32],
            spray: vec![Droplet::default(); 32],
        }
    }
}

impl Pillar {
    pub(in crate::cascade) fn tick(&mut self, origin: Vec3, rng: &mut Random) {
        for jet in &mut self.jets {
            jet.tick(origin, self.life, rng);
        }
        for d in &mut self.spray {
            if !d.active {
                let drift = Vec3::new((rng.unit() - 0.5) * 200., 0., (rng.unit() - 0.5) * 200.);
                d.p = origin + drift;
                d.v = drift * 0.1;
                d.v.y -= (rng.unit() + 0.5) * 4.;
                d.tile = rng.below(4) as u8;
                d.size = rng.unit() * 30. + 30.;
                d.timer = rng.below(60) as u16;
                d.active = true;
            } else {
                d.v.y += 0.2;
                d.p += d.v;
                if d.timer.is_multiple_of(15) && d.tile < 3 {
                    d.tile += 1;
                }
                d.size += 1.;
                d.alpha = (d.timer * 2) as u8;
                if d.timer != 0 {
                    d.timer -= 1;
                } else if self.life >= 60 {
                    d.active = false;
                }
            }
        }
        self.life -= 1;
    }

    pub(in crate::cascade) fn draw(&self, view: &mut View) {
        for jet in &self.jets {
            jet.draw(view);
        }
        for d in self.spray.iter().filter(|d| d.visible()) {
            let color = (u32::from(d.alpha) << 25) | 0x808080;
            view.billboard(d.p, d.tile(), color, Material::Add(4));
        }
    }
}

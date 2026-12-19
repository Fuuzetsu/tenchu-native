//! Echigoya's two emitters share a temporary draw vector. The point
//! packets reuse its depth, even after a rejected puff or point.
use super::{Material, Vertex, View, tag};
use crate::{
    math::{self, IDENTITY},
    random::Random,
};
use glam::Vec3;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Particle {
    p: Vec3,
    speed: f32,
    life: u8,
    tile: u8,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Dust {
    puffs: [Particle; 4],
    points: [Particle; 4],
    puff_timer: u8,
    point_timer: u8,
}

impl Dust {
    pub fn tick(&mut self, site: Vec3, rng: &mut Random) {
        self.puff_timer += 1;
        if self.puff_timer > 60 {
            self.puff_timer = 0;
            if let Some(p) = self.puffs.iter_mut().find(|p| p.life == 0) {
                p.life = 180;
                p.p = site;
                p.speed = rng.below(8) as f32 * 0.1 + 0.5;
                p.tile = rng.below(4) as u8;
            }
        }
        self.point_timer += 1;
        if self.point_timer > 10 {
            self.point_timer = 0;
            if let Some(p) = self.points.iter_mut().find(|p| p.life == 0) {
                p.life = 60;
                p.p = site;
                p.p.x += rng.below(100) as f32 - 50.;
                p.p.z += rng.below(100) as f32 - 50.;
                p.speed = rng.below(30) as f32 * 0.1 + 2.;
            }
        }
        for p in self.puffs.iter_mut().chain(&mut self.points) {
            if p.life != 0 {
                p.life -= 1;
                p.p.y += p.speed;
            }
        }
    }

    pub fn draw(&self, view: &mut View, test: &mut [f32; 4]) {
        for p in self.puffs.iter().filter(|p| p.life != 0) {
            let age = 180 - p.life;
            let radius = f32::from(age) * 0.5 + 50.;
            let u = f32::from(p.tile) * 32. + 0.5;
            let quads = Vertex::square(radius, [u, 224.5, u + 31., 255.5].map(|n| n / 256.));
            let color = u32::from(age.min(p.life)) << 24 | 0x050505;
            *test = [0., 0., 0., 1.];
            view.project_card(p.p, quads, color, Material::Add(6), false, test);
        }
        // The submitted stride is 24 even though each point writes four words.
        let start = view.header(test[2], tag::POINTS, None, IDENTITY);
        let mut count = 0;
        for p in self.points.iter().filter(|p| p.life != 0) {
            let [x, y, z] = p.p.to_array();
            *test = math::transform(&view.camera, [x, -y, z, test[3]]);
            if view.reject(*test) {
                continue;
            }
            let age = 60 - p.life;
            let alpha = if age < 20 { age } else { 60 };
            let color = u32::from(alpha) << 24 | 0x808020;
            view.words
                .extend([x.to_bits(), (-y).to_bits(), z.to_bits(), color]);
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

#[test]
fn new_puff_moves_immediately_and_hands_depth_to_the_points() {
    let mut group = Dust::default();
    let mut rng = Random(4);
    let mut view = View::new(IDENTITY, IDENTITY);
    let site = Vec3::new(0., 0., 0.5);
    for _ in 0..60 {
        group.tick(site, &mut rng);
    }
    let mut test = [0.; 4];
    group.draw(&mut view, &mut test);
    assert_eq!(test[3], 0.);
    group.tick(site, &mut rng);
    group.draw(&mut view, &mut test);
    assert_eq!(test[3], 1.);
    assert!(group.puffs[0].p.y > 0.);
    let point_offset = *view.offsets.last().unwrap() as usize;
    assert_eq!(f32::from_bits(view.words[point_offset + 2]), 0.5);
}

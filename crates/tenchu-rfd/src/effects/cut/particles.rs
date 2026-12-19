use crate::{
    collision::Stage,
    effects::{Material, Vertex, View},
    random::Random,
    terrain::Terrain,
};
use glam::Vec3;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Sprite {
    point: Vec3,
    velocity: Vec3,
    radius: f32,
    alpha: u8,
    tile: u8,
    life: i16,
    active: bool,
}

fn scatter(rng: &mut Random, offset: f32, size: f32) -> Vec3 {
    Vec3::new(rng.unit() - 0.5, rng.unit() - offset, rng.unit() - 0.5) * size
}

impl Sprite {
    fn spawn(&mut self, life: i16) {
        self.life = life;
        self.alpha = 0;
        self.active = true;
    }

    fn countdown(&mut self, renew: bool) {
        if self.life != 0 {
            self.life -= 1;
        } else if renew {
            self.active = false;
        }
    }

    fn cycle(&mut self, period: i16) {
        if self.life % period == 0 {
            self.tile = (self.tile + 1) & 3;
        }
    }

    pub fn aura(&mut self, rng: &mut Random, center: Vec3, wind: Option<Vec3>, time: i16) {
        if !self.active {
            self.point = scatter(rng, 0.5, 30.) + center;
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 2.,
                -rng.unit() - 0.5,
                (rng.unit() - 0.5) * 2.,
            );
            self.tile = rng.below(4) as u8;
            self.radius = rng.unit() * 10. + 10.;
            self.spawn(rng.below(60) as i16);
        } else {
            self.velocity.y -= 0.01;
            if let Some(wind) = wind {
                self.point += wind;
            }
            self.point += self.velocity;
            self.radius += 1.;
            self.alpha = (self.life * 2) as u8;
            self.countdown(time > 60);
        }
    }

    pub fn flame(&mut self, rng: &mut Random, center: Vec3, time: i16) {
        if !self.active {
            let delta = scatter(rng, 0.7, 20.);
            self.point = center + delta;
            self.velocity = delta * 0.03;
            self.tile = rng.below(4) as u8;
            self.radius = rng.unit() * 20. + 20.;
            self.spawn(rng.below(30) as i16);
        } else {
            self.velocity.y -= 0.1;
            self.point += self.velocity;
            self.cycle(6);
            self.radius -= 1.;
            self.alpha = (self.life * 3) as u8;
            self.countdown(time >= 30);
        }
    }

    pub fn moth(&mut self, rng: &mut Random, center: Vec3, wind: Option<Vec3>) {
        if !self.active {
            let delta = scatter(rng, 0.8, 1.);
            self.point = center + delta;
            self.velocity = delta * 0.2;
            self.tile = rng.below(4) as u8;
            self.radius = 1.5;
            self.spawn(rng.below(20) as i16);
        } else {
            self.velocity *= 0.95;
            self.velocity.y -= 0.02;
            self.point += self.velocity;
            if let Some(wind) = wind {
                self.point += wind * 0.1;
            }
            self.cycle(6);
            self.radius -= 0.05;
            self.alpha = (self.life * 8) as u8;
            self.countdown(true);
        }
    }

    pub fn curse(&mut self, rng: &mut Random, base: Vec3, span: Vec3, time: u8) {
        if !self.active {
            self.point = base + span * rng.unit();
            self.point += scatter(rng, 0.8, 10.);
            self.velocity = Vec3::new(0., rng.unit() * 0.3, 0.);
            self.tile = rng.below(4) as u8;
            self.radius = rng.unit() * 8. + 8.;
            self.spawn(rng.below(40) as i16);
        } else {
            self.velocity.y += 0.02;
            self.point += self.velocity;
            self.cycle(10);
            self.radius += 0.1;
            self.alpha = if self.alpha < time * 3 {
                self.alpha + 3
            } else {
                time * 3
            };
            self.countdown(true);
        }
    }

    pub fn dust(
        &mut self,
        rng: &mut Random,
        center: Vec3,
        wind: Option<Vec3>,
        time: i16,
        stage: &mut Stage,
        terrain: &Terrain,
    ) -> Option<u32> {
        if !self.active {
            self.point = center
                + Vec3::new(
                    (rng.unit() - 0.5) * 1200.,
                    (rng.unit() - 1.) * 40.,
                    (rng.unit() - 0.5) * 1200.,
                );
            let (floor, index) = stage.effect_clearance(terrain, self.point, 1.);
            self.point.y = floor - rng.unit() * 50.;
            self.velocity = Vec3::new((rng.unit() - 0.5) * 0.7, -0.02, (rng.unit() - 0.5) * 0.7);
            self.tile = rng.below(4) as u8;
            self.radius = rng.unit() * 90. + 60.;
            self.spawn((rng.below(300) as i16 + 300).min(time));
            return index;
        }
        self.point += self.velocity;
        if let Some(wind) = wind {
            self.point += wind * 0.2;
        }
        self.radius += (rng.unit() - 0.5) * 0.2;
        let delta = center - self.point;
        let alpha = ((2400. - delta.length()) / 2400. * 80.) as i32 as i16;
        if i16::from(self.alpha) < alpha {
            self.alpha += 1;
        } else {
            self.alpha = alpha as u8;
        }
        // This compares lifetime with the distance target, even while fading in.
        if self.life / 4 < alpha {
            self.alpha = (self.life / 4) as u8;
        }
        self.countdown(time >= 300);
        if (delta.x * delta.x + delta.z * delta.z).sqrt() > 1200. {
            self.active = false;
        }
        None
    }

    pub fn draw(&self, view: &mut View, all: bool, row: f32, tint: u32, material: Material) {
        if !all && (!self.active || self.life == 0) {
            return;
        }
        let left = f32::from(self.tile) * 32.;
        let uv = [left + 0.5, row + 0.5, left + 31.5, row + 31.5].map(|n| n / 256.);
        view.billboard(
            self.point,
            Vertex::square(self.radius, uv),
            u32::from(self.alpha) << 24 | tint,
            material,
        );
    }
}

#[test]
fn short_dust_lifetime_overrides_the_distance_fade_on_its_first_visible_tick() {
    let mut sprite = Sprite {
        active: true,
        life: 56,
        ..Default::default()
    };
    sprite.dust(
        &mut Random(15),
        Vec3::ZERO,
        None,
        56,
        &mut Stage::default(),
        &Terrain::default(),
    );
    assert_eq!((sprite.life, sprite.alpha), (55, 14));
}

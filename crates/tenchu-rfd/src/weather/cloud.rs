use super::*;

// Mist, haze and steam share a four-tile billboard, with different
// lifetimes and different rules for when a particle can be seen.
#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Vapor {
    p: Vec3,
    velocity: Vec3,
    radius: f32,
    tile: i32,
    alpha: u8,
    life: u16,
    active: bool,
}

impl Vapor {
    fn age(&mut self) {
        if self.life == 0 {
            self.active = false;
        } else {
            self.life -= 1;
        }
    }

    fn draw(&self, view: &mut View, v: f32, color: u32, material: Material) {
        let u = (self.tile as f32 * 32. + 0.5) / 256.;
        let v = v / 256.;
        let vertices = Vertex::square(self.radius, [u, v, u + 31. / 256., v + 31. / 256.]);
        view.billboard(self.p, vertices, color, material);
    }

    pub fn mist(
        &mut self,
        center: Vec3,
        castle: bool,
        wind: Option<Vec3>,
        rng: &mut Random,
        ground: &mut impl FnMut(Vec3) -> f32,
    ) {
        if !self.active {
            self.p = scatter(center, 1200., rng);
            self.p.y = ground(self.p) - rng.unit() * 50.;
            let speed = if castle { 0.7 } else { 1.5 };
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * speed,
                -0.01,
                (rng.unit() - 0.5) * speed,
            );
            self.tile = rng.below(4);
            self.radius = rng.unit() * 90. + 90.;
            self.alpha = 0;
            self.life = rng.below(600) as u16 + 600;
            self.active = true;
            return;
        }
        self.p += self.velocity;
        if let Some(wind) = wind {
            self.p += wind;
        }
        self.radius += (rng.unit() - 0.5) * 0.2;
        let delta = center - self.p;
        let alpha = ((1200. - delta.length()) / 1200. * 20.) as u8;
        self.alpha = (self.alpha + 1).min(alpha);
        if self.life / 4 < u16::from(alpha) {
            self.alpha = (self.life / 4) as u8;
        }
        self.age();
        if (delta.x * delta.x + delta.z * delta.z).sqrt() > 1200. {
            self.active = false;
        }
    }

    pub fn haze(&mut self, center: Vec3, wind: Option<Vec3>, rng: &mut Random) {
        if !self.active {
            self.p = scatter(center, 384., rng);
            self.p.y += (rng.unit() - 0.5) * 384.;
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 2.,
                rng.unit() - 0.5,
                (rng.unit() - 0.5) * 2.,
            );
            self.tile = rng.below(4);
            self.radius = 150.;
            self.alpha = 0;
            self.life = rng.below(200) as u16;
            self.active = true;
            return;
        }
        if let Some(wind) = wind {
            self.p += wind;
        }
        self.p += self.velocity;
        if self.p.distance_squared(center) < 57600. {
            let limit = (self.life / 10) as u8;
            if self.alpha < limit {
                if self.life.is_multiple_of(10) {
                    self.alpha += 1;
                }
            } else {
                self.alpha = limit;
            }
        } else if self.alpha != 0 {
            self.alpha -= 1;
        } else {
            self.active = false;
        }
        self.age();
    }

    pub fn steam(&mut self, wind: Option<Vec3>, rng: &mut Random) {
        if !self.active {
            self.p = Vec3::new(
                rng.unit() * 1200. + 7050.,
                -759.,
                rng.unit() * 1350. - 23850.,
            );
            self.velocity = Vec3::ZERO;
            self.radius = rng.unit() * 100. + 120.;
            self.tile = rng.below(4);
            self.life = rng.below(64) as u16 + 64;
            self.alpha = self.life as u8;
            self.active = true;
            return;
        }
        self.velocity.y -= 0.05;
        self.p += self.velocity;
        if let Some(wind) = wind {
            self.p += wind * 0.5;
        }
        self.alpha = self.alpha.saturating_sub(1);
        self.age();
    }
}

pub(super) fn draw_mist(layer: &[Vapor; 48], view: &mut View, stage: i32, center: Vec3) {
    if stage == 7
        && (-500. ..500.).contains(&center.x)
        && (-1000. ..0.).contains(&center.y)
        && (-500. ..500.).contains(&center.z)
    {
        return;
    }
    let count = if matches!(crate::rain::region(5, stage, center), 2 | 4) {
        24
    } else {
        48
    };
    let (rgb, material) = if stage == 7 {
        (0x5a5046, Material::Alpha(6))
    } else {
        (0x32281e, Material::Add(6))
    };
    for v in &layer[..count] {
        if v.life != 0 && v.alpha != 0 {
            v.draw(view, 192.5, (u32::from(v.alpha / 2) << 24) | rgb, material);
        }
    }
}

pub(super) fn draw_haze(layer: &[Vapor; 32], view: &mut View) {
    for v in layer {
        if v.active && v.alpha != 0 && v.life != 0 {
            v.draw(
                view,
                0.5,
                (u32::from(v.alpha) << 24) | 0x5a5a6e,
                Material::Alpha(6),
            );
        }
    }
}

pub(super) const POOL: Vec3 = Vec3::new(7050., -889., -23850.);

pub(super) fn draw_steam(layer: &[Vapor; 200], view: &mut View) {
    // The pool updates all 200 slots but submits only the first hundred.
    for v in &layer[..100] {
        if v.active {
            v.draw(
                view,
                0.5,
                (u32::from(v.alpha / 2) << 24) | 0x303030,
                Material::Add(6),
            );
        }
    }
}

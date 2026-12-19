use super::*;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Puff {
    y: f32,
    radius: f32,
    growth: f32,
    size: f32,
    alpha: u8,
    velocity: f32,
    angle: f32,
    spin: f32,
    delay: i16,
    active: bool,
}

impl Puff {
    pub(super) fn step(&mut self, rng: &mut Random) {
        if !self.active {
            self.angle = (rng.unit() - 0.5) * TAU;
            self.y = (rng.unit() - 0.5) * 50.;
            self.radius = rng.unit() * 40.;
            self.spin = -FRAC_PI_4;
            self.velocity = rng.unit() * -10. - 1.;
            self.growth = rng.unit() * 5. + 0.2;
            self.size = rng.unit() * 20. + 20.;
            // A fresh roll on each update, even if the previous delay was positive.
            self.delay = rng.below(30) as i16;
            self.alpha = 120 - self.delay as u8;
            if self.delay == 0 {
                self.delay = 60;
                self.active = true;
            } else {
                self.delay -= 1;
            }
            return;
        }
        self.spin *= 0.94;
        self.velocity *= 0.98;
        self.growth *= 0.99;
        self.angle = wrap(self.angle + self.spin);
        self.y += self.velocity;
        self.radius += self.growth;
        if self.delay != 0 {
            self.delay -= 1;
        } else {
            self.alpha = self.alpha.saturating_sub(1);
        }
        self.size += 2.;
    }

    pub(super) fn draw(&self, view: &mut View, origin: Vec3) {
        if !self.active || self.alpha == 0 {
            return;
        }
        let offset = Vec3::new(
            self.angle.sin() * self.radius,
            self.y,
            self.angle.cos() * self.radius,
        );
        view.billboard(
            offset + origin,
            Vertex::square(self.size, [0.5, 224.5, 31.5, 255.5].map(|n| n / 256.)),
            (u32::from(self.alpha / 3 * 2) << 24) | 0x252d2d,
            Material::Add(6),
        );
    }
}

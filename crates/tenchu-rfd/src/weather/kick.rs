use super::*;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Particle {
    p: Vec3,
    velocity: Vec3,
    tile: i32,
    size: f32,
    alpha: u8,
    life: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Kind {
    Fine,
    Spread,
    Normal,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    center: Vec3,
    kind: Kind,
    drops: [Particle; 4],
    pub started: bool,
}

impl Spray {
    pub fn new(center: Vec3, kind: Kind) -> Self {
        Self {
            center,
            kind,
            drops: [Particle::default(); 4],
            started: false,
        }
    }

    pub fn start(&mut self, rng: &mut Random) {
        let fine = matches!(self.kind, Kind::Fine);
        for s in &mut self.drops {
            s.p = scatter(self.center, if fine { 5. } else { 40. }, rng);
            let delta = s.p - self.center;
            let (mut velocity, y) = match self.kind {
                Kind::Fine => (delta * 0.5, -3.),
                Kind::Spread => (delta * 0.2, -4.5),
                Kind::Normal => (normalize(delta) * 2., -5.),
            };
            velocity.y = y;
            s.velocity = velocity;
            s.tile = rng.below(4);
            s.size = rng.unit() * 4. + if fine { 12. } else { 16. };
            s.alpha = 165;
        }
        self.drops[0].life = 45;
        for s in &mut self.drops[1..] {
            s.life = rng.below(10) as u8 + 45;
        }
        self.started = true;
    }

    pub fn tick(&mut self) -> bool {
        let fine = matches!(self.kind, Kind::Fine);
        for s in &mut self.drops {
            s.velocity.y += 0.2;
            s.p += s.velocity;
            if !fine {
                s.velocity *= 0.91;
            }
            if s.life.is_multiple_of(10) {
                s.tile = (s.tile + 1) % 4;
            }
            if s.life <= 45 {
                s.size += if fine { 0.3 } else { 0.5 };
                if s.alpha >= 4 {
                    s.alpha -= 4;
                }
            }
            s.life -= 1;
        }
        self.drops[0].life == 0
    }

    pub fn draw(&self, view: &mut View) {
        for s in &self.drops {
            if s.life > 45 {
                continue;
            }
            let u = (s.tile as f32 * 32. + 128.5) / 256.;
            let vertices = Vertex::square(s.size, [u, 128.5 / 256., u + 31.5 / 256., 159.5 / 256.]);
            view.billboard(
                s.p,
                vertices,
                (u32::from(s.alpha / 2) << 24) | 0x202020,
                Material::Add(4),
            );
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Dust {
    center: Vec3,
    drops: [Particle; 6],
    pub life: u8,
}

impl Dust {
    pub fn new(center: Vec3) -> Self {
        Self {
            center,
            drops: [Particle::default(); 6],
            life: 40,
        }
    }

    pub fn start(&mut self, rng: &mut Random) {
        for s in &mut self.drops {
            s.p = scatter(self.center, 5., rng);
            s.velocity = s.p - self.center;
            s.size = 32.;
            s.alpha = 165;
        }
        self.life -= 1;
    }

    pub fn tick(&mut self, wind: Option<Vec3>) {
        for s in &mut self.drops {
            s.velocity.y -= 0.01;
            s.p += s.velocity;
            if let Some(wind) = wind {
                s.p += wind * 2.;
            }
            s.size += 1.;
            if s.alpha >= 4 {
                s.alpha -= 4;
            }
        }
        self.life -= 1;
    }

    pub fn draw(&self, view: &mut View) {
        for s in &self.drops {
            let vertices = Vertex::square(
                s.size,
                [0.5 / 256., 192.5 / 256., 63.5 / 256., 255.5 / 256.],
            );
            view.billboard(
                s.p,
                vertices,
                (u32::from(s.alpha / 2) << 24) | 0x606060,
                Material::Add(4),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_spray_particle_ends_the_task_while_others_are_still_falling() {
        let mut rng = Random(42);
        let mut spray = Spray::new(Vec3::ZERO, Kind::Normal);
        spray.start(&mut rng);
        let p = spray.drops[0].p;
        let velocity = spray.drops[0].velocity;
        assert!(!spray.tick());
        assert_eq!(spray.drops[0].p.y, -4.8);
        assert_eq!(spray.drops[0].p.x, p.x + velocity.x);
        assert_eq!(spray.drops[0].velocity.x, velocity.x * 0.91);
        for _ in 1..44 {
            assert!(!spray.tick());
        }
        assert!(spray.tick());
        assert!(spray.drops[1..].iter().any(|s| s.life != 0));
    }
}

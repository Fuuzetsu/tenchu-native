use super::*;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Flake {
    p: Vec3,
    tile: i32,
    alpha: u8,
    age: i16,
    active: bool,
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Ground {
    p: Vec3,
    velocity: Vec3,
    alpha: u8,
    size: f32,
    age: i16,
    active: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Snowfall {
    #[serde(with = "serde_big_array::BigArray")]
    flakes: [Flake; 120],
    #[serde(with = "serde_big_array::BigArray")]
    points: [Ground; 70],
    mist: [Ground; 20],
}

impl Default for Snowfall {
    fn default() -> Self {
        Self {
            flakes: [Flake::default(); 120],
            points: [Ground::default(); 70],
            mist: [Ground::default(); 20],
        }
    }
}

pub(super) fn region(tables: &Snow, p: Vec3) -> u32 {
    for (i, s) in tables.shelters.iter().enumerate() {
        if p.cmpge(Vec3::from_array(s.min)).all() && p.cmplt(Vec3::from_array(s.max)).all() {
            return match i {
                0 => 4,
                1 => 1,
                2 => 3,
                3..=5 => 2,
                _ => 5,
            };
        }
    }
    0
}

fn falling(p: Vec3) -> bool {
    !((11200. ..14000.).contains(&p.x) && (-11300. ..-7000.).contains(&p.z))
}

impl Flake {
    fn tick(&mut self, center: Vec3, wind: Option<Vec3>, rng: &mut Random) {
        if !self.active {
            self.p = scatter(center, 800., rng);
            self.p.y += (rng.unit() - 0.5) * 800.;
            self.tile = rng.below(4);
            self.alpha = 0;
            self.age = 0;
            self.active = true;
            return;
        }
        if let Some(wind) = wind {
            self.p += wind;
        }
        self.p.y += 2.;
        self.p = scatter(self.p, 0.5, rng);
        self.alpha = self.age.min(20) as u8;
        self.age = self.age.wrapping_add(1);
        if self.p.distance(center) > 500. {
            self.active = false;
        }
    }
}

impl Ground {
    fn tick(
        &mut self,
        center: Vec3,
        mist: bool,
        wind: Option<Vec3>,
        terrain: &Terrain,
        rng: &mut Random,
    ) {
        if !self.active {
            self.p = scatter(center, 640., rng);
            let h = terrain.height(self.p, false).0;
            // findEffectGround writes through the same Y used by the += expression.
            self.p.y = h + f32::from(h <= self.p.y + 5.);
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 0.4,
                if mist { -0.3 } else { rng.unit() - 2. },
                (rng.unit() - 0.5) * 0.4,
            );
            self.alpha = 0;
            if mist {
                self.size = rng.unit() * 50. + 100.;
                self.age = 0;
            } else {
                self.age = rng.below(10) as i16;
            }
            self.active = true;
            return;
        }
        if let Some(wind) = wind {
            self.p += wind * 8.;
        }
        self.p += self.velocity;
        if mist {
            self.size += 1.;
            self.alpha = self.age.min(40 - self.age) as u8;
            self.age += 1;
            if self.age >= 40 || self.p.distance(center) > 400. {
                self.active = false;
            }
        } else {
            self.alpha = (self.age * 11) as u8;
            if matches!(self.age, 7 | 8) {
                self.alpha += 100;
            }
            if self.age == 0 {
                self.active = false;
            } else {
                self.age -= 1;
            }
            if self.p.distance_squared(center) > 160000. {
                self.active = false;
            }
        }
    }
}

impl Snowfall {
    pub fn tick(&mut self, center: Vec3, wind: Option<Vec3>, terrain: &Terrain, rng: &mut Random) {
        if falling(center) {
            for flake in &mut self.flakes {
                flake.tick(center, wind, rng);
            }
            for point in &mut self.points {
                point.tick(center, false, wind, terrain, rng);
            }
        }
        for mist in &mut self.mist {
            mist.tick(center, true, wind, terrain, rng);
        }
    }

    pub fn draw(&self, center: Vec3, tables: &Snow, view: &mut View) {
        if falling(center) {
            for f in &self.flakes {
                if !f.active || region(tables, f.p) != 0 {
                    continue;
                }
                let u = ((f.tile / 2 * 8) as f32 + 128.5) / 256.;
                let vertices = Vertex::square(7., [u, 64.5 / 256., u + 7. / 256., 71.5 / 256.]);
                view.billboard(
                    f.p,
                    vertices,
                    ((u32::from(f.alpha) * 3) << 24) | 0x808080,
                    Material::Add(4),
                );
            }
            view.points(
                self.points
                    .iter()
                    .filter(|s| s.active && region(tables, s.p) == 0)
                    .map(|s| (s.p, ((u32::from(s.alpha) * 2) << 24) | 0x808080)),
            );
        }
        for s in &self.mist {
            if !s.active || region(tables, s.p) != 0 {
                continue;
            }
            let mut vertices = Vertex::square(
                s.size,
                [0.5 / 256., 192.5 / 256., 63.5 / 256., 255.5 / 256.],
            );
            vertices[0].y = 0.;
            vertices[1].x = 0.;
            vertices[2].x = 0.;
            vertices[3].y = 0.;
            view.billboard(
                s.p,
                vertices,
                ((u32::from(s.alpha) * 2) << 24) | 0x808080,
                Material::Add(4),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_the_courtyard_freezes_flakes_and_points_but_not_mist() {
        let mut snow = Snowfall::default();
        let terrain = Terrain::default();
        let mut rng = Random(100);
        let edge = Vec3::new(11200., 0., -11300.);
        snow.tick(edge - Vec3::X, None, &terrain, &mut rng);
        let flake = snow.flakes[0].p;
        let point = snow.points[0].p;
        let mist = snow.mist[0].p;
        snow.tick(edge, Some(Vec3::X), &terrain, &mut rng);
        assert_eq!(snow.flakes[0].p, flake);
        assert_eq!(snow.points[0].p, point);
        assert_ne!(snow.mist[0].p, mist);
    }
}

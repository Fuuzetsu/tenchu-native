use super::*;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Pool {
    pub serial: u32,
    pub origin: Vec3,
    pub life: u16,
    drops: [Drop; 5],
    alpha: u8,
    expanding: u8,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Drop {
    center: Vec3,
    normal: Vec3,
    corners: [Vec3; 4],
    radius: f32,
    growth: f32,
    tile: i32,
}

impl Drop {
    fn place(&mut self) {
        let mut points = [self.center; 4];
        points[0].x += self.radius;
        points[1].z += self.radius;
        points[2].z -= self.radius;
        points[3].x -= self.radius;
        self.corners = points.map(|p| align(p, self.center, self.normal));
    }
}

impl Pool {
    pub fn new(origin: Vec3) -> Self {
        Self {
            origin,
            life: 2600,
            ..Default::default()
        }
    }

    pub fn tick(
        &mut self,
        stage: i32,
        fixed: bool,
        rng: &mut Random,
        mut floor: impl FnMut(Vec3) -> (f32, Vec3),
    ) {
        if self.life == 2600 {
            for drop in &mut self.drops {
                drop.center = self.origin;
                drop.center.x += (-0.5 + rng.unit()) * 60.;
                drop.center.z += (-0.5 + rng.unit()) * 60.;
                if fixed {
                    drop.normal = Vec3::Y;
                } else {
                    let (height, normal) = floor(drop.center);
                    drop.normal = normal;
                    drop.center.y = if height > 0. && height < 10. {
                        0.
                    } else {
                        height
                    };
                    drop.center.y -= 3.;
                    if raised(stage) {
                        drop.center.y -= 2.;
                    }
                }
                drop.radius = rng.unit() * 16. + 10.;
                drop.growth = rng.unit() * 3. + 1.;
                drop.place();
                drop.tile = rng.below(4);
            }
            self.alpha = 100;
            self.expanding = 30;
        } else {
            if self.expanding != 0 {
                self.expanding -= 1;
                for drop in &mut self.drops {
                    drop.radius += drop.growth;
                    drop.growth *= 0.94;
                    drop.place();
                }
            }
            if self.life < 100 {
                self.alpha = self.life as u8;
            }
        }
        self.life -= 1;
    }

    pub fn patches(&self, out: &mut Vec<BloodPatch>) {
        if !(1..2600).contains(&self.life) {
            return;
        }
        out.extend(self.drops.iter().enumerate().map(|(i, drop)| BloodPatch {
            id: super::patch_id(self.serial, i),
            age: 2600 - self.life,
            corners: drop.corners.map(|p| p - Vec3::Y * 5.),
            tile: drop.tile as u8 + 12,
            pool: true,
        }));
    }

    pub fn draw(&self, view: &mut View) {
        for (i, drop) in self.drops.iter().enumerate() {
            let corners = drop.corners.map(|p| Vec3::new(p.x, -(p.y - 5.), p.z));
            let uv = uv(drop.tile);
            let color =
                ((u32::from(self.alpha) * 2) << 24) | if i < 3 { 0x301414 } else { 0x142323 };
            draw(view, corners, uv, color, i < 3);
        }
    }
}

pub(super) fn uv(tile: i32) -> [[f32; 2]; 4] {
    std::array::from_fn(|j| {
        [
            (tile + (j & 1) as i32) as f32 * 0.125,
            if j < 2 { 0.875 } else { 1. },
        ]
    })
}

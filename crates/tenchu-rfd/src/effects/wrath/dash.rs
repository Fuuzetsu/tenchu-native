use super::{Material, Memory, Random, Result, Vec3, View, model, square};
use crate::{effects::tag, weather::scatter};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Dash {
    heads: [Vec3; 10],
    tails: [Vec3; 10],
    previous: Option<Vec3>,
    alpha: u8,
}

impl Dash {
    pub fn advance(&mut self, ram: &Memory<'_>, model: u32, life: &mut u8) -> Result<()> {
        let joints = [11, 12, 14, 16, 18, 19, 22, 23, 26, 27];
        for (p, joint) in self.heads.iter_mut().zip(joints) {
            *p = model::joint(ram, model, joint)?;
        }
        if let Some(previous) = self.previous {
            let delta = (previous - self.heads[0]) * 20.;
            self.tails = self.heads.map(|p| p + delta);
            self.previous = Some(self.heads[0]);
            self.alpha = (*life).min(16);
            *life -= 1;
        } else {
            self.previous = Some(Vec3::from_array(ram.read(model + 112)?));
            self.tails = self.heads;
        }
        Ok(())
    }

    pub fn draw(&self, view: &mut View) {
        let color = u32::from(self.alpha / 2) << 24 | 0x808080;
        let flip = |p: Vec3| Vec3::new(p.x, -p.y, p.z);
        for (a, b) in self.heads.into_iter().zip(self.tails) {
            let a = flip(a);
            let b = flip(b);
            let vertices = [a, a - Vec3::Y * 10., b, b - Vec3::Y * 10.];
            let center = (vertices[0] + vertices[1] + vertices[2] + vertices[3]) * 0.25;
            let (depth, outside) = view.test_point(center.extend(1.).to_array());
            if outside {
                continue;
            }
            let start = view.solid_header(tag::FACE_ADD, depth);
            for (p, rgb) in vertices.into_iter().zip([color, color, 0x808080, 0x808080]) {
                view.words.extend(p.to_array().map(f32::to_bits));
                view.words.push(rgb);
            }
            view.words[start] = (view.words.len() - start) as u32;
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Puff {
    p: Vec3,
    velocity: Vec3,
    tile: u8,
    size: f32,
    alpha: u8,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Dust {
    feet: [Vec3; 2],
    puffs: [Puff; 4],
}

impl Dust {
    pub fn advance(
        &mut self,
        ram: &Memory<'_>,
        model: u32,
        life: u8,
        wind: Option<Vec3>,
        rng: &mut Random,
    ) -> Result<()> {
        match life {
            60 => self.feet = [model::joint(ram, model, 25)?, model::joint(ram, model, 30)?],
            49 => {
                for (i, puff) in self.puffs.iter_mut().enumerate() {
                    let foot = self.feet[i / 2];
                    puff.p = scatter(foot, 10., rng);
                    puff.velocity = puff.p - foot;
                    puff.tile = rng.below(4) as u8;
                    puff.size = 38.;
                    puff.alpha = (rng.below(20) + 30) as u8;
                }
            }
            0..=48 => {
                for puff in &mut self.puffs {
                    puff.velocity.y -= 0.01;
                    puff.velocity *= 0.95;
                    if let Some(wind) = wind {
                        puff.p += wind;
                    }
                    puff.p += puff.velocity;
                    puff.size += 1.;
                    puff.alpha = puff.alpha.saturating_sub(1);
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn draw(&self, view: &mut View, snow: bool) {
        let (rgb, material) = if snow {
            (0x707070, Material::Add(6))
        } else {
            (0x1c1a14, Material::Alpha(6))
        };
        for puff in &self.puffs {
            let left = f32::from(puff.tile) * 32. + 0.5;
            let vertices = square(
                puff.size,
                [left, 192.5, left + 31., 223.5].map(|n| n / 256.),
            );
            view.billboard(
                puff.p,
                vertices,
                u32::from(puff.alpha / 2) << 24 | rgb,
                material,
            );
        }
    }
}

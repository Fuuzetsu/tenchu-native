//! The two cut effects use different joints, alpha timing and lifetime rules.
use super::Droplet;
use crate::{
    effects::{Material, View},
    random::Random,
};
use glam::Vec3;
use tenchu_assets::Result;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    pub model: u32,
    cut: i16,
    falling: bool,
    drops: Vec<Droplet>,
}

impl Spray {
    pub fn new(model: u32, cut: i16, falling: bool) -> Self {
        Self {
            model,
            cut,
            falling,
            drops: vec![Droplet::default(); if falling { 32 } else { 20 }],
        }
    }

    pub fn expired(&self, cut: i16) -> bool {
        if self.falling {
            i32::from(self.cut) + 4 < i32::from(cut)
        } else {
            cut != self.cut
        }
    }

    pub fn tick(&mut self, rng: &mut Random, joint: impl Fn(u32) -> Result<Vec3>) -> Result<()> {
        let feet = if self.falling {
            [Vec3::ZERO; 2]
        } else {
            [joint(23)?, joint(28)?]
        };
        for (i, d) in self.drops.iter_mut().enumerate() {
            if !d.active {
                if self.falling {
                    d.p = joint(rng.below(22) as u32 + 8)?;
                    let delta = Vec3::new(
                        (rng.unit() - 0.5) * 20.,
                        (rng.unit() - 0.5) * 20. + 5.,
                        (rng.unit() - 0.5) * 20.,
                    );
                    d.p += delta;
                    d.v = delta * 0.1;
                    d.size = rng.unit() * 20. + 20.;
                } else {
                    d.p = feet[i / 10];
                    d.p.x += (rng.unit() - 0.5) * 20.;
                    d.p.y += (rng.unit() - 0.5) * 20.;
                    d.p.z += (rng.unit() - 0.5) * 20.;
                    d.v = Vec3::new(
                        (rng.unit() - 0.5) * 2.,
                        -rng.unit() * 2.,
                        -rng.unit() * 2. - 2.,
                    );
                    d.size = rng.unit() * 10. + 20.;
                }
                d.tile = rng.below(4) as u8;
                d.timer = rng.below(if self.falling { 30 } else { 20 }) as u16;
                d.active = true;
            } else {
                d.p += d.v;
                d.size += 2.;
                let step = if self.falling { 7 } else { 5 };
                if d.timer.is_multiple_of(step) && d.tile < 3 {
                    d.tile += 1;
                }
                if self.falling {
                    d.alpha = (d.timer * 2) as u8;
                }
                if d.timer != 0 {
                    d.timer -= 1;
                } else {
                    d.active = false;
                }
            }
            if !self.falling {
                d.alpha = (d.timer * 3) as u8;
            }
        }
        Ok(())
    }

    pub fn draw(&self, view: &mut View) {
        for d in self.drops[..20].iter().filter(|d| d.visible()) {
            let vertices = if self.falling {
                d.tile()
            } else {
                d.square([0.5, 128.5, 63.5, 191.5])
            };
            view.billboard(
                d.p,
                vertices,
                (u32::from(d.alpha) << 25) | 0x786666,
                Material::Add(4),
            );
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Emitter {
    pub model: u32,
    pub callbacks: [u32; 2],
    pub delay: [u8; 2],
}

impl Emitter {
    pub fn tick(&mut self, joint: impl Fn(u32) -> Result<Vec3>) -> Result<[Option<Vec3>; 2]> {
        let mut out = [None; 2];
        for (i, delay) in self.delay.iter_mut().enumerate() {
            if *delay != 0 {
                *delay -= 1;
                continue;
            }
            let mut p = joint([23, 28][i])?;
            if p.y >= -150. {
                *delay = 4;
                p.y = -70.;
                out[i] = Some(p);
            } else {
                *delay = 2;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raised_foot_retries_early_and_the_waterline_is_inclusive() {
        let mut e = Emitter {
            model: 0,
            callbacks: [0; 2],
            delay: [0; 2],
        };
        let p = e
            .tick(|bone| {
                Ok(Vec3::new(
                    bone as f32,
                    if bone == 23 { -150. } else { -150.01 },
                    5.,
                ))
            })
            .unwrap();
        assert_eq!(p, [Some(Vec3::new(23., -70., 5.)), None]);
        for _ in 0..2 {
            assert_eq!(e.tick(|_| unreachable!()).unwrap(), [None; 2]);
        }
        let p = e.tick(|bone| Ok(Vec3::X * bone as f32)).unwrap();
        assert_eq!(p, [None, Some(Vec3::new(28., -70., 0.))]);
    }
}

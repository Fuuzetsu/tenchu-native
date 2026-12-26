//! The joint attack advances a hundred sprites but only submits the
//! first fifty to each viewport. The other fifty still consume RNG.
use super::{
    Frame, View,
    screen::{ColorVertex, Tile},
    tag,
};
use crate::{host::Memory, math::wrap, random::Random, tasks::Tasks};
use std::{collections::HashMap, f32::consts::TAU};
use tenchu_assets::Result;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    angle: f32,
    spin: f32,
    tile: i32,
    size: f32,
    life: i16,
    alpha: u8,
    active: bool,
}

impl Particle {
    fn step(&mut self, rng: &mut Random) {
        if !self.active {
            *self = Self {
                x: rng.unit() * 640.,
                y: rng.unit() * 448. + 50.,
                vx: (rng.unit() - 0.5) * 0.5,
                vy: (rng.unit() - 1.) * 0.5,
                angle: (rng.unit() - 0.5) * TAU,
                spin: (rng.unit() - 0.5) * 0.05,
                tile: rng.below(4),
                size: rng.unit() * 100. + 150.,
                life: rng.below(60) as i16,
                alpha: 0,
                active: true,
            };
            return;
        }
        self.vy -= 0.01;
        self.x += self.vx;
        self.y += self.vy;
        if self.x < -50. || self.x >= 690. || self.y < -50. || self.y >= 498. {
            self.active = false;
        }
        self.angle = wrap(self.angle + self.spin);
        self.size += 0.01;
        if self.life != 0 {
            self.life -= 1;
            self.alpha += 1;
        } else if self.alpha != 0 {
            self.alpha -= 1;
        } else {
            self.active = false;
        }
    }

    fn draw(&self, view: &mut View, full: bool) {
        let x = self.angle.cos() * self.size;
        let y = self.angle.sin() * self.size;
        let corners = [
            [self.x - x, self.y - y],
            [self.x + y, self.y - x],
            [self.x - y, self.y + x],
            [self.x + x, self.y + y],
        ];
        if !full
            && corners.iter().all(|p| {
                if view.half == 0 {
                    p[0] > 320.
                } else {
                    p[0] < 320.
                }
            })
        {
            return;
        }
        let u = (self.tile as f32 * 32. + 0.5) / 256.;
        let v = 32.5 / 256.;
        let tiles = std::array::from_fn(|i| Tile {
            position: [corners[i][0], corners[i][1], 1f32.next_down(), 1.],
            color: (u32::from(self.alpha / 3) << 24) | 0x404040,
            uv: [[u, u + 31. / 256.][i % 2], [v, v + 31. / 256.][i / 2]],
        });
        view.ortho_texture(tag::ORTHO_TEXTURE_ADD, 6, tiles);
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Mist {
    particles: Box<[Particle]>,
    scroll: i32,
}

impl Mist {
    fn new(count: usize) -> Self {
        Self {
            particles: vec![Particle::default(); count].into_boxed_slice(),
            scroll: 0,
        }
    }

    fn step(&mut self, rng: &mut Random) {
        for particle in &mut self.particles {
            particle.step(rng);
        }
        self.scroll = (self.scroll + 1).min(640);
    }

    fn draw(&self, view: &mut View, full: bool) {
        let half = view.half as f32;
        let [left, right] = if full {
            [0., 640.]
        } else {
            [half * 320., (half + 1.) * 320.]
        };
        let bounds = [[left, 0.], [right, 0.], [left, 480.], [right, 480.]];
        let background = bounds.map(|[x, y]| ColorVertex {
            position: [x, y, 1., 1.],
            color: 0xff000000,
        });
        let first = view.screen_header(tag::ORTHO_COLOR, 0., None);
        view.words
            .extend_from_slice(bytemuck::cast_slice(&background));
        view.words[first] = (view.words.len() - first) as u32;
        for particle in &self.particles[..50] {
            particle.draw(view, full);
        }
        let scroll = self.scroll as f32 / 640.;
        let tiles = std::array::from_fn(|i| Tile {
            position: [bounds[i][0], bounds[i][1], 1f32.next_down().next_down(), 1.],
            color: 0x80606060,
            uv: [(half + (i % 2) as f32) * 0.5 - scroll, (i / 2) as f32],
        });
        view.ortho_texture(tag::ORTHO_TEXTURE, 244, tiles);
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Overlays(
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")] HashMap<u32, Mist>,
);

impl Overlays {
    pub fn start(&mut self, task: u32) {
        self.0.insert(task, Mist::new(100));
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        [task, address, update, active]: [u32; 4],
    ) -> Result<u32> {
        // The full-width second view has no scheduled task.
        if task == 0 {
            if address == 0 {
                self.0.remove(&0);
                return Ok(0);
            }
            let frame: Frame = ram.read(address)?;
            let mist = self.0.entry(0).or_insert_with(|| Mist::new(50));
            mist.step(rng);
            let mut view = frame.view(ram, 1)?;
            mist.draw(&mut view, true);
            frame.append(ram, &view)?;
            return Ok(1);
        }
        let mist = self.0.get_mut(&task).ok_or("Unknown RFD joint overlay")?;
        if update != 0 {
            mist.step(rng);
        }
        if active == 0 {
            self.0.remove(&task);
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        let frame: Frame = ram.read(address)?;
        for half in 0..2 {
            let mut view = frame.view(ram, half)?;
            let full = view.online;
            mist.draw(&mut view, full);
            frame.append(ram, &view)?;
        }
        Ok(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::IDENTITY;

    #[test]
    fn a_quad_touching_the_seam_is_submitted_to_both_halves() {
        let mut particle = Particle {
            x: 300.,
            y: 240.,
            size: 20.,
            ..Particle::default()
        };
        let mut view = View::new(IDENTITY, IDENTITY);
        particle.draw(&mut view, false);
        view.half = 1;
        particle.draw(&mut view, false);
        particle.x = 300f32.next_down();
        particle.draw(&mut view, false);
        assert_eq!(view.offsets.len(), 2);
        particle.draw(&mut view, true);
        assert_eq!(view.offsets.len(), 3);
    }

    #[test]
    fn the_last_fade_tick_draws_before_reseeding() {
        let mut rng = Random(7);
        let mut particle = Particle {
            active: true,
            x: 20.,
            y: 30.,
            alpha: 1,
            ..Particle::default()
        };
        particle.step(&mut rng);
        assert_eq!(particle.alpha, 0);
        assert!(particle.active);
        particle.step(&mut rng);
        assert!(!particle.active);
        assert_eq!(rng.0, 7);
        particle.step(&mut rng);
        assert!(particle.active);
        assert_ne!(rng.0, 7);
    }
}

//! Ayame's 65 by 65 water grid. The only drops requested in this scene
//! start at the water line and expire on their first update.
use super::*;
use crate::{
    effects::{Frame as Effects, screen::Tile},
    math::{Matrix, transform},
    random::Random,
};
use glam::Vec3;
use std::f32::consts::PI;

const SIDE: usize = 65;
const CELLS: usize = SIDE * SIDE;
const HEIGHTS: u32 = 0x1000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Splash {
    column: i32,
    row: i32,
    amplitude: f32,
    period: i32,
    length: i32,
    speed: i32,
    decay: f32,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Ripple {
    splash: Splash,
    active: u32,
    radius: i32,
    loss: f32,
    delay: i16,
    phase: u16,
}
impl Ripple {
    fn seed(rng: &mut Random) -> Self {
        let amplitude = rng.unit() + 2.;
        let column = rng.below(64);
        let row = rng.below(64);
        let delay = (rng.below(16) + 3) as i16;
        let speed = rng.below(3) + 16;
        Self {
            splash: Splash {
                column,
                row,
                amplitude,
                speed,
                period: 40,
                length: 512,
                decay: 0.004,
            },
            delay,
            ..Self::zeroed()
        }
    }

    fn advance(&mut self, wave: &[f32; 256], heights: &mut [f32; CELLS], clear: &mut bool) {
        let wait = self.delay;
        self.delay = self.delay.wrapping_sub(1);
        if wait > 0 {
            return;
        }
        let s = &mut self.splash;
        let mut rings = [0f32; 256];
        for i in 0..s.length / s.period {
            let ring = (self.radius >> 4) - i;
            if ring < 0 {
                break;
            }
            if ring <= 255 {
                let phase = (i * s.period + i32::from(self.phase)) as u8;
                rings[ring as usize] =
                    -(f64::from(wave[phase as usize]) * f64::from(s.amplitude)) as f32;
            }
        }
        self.radius += s.speed;
        self.phase = self.phase.wrapping_add(2);
        self.loss += s.decay;
        if *clear {
            heights.fill(0.);
            *clear = false;
        }
        let radius = self.radius >> 4;
        let cx = s.column - 1;
        let cy = s.row - 1;
        for y in (cy - radius).max(0)..=(cy + radius).min(64) {
            for x in (cx - radius).max(0)..=(cx + radius).min(64) {
                let dx = cx - x;
                let dy = cy - y;
                let distance = ((dx * dx + dy * dy) as f32).sqrt() as usize;
                heights[y as usize * SIDE + x as usize] += rings[distance];
            }
        }
        s.amplitude -= self.loss;
        if radius > 268 || s.amplitude < 0. {
            self.active = 0;
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Water {
    scene: u32,
    startup: u32,
    frames: u32,
    delay: u32,
    ripples: [Ripple; 24],
    wave: [f32; 256],
}

impl Water {
    fn add(&mut self, splash: Splash, rng: &mut Random) {
        let Some(slot) = self.ripples.iter_mut().find(|r| r.active == 0) else {
            return;
        };
        if splash.amplitude == 0. {
            *slot = Ripple::seed(rng);
            slot.splash.column = splash.column;
            slot.splash.row = splash.row;
        } else {
            // A nonrandom splash inherits the old delay, including a
            // negative counter when reusing an expired ripple.
            *slot = Ripple {
                splash,
                delay: slot.delay,
                ..Ripple::zeroed()
            };
        }
        slot.active = 1;
    }
    fn update(
        &mut self,
        heights: &mut [f32; CELLS],
        ram: &mut Memory<'_>,
        rng: &mut Random,
    ) -> Result<()> {
        let mut clear = true;
        for ripple in &mut self.ripples {
            if ripple.active != 0 {
                ripple.advance(&self.wave, heights, &mut clear);
            }
        }
        if self.frames != 0 && ram.read::<u32>(self.scene + 60)? & 0x10000 != 0 {
            bits(ram, self.scene + 60, 0x10000, 0)?;
            self.add(ram.read(self.scene + 112)?, rng);
        }
        self.frames = self.frames.wrapping_add(1);
        Ok(())
    }
}

fn fans() -> impl Iterator<Item = [usize; 10]> {
    (1..64).step_by(2).flat_map(|y| {
        (1..64).step_by(2).map(move |x| {
            let i = y * SIDE + x;
            [
                i,
                i - 66,
                i - 65,
                i - 64,
                i + 1,
                i + 66,
                i + 65,
                i + 64,
                i - 1,
                i - 66,
            ]
        })
    })
}

fn coordinate(base: f32, axis: f32, vertical: f32) -> f32 {
    let offset = if axis == 0. {
        base
    } else {
        12. / (vertical / axis) + base
    };
    offset.clamp(1., 255.)
}

fn project(points: &[f32; CELLS], matrix: &Matrix) -> Vec<Tile> {
    let mut grid = Vec::with_capacity(CELLS);
    for (i, &height) in points.iter().enumerate() {
        grid.push(Vec3::new(
            (i % SIDE) as f32 * 4. - 128.,
            height,
            (i / SIDE) as f32 * -4. + 128.,
        ));
    }
    let mut normals = vec![Vec3::NEG_Y; CELLS];
    for fan in fans() {
        let center = fan[0];
        for pair in fan[1..].windows(2) {
            let a = pair[0];
            let b = pair[1];
            let n = (grid[a] - grid[center]).cross(grid[b] - grid[center]);
            normals[center] += n;
            normals[a] += n;
            normals[b] += n;
        }
    }
    grid.into_iter()
        .zip(normals)
        .enumerate()
        .map(|(i, (position, n))| {
            let u = (32. + coordinate((i % SIDE) as f32 * 4., n.x, n.y)) / 512.;
            let v = coordinate((i / SIDE) as f32 * 4., n.z, n.y) / 256.;
            let [x, y, _, w] = transform(matrix, position.extend(1.).to_array());
            let inv = 1. / w;
            Tile {
                position: [x * inv - 1728., (y * inv - 1936.) * 2., 0.999_999_94, 1.],
                color: 0x80808080,
                uv: [
                    (u - 33. / 512.) / (254. / 512.),
                    (v - 1. / 256.) / (254. / 256.),
                ],
            }
        })
        .collect()
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn start_water(&mut self) -> Result<()> {
        let task = self.child(14, *b"WATE", 0x1800, 0x4d258)?;
        let water = Water {
            scene: self.task,
            ripples: std::array::from_fn(|_| Ripple::seed(&mut self.host.rng)),
            wave: std::array::from_fn(|i| -(i as f32 * PI / 128.).sin()),
            ..Water::zeroed()
        };
        self.ram.write(task + 32, bytes_of(&water))?;
        self.ram.write(self.task + 108, bytes_of(&task))?;
        self.ram.write(self.frame.fog, &[0; 4])
    }

    pub(super) fn water(&mut self) -> Result<()> {
        let mut water: Water = self.ram.read(self.task + 32)?;
        if water.startup < 3 {
            water.startup += 1;
            if water.startup == 3 {
                self.ram
                    .write(self.task + 4, bytes_of(&self.callback(15)?))?;
            }
        } else {
            let mut heights = self.ram.read::<[f32; CELLS]>(self.task + HEIGHTS)?;
            if self.kind == 14 {
                water.update(&mut heights, self.ram, &mut self.host.rng)?;
                self.ram.write(self.task + HEIGHTS, bytes_of(&heights))?;
            }
            if water.delay < 236 {
                water.delay += 1;
                let projection = self.ram.read::<Matrix>(self.frame.primary)?;
                self.ram
                    .write(self.frame.projection, bytes_of(&projection))?;
            } else {
                let projection = self.ram.read::<Matrix>(self.frame.active)?;
                self.ram
                    .write(self.frame.projection, bytes_of(&projection))?;
                let vertices = project(&heights, &projection);
                let fx: Effects = self.ram.read(self.frame.effects)?;
                let mut list = fx.view(self.ram, 0)?;
                for fan in fans() {
                    list.water_fan(&fan.map(|index| vertices[index]));
                }
                fx.append(self.ram, &list)?;
            }
        }
        self.ram.write(self.task + 32, bytes_of(&water))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_splash_emits_immediately_and_retains_the_last_displacement() {
        let mut water = Water::zeroed();
        let mut rng = Random(7);
        let splash = Splash {
            column: 1,
            row: 1,
            amplitude: 2.,
            period: 40,
            length: 1024,
            speed: 4,
            decay: 3.,
        };
        water.wave[0] = -1.;
        water.ripples[0].delay = 1;
        let mut heights = [1.; CELLS];
        water.add(splash, &mut rng);
        let mut clear = true;
        let first = &mut water.ripples[0];
        first.advance(&water.wave, &mut heights, &mut clear);
        assert_eq!(heights[0], 1.);
        assert!(clear);
        first.advance(&water.wave, &mut heights, &mut clear);
        assert_eq!(&heights[..2], &[2., 0.]);
        assert_eq!(first.active, 0);
        water.add(
            Splash {
                column: 2,
                ..splash
            },
            &mut rng,
        );
        clear = true;
        water.ripples[0].advance(&water.wave, &mut heights, &mut clear);
        assert_eq!(&heights[..2], &[0., 2.]);
        assert_eq!(rng.0, 7);
    }
}

use super::*;
use crate::math::Matrix;
use std::f32::consts::FRAC_PI_6;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Wheel {
    glyphs: [Glyph; 9],
    radius: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Glyph {
    previous: [Vec3; 4],
    y: f32,
    scale: f32,
    alpha: u8,
    rise: f32,
    angle: f32,
    spin: f32,
}

impl Wheel {
    pub(super) fn step(&mut self, frame: i16, timing: Timing, rng: &mut Random) {
        let first = self.radius == 0.;
        for (index, glyph) in self.glyphs.iter_mut().enumerate() {
            let delay = timing.voice + timing.period * index as i16;
            if first {
                glyph.start(index, f32::from(delay), rng);
            } else {
                glyph.step(frame, timing.duration - delay, timing.period);
            }
        }
        if first {
            self.radius = 30.;
        } else if frame >= timing.duration - 14 {
            self.radius += 5.;
        }
    }

    pub(super) fn draw(&mut self, view: &mut View, origin: Vec3) {
        if self.radius == 0. {
            return;
        }
        let world = world(origin);
        // All nine trails read the last draw, including on alternate callbacks.
        for (index, glyph) in self.glyphs.iter().enumerate() {
            glyph.trail(view, index, world);
        }
        let depth = transform(&view.camera, world[3])[2];
        for (index, glyph) in self.glyphs.iter_mut().enumerate() {
            glyph.draw(view, index, world, depth, self.radius);
        }
    }
}

impl Glyph {
    fn start(&mut self, index: usize, delay: f32, rng: &mut Random) {
        self.angle = (rng.unit() - 0.5) * TAU;
        self.y = (rng.unit() - 0.5) * 50.;
        // A limit of zero still consumes a random value for the first three glyphs.
        let turns = (rng.below(index as i32 / 3) + 1) as f32 * TAU;
        let angle = if index % 2 == 1 {
            turns + self.angle
        } else {
            self.angle - turns
        };
        self.spin = (-0.261_799_4 - angle) / delay;
        self.rise = (-150. - self.y) / delay;
        self.scale = rng.unit() * 0.5;
        self.alpha = 100;
    }

    fn step(&mut self, frame: i16, cutoff: i16, period: i16) {
        if frame >= cutoff || frame < cutoff - period {
            self.angle = wrap(self.angle + self.spin);
            self.y += self.rise;
            if self.y < -200. {
                self.spin *= 0.99;
                self.rise *= 0.97;
                self.alpha = self.alpha.saturating_sub(1);
            }
        }
        if frame < 70 && self.alpha >= 5 {
            self.alpha -= 5;
        }
    }

    fn trail(&self, view: &mut View, index: usize, world: Matrix) {
        let center = self.previous.iter().copied().fold(Vec3::ZERO, |a, b| a + b) * 0.25;
        let point = transform(&world, center.extend(1.).to_array());
        let depth = transform(&view.camera, point)[2];
        let [left, top, right, bottom] = gauge_uv(index, true);
        let points = std::array::from_fn(|i| Point {
            position: self.previous[i].to_array(),
            color: (u32::from(self.alpha / 6) << 24) | 0x808090,
            uv: [[right, left][i % 2], [top, bottom][i / 2]],
        });
        view.enqueue(depth, Material::Add(texture(index)), world, points);
    }

    fn draw(&mut self, view: &mut View, index: usize, world: Matrix, depth: f32, radius: f32) {
        let angles = [self.angle, wrap(self.angle + FRAC_PI_6)];
        self.previous = std::array::from_fn(|i| {
            let angle = angles[i % 2];
            let y = [self.y, self.y + 50.][i / 2];
            let r = if y < 0. {
                (-y).sqrt() * 4. * self.scale + radius
            } else {
                radius - 5.
            };
            Vec3::new(angle.sin() * r, -y, angle.cos() * r)
        });
        let color = if self.previous[1].x > self.previous[0].x {
            (u32::from(self.alpha / 4) << 24) | 0x404048
        } else {
            (u32::from(self.alpha / 2) << 24) | 0x808090
        };
        let [u, v] = symbol_uv(index);
        let points = std::array::from_fn(|i| Point {
            position: self.previous[i].to_array(),
            color,
            uv: [[u + 0.25, u][i % 2], [v, v + 0.25][i / 2]],
        });
        view.enqueue(depth, Material::Add(texture(index)), world, points);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_pauses_after_reaching_the_voice_cue_for_exactly_one_cycle() {
        for flags in [0, 0x08000000] {
            let timing = Timing::new(flags);
            let mut glyph = Glyph::default();
            let mut rng = Random(1);
            glyph.start(0, f32::from(timing.voice), &mut rng);
            let cue = timing.duration - timing.voice;
            glyph.step(cue, cue, timing.period);
            let arrival = (glyph.angle, glyph.y);
            for elapsed in 1..=timing.period {
                glyph.step(cue - elapsed, cue, timing.period);
                assert_eq!((glyph.angle, glyph.y), arrival);
            }
            glyph.step(cue - timing.period - 1, cue, timing.period);
            assert_ne!((glyph.angle, glyph.y), arrival);
        }
    }

    #[test]
    fn alternate_draw_advances_the_trail_without_advancing_the_wheel() {
        let mut wheel = Wheel::default();
        let timing = Timing::new(0);
        wheel.step(timing.duration, timing, &mut Random(1));
        let mut view = View::new(IDENTITY, IDENTITY);
        wheel.draw(&mut view, Vec3::ZERO);
        let first = view.offsets[0] as usize + 22;
        let glyph = view.offsets[9] as usize + 22;
        assert_eq!(view.words[first..first + 3], [0; 3]);
        wheel.draw(&mut view, Vec3::ZERO);
        let trail = view.offsets[18] as usize + 22;
        assert_eq!(view.words[trail..trail + 3], view.words[glyph..glyph + 3]);
        assert_ne!(
            view.words[trail + 3..trail + 6],
            view.words[glyph + 3..glyph + 6]
        );
    }
}

use super::*;

const INNER: usize = 20;
pub(super) const OUTER: usize = 44;

#[derive(Clone, Copy, Default)]
pub(super) struct Panel {
    top: f32,
    scale: f32,
    alpha: u8,
    rise: f32,
    angle: f32,
    spin: f32,
    active: bool,
}

impl Panel {
    pub(super) fn step(&mut self, index: usize, frame: i16, rng: &mut Random) {
        if !self.active {
            self.angle = wrap(if index < INNER {
                index as f32 * TAU / INNER as f32
            } else {
                (index - INNER) as f32 * TAU / OUTER as f32
            });
            self.spin = if index % 2 == 1 {
                0.02617994
            } else {
                -0.02617994
            };
            self.rise = -20.;
            self.scale = rng.unit() * 0.5 + 0.2;
            self.alpha = 40;
            self.active = true;
        } else {
            self.angle = wrap(self.angle + self.spin);
            self.top += self.rise;
            if frame < 70 && self.alpha >= 2 {
                self.alpha -= 2;
            }
            if self.top < -250. {
                self.rise = 0.;
            }
        }
    }

    pub(super) fn draw(&self, view: &mut View, origin: Vec3, index: usize, radius: f32) {
        if !self.active {
            return;
        }
        let mut world = IDENTITY;
        world[3] = [origin.x, -origin.y, origin.z, 1.];
        let (base, factor, upper, lower) = if index < INNER {
            (radius * 0.4, 3., 0x24190e, 0x968a58)
        } else {
            (radius, 10., 0x19140e, 0x19140e)
        };
        let top_radius = if self.top < 0. {
            (-self.top).sqrt() * factor * self.scale + base
        } else {
            base - 5.
        };
        let angles = [self.angle, wrap(self.angle + FRAC_PI_4)];
        let lower = ((u32::from(self.alpha) * 2) << 24) | lower;
        let mut visible = false;
        let mut depth = 0.;
        let vertices = [0, 1, 2, 3].map(|i| {
            let angle = angles[i % 2];
            let (radius, y, color) = if i < 2 {
                (top_radius, -self.top, upper)
            } else {
                (base - 5., -40., lower)
            };
            let x = angle.sin() * radius;
            let z = angle.cos() * radius;
            let point = transform(&world, [x, y, z, 1.]);
            let (key, outside) = view.test_point(point);
            visible |= !outside;
            depth = key;
            [x.to_bits(), y.to_bits(), z.to_bits(), color]
        });
        if visible {
            let start = view.begin(tag::FACE_ADD, depth);
            view.words.extend([0x42, 16]);
            view.words
                .extend(world.into_iter().flatten().map(f32::to_bits));
            view.words.extend(vertices.into_iter().flatten());
            view.words[start] = (view.words.len() - start) as u32;
        }
    }
}

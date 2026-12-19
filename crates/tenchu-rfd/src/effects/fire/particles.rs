use super::*;

fn move_particle(rng: &mut Random, p: &mut [f32; 4], v: &mut [f32; 4], lift: f32) {
    v[1] += lift;
    v[0] += (rng.unit() - 0.5) * 0.5;
    v[2] += (rng.unit() - 0.5) * 0.5;
    for (coord, step) in p.iter_mut().zip(v) {
        *coord += *step;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Sprites {
    pub origin: u32,
    points: [[f32; 4]; 6],
    velocity: [[f32; 4]; 6],
    size: [f32; 6],
}

pub(super) struct Cloud {
    pub data: Sprites,
    alpha: [u8; 6],
    tile: [i16; 6],
}

impl Cloud {
    pub fn read(ram: &Memory<'_>, id: u32, smoke: bool) -> Result<Self> {
        Ok(Self {
            data: ram.read(id + HEADER)?,
            alpha: ram.read(id + 252)?,
            tile: if smoke { ram.read(id + 258)? } else { [1; 6] },
        })
    }
    pub fn store(&self, ram: &mut Memory<'_>, id: u32, smoke: bool) -> Result<()> {
        ram.write(id + HEADER, bytes_of(&self.data))?;
        ram.write(id + 252, &self.alpha)?;
        if smoke {
            ram.write(id + 258, bytes_of(&self.tile))?;
        }
        Ok(())
    }
    fn spawn(&mut self, i: usize, rng: &mut Random, mut position: [f32; 4], smoke: bool) {
        if i == 0 {
            position[1] -= 5.;
        } else {
            position[0] += (rng.unit() - 0.5) * 10.;
            position[2] += (rng.unit() - 0.5) * 10.;
        }
        self.data.points[i] = position;
        self.data.velocity[i] = [0., rng.unit() - if smoke { 2. } else { 3. }, 0., 0.];
        self.data.size[i] = rng.unit() * 3. + 7.;
        if smoke {
            self.alpha[i] = rng.below(140) as u8;
            self.tile[i] = 0;
        } else {
            self.alpha[i] = rng.below(16) as u8 + 220;
        }
    }

    pub fn reset(&mut self, rng: &mut Random, origin: [f32; 4], smoke: bool) {
        for i in 0..6 {
            self.spawn(i, rng, origin, smoke);
        }
    }

    pub fn step(&mut self, rng: &mut Random, origin: [f32; 4], smoke: bool) {
        for i in 0..6 {
            if self.alpha[i] < if smoke { 5 } else { 32 } {
                self.spawn(i, rng, origin, smoke);
            }
            move_particle(
                rng,
                &mut self.data.points[i],
                &mut self.data.velocity[i],
                if smoke { -0.05 } else { 0.05 },
            );
            if smoke {
                self.data.size[i] += 1.;
                if self.alpha[i] >= 5 {
                    self.alpha[i] -= 5;
                }
                if self.tile[i] < 3 && self.alpha[i].is_multiple_of(40) {
                    self.tile[i] += 1;
                }
            } else {
                self.data.size[i] -= 0.5;
                if self.alpha[i] > 19 {
                    self.alpha[i] -= 19;
                }
            }
        }
    }

    pub fn draw(&self, view: &mut View, smoke: bool) {
        let material = if smoke {
            Material::Alpha(6)
        } else {
            Material::Add(6)
        };
        for i in 0..6 {
            let size = self.data.size[i];
            let alpha = u32::from(self.alpha[i]) << 24;
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            let quad = std::array::from_fn(|j| {
                let right = j >= 2;
                let down = j & 1 != 0;
                let height = if right && !smoke { size * 2. } else { size };
                Point {
                    position: [
                        if right { size } else { -size },
                        if down { height } else { -height },
                        0.,
                    ],
                    color: if smoke {
                        alpha | 0x0e0505
                    } else if right {
                        alpha | 0x606060
                    } else {
                        0x606060
                    },
                    uv: [
                        if down { u + 31. } else { u },
                        if right { 127.5 } else { 96.5 },
                    ]
                    .map(|v| v / 256.),
                }
            });
            card(view, self.data.points[i], material, quad);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Trail {
    points: [[f32; 4]; 20],
    velocity: [[f32; 4]; 20],
    size: [f32; 20],
    alpha: [u8; 20],
    tile: [i16; 20],
    life: i16,
    phase: i16,
}

impl Trail {
    fn init(&mut self, rng: &mut Random) {
        for i in 0..20 {
            let v = [
                (rng.unit() - 0.5) * 5.,
                (rng.unit() - 0.8) * 3.,
                (rng.unit() - 0.5) * 5.,
                0.,
            ];
            self.velocity[i] = v;
            self.points[i][0] += v[0];
            self.points[i][2] += v[2];
            self.size[i] = 30.;
            self.alpha[i] = rng.below(30) as u8 + 30;
            self.tile[i] = 0;
        }
        self.life = 60;
        self.phase = 1;
    }

    fn step(&mut self, rng: &mut Random) {
        for i in 0..20 {
            move_particle(rng, &mut self.points[i], &mut self.velocity[i], -0.01);
            self.size[i] += 2.;
            self.alpha[i] = self.alpha[i].saturating_sub(1);
            if self.tile[i] < 3 && self.alpha[i].is_multiple_of(30) {
                self.tile[i] += 1;
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let mut center = [0.; 3];
        for [x, y, z, _] in self.points {
            center[0] += x;
            center[1] += -y;
            center[2] += z;
        }
        // ApiVector4::operator/= scales each component by the rounded reciprocal.
        let [cx, cy, cz] = center.map(|c| c * (1. / 20.));
        let mut world = view.world;
        world[3] = [cx, cy, cz, 1.];
        let (depth, culled) = view.test_point(world[3]);
        if culled {
            return;
        }
        let start = view.header(depth, tag::QUADS, Some(6), world);
        for i in 0..20 {
            let [x, y, z, _] = self.points[i];
            let r = self.size[i];
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            let color = (u32::from(self.alpha[i]) << 24) | 0x050505;
            let quad = [(false, false), (false, true), (true, true), (true, false)].map(
                |(right, bottom)| Point {
                    position: [
                        if right { x + r } else { x - r } - cx,
                        if bottom { -y + r } else { -y - r } - cy,
                        z - cz,
                    ],
                    color,
                    uv: [
                        if bottom { u + 31. } else { u },
                        if right { 31.5 } else { 0.5 },
                    ]
                    .map(|v| v / 256.),
                },
            );
            view.words.extend_from_slice(cast_slice(&quad));
        }
        view.words.push(20);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(super) fn trail(
    ram: &mut Memory<'_>,
    id: u32,
    rng: &mut Random,
    frame: Frame,
    update: bool,
) -> Result<()> {
    let mut trail: Trail = ram.read(id + HEADER)?;
    if !update {
        return if trail.phase != 0 {
            frame.draw_views(ram, |v| trail.draw(v))
        } else {
            Ok(())
        };
    }
    // The retail task tests life before initialization, even on its first tick.
    if trail.life == 0 {
        return Tasks::destroy(ram, id);
    }
    match trail.phase {
        0 => {
            ram.write(id + GROUP, &[17])?;
            trail.init(rng);
        }
        1 => {
            trail.step(rng);
            frame.draw_views(ram, |v| trail.draw(v))?;
        }
        _ => {}
    }
    trail.life = trail.life.wrapping_sub(1);
    ram.write(id + HEADER, bytes_of(&trail))
}

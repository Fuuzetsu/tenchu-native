//! The glow samples fresh jitter on each draw, before the update
//! allocates any orbit particles. Keep that order on split screens.
use super::*;
use crate::math::wrap;
use std::f32::consts::{PI, TAU};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Glow {
    variant: i16,
    pad: u16,
    radius: f32,
    alpha: u8,
    unused: u8,
    phase: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Orbit {
    position: [Vector; 24],
    radius: [f32; 24],
    spread: [f32; 24],
    angle: [f32; 24],
    spin: [f32; 24],
    height: [f32; 24],
    rise: [f32; 24],
    tile: [i16; 24],
    size: [f32; 24],
    alpha: [u8; 24],
    timer: [i16; 24],
    phase: [i16; 24],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Mist {
    position: [Vector; 24],
    velocity: [Vector; 24],
    angle: [f32; 24],
    spin: [f32; 24],
    tile: [i16; 24],
    size: [f32; 24],
    alpha: [u8; 24],
    timer: [i16; 24],
    phase: [i16; 24],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cloud {
    source: u32,
    fade: u32,
    center: Vector,
    size: f32,
    life: i16,
    intensity: i16,
    glow: Glow,
    orbit: Orbit,
    mist: Mist,
}

pub(crate) fn spawn<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    source: u32,
    life: i16,
    callbacks: [u32; 2],
) -> Result<()> {
    let id = schedule::<Cloud>(ram, &mut host.tasks, &mut host.pool, callbacks, *b"Ecto")?;
    let mut cloud = Cloud {
        source,
        fade: 0,
        size: 50.,
        life,
        intensity: 0,
        ..ram.read(id + DATA)?
    };
    cloud.glow.phase = 0;
    cloud.orbit.phase.fill(0);
    cloud.orbit.angle.fill(0.);
    cloud.orbit.spin.fill(0.);
    cloud.mist.phase.fill(0);
    cloud.mist.angle.fill(0.);
    cloud.mist.spin.fill(0.);
    ram.write(id + DATA, bytes_of(&cloud))
}

impl Glow {
    fn advance(&mut self, rng: &mut Random, life: i16, intensity: i16) {
        self.variant = rng.below(3) as i16;
        if self.phase == 0 {
            self.radius = 0.;
            self.alpha = 0;
            self.phase = 1;
            return;
        }
        self.radius = f32::from(if life < 40 { 80 - intensity } else { intensity }) * 1.2;
        self.alpha = match life {
            ..20 => 0,
            20..40 => ((intensity - 20) * 6) as u8,
            _ => (intensity * 3) as u8,
        };
    }

    fn draw(&self, view: &mut View, center: Vector, rng: &mut Random) {
        let offset = super::super::scatter(rng, 5.);
        let position = Vec3::from_slice(&offset) + Vec3::from_slice(&center);
        let color = u32::from(self.alpha) << 24 | 0x800000;
        let uv = [224.5, 64.5, 255.5, 95.5].map(|x| x / 256.);
        view.billboard(
            position,
            Vertex::square(self.radius, uv),
            color,
            Material::Add(6),
        );
    }
}

impl Orbit {
    fn advance(&mut self, rng: &mut Random, center: Vector, life: i16, intensity: i16) {
        for i in 0..24 {
            if self.phase[i] == 0 {
                self.spread[i] = rng.unit() * 22.5;
                self.height[i] = (rng.unit() - 0.5) * 72.;
                if intensity < 40 {
                    self.height[i] *= f32::from(intensity) / 40.;
                }
                self.rise[i] = rng.unit() - 0.5;
                self.angle[i] = (rng.unit() - 0.5) * TAU;
                self.spin[i] = -0.3;
                self.timer[i] = rng.below(40) as i16;
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * 6. + 15.;
                self.alpha[i] = (self.timer[i] * 6) as u8;
                self.phase[i] = 1;
            } else {
                self.rise[i] += 0.02;
                self.height[i] += self.rise[i];
                self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                if self.size[i] >= 0.3 {
                    self.size[i] -= 0.3;
                }
                if self.alpha[i] >= 6 {
                    self.alpha[i] -= 6;
                }
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if life > 40 {
                    self.phase[i] = 0;
                }
            }
            let mut radius = 22.5 + self.spread[i];
            radius -= self.height[i] * self.height[i] * 0.01;
            if intensity < 40 {
                radius *= if life > 40 {
                    f32::from(intensity) / 40.
                } else {
                    f32::from(40 - intensity) / 40. + 1.
                };
            }
            self.radius[i] = radius;
            let point = &mut self.position[i];
            *point = center;
            point[1] += self.height[i];
            point[0] += self.angle[i].sin() * radius;
            point[2] += self.angle[i].cos() * radius;
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..24 {
            if self.phase[i] != 0 && self.timer[i] != 0 {
                particle(
                    view,
                    self.position[i],
                    self.size[i],
                    self.tile[i],
                    self.alpha[i],
                    None,
                );
            }
        }
    }
}

impl Mist {
    fn advance(
        &mut self,
        rng: &mut Random,
        center: Vector,
        life: i16,
        intensity: i16,
        wind: Option<Vector>,
    ) {
        for i in 0..24 {
            if self.phase[i] == 0 {
                let spread = f32::from(intensity) / 40. * 45.;
                let d = [
                    (rng.unit() - 0.5) * spread,
                    (rng.unit() - 0.3) * (spread * 0.8),
                    (rng.unit() - 0.5) * spread,
                    0.,
                ];
                self.position[i] = add(center, d);
                self.position[i][1] -= 21.;
                self.position[i][3] = 1.;
                self.velocity[i] = scale(d, 0.1);
                self.angle[i] = (rng.unit() - 0.5) * PI;
                self.spin[i] = (rng.unit() - 0.5) * 0.3;
                self.timer[i] = rng.below(40) as i16;
                self.size[i] = 54.;
                self.alpha[i] = (self.timer[i] * 6) as u8;
                self.tile[i] = rng.below(4) as i16;
                self.phase[i] = 1;
            } else {
                self.velocity[i] = scale(self.velocity[i], 0.95);
                self.velocity[i][1] += 0.15;
                if let Some(w) = wind {
                    self.position[i] = add(self.position[i], scale(w, 0.45));
                }
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if life > 40 {
                    self.phase[i] = 0;
                }
                self.size[i] -= 1.2;
                if self.alpha[i] >= 6 {
                    self.alpha[i] -= 6;
                }
                if self.timer[i] % 6 == 0 {
                    self.tile[i] += 1;
                }
                if self.tile[i] > 3 {
                    self.tile[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..24 {
            if self.phase[i] != 0 && self.timer[i] != 0 {
                particle(
                    view,
                    self.position[i],
                    self.size[i],
                    self.tile[i],
                    self.alpha[i],
                    Some(self.angle[i]),
                );
            }
        }
    }
}

fn particle(view: &mut View, point: Vector, size: f32, tile: i16, alpha: u8, angle: Option<f32>) {
    let u = (f32::from(tile) * 32. + 0.5) / 256.;
    let mut vertices = Vertex::square(size, [u, 160.5 / 256., u + 31. / 256., 191.5 / 256.]);
    let tint = if let Some(angle) = angle {
        let x = angle.cos() * size;
        let y = angle.sin() * size;
        for (vertex, [a, b]) in vertices
            .iter_mut()
            .zip([[-x, -y], [y, -x], [-y, x], [x, y]])
        {
            vertex.x = a;
            vertex.y = b;
        }
        0x37424c
    } else {
        0x30323c
    };
    vertices.swap(2, 3);
    view.billboard(
        Vec3::from_slice(&point),
        vertices,
        u32::from(alpha) << 24 | tint,
        Material::Add(6),
    );
}

pub(super) fn frame(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    id: u32,
    frame: &Frame,
    mode: u32,
) -> Result<()> {
    let mut effect: Cloud = ram.read(id + DATA)?;
    if mode != 0 {
        if effect.fade != 0 && ram.read::<i16>(effect.fade)? != 0 {
            effect.life = 40;
        }
        if mode & 2 != 0 || effect.life == 0 {
            return Tasks::destroy(ram, id);
        }
        effect.center = ram.read(effect.source)?;
        effect.life -= 1;
        if effect.intensity < 40 {
            effect.intensity += 1;
        }
        if effect.life < 40 {
            effect.intensity = effect.life;
        }
        effect.glow.advance(rng, effect.life, effect.intensity);
    }
    if effect.glow.phase != 0 {
        for _ in 0..=frame.split {
            frame.primary(ram, |view| effect.glow.draw(view, effect.center, rng))?;
        }
    }
    if mode != 0 {
        effect
            .orbit
            .advance(rng, effect.center, effect.life, effect.intensity);
    }
    frame.draw_views(ram, |view| effect.orbit.draw(view))?;
    if mode != 0 {
        effect.mist.advance(
            rng,
            effect.center,
            effect.life,
            effect.intensity,
            frame.wind_vector(ram)?,
        );
        ram.write(id + DATA, bytes_of(&effect))?;
    }
    frame.draw_views(ram, |view| effect.mist.draw(view))
}

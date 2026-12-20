use super::*;
use crate::random::Random;

// A single allocation contains a complete task header per particle.
// Only the first header is linked into the scheduler.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Particle {
    task: [u32; 8],
    origin: Vector,
    reserved: u32,
    position: Vector,
    velocity: Vector,
    unused: Vector,
    size: f32,
    tile: i16,
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
    life: i16,
    phase: i16,
    pad: i16,
}

fn floor<S>(host: &mut Host<S>, ram: &mut Memory<'_>, p: Vector) -> Result<Vector> {
    let (mut y, hit) = host
        .collision
        .effect_clearance(&host.terrain, Vec3::from_slice(&p), 1.);
    if let Some(hit) = hit {
        let roles = host.cues.roles;
        let index = ram.read::<u32>(roles.buffer)? + roles.hit;
        ram.write(index, bytes_of(&hit))?;
    }
    if y > 0. && y < 10. {
        y = 0.;
    }
    Ok([p[0], y, p[2], p[3]])
}

fn init<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    layer: Layer,
    particles: &mut [Particle],
) -> Result<()> {
    let origin = particles[0].origin;
    let p = &mut particles[0];
    match layer {
        Wave | Reflection | Ground | Flare => {
            p.life = match layer {
                Wave => 20,
                Ground => 220,
                _ => 40,
            };
            if layer == Flare {
                p.size = 16.;
            } else {
                p.position = floor(host, ram, origin)?;
                p.size = if layer == Wave { 32. } else { 12. };
                let dy = p.position[1] - origin[1];
                if p.position[1] < 0. && dy != 0. {
                    p.size /= if layer == Wave { dy / 4. } else { dy };
                }
            }
            match layer {
                Wave => p.alpha = 128,
                Ground => p.alpha = 48,
                _ => p.tint([255, 255, 255, 204]),
            }
        }
        Sparks => {
            let rng = &mut host.rng;
            for p in &mut particles[..30] {
                p.position = origin;
                p.position[1] -= 10.;
                p.velocity[0] = (rng.unit() - 0.5) * 18.;
                p.velocity[2] = (rng.unit() - 0.5) * 18.;
                p.velocity[1] = (rng.unit() - 0.7) * 18.;
                p.life = rng.below(30) as i16 + 70;
                p.size = 8.;
                p.tint([255, 255, 255, rng.below(10) as u8 + 239]);
            }
            particles[0].life = 70;
            particles[29].life = 90;
            particles.copy_within(0..30, 30);
        }
        Smoke => {
            let rng = &mut host.rng;
            for p in &mut *particles {
                p.position = origin;
                p.velocity[0] = (rng.unit() - 0.5) * 2.;
                p.velocity[2] = (rng.unit() - 0.5) * 2.;
                p.velocity[1] = rng.unit() - 0.9;
                p.life = rng.below(35) as i16 + 200;
                p.size = rng.unit() * 10. + 6.;
                p.alpha = rng.below(20) as u8 + 223;
            }
            particles[0].life = 200;
            particles[9].life = 225;
        }
        Embers => {
            for p in &mut *particles {
                p.life = host.rng.below(40) as i16 + 95;
                p.position = floor(host, ram, origin)?;
                p.position[0] += (host.rng.unit() - 0.5) * 250.;
                p.position[2] += (host.rng.unit() - 0.5) * 250.;
                p.size = host.rng.unit() * 64. + 64.;
                p.tint([255, 176, 99, 204]);
            }
            particles[0].life = 95;
            particles[6].life = 115;
        }
        _ => unreachable!(),
    }
    particles[0].phase = 1;
    Ok(())
}

impl Particle {
    fn tint(&mut self, [r, g, b, a]: [u8; 4]) {
        self.red = r;
        self.green = g;
        self.blue = b;
        self.alpha = a;
    }
    fn travel(&mut self, scale: f32) {
        for i in 0..3 {
            self.velocity[i] *= scale;
            self.position[i] += self.velocity[i];
        }
    }
    fn flash(&mut self, layer: Layer) {
        if layer == Flare {
            self.size += 26.;
            if self.life > 22 {
                self.size -= 7.;
            }
        } else {
            self.size += 24.;
        }
        self.alpha = self.alpha.saturating_sub(if self.life > 27 {
            5
        } else if self.alpha >= 80 {
            50
        } else {
            7
        });
        if self.green > 176 {
            self.green -= 7;
        }
        if self.blue > 99 {
            self.blue -= 12;
        }
    }
    fn smoke(&mut self) {
        self.velocity[1] -= 0.05;
        self.travel(if (166..177).contains(&self.life) {
            1.05
        } else {
            1.
        });
        if self.life >= 164 {
            self.size += 2.;
        } else if self.life % 3 != 0 {
            self.size += 1.;
        }
        if self.alpha > 160 {
            self.alpha -= 1;
        } else if self.alpha > 48 {
            self.alpha -= 4;
        } else if self.life % 3 == 0 {
            self.alpha = self.alpha.saturating_sub(1);
        }
        if self.life % 4 == 0 {
            self.tile = (self.tile + 1) % 4;
        }
    }
    fn spark(&mut self) {
        self.velocity[1] += 0.2;
        self.travel(if self.life > 44 { 0.92 } else { 1. });
        self.alpha = self
            .alpha
            .saturating_sub(if self.alpha > 30 { 4 } else { 2 });
        if self.green > 136 {
            self.green -= 5;
        }
        if self.blue > 79 {
            self.blue -= 8;
        }
        self.size += 3.;
        if self.life % 7 == 0 && self.tile < 3 {
            self.tile += 1;
        }
    }
    fn active(&self, layer: Layer) -> bool {
        self.life
            < match layer {
                Ground => 200,
                Wave => 21,
                Flare | Reflection => 30,
                Smoke => 180,
                _ => 60,
            }
    }
    fn advance(&mut self, layer: Layer, rng: &mut Random) {
        match layer {
            Wave => {
                if self.size > 1. {
                    self.size += 16.;
                } else if self.size < -1. {
                    self.size -= 16.;
                }
                self.alpha = self.alpha.saturating_sub(8);
            }
            Ground => {
                self.size += rng.unit() * 2. + 2.;
                if self.size > 100. {
                    self.size += 1.;
                }
                if self.alpha <= 1 || self.life % 4 == 0 {
                    self.alpha = self.alpha.saturating_sub(1);
                }
            }
            Reflection | Flare => self.flash(layer),
            Embers => {
                self.alpha = self.alpha.saturating_sub(if self.life > 57 {
                    5
                } else if self.alpha >= 80 {
                    30
                } else {
                    2
                })
            }
            Smoke => self.smoke(),
            Sparks => self.spark(),
            _ => unreachable!(),
        }
    }
    fn draw(&self, view: &mut View, layer: Layer) {
        let tint = u32::from_be_bytes([self.alpha, self.red, self.green, self.blue]);
        let alpha = u32::from(self.alpha) << 24;
        let add = Material::Add(6);
        let pos = Vec3::from_slice(&self.position);
        let r = self.size;
        let (uv, scale, color, material) = match layer {
            Wave => ([128., 32., 160., 64.], r * 1.5, alpha | 0xffffff, add),
            Reflection => ([128., 64., 192., 128.], r * 1.5, tint, add),
            Ground => (
                [224., 64., 256., 96.],
                r,
                alpha | 0x303030,
                Material::Subtract(6),
            ),
            Embers => ([192., 192., 255., 255.], r, tint, add),
            Flare => ([128., 64., 191., 127.], r * 1.5, tint, add),
            Smoke => {
                let u = f32::from(self.tile) * 32.;
                (
                    [u + 1., 225., u + 31., 255.],
                    r,
                    alpha | 0x080808,
                    Material::Alpha(6),
                )
            }
            Sparks => {
                let u = f32::from(self.tile % 2) * 64. + 128.;
                let v = f32::from(self.tile / 2) * 64. + 128.;
                ([u, v, u + 63., v + 63.], r, tint, add)
            }
            _ => unreachable!(),
        };
        let mut quad = Vertex::square(scale, uv.map(|v| v / 256.));
        if matches!(layer, Flare | Smoke | Sparks) {
            let center = if layer == Flare {
                Vec3::from_slice(&self.origin)
            } else {
                pos
            };
            view.billboard(center, quad, color, material);
        } else {
            for (vertex, (x, z)) in
                quad.iter_mut()
                    .zip([(scale, 0.), (0., scale), (0., -scale), (-scale, 0.)])
            {
                vertex.x = x;
                vertex.y = z;
            }
            view.horizontal(pos - Vec3::Y * 5., quad, color, material);
        }
    }
}

pub(super) fn step<const N: usize, S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    blast: &Blast<'_>,
) -> Result<bool> {
    let layer = blast.layer;
    let id = blast.id;
    let mut group = ram.read::<[Particle; N]>(id)?;
    if blast.update && layer == Flare && group[0].life == 0 {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    let mut select = false;
    if group[0].phase == 0 && blast.update {
        init(host, ram, layer, &mut group)?;
    } else if group[0].phase != 0 || layer == Wave {
        if blast.update {
            if layer == Flare && group[0].life == 30 {
                host.lights.flash(
                    Vec3::from_slice(&group[0].origin).to_array(),
                    [2., 1.8, 1.16],
                    500.,
                );
            }
            for i in 0..N {
                if !group[i].active(layer) {
                    continue;
                }
                if layer == Sparks && i >= 30 {
                    group[i] = group[i - 30];
                    group[i].travel(0.5);
                } else {
                    group[i].advance(layer, &mut host.rng);
                }
            }
        }
        if N > 1 || group[0].active(layer) {
            // In the portable build the flare's clipping matrix overlaps
            // the unset light color of an immediately following rocket trail.
            if layer == Flare && blast.update {
                host.spark_tail = blast
                    .scene
                    .frame
                    .view(ram, blast.scene.frame.split as usize)?
                    .projection[2];
            }
            select = blast.draw(ram, |view| {
                for p in &group {
                    if p.active(layer) {
                        p.draw(view, layer);
                    }
                }
            })?;
        }
    }
    if blast.update {
        let expired = group[N - 1].life == 0;
        for p in &mut group {
            if N == 1 || p.life > 0 {
                p.life -= 1;
            }
        }
        ram.write(id, bytes_of(&group))?;
        if expired || (N > 1 && group[N - 1].life == 0) {
            Tasks::destroy(ram, id)?;
        }
    }
    Ok(select)
}

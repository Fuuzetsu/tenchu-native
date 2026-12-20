use super::*;
use crate::terrain::Activity;
use std::f32::consts::{FRAC_PI_4, PI};

// The fire and smoke arrays have different strides. The contact task
// reads the radius and lifetime directly from the shared header.
#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Ring {
    center: Vector,
    points: [Vector; 8],
    radius: f32,
    speed: f32,
    angle: [f32; 8],
    spin: f32,
    life: i16,
    phase: i16,
    fire: [Fire; 8],
    smoke: [Smoke; 8],
    rotation: f32,
    turn: f32,
    opacity: u8,
    pad: u8,
    ring: i16,
    size: f32,
    alpha: u8,
    reserved: u8,
    flash: i16,
}

macro_rules! particles {
    ($group:ident,$n:literal) => {
        #[derive(Clone, Copy, Zeroable, Pod)]
        #[repr(C)]
        struct $group {
            position: [Vector; $n],
            velocity: [Vector; $n],
            angle: [f32; $n],
            spin: [f32; $n],
            size: [f32; $n],
            alpha: [u8; $n],
            tile: [i16; $n],
            phase: [i16; $n],
            remaining: [i16; $n],
        }
        impl $group {
            fn cloud(&mut self) -> Cloud<'_> {
                Cloud {
                    position: &mut self.position,
                    velocity: &mut self.velocity,
                    angle: &mut self.angle,
                    spin: &mut self.spin,
                    size: &mut self.size,
                    alpha: &mut self.alpha,
                    tile: &mut self.tile,
                    phase: &mut self.phase,
                    remaining: &mut self.remaining,
                }
            }
        }
    };
}
particles!(Fire, 24);
particles!(Smoke, 16);

struct Cloud<'a> {
    position: &'a mut [Vector],
    velocity: &'a mut [Vector],
    angle: &'a mut [f32],
    spin: &'a mut [f32],
    size: &'a mut [f32],
    alpha: &'a mut [u8],
    tile: &'a mut [i16],
    phase: &'a mut [i16],
    remaining: &'a mut [i16],
}

impl Cloud<'_> {
    fn advance(
        &mut self,
        rng: &mut Random,
        point: Vector,
        center: Vector,
        life: i16,
        wind: Option<Vector>,
        smoke: bool,
    ) {
        let distance = Vec3::from_slice(&point).distance(Vec3::from_slice(&center));
        for i in 0..self.phase.len() {
            if self.phase[i] == 0 {
                let delta = [
                    (rng.unit() - 0.5) * 5.,
                    if smoke {
                        (rng.unit() - 0.8) * 4.
                    } else {
                        (rng.unit() - 1.) * 2.
                    },
                    (rng.unit() - 0.5) * 5.,
                    0.,
                ];
                self.position[i] = add(if smoke && i % 8 >= 4 { center } else { point }, delta);
                self.velocity[i] = delta.map(|v| v * 0.5);
                if life > if smoke { 70 } else { 100 } {
                    for v in &mut self.velocity[i][..3] {
                        *v *= 6.;
                    }
                }
                self.angle[i] = (rng.unit() - 0.5) * if smoke { TAU } else { PI };
                self.spin[i] = (rng.unit() - 0.5) * if smoke { 0.2 } else { 0.5 };
                let lifetime = if smoke { 80 } else { 40 };
                self.remaining[i] = rng.below(lifetime) as i16;
                self.size[i] = ((if smoke { 130. } else { 100. }) - distance * 0.08)
                    * f32::from(self.remaining[i])
                    / lifetime as f32;
                self.alpha[i] = self.remaining[i] as u8 * if smoke { 1 } else { 4 };
                self.tile[i] = rng.below(4) as i16;
                if !smoke || life < if i < 8 { 90 } else { 75 } {
                    self.phase[i] = 1;
                }
            } else {
                let v = &mut self.velocity[i];
                for d in &mut v[..3] {
                    *d *= 0.95;
                }
                v[1] -= if smoke { 0.2 } else { 0.25 };
                if let Some(wind) = wind {
                    self.position[i] = add(self.position[i], wind);
                }
                self.position[i] = add(self.position[i], *v);
                self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                if self.remaining[i] != 0 {
                    self.remaining[i] -= 1;
                } else if life >= if smoke { 110 } else { 40 } {
                    self.phase[i] = 0;
                }
                if smoke {
                    self.size[i] += 1.;
                    self.alpha[i] = self.alpha[i].saturating_sub(1 + u8::from(i < 8));
                } else {
                    if life > 95 {
                        self.size[i] -= 0.4;
                    } else {
                        self.size[i] *= 0.97;
                    }
                    if self.alpha[i] >= 4 {
                        self.alpha[i] -= 4;
                    }
                    if self.remaining[i] < 13 && self.alpha[i] >= 2 {
                        self.alpha[i] -= 2;
                    }
                }
                if self.remaining[i] % 6 == 0 {
                    self.tile[i] = (self.tile[i] + 1) & 3;
                }
            }
        }
    }

    fn submit(&self, view: &mut View, range: std::ops::Range<usize>, smoke: bool) -> bool {
        let n = range.len() as f32;
        let center = self.position[range.clone()]
            .iter()
            .map(|&[x, y, z, _]| Vec3::new(x, -y, z))
            .sum::<Vec3>()
            / n;
        let mut world = view.inverse_camera();
        world[3] = center.extend(1.).to_array();
        let (depth, outside) = view.test_point(world[3]);
        if outside {
            return false;
        }
        let tag = if range.start == 0 {
            tag::QUADS
        } else {
            tag::QUADS_ADD
        };
        let start = view.header(depth, tag, Some(6), world);
        let mut count = 0;
        for i in range {
            if self.phase[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.position[i];
            let size = self.size[i];
            let (dx, dy) = if smoke {
                (self.angle[i].cos() * size, self.angle[i].sin() * size)
            } else {
                (size, size)
            };
            let uv_top = if !smoke {
                96.5
            } else if i < 8 {
                64.5
            } else {
                32.5
            };
            let left = f32::from(self.tile[i]) * 32. + 0.5;
            let alpha = u32::from(self.alpha[i]);
            let color = if !smoke {
                alpha << 24 | 0x5558c3
            } else if i < 8 {
                (alpha / 2) << 24 | 0x808080
            } else {
                alpha << 24 | 0x101010
            };
            for j in [0, 1, 3, 2] {
                let point = Point {
                    position: [
                        x + [-dx, -dy, dy, dx][j] - center.x,
                        -y + [-dy, dx, -dx, dy][j] - center.y,
                        z - center.z,
                    ],
                    color,
                    uv: [
                        (left + [0., 31.][j % 2]) / 256.,
                        (uv_top + [0., 31.][j / 2]) / 256.,
                    ],
                };
                view.words
                    .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&point)));
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
        true
    }
}

pub(super) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, center: Vector) -> Result<u32> {
    let mut ring = Ring::zeroed();
    ring.center = center;
    ring.points = [center; 8];
    ring.life = 110;
    schedule(host, ram, *b"Kary", [op::StepKaryu, op::DrawKaryu], &ring)
}

impl Ring {
    fn move_out(&mut self) {
        self.speed *= 0.99;
        self.spin *= 0.98;
        if self.radius < 400. {
            self.radius += self.speed;
        }
        for (angle, p) in self.angle.iter_mut().zip(&mut self.points) {
            if self.radius < 400. {
                *angle = wrap(*angle + self.spin);
            }
            *p = self.center;
            p[0] += angle.sin() * self.radius;
            p[2] += angle.cos() * self.radius;
        }
    }
    fn brighten(&mut self, rng: &mut Random) {
        if self.ring == 0 {
            self.rotation = wrap(rng.unit() * TAU);
            self.turn = 0.03;
            self.opacity = 60;
            self.ring = 1;
        } else {
            self.rotation = wrap(self.rotation + self.turn);
            self.opacity = self.opacity.saturating_sub(1);
        }
        if self.life > 95 {
            if self.flash == 0 {
                self.alpha = 120;
                self.flash = 1;
            } else {
                self.size += 40.;
                if self.alpha >= 8 {
                    self.alpha -= 8;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        let [x, y, z, _] = self.center;
        let point = Vec3::new(x, -y, z);
        let (depth, rejected) = view.test_point(point.extend(1.).to_array());
        if !rejected {
            let c = self.rotation.cos() * 300.;
            let s = self.rotation.sin() * 300.;
            let corners = [(-c, s), (s, c), (-s, -c), (c, -s)]
                .map(|(dx, dz)| Vec3::new(x + dx, -y + 7., z + dz));
            let uv = Vertex::square(0., [0.002, 0.502, 0.4373, 0.9373]).map(|v| [v.u, v.v]);
            view.world_quad(
                depth,
                Material::Add(8),
                corners,
                uv,
                [u32::from(self.opacity) << 24 | 0x808080; 4],
            );
        }
        if self.life > 95 && self.flash != 0 && !view.test_point(point.extend(1.).to_array()).1 {
            let quad = Vertex::diamond(self.size, [0.5, 0.125, 0.625, 0.25]);
            view.world_quad(
                depth,
                Material::Add(6),
                quad.map(|v| Vec3::new(x + v.x, -y + 6., z + v.y)),
                quad.map(|v| [v.u, v.v]),
                [u32::from(self.alpha) << 24 | 0x808080; 4],
            );
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    update: bool,
) -> Result<bool> {
    let mut ring = ram.read::<Ring>(id + 32)?;
    if update && (scene.end || ring.life == 0) {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    if ring.phase == 0 {
        if update {
            ring.phase = 1;
            ring.speed = 7.;
            ring.spin = 0.03;
            ring.angle = std::array::from_fn(|i| wrap(i as f32 * FRAC_PI_4));
            ring.life -= 1;
            ram.write(id + 32, bytes_of(&ring))?;
        }
        return Ok(false);
    }
    if update {
        ring.move_out();
    }
    let activity = Activity::sample(host, ram)?;
    let visible =
        |p: Vector| activity.visible(Vec3::from_slice(&p), &host.terrain, &host.files.regions);
    let wind = scene.frame.wind_vector(ram)?;
    let mut views = (0..=scene.frame.split)
        .map(|i| scene.frame.view(ram, i as usize))
        .collect::<Result<Vec<_>>>()?;
    for (i, p) in ring.points.into_iter().enumerate() {
        if !visible(p) {
            continue;
        }
        let mut fire = ring.fire[i].cloud();
        let mut smoke = ring.smoke[i].cloud();
        if update {
            fire.advance(&mut host.rng, p, ring.center, ring.life, wind, false);
            smoke.advance(&mut host.rng, p, ring.center, ring.life, wind, true);
        }
        for view in &mut views {
            if fire.submit(view, 0..12, false) {
                fire.submit(view, 12..24, false);
            }
            if ring.life > 0 {
                smoke.submit(view, 0..16, true);
            }
        }
    }
    let active = ring.life > 50 && visible(ring.center);
    if active && update {
        ring.brighten(&mut host.rng);
    }
    for mut view in views {
        if active && ring.ring != 0 {
            ring.draw(&mut view);
        }
        scene.frame.append(ram, &view)?;
    }
    if update {
        ring.life -= 1;
        ram.write(id + 32, bytes_of(&ring))?;
    }
    Ok(active && ring.ring != 0)
}

//! A guard cancel lights the scene, throws forty streaks and expands two
//! tilted waves. The magic guard instead follows the model's current yaw.
use super::{Frame, Material, Vertex, View, tag};
use crate::{
    host::{Host, Memory, op},
    math::{self, IDENTITY},
    model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::Result;

type Vector = [f32; 4];

fn relative(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i] + b[i])
}
fn world([x, y, z, _]: Vector) -> Vec3 {
    Vec3::new(x, -y, z)
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Magic {
    model: u32,
    center: Vector,
    radius: f32,
    visible: i16,
    life: i16,
    corners: [[Vector; 4]; 2],
    angles: [[f32; 4]; 2],
    alpha: u8,
    pad: [u8; 3],
}

impl Magic {
    fn advance(&mut self, yaw: f32) {
        self.life -= 1;
        self.visible = 1;
        let rotation = math::multiply(IDENTITY, math::rotation_y(yaw));
        for (i, speed) in [0.02, 0.04].into_iter().enumerate() {
            for k in 0..4 {
                let angle = math::wrap(self.angles[i][k] + speed);
                self.angles[i][k] = angle;
                let point = [angle.sin() * self.radius, angle.cos() * self.radius, 0., 0.];
                self.corners[i][k] = relative(math::transform(&rotation, point), self.center);
            }
        }
        self.alpha = (self.life * 4) as u8;
    }

    fn draw(&self, view: &mut View) {
        for ring in self.corners {
            let points = ring.map(world);
            // Sum in angular order before swapping the final two vertices for the strip.
            let center = points.into_iter().sum::<Vec3>() * 0.25;
            let (depth, outside) = view.test_point(center.extend(1.).to_array());
            if !outside {
                view.world_quad(
                    depth,
                    Material::Add(8),
                    [0, 1, 3, 2].map(|i| points[i]),
                    [[0.75, 0.5], [1., 0.5], [0.75, 0.75], [1., 0.75]],
                    [(u32::from(self.alpha) << 24) | 0x1c2630; 4],
                );
            }
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flash {
    angle: f32,
    spin: f32,
    alpha: u8,
    pad: u8,
    phase: i16,
}

impl Flash {
    fn advance(&mut self, rng: &mut Random) {
        match self.phase {
            0 => {
                self.angle = math::wrap((rng.unit() - 0.5) * TAU);
                self.spin = -0.03;
                self.alpha = 30;
                self.phase = 1;
            }
            1 => {
                self.angle = math::wrap(self.angle + self.spin);
                self.alpha = self.alpha.saturating_sub(1);
            }
            _ => {}
        }
    }
    fn draw(&self, view: &mut View, center: Vector) {
        if self.phase == 0 {
            return;
        }
        let c = self.angle.cos() * 100.;
        let s = self.angle.sin() * 100.;
        let points = [(c, -s), (-s, -c), (s, c), (-c, s)];
        let vertices = std::array::from_fn(|i| Vertex {
            x: points[i].0,
            y: points[i].1,
            u: [0.5, 111.5][i / 2] / 256.,
            v: [128.5, 239.5][i % 2] / 256.,
        });
        view.billboard(
            Vec3::from_slice(&center),
            vertices,
            (u32::from(self.alpha) << 24) | 0x808080,
            Material::Add(8),
        );
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Streaks {
    points: [[Vector; 2]; 40],
    velocity: [Vector; 40],
    alpha: [u8; 40],
    life: [i16; 40],
    unused: i16,
    phase: i16,
}

impl Streaks {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        match self.phase {
            0 => {
                for i in 0..40 {
                    let mut p = center;
                    for (axis, component) in p[..3].iter_mut().enumerate() {
                        let v = (rng.unit() - 0.5) * 10.;
                        self.velocity[i][axis] = v;
                        *component += v * 5.;
                    }
                    self.velocity[i][3] = 0.;
                    self.points[i] = [p; 2];
                    self.life[i] = (rng.below(20) + 10) as i16;
                    self.alpha[i] = (self.life[i] * 10) as u8;
                }
                self.phase = 1;
            }
            1 => {
                for i in 0..40 {
                    let [head, tail] = &mut self.points[i];
                    *tail = *head;
                    for axis in 0..3 {
                        let v = &mut self.velocity[i][axis];
                        *v *= 0.98;
                        tail[axis] -= *v * 3.;
                        head[axis] += *v;
                    }
                    if self.alpha[i] >= 10 {
                        self.alpha[i] -= 10;
                    }
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    }
                }
            }
            _ => {}
        }
    }
    fn draw(&self, view: &mut View) {
        if self.phase == 0 {
            return;
        }
        let center = self.points.iter().map(|p| world(p[0])).sum::<Vec3>() * (1. / 40.);
        let (depth, outside) = view.test_point(center.extend(1.).to_array());
        if outside {
            return;
        }
        let start = view.solid_header(tag::LINES_ADD, depth);
        let mut count = 0;
        for i in 0..40 {
            if self.life[i] == 0 {
                continue;
            }
            let [a, b] = self.points[i].map(world);
            view.words.extend(a.to_array().map(f32::to_bits));
            view.words.push((u32::from(self.alpha[i]) << 24) | 0xff8850);
            view.words.extend(b.to_array().map(f32::to_bits));
            view.words.push(0xffe890);
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Waves {
    points: [[Vector; 4]; 2],
    rotation: [Vector; 2],
    radius: [f32; 2],
    alpha: u8,
    pad: u8,
    phase: i16,
}

impl Waves {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        match self.phase {
            0 => {
                for i in 0..2 {
                    let angle = std::array::from_fn::<_, 3, _>(|_| (rng.unit() - 0.5) * TAU);
                    self.rotation[i] = [angle[0], angle[1], angle[2], 0.];
                    self.radius[i] = rng.unit() * 10.;
                    self.points[i] = [center; 4];
                }
                self.alpha = 120;
                self.phase = 1;
            }
            1 => {
                for i in 0..2 {
                    self.radius[i] += 12.;
                    let r = self.radius[i];
                    let [pitch, yaw, roll, _] = self.rotation[i];
                    let mut matrix = math::pitch_yaw(pitch, yaw);
                    if roll.to_bits() != 0 {
                        matrix = math::multiply(matrix, math::rotation_z(roll));
                    }
                    self.points[i] = [(-r, -r), (r, -r), (-r, r), (r, r)]
                        .map(|(x, z)| relative(center, math::transform(&matrix, [x, 0., z, 0.])));
                }
                self.alpha = self.alpha.saturating_sub(8);
            }
            _ => {}
        }
    }
    fn draw(&self, view: &mut View) {
        if self.phase == 0 || self.alpha == 0 {
            return;
        }
        for points in self.points {
            view.centered_quad(
                points.map(world),
                [[0.875, 0.125], [1., 0.125], [0.875, 0.25], [1., 0.25]],
                (u32::from(self.alpha) << 24) | 0x1c1c1c,
                Material::Alpha(6),
            );
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Cancel {
    center: Vector,
    timer: i16,
    pad: i16,
    flash: Flash,
    sparks: Streaks,
    waves: Waves,
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    magic: bool,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(d)?;
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: if magic { 23000 } else { 23010 },
            group: 17,
            label: if magic { *b"MGar" } else { *b"GCnc" },
            size: 32
                + if magic {
                    size_of::<Magic>()
                } else {
                    size_of::<Cancel>()
                } as u32,
        },
    )?;
    if magic {
        let rings = Magic {
            model: a,
            center: ram.read(b)?,
            radius: ram.read(c)?,
            life: 30,
            angles: [std::array::from_fn(|i| math::wrap(i as f32 * PI / 2.)); 2],
            ..Magic::zeroed()
        };
        ram.write(task + 32, bytes_of(&rings))?;
    } else {
        let center = if a == 0 {
            model::joint_point(ram, b, c)?
        } else {
            let last = ram.read::<u16>(a + 166)?.wrapping_sub(1) & 7;
            let [begin, end] = ram.read::<[Vector; 2]>(a + 664 + u32::from(last) * 32)?;
            let mut offset = std::array::from_fn(|i| end[i] - begin[i]);
            for axis in &mut offset[..3] {
                *axis *= 0.6;
            }
            relative(offset, begin)
        };
        let cancel = Cancel {
            center,
            timer: 30,
            ..Cancel::zeroed()
        };
        ram.write(task + 32, bytes_of(&cancel))?;
        let frame: Frame = ram.read(d + 8)?;
        frame.primary(ram, |view| view.screen_quad(0xffffff, 0x40808080, true))?;
    }
    Ok(task)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    if op != op::StepGuardEffect {
        return start(host, ram, op == op::MagicGuard, args);
    }
    let [task, address, mode, _] = args;
    let frame: Frame = ram.read(address)?;
    let update = mode & 2 != 0;
    let end = mode & 4 != 0;
    if mode & 1 != 0 {
        let mut magic: Magic = ram.read(task + 32)?;
        if update {
            if end || magic.life == 0 || ram.read::<u32>(magic.model + 212)? & 0x400 != 0 {
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
            magic.advance(ram.read(magic.model + 132)?);
            ram.write(task + 32, bytes_of(&magic))?;
        }
        if magic.visible == 0 {
            return Ok(0);
        }
        frame.draw_views(ram, |view| magic.draw(view))?;
    } else {
        let mut cancel: Cancel = ram.read(task + 32)?;
        if update {
            if end || cancel.timer == 0 {
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
            cancel.flash.advance(&mut host.rng);
            cancel.sparks.advance(&mut host.rng, cancel.center);
            cancel.waves.advance(&mut host.rng, cancel.center);
        }
        frame.draw_views(ram, |view| {
            cancel.flash.draw(view, cancel.center);
            cancel.sparks.draw(view);
            cancel.waves.draw(view);
        })?;
        if update {
            cancel.timer -= 1;
            if cancel.timer > 25 {
                host.lights
                    .flash(Vec3::from_slice(&cancel.center).to_array(), [1.; 3], 100.);
            }
            ram.write(task + 32, bytes_of(&cancel))?;
        }
        return Ok(u32::from(
            cancel.sparks.phase != 0 || cancel.waves.phase != 0,
        ));
    }
    Ok(1)
}

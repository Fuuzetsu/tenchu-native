//! The red flash draws the sphere, then all rays, then vertical bolts in
//! both views. The last half of each group subtracts from the scene.
use super::schedule;
use crate::{
    effects::{
        Frame, Material, Point, Vertex, View,
        arc::{self, Stroke},
        directed,
        impact::add,
        scatter, sphere,
    },
    host::{Host, Memory, op},
    math::{self, wrap},
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::Result;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ray {
    points: [Vector; 10],
    width: [f32; 10],
    delay: i16,
    life: i16,
    active: u32,
}

impl Ray {
    fn advance(&mut self, rng: &mut Random, center: Vector, radius: f32) {
        if self.active == 0 {
            if self.delay != 0 {
                self.delay -= 1;
                return;
            }
            let offset = [
                (rng.unit() - 0.5) * 5.,
                (rng.unit() - 1.) * 2.,
                (rng.unit() - 0.5) * 5.,
                0.,
            ];
            let step = directed(offset, (radius * 0.5 * 0.02) * ((rng.unit() + 1.) * 6.));
            self.points[0] = add(center, offset);
            for i in 1..10 {
                self.points[i] = add(add(self.points[i - 1], step), scatter(rng, 6.));
            }
            self.width.fill_with(|| (rng.unit() + 1.) * 3.);
            self.life = (rng.below(6) + 2) as i16;
            self.active = 1;
        } else {
            for p in &mut self.points {
                *p = add(*p, scatter(rng, 6.));
            }
            self.width[1..9].fill_with(|| (rng.unit() + 1.) * 3.);
            if self.life != 0 {
                self.life -= 1;
            } else {
                self.delay = rng.below(20) as i16;
                self.active = 0;
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Bolt {
    points: [Vector; 12],
    width: [f32; 12],
    life: i16,
    active: i16,
}
impl Bolt {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        if self.active == 0 {
            let offset = [(rng.unit() - 0.5) * 20., 0., (rng.unit() - 0.5) * 20., 0.];
            self.points[0] = add(center, offset);
            for i in 1..12 {
                let offset = [
                    (rng.unit() - 0.5) * 20.,
                    (rng.unit() - 1.5) * 30.,
                    (rng.unit() - 0.5) * 20.,
                    0.,
                ];
                self.points[i] = add(self.points[i - 1], offset);
            }
            self.width[..11].fill_with(|| (rng.unit() + 1.) * 4.);
            self.width[11] = 1.;
            self.life = (rng.below(6) + 2) as i16;
            self.active = 1;
        } else {
            for p in &mut self.points {
                *p = add(*p, scatter(rng, 10.));
            }
            for width in &mut self.width[..11] {
                *width += (rng.unit() - 0.5) * 2.;
            }
            self.life = (self.life - 1).max(0);
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ember {
    point: Vec3,
    velocity: Vec3,
    size: f32,
    timer: i16,
    alpha: u8,
    pad: u8,
}
impl Ember {
    fn advance(&mut self, rng: &mut Random, center: Vec3, life: i16) {
        if life == 49 {
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 10.,
                (rng.unit() - 2.) * 4.,
                (rng.unit() - 0.5) * 10.,
            );
            self.point = center + self.velocity;
            self.size = rng.unit() * 1.5 + 0.5;
            self.timer = rng.below(life.into()) as i16;
        } else {
            self.velocity.y += 0.2;
            self.point += self.velocity;
            self.alpha = (self.timer * 2) as u8;
            self.timer = (self.timer - 1).max(0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spark {
    center: Vector,
    radius: f32,
    flash: i16,
    life: i16,
    rays: [Ray; 10],
    bolts: [Bolt; 4],
    embers: [Ember; 6],
}

impl Spark {
    fn advance(&mut self, rng: &mut Random) {
        if self.radius < 200. {
            self.radius += 20.;
        }
        self.flash = (self.flash - 1).max(0);
        self.life -= 1;
        if self.flash != 0 {
            for ray in &mut self.rays {
                ray.advance(rng, self.center, self.radius);
            }
            for bolt in &mut self.bolts {
                bolt.advance(rng, self.center);
            }
        }
        for ember in &mut self.embers {
            ember.advance(rng, Vec3::from_slice(&self.center), self.life);
        }
    }
    fn sphere(&self, view: &mut View, eye: Vector) {
        let color = ((self.flash.min(10) as u32 * 4) << 24) | 0x2d0000;
        let mut world = math::IDENTITY;
        let [x, y, z, _] = self.center;
        world[3] = [x, -(y - 2.), z, 1.];
        let (depth, out) = view.test_point(world[3]);
        if !out {
            let r = self.radius;
            let quad = [0, 1, 2, 3].map(|i| Point {
                position: [[-r, r][i % 2], [-r, r][i / 2], 0.],
                color,
                uv: [[0.25, 0.375][i % 2], [0.875, 1.][i / 2]],
            });
            view.enqueue(depth, Material::Add(6), world, quad);
        }
        let mut draw = |point: Vector, r| {
            view.billboard(
                Vec3::from_slice(&point),
                Vertex::square(r, [64.5, 224.5, 95.5, 255.5].map(|x| x / 256.)),
                color,
                Material::Add(6),
            );
        };
        draw(self.center, self.radius);
        for (point, r) in sphere::slices(self.center, eye, self.radius)
            .into_iter()
            .zip(sphere::extent(self.radius))
        {
            draw(point, r);
        }
    }
    fn draw(&self, ram: &mut Memory<'_>, frame: Frame) -> Result<()> {
        if self.life == 50 {
            return Ok(());
        }
        if self.flash != 0 {
            for half in 0..=frame.split as usize {
                let mut view = frame.view(ram, half)?;
                self.sphere(&mut view, frame.eye(ram, half)?);
                frame.append(ram, &view)?;
            }
            frame.draw_views(ram, |view| {
                for (i, ray) in self.rays.iter().enumerate() {
                    arc::strip(
                        view,
                        &ray.points,
                        &ray.width,
                        ray.delay,
                        0x9b5a4b,
                        6,
                        Stroke::Ray(i >= 5),
                    );
                }
                for (i, ray) in self.rays.iter().enumerate() {
                    arc::glints(
                        view,
                        &ray.points,
                        20.,
                        0x069b5a4b,
                        [224.5, 64.5],
                        Stroke::Ray(i >= 5),
                    );
                }
            })?;
            frame.draw_views(ram, |view| {
                let active = self
                    .bolts
                    .iter()
                    .enumerate()
                    .filter(|(_, bolt)| bolt.life != 0);
                for (i, bolt) in active.clone() {
                    arc::strip(
                        view,
                        &bolt.points,
                        &bolt.width,
                        0,
                        0x9b5a4b,
                        6,
                        Stroke::Bolt(i >= 2),
                    );
                }
                for (i, bolt) in active {
                    arc::glints(
                        view,
                        &bolt.points,
                        40.,
                        0x069b5a4b,
                        [224.5, 64.5],
                        Stroke::Bolt(i >= 2),
                    );
                }
            })?;
        }
        frame.draw_views(ram, |view| {
            for p in &self.embers {
                if p.timer != 0 {
                    view.billboard(
                        p.point,
                        Vertex::square(p.size, [160.5, 192.5, 191.5, 223.5].map(|x| x / 256.)),
                        ((p.alpha as u32) << 24) | 0x9b5a4b,
                        Material::Add(2),
                    );
                }
            }
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Circle {
    center: Vec3,
    angle: [[f32; 4]; 2],
    life: i16,
    alpha: u8,
    pad: u8,
}
impl Circle {
    fn advance(&mut self) {
        for (layer, speed) in self.angle.iter_mut().zip([0.02, 0.04]) {
            for a in layer {
                *a = wrap(*a + speed);
            }
        }
        self.alpha = (self.life * 2) as u8;
        self.life -= 1;
    }
    fn draw(&self, view: &mut View) {
        if self.life == 50 {
            return;
        }
        for layer in self.angle {
            let mut visible = false;
            let mut depth = 0.;
            let quad = [0, 1, 2, 3].map(|j| {
                let a = layer[j];
                let position = [
                    self.center.x + a.sin() * 200.,
                    -(self.center.y - 4.) + 5.,
                    self.center.z + a.cos() * 200.,
                ];
                let (z, out) = view.test_point(Vec3::from_array(position).extend(1.).into());
                depth = z;
                visible |= !out;
                Point {
                    position,
                    color: ((self.alpha as u32) << 24) | 0x410a0a,
                    uv: [[0.75, 1.][j % 2], [0.5, 0.75][j / 2]],
                }
            });
            if visible {
                let [a, b, c, d] = quad;
                view.enqueue(depth, Material::Add(8), math::IDENTITY, [a, b, d, c]);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Puff {
    point: Vec3,
    velocity: Vec3,
    size: f32,
    tile: i16,
    timer: i16,
    alpha: u8,
    active: u8,
    pad: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Smoke {
    center: Vec3,
    spread: i16,
    life: i16,
    puffs: [Puff; 30],
}
impl Smoke {
    fn advance(&mut self, rng: &mut Random) {
        for (i, p) in self.puffs.iter_mut().enumerate() {
            if p.active == 0 {
                let offset = Vec3::new(
                    (rng.unit() - 0.5) * 30.,
                    (rng.unit() - 0.5) * 20.,
                    (rng.unit() - 0.5) * 30.,
                );
                p.point = self.center + offset;
                let angle = wrap(i as f32 / 30. * TAU);
                p.velocity = Vec3::new(angle.sin() * 15., 0., angle.cos() * 15.);
                if self.spread < 40 {
                    p.velocity *= 0.4;
                }
                p.size = rng.unit() * 50. + 100.;
                p.tile = rng.below(4) as i16;
                p.alpha = 0;
                p.timer = rng.below(40) as i16;
                p.active = 1;
            } else {
                p.velocity *= if self.spread > 10 { 0.9 } else { 0.98 };
                p.velocity.y -= 0.15;
                p.point += p.velocity;
                p.size -= 0.5;
                p.alpha = p.timer as u8;
                if p.timer != 0 {
                    p.timer -= 1;
                } else if self.life > 40 {
                    p.active = 0;
                }
            }
        }
        self.spread = (self.spread - 1).max(0);
        self.life -= 1;
    }
    fn draw(&self, view: &mut View) {
        for p in &self.puffs {
            if p.active == 0 || p.timer == 0 {
                continue;
            }
            let u = (p.tile as f32 * 32. + 0.5) / 256.;
            let quad = Vertex::square(p.size, [u, 0.5 / 256., u + 31. / 256., 31.5 / 256.]);
            view.billboard(
                p.point,
                quad,
                ((p.alpha as u32) << 24) | 0x828278,
                Material::Subtract(6),
            );
        }
    }
}

pub(crate) fn circle<S>(host: &mut Host<S>, ram: &mut Memory<'_>, center: Vec3) -> Result<u32> {
    let id = schedule(
        host,
        ram,
        *b"Magi",
        216,
        op::StepMagicCircle,
        op::DrawMagicCircle,
    )?;
    let angle = std::array::from_fn(|i| wrap(i as f32 * PI / 2.));
    ram.write(
        id + 32,
        bytes_of(&Circle {
            center,
            angle: [angle; 2],
            life: 50,
            ..Circle::zeroed()
        }),
    )?;
    Ok(id)
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, center: Vector) -> Result<u32> {
    let id = schedule(
        host,
        ram,
        *b"Spar",
        3556,
        op::StepMagicSpark,
        op::DrawMagicSpark,
    )?;
    ram.write(
        id + 32,
        bytes_of(&Spark {
            center,
            flash: 20,
            life: 50,
            ..Spark::zeroed()
        }),
    )?;
    let center = Vec3::from_slice(&center);
    circle(host, ram, center)?;
    let smoke = schedule(
        host,
        ram,
        *b"Tspk",
        1344,
        op::StepMagicSmoke,
        op::DrawMagicSmoke,
    )?;
    ram.write(
        smoke + 32,
        bytes_of(&Smoke {
            center,
            spread: 50,
            life: 60,
            ..Smoke::zeroed()
        }),
    )?;
    Ok(id)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
    frame: Frame,
    end: bool,
) -> Result<()> {
    match service {
        op::StepMagicSpark | op::DrawMagicSpark => {
            let mut spark = ram.read::<Spark>(id + 32)?;
            if service == op::StepMagicSpark {
                if end || spark.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                if spark.flash != 0 {
                    host.lights
                        .flash(Vec3::from_slice(&spark.center).into(), [1., 0., 0.], 300.);
                }
                spark.advance(&mut host.rng);
                ram.write(id + 32, bytes_of(&spark))?;
            }
            spark.draw(ram, frame)?;
            if spark.flash != 0 && spark.life != 50 {
                ram.write(host.cues.roles.view, bytes_of(&frame.split))?;
            }
            Ok(())
        }
        op::StepMagicCircle | op::DrawMagicCircle => {
            let mut circle = ram.read::<Circle>(id + 32)?;
            if service == op::StepMagicCircle {
                if end || circle.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                circle.advance();
                ram.write(id + 32, bytes_of(&circle))?;
            }
            frame.draw_views(ram, |v| circle.draw(v))?;
            if circle.life != 50 {
                ram.write(host.cues.roles.view, bytes_of(&frame.split))?;
            }
            Ok(())
        }
        _ => {
            let mut smoke = ram.read::<Smoke>(id + 32)?;
            if service == op::StepMagicSmoke {
                if end || smoke.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                smoke.advance(&mut host.rng);
                ram.write(id + 32, bytes_of(&smoke))?;
            }
            frame.draw_views(ram, |v| smoke.draw(v))
        }
    }
}

//! Tesshu's charge samples the hand each tick. Release is latched
//! after the last unreleased draw when the action changes.
use super::{
    Material, Point, View, arc::orient, directed, rites::schedule, scatter, story::Scene, tag,
};
use crate::{
    host::{Host, Memory, op},
    math::{self, IDENTITY, transform},
    model,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use std::f32::consts::{FRAC_PI_8, TAU};
use tenchu_assets::Result;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Motes {
    position: [Vector; 20],
    distance: [f32; 20],
    angle: [f32; 20],
    unused: [f32; 20],
    rotation: [Vector; 20],
    size: [f32; 20],
    alpha: [u8; 20],
    phase: [i16; 20],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Rings {
    radius: f32,
    angle: [f32; 8],
    spin: [f32; 8],
    frame: i16,
    phase: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Charge {
    player: i16,
    pad: i16,
    model: u32,
    center: Vector,
    age: i16,
    remaining: i16,
    motes: Motes,
    rings: Rings,
}

pub(crate) fn action<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    player: u32,
    release: bool,
) -> Result<u32> {
    let address = host.cues.roles.released + 2 * player;
    ram.write(address, bytes_of(&i16::from(release)))?;
    if release {
        return Ok(0);
    }
    let actor = ram.read::<u32>(host.layout.players + 4 * player)?;
    let mut charge = Charge {
        player: player as i16,
        model: actor + 160,
        remaining: 20,
        ..Charge::zeroed()
    };
    charge.motes.rotation.fill([0., 0., 0., 1.]);
    let id = schedule(
        host,
        ram,
        *b"Char",
        [op::StepCharge, op::DrawCharge],
        &charge,
    )?;
    host.lights.flash([0.; 3], [0.5, 0.5, 1.], 100.);
    Ok(id)
}

impl Motes {
    fn advance(&mut self, rng: &mut Random, center: &mut Vector, released: bool) {
        for i in 0..20 {
            if self.phase[i] == 0 {
                self.distance[i] = rng.unit() * 30. + 30.;
                self.angle[i] = (rng.unit() - 0.5) * TAU;
                self.rotation[i] = scatter(rng, TAU);
                self.size[i] = rng.unit() * 2. + 2.;
                self.alpha[i] = 0;
                self.phase[i] = 1;
            } else {
                if released {
                    self.distance[i] = 3.;
                } else if self.distance[i] >= 2. {
                    self.distance[i] -= 2.;
                } else {
                    self.phase[i] = 0;
                }
                if self.alpha[i] < 128 {
                    self.alpha[i] += 5;
                }
            }
            let d = self.distance[i];
            let angle = self.angle[i];
            let offset = [angle.sin() * d, 0., angle.cos() * d, 0.];
            self.position[i] = orient(center, offset, directed(self.rotation[i], 1.));
        }
    }
    fn draw(&self, view: &mut View) {
        for i in 0..20 {
            if self.phase[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.position[i];
            let mut world = IDENTITY;
            world[3] = [x, -y, z, 1.];
            let (depth, reject) = view.test_point(transform(&world, IDENTITY[3]));
            if reject {
                continue;
            }
            let s = self.size[i];
            let quad = [0, 1, 2, 3].map(|j| Point {
                position: [[-s, s][j % 2], [-s, s][j / 2], 0.],
                uv: [[0.5, 31.5][j / 2] / 256., [128.5, 159.5][j % 2] / 256.],
                color: u32::from(self.alpha[i]) << 24 | 0x404080,
            });
            view.enqueue(depth, Material::Add(6), world, quad);
        }
    }
}

impl Rings {
    fn advance(&mut self, rng: &mut Random, age: i16) {
        if self.phase == 0 {
            for i in 0..8 {
                self.angle[i] = math::wrap((rng.unit() - 0.5) * TAU);
                self.spin[i] = if i % 2 == 0 { -1. } else { 1. };
            }
            self.phase = 1;
        } else {
            for i in 0..8 {
                self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
            }
            self.frame = (self.frame + 1) % 8;
        }
        self.radius = f32::from(age) * 0.2 + f32::from(self.frame - 4) * 0.8;
    }

    fn draw(&self, view: &mut View, rng: &mut Random, [x, y, z, _]: Vector) {
        let mut world = view.inverse_camera();
        world[3] = [x, -y, z, 1.];
        let divisor = if view.split { 2. } else { 1. };
        let (u, v, depth) = project(view, &world, IDENTITY[3]);
        let mut vertex = Point {
            position: [0.; 3],
            color: 0xffc0c0c0,
            uv: [
                (rng.below(41) as f32 + u - 20.) * 2. / divisor,
                rng.below(41) as f32 + v - 20.,
            ],
        };
        for angle in self.angle {
            // Each fan inherits the preceding fan's final rim vertex.
            let start = view.header(depth, tag::CAPTURE_FAN_ADD, None, world);
            view.words
                .extend_from_slice(cast_slice(std::slice::from_ref(&vertex)));
            for i in 1..18 {
                let a = math::wrap(i as f32 * FRAC_PI_8 + angle);
                let p = [a.cos() * self.radius, -a.sin() * self.radius, 0.];
                let (u, v, _) = project(view, &world, [p[0], p[1], 0., 1.]);
                vertex = Point {
                    position: p,
                    color: 0xc0c0c0,
                    uv: [u * 2. / divisor, v],
                };
                view.words
                    .extend_from_slice(cast_slice(std::slice::from_ref(&vertex)));
            }
            view.words.push(18);
            view.words[start] = (view.words.len() - start) as u32;
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let mut charge = ram.read::<Charge>(id + 32)?;
    let player = charge.player as u32;
    let release = host.cues.roles.released + 2 * player;
    let released = ram.read::<i16>(release)? != 0;
    if advance {
        if scene.end || charge.remaining == 0 || charge.age >= 300 {
            return Tasks::destroy(ram, id);
        }
        charge.center = model::joint_point(ram, charge.model, 4)?;
        charge
            .motes
            .advance(&mut host.rng, &mut charge.center, released);
        charge.rings.advance(&mut host.rng, charge.age);
    }
    scene
        .frame
        .draw_views(ram, |view| charge.motes.draw(view))?;
    if charge.rings.phase != 0 {
        scene.frame.draw_views(ram, |view| {
            charge.rings.draw(view, &mut host.rng, charge.center)
        })?;
    }
    if advance {
        charge.age += 1;
        if released {
            charge.remaining -= 1;
        }
        if charge.remaining > 10 {
            let [x, y, z, _] = charge.center;
            host.lights.flash([x, y, z], [1., 1., 1.2], 100.);
        }
        let actor = ram.read::<u32>(host.layout.players + 4 * player)?;
        if actor != 0 && ram.read::<i32>(actor + 808)? != 57 {
            ram.write(release, bytes_of(&1i16))?;
        }
        ram.write(id + 32, bytes_of(&charge))?;
    }
    Ok(())
}

pub(super) fn project(view: &View, world: &math::Matrix, local: Vector) -> (f32, f32, f32) {
    let [width, height] = view.capture;
    let eye = transform(&view.camera, transform(world, local));
    let [mut x, mut y, _, w] = transform(&view.projection, eye);
    if w != 0. {
        x /= w;
        y /= w;
    }
    (
        width / 4. * x + width / 4. + view.half as f32 * (width / 2.),
        -(height / 2.) * y + height / 2.,
        eye[2],
    )
}

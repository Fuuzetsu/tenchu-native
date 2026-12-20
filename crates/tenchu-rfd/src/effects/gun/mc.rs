//! Machine-gun rounds leave ten delayed streaks. The four muzzle
//! layers take the normalized shot vector, the trail keeps its speed.
use super::{Vector, add, directed, scatter, schedule};
use crate::{
    effects::{Material, Vertex, View, story::Scene, tag},
    host::{Host, Memory, op},
    random::Random,
    tasks::{Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Trail {
    origin: Vector,
    position: Vector,
    velocity: Vector,
    timer: i16,
    pad: i16,
    point: [Vector; 10],
    previous: [Vector; 10],
    drift: [Vector; 10],
    alpha: [u8; 10],
    delay: [i16; 10],
    phase: [i16; 10],
    reserve: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sparks {
    start: [Vector; 10],
    end: [Vector; 10],
    alpha: [u8; 10],
    phase: i16,
    timer: i16,
    pad: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Flash {
    point: [Vector; 4],
    velocity: [Vector; 4],
    tile: [i16; 4],
    radius: [f32; 4],
    alpha: [u8; 4],
    phase: i16,
    timer: i16,
}
fn scale([x, y, z, w]: Vector, f: f32) -> Vector {
    [x * f, y * f, z * f, w]
}

fn lines(view: &mut View, a: &[Vector; 10], b: &[Vector; 10], alpha: &[u8; 10]) {
    let start = view.solid_header(tag::LINES_ADD, 0.);
    let mut count = 0;
    for i in 0..10 {
        if alpha[i] == 0 {
            continue;
        }
        let [x, y, z, _] = a[i];
        let [u, v, w, _] = b[i];
        view.words.extend([
            x.to_bits(),
            (-y).to_bits(),
            z.to_bits(),
            u32::from(alpha[i]) << 24 | 0xff9000,
            u.to_bits(),
            (-v).to_bits(),
            w.to_bits(),
            0xff9000,
        ]);
        count += 1;
    }
    view.words.push(count);
    view.words[start] = (view.words.len() - start) as u32;
}

fn sprite(
    view: &mut View,
    point: Vector,
    r: f32,
    tile: i16,
    alpha: u8,
    flash: bool,
    material: Material,
) {
    let left = f32::from(tile) * 32. + 0.5;
    let (top, color) = if flash {
        (160.5, 0xff9000)
    } else {
        (32.5, 0x101010)
    };
    let mut vertices = Vertex::square(r, [left, top, left + 31., top + 31.].map(|t| t / 256.));
    for (v, (x, y)) in vertices
        .iter_mut()
        .zip([(-r, 0.), (0., r), (0., -r), (r, 0.)])
    {
        v.x = x;
        v.y = y;
    }
    view.billboard(
        Vec3::from_slice(&point),
        vertices,
        u32::from(alpha) << 24 | color,
        material,
    );
}
impl Trail {
    fn advance(&mut self, rng: &mut Random) {
        self.position = add(self.position, self.velocity);
        self.timer -= 1;
        let delta = scale(self.velocity, 0.2);
        for i in 0..10 {
            match self.phase[i] {
                0 => {
                    self.delay[i] = i as i16 * 2;
                    self.phase[i] = 1;
                }
                1 if self.delay[i] != 0 => self.delay[i] -= 1,
                1 => {
                    self.point[i] = self.position;
                    self.previous[i] = self.position;
                    self.drift[i] = scatter(rng, 2.);
                    self.alpha[i] = 100;
                    self.phase[i] = 2;
                }
                _ => {
                    self.drift[i][1] += 0.5;
                    self.previous[i] = self.point[i];
                    self.point[i] = add(add(self.point[i], self.drift[i]), delta);
                    self.alpha[i] = self.alpha[i].saturating_sub(10);
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        lines(view, &self.point, &self.previous, &self.alpha);
    }
}
impl Sparks {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..10 {
            if self.phase == 0 {
                let d = scatter(rng, 4.);
                self.start[i] = add(self.start[i], d);
                self.end[i] = add(self.end[i], scale(d, 3.));
                self.alpha[i] = 100;
            } else {
                self.alpha[i] = self.alpha[i].saturating_sub(10);
            }
        }
        self.phase = 1;
        self.timer -= 1;
    }
    fn draw(&self, view: &mut View) {
        lines(view, &self.start, &self.end, &self.alpha);
    }
}
impl Flash {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..4 {
            if self.phase == 0 {
                self.point[i] = add(self.point[i], scatter(rng, 4.));
                self.tile[i] = rng.below(4) as i16;
                self.radius[i] = rng.unit() * 5. + 5.;
                self.alpha[i] = 100;
            } else {
                self.point[i] = add(self.point[i], self.velocity[i]);
                self.radius[i] += 0.5;
                self.alpha[i] = self.alpha[i].saturating_sub(10);
            }
        }
        self.phase = 1;
        self.timer -= 1;
    }
    fn draw(&self, view: &mut View) {
        for i in 0..4 {
            if self.alpha[i] != 0 {
                sprite(
                    view,
                    self.point[i],
                    self.radius[i],
                    self.tile[i],
                    self.alpha[i],
                    true,
                    Material::Add(6),
                );
            }
        }
    }
}

macro_rules! cloud {
    ($name:ident,$n:literal,$padding:literal,$gas:literal) => {
        #[repr(C)]
        #[derive(Clone, Copy, Pod, Zeroable)]
        struct $name {
            point: [Vector; $n],
            velocity: [Vector; $n],
            tile: [i16; $n],
            radius: [f32; $n],
            life: [i16; $n],
            alpha: [u8; $n],
            phase: [i16; $n],
            timer: i16,
            pad: [u8; $padding],
        }
        impl $name {
            fn advance(&mut self, rng: &mut Random) {
                for i in 0..$n {
                    if self.phase[i] == 0 {
                        self.velocity[i] =
                            add(self.velocity[i], scatter(rng, if $gas { 2. } else { 1. }));
                        self.point[i] = add(self.point[i], self.velocity[i]);
                        self.tile[i] = rng.below(4) as i16;
                        self.radius[i] = rng.unit() * if $gas { 15. } else { 10. } + 15.;
                        self.life[i] = rng.below(i32::from(self.timer)) as i16;
                        self.phase[i] = 1;
                    } else {
                        if $gas {
                            self.velocity[i] = scale(self.velocity[i], 0.98);
                        } else {
                            self.velocity[i][1] -= 0.05;
                        }
                        self.point[i] = add(self.point[i], self.velocity[i]);
                        self.radius[i] += if $gas { 0.5 } else { 1. };
                        if self.life[i] != 0 {
                            self.life[i] -= 1;
                        } else {
                            self.phase[i] = 0;
                        }
                    }
                    self.alpha[i] = (self.life[i] / if $gas { 2 } else { 1 }) as u8;
                }
                self.timer -= 1;
            }
            fn draw(&self, view: &mut View) {
                // Gas advances eight puffs but displays only the first six.
                for i in 0..6 {
                    if self.phase[i] != 0 && self.life[i] != 0 {
                        sprite(
                            view,
                            self.point[i],
                            self.radius[i],
                            self.tile[i],
                            self.alpha[i],
                            false,
                            if $gas {
                                Material::Add(6)
                            } else {
                                Material::Alpha(6)
                            },
                        );
                    }
                }
            }
        }
    };
}
cloud!(Smoke, 6, 0, false);
cloud!(Gas, 8, 2, true);

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: Vector,
    velocity: Vector,
) -> Result<()> {
    let trail = Trail {
        origin,
        position: add(origin, velocity),
        velocity,
        timer: 30,
        ..Trail::zeroed()
    };
    let unit = directed(velocity, 1.);
    let sparks = Sparks {
        start: [origin; 10],
        end: [add(origin, scale(unit, 20.)); 10],
        timer: 10,
        ..Sparks::zeroed()
    };
    let flash = Flash {
        point: [origin; 4],
        velocity: [scale(unit, 0.5); 4],
        timer: 30,
        ..Flash::zeroed()
    };
    let smoke = Smoke {
        point: [origin; 6],
        velocity: [unit; 6],
        timer: 60,
        ..Smoke::zeroed()
    };
    let recoil = scale(unit, -3.);
    let gas = Gas {
        point: [add(origin, recoil); 8],
        velocity: [recoil; 8],
        timer: 120,
        ..Gas::zeroed()
    };
    schedule(
        host,
        ram,
        *b"McGu",
        23000,
        [op::StepMcTrail, op::DrawMcTrail].map(callback),
        &trail,
    )?;
    schedule(
        host,
        ram,
        *b"MGsp",
        23000,
        [op::StepMcSparks, op::DrawMcSparks].map(callback),
        &sparks,
    )?;
    schedule(
        host,
        ram,
        *b"MGfi",
        23000,
        [op::StepMcFlash, op::DrawMcFlash].map(callback),
        &flash,
    )?;
    schedule(
        host,
        ram,
        *b"MGsm",
        23000,
        [op::StepMcSmoke, op::DrawMcSmoke].map(callback),
        &smoke,
    )?;
    schedule(
        host,
        ram,
        *b"MGga",
        23000,
        [op::StepMcGas, op::DrawMcGas].map(callback),
        &gas,
    )
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    macro_rules! draw{
        ($kind:ty,$step:ident,$select:expr $(,$phase:ident)?)=>{{
            let mut state=ram.read::<$kind>(id+32)?;
            if service==op::$step{
                if scene.end||state.timer==0{Tasks::destroy(ram,id)?;return Ok(false);}
                state.advance(&mut host.rng);
                ram.write(id+32,bytes_of(&state))?;
            }
            $(if state.$phase==0{return Ok(false);})?
            scene.frame.draw_views(ram,|view|state.draw(view))?;
            Ok($select)
        }};
    }
    match service {
        op::StepMcTrail | op::DrawMcTrail => draw!(Trail, StepMcTrail, true),
        op::StepMcSparks | op::DrawMcSparks => draw!(Sparks, StepMcSparks, true, phase),
        op::StepMcFlash | op::DrawMcFlash => draw!(Flash, StepMcFlash, true, phase),
        op::StepMcSmoke | op::DrawMcSmoke => draw!(Smoke, StepMcSmoke, false),
        op::StepMcGas | op::DrawMcGas => draw!(Gas, StepMcGas, false),
        _ => unreachable!(),
    }
}

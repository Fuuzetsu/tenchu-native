//! EM09's linked trail is both a moving attack and a screen capture
//! effect. Each link pushes every subsequent point before limiting
//! its own distance, and the pushes accelerate the link in place.
mod cloud;
use super::{Frame, Material, Random, Vertex, View, directed, tag};
use crate::{
    host::{Host, Memory},
    model,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
pub(crate) use cloud::spawn as cloud;
use glam::{Vec3, Vec4};
use tenchu_assets::Result;

type Vector = [f32; 4];
const DATA: u32 = 32;

fn schedule<T: Pod>(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    [callback, alternate]: [u32; 2],
    label: [u8; 4],
) -> Result<u32> {
    tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate,
            group: 17,
            priority: 23000,
            label,
            size: DATA + size_of::<T>() as u32,
        },
    )
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Trail {
    model: u32,
    joint: u32,
    goal: Vector,
    origin: Vector,
    points: [Vector; 8],
    velocity: [Vector; 8],
    reach: i16,
    phase: i16,
    strip: i16,
    padding: i16,
    mist: Ripples,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ripples {
    position: [Vector; 48],
    velocity: [Vector; 48],
    radius: [f32; 48],
    alpha: [u8; 48],
    timer: [i16; 48],
    phase: [i16; 48],
}

pub(crate) fn trail(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    model: u32,
    goal: Vector,
    callbacks: [u32; 2],
) -> Result<u32> {
    let id = schedule::<Trail>(ram, tasks, pool, callbacks, *b"Siki")?;
    let origin = model::joint_point(ram, model, 4)?;
    let mut effect = Trail {
        model,
        joint: 4,
        goal,
        origin,
        points: [origin; 8],
        reach: 0,
        phase: 0,
        strip: 0,
        ..ram.read(id + DATA)?
    };
    effect.mist.phase.fill(0);
    ram.write(id + DATA, bytes_of(&effect))?;
    Ok(id)
}

pub(crate) fn retract(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    ram.write(
        id + DATA + std::mem::offset_of!(Trail, phase) as u32,
        bytes_of(&3i16),
    )
}

pub(crate) fn point(ram: &Memory<'_>, id: u32, tick: i16) -> Result<Vector> {
    ram.read(id + DATA + std::mem::offset_of!(Trail, points) as u32 + 16 * (tick as u32 & 7))
}

fn scale([x, y, z, w]: Vector, amount: f32) -> Vector {
    [x * amount, y * amount, z * amount, w]
}
fn add(a: Vector, b: Vector) -> Vector {
    (Vec4::from_array(a) + Vec4::from_array(b)).to_array()
}
fn delta(a: Vector, b: Vector) -> Vector {
    (Vec4::from_array(a) - Vec4::from_array(b)).to_array()
}

impl Trail {
    fn extend(&mut self) {
        self.reach += 1;
        if self.reach >= 50 {
            self.phase += 1;
        }
        let span = f32::from(self.reach) * 2.;
        for i in 0..8 {
            for point in &mut self.points[i..] {
                let velocity = self.velocity[i];
                self.velocity[i] = add(velocity, directed(velocity, 0.025));
                *point = add(*point, self.velocity[i]);
            }
            let base = if i == 0 {
                self.origin
            } else {
                self.points[i - 1]
            };
            let [x, y, z, _] = delta(self.points[i], base);
            let gap = (x * x + y * y + z * z).sqrt();
            if i != 0 && gap < span {
                let flat = (x * x + z * z).sqrt();
                let rise = (span * span - flat * flat).sqrt();
                for point in &mut self.points[i..] {
                    point[1] -= rise;
                }
            }
            if gap > 50. {
                self.points[i] = add(directed(delta(self.goal, base), 50.), base);
            }
        }
    }

    fn advance(&mut self) {
        match self.phase {
            0 => {
                let mut speed = directed(delta(self.goal, self.origin), 2.);
                for v in &mut self.velocity {
                    *v = speed;
                    speed = scale(speed, 0.9);
                }
                self.phase = 1;
            }
            1 => self.extend(),
            3 => {
                if self.reach >= 2 {
                    self.reach -= 2;
                } else {
                    self.phase += 1;
                }
                let mut base = self.origin;
                for p in &mut self.points {
                    *p = add(base, directed(delta(*p, base), f32::from(self.reach)));
                    base = *p;
                }
            }
            _ => {}
        }
    }

    fn strip(&self, view: &mut View) {
        let convert = |[x, y, z, _]: Vector| Vec3::new(x, -y, z);
        let mut prev = convert(self.origin);
        for (i, next) in self.points.map(convert).into_iter().enumerate() {
            let edge = Vec3::Y * (8 - i) as f32;
            let points = [prev, prev - Vec3::Y * (9 - i) as f32, next, next - edge];
            prev = next;
            let center = (points[0] + points[1] + points[2] + points[3]) * 0.25;
            let (depth, outside) = view.test_point(center.extend(1.).to_array());
            if outside {
                continue;
            }
            let start = view.solid_header(tag::FACE_ADD, depth);
            for point in points {
                view.words.extend(point.to_array().map(f32::to_bits));
                view.words.push(0x80808080);
            }
            view.words[start] = (view.words.len() - start) as u32;
        }
    }

    fn ripples(&mut self, rng: &mut Random) {
        let mist = &mut self.mist;
        let mut base = self.origin;
        for (index, p) in self.points.into_iter().enumerate() {
            for i in 6 * index..6 * index + 6 {
                if mist.phase[i] == 0 {
                    mist.position[i] = add(base, scale(delta(p, base), rng.unit()));
                    mist.velocity[i] = [
                        (rng.unit() - 0.5) * 5.,
                        (rng.unit() - 0.7) * 5.,
                        (rng.unit() - 0.5) * 5.,
                        0.,
                    ];
                    mist.radius[i] = rng.unit() * 10. + 18.;
                    mist.timer[i] = rng.below(32) as i16;
                    mist.alpha[i] = mist.timer[i] as u8;
                    mist.phase[i] = 1;
                } else {
                    mist.velocity[i] = scale(mist.velocity[i], 0.95);
                    mist.velocity[i][1] -= 0.05;
                    mist.position[i] = add(mist.position[i], mist.velocity[i]);
                    mist.radius[i] -= 0.6;
                    mist.alpha[i] = mist.alpha[i].saturating_sub(1);
                    if mist.timer[i] != 0 {
                        mist.timer[i] -= 1;
                    } else if self.phase < 3 || self.reach > 30 {
                        mist.phase[i] = 0;
                    }
                }
            }
            base = p;
        }
    }
}

pub(crate) fn frame(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    [id, address, trail, mode]: [u32; 4],
) -> Result<()> {
    let frame: Frame = ram.read(address)?;
    if trail == 0 {
        return cloud::frame(ram, rng, id, &frame, mode);
    }
    let mut effect: Trail = ram.read(id + DATA)?;
    if mode != 0 {
        if mode & 2 != 0 || effect.phase == 4 || ram.read::<u32>(effect.model + 212)? & 0x400 != 0 {
            return Tasks::destroy(ram, id);
        }
        effect.origin = model::joint_point(ram, effect.model, effect.joint)?;
        effect.advance();
    } else if effect.phase == 0 {
        return Ok(());
    }
    // Strip submissions both target the first view in split-screen.
    for _ in 0..=frame.split {
        frame.primary(ram, |view| effect.strip(view))?;
    }
    if mode != 0 {
        effect.ripples(rng);
        ram.write(id + DATA, bytes_of(&effect))?;
    }
    frame.draw_views(ram, |view| {
        for (p, r) in effect.mist.position.iter().zip(effect.mist.radius) {
            view.diamond(Vec3::from_slice(p), r, 0x80ffffff, rng);
        }
    })
}

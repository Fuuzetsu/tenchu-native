use super::Scene;
use crate::{
    effects::{Capture, Frame, Material, Point, arc, impact::add, scatter, sphere},
    host::{Host, Memory, op},
    math::{self, wrap},
    model,
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Bolt {
    pub(super) points: [[f32; 4]; 18],
    velocity: [f32; 4],
    pub(super) width: [f32; 18],
    life: i16,
    pub(super) phase: i16,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Orb {
    model: u32,
    center: [f32; 4],
    cut: i16,
    time: u8,
    alpha: u8,
    glow: u32,
    bolts: [Bolt; 4],
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    cut: i16,
    bright: bool,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepOrb),
            alternate: callback(op::DrawOrb),
            priority: 22999,
            size: 1588,
            group: 17,
            label: *b"RBal",
        },
    )?;
    // Both forms use joint 20 regardless of the joint in the script.
    let center = model::joint_point(ram, model, 20)?;
    let mut orb = Orb {
        model,
        cut,
        center,
        ..Orb::zeroed()
    };
    if bright {
        orb.time = 70;
        orb.glow = sphere::create(
            host,
            ram,
            id + 36,
            sphere::Light {
                center,
                radius: 120.,
                rgba: 0x602020,
                variant: 0,
            },
        )?;
    }
    ram.write(id + 32, bytes_of(&orb))
}

impl Bolt {
    pub(super) fn advance(&mut self, rng: &mut Random, center: [f32; 4], spread: f32) {
        if self.phase == 0 {
            self.velocity = scatter(rng, 8.);
            self.points[0] = add(center, scatter(rng, spread));
            for j in 1..18 {
                self.points[j] = add(add(self.points[j - 1], self.velocity), scatter(rng, 6.));
            }
            self.width.fill(0.2);
            self.life = (rng.below(6) + 6) as i16;
            self.phase = 1;
        } else {
            self.points.copy_within(..17, 1);
            self.points[0] = add(add(self.points[0], self.velocity), scatter(rng, 6.));
            for w in &mut self.width[1..17] {
                *w = rng.unit() + 0.5;
            }
            if self.life != 0 {
                self.life -= 1;
            } else {
                self.phase = 0;
            }
        }
    }
}

pub(super) fn update<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let mut orb = ram.read::<Orb>(id + 32)?;
    if advance {
        if scene.end || !scene.running || orb.cut != scene.cut {
            if orb.glow != 0 {
                sphere::stop(ram, orb.glow)?;
            }
            return Tasks::destroy(ram, id);
        }
        orb.center = model::joint_point(ram, orb.model, 20)?;
        if orb.time != 0 {
            orb.alpha = match orb.time {
                50.. => orb.alpha + 9,
                30.. => 180,
                _ => orb.alpha - 5,
            };
            ram.write(orb.glow + 124, &[orb.alpha])?;
            orb.time -= 1;
        }
        for bolt in &mut orb.bolts {
            bolt.advance(&mut host.rng, orb.center, 60.);
        }
        ram.write(id + 32, bytes_of(&orb))?;
    }
    scene.frame.primary(ram, |view| {
        let active = orb.bolts.iter().filter(|p| p.phase != 0);
        for bolt in active.clone() {
            arc::strip(
                view,
                &bolt.points,
                &bolt.width,
                0,
                0x6e80b2,
                2,
                arc::Stroke::Vertical,
            );
        }
        for bolt in active {
            arc::glints(
                view,
                &bolt.points,
                16.,
                0x026e80b2,
                [160.5, 96.5],
                arc::Stroke::Vertical,
            );
        }
    })
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Reflection {
    point: Vec3,
    angle: f32,
    spin: f32,
    height: f32,
}
impl Reflection {
    fn place(&mut self, origin: Vec3) {
        self.point =
            Vec3::new(self.angle.sin() * 50., self.height, self.angle.cos() * 50.) + origin;
    }
}

pub(super) fn mirror<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepMirror),
            alternate: callback(op::DrawMirror),
            priority: 23000,
            size: 1956,
            group: 17,
            label: *b"TRmi",
        },
    )?;
    ram.write(id + 32, bytes_of(&model))?;
    ram.write(model + 172, bytes_of(&32f32))?;
    let origin = ram.read::<Vec3>(model + 112)?;
    let particles = std::array::from_fn::<_, 60, _>(|i| {
        let mut p = Reflection {
            angle: (host.rng.unit() - 0.5) * TAU,
            spin: (host.rng.unit() - 0.5) * TAU,
            height: (i % 30) as f32 * -5.,
            ..Reflection::zeroed()
        };
        p.place(origin);
        p
    });
    ram.write(id + 36, bytes_of(&particles))?;
    let [update, draw] = host.cues.roles.skull;
    let player = ram.read::<u32>(host.layout.players)?;
    host.request(ram, op::SkullAura, [model, player + 72, update, draw])?;
    Ok(())
}

pub(super) fn reflect<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    frame: Frame,
    advance: bool,
    stopped: bool,
) -> Result<()> {
    let model = ram.read::<u32>(id + 32)?;
    let mut particles = ram.read::<[Reflection; 60]>(id + 36)?;
    if advance {
        if stopped || ram.read::<u32>(model + 212)? & 0x400 != 0 {
            return Tasks::destroy(ram, id);
        }
        let origin = ram.read::<Vec3>(model + 112)?;
        for p in &mut particles {
            p.angle = wrap(p.angle + p.spin);
            p.place(origin);
        }
        ram.write(id + 36, bytes_of(&particles))?;
    }
    if ram.read::<u32>(model + 376)? != ram.read::<u32>(host.cues.roles.render)? {
        return Ok(());
    }
    frame.primary(ram, |view| {
        for p in particles {
            view.capture_card(
                p.point,
                [[-8., -8.], [8., -8.], [-8., 8.], [8., 8.]],
                0x80ffffff,
                &mut host.rng,
                Capture::Mirror,
            );
        }
    })
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Rim {
    height: [f32; 16],
    timer: i16,
    phase: i16,
}

pub(crate) fn circle<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<u32> {
    if ram.read::<u16>(host.layout.layout)? != 1 {
        return Ok(0);
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepCircle),
            alternate: callback(op::DrawCircle),
            priority: 23000,
            size: 128,
            group: 17,
            label: *b"GCir",
        },
    )?;
    ram.write(id + 32, bytes_of(&Rim::zeroed()))?;
    Ok(id)
}

pub(super) fn rim<S>(
    host: &Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    if advance && scene.end {
        return Tasks::destroy(ram, id);
    }
    if ram.read::<i16>(host.layout.stage)? == 7 && ram.read::<i8>(host.sky_data.event)? < 3 {
        return Ok(());
    }
    let mut rim = ram.read::<Rim>(id + 32)?;
    if advance {
        for (i, v) in rim.height.iter_mut().enumerate() {
            *v = wrap(f32::from(i as i16 - rim.timer / 2) / PI).sin() * 20. - 100.;
        }
        if rim.phase == 0 {
            rim.phase = 1;
            rim.timer = 0;
        } else if rim.timer == 0 {
            rim.timer = 120;
        } else {
            rim.timer -= 1;
        }
        ram.write(id + 32, bytes_of(&rim))?;
    }
    scene.frame.primary(ram, |view| {
        let mut world = math::IDENTITY;
        world[3] = [3100., 345., -5550., 1.];
        for j in 0..16 {
            let mut center = Vec3::ZERO;
            let quad = std::array::from_fn(|i| {
                let k = (j + i % 2) % 16;
                let a = wrap(k as f32 * TAU / 16.);
                let position = Vec3::new(
                    a.sin() * 250.,
                    if i < 2 { -0. } else { -rim.height[k] },
                    a.cos() * 250.,
                );
                center += position;
                Point {
                    position: position.into(),
                    color: if i < 2 { 0x50404060 } else { 0x404060 },
                    uv: [[192.5, 223.5][i % 2] / 256., [128.5, 63.5][i / 2] / 256.],
                }
            });
            let p = math::transform(&world, (center * 0.25).extend(1.).to_array());
            let (z, out) = view.test_point(p);
            if !out {
                view.enqueue(z, Material::Add(2), world, quad);
            }
        }
    })
}

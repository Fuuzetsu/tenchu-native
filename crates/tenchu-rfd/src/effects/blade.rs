//! Shared emission along one or both blades. The charging sword throws
//! faster smoke initially. Muramasa keeps a fixed tint and adds heat haze.
use super::{
    Material, Vertex, View, arc::difference, impact::add, rites::schedule, story::Scene,
    strike::scale,
};
use crate::{
    graphics::packet::argb,
    host::{Host, Memory, op},
    math,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::Result;

type Vector = [f32; 4];
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Blade {
    base: Vector,
    reach: Vector,
}
impl Blade {
    pub(super) fn new(base: Vector, tip: Vector) -> Self {
        Self {
            base,
            reach: difference(tip, base),
        }
    }
    pub(super) fn emit(self, rng: &mut Random, bias: f32) -> (Vector, Vector) {
        let point = add(scale(self.reach, rng.unit() + bias), self.base);
        let offset = [
            (rng.unit() - 0.5) * 5.,
            (rng.unit() - 1.) * 2.,
            (rng.unit() - 0.5) * 5.,
            0.,
        ];
        (add(point, offset), offset)
    }
}

macro_rules! fire_slots {
    ($name:ident, $n:literal) => {
        #[repr(C)]
        #[derive(Clone, Copy, Pod, Zeroable)]
        pub(super) struct $name {
            position: [Vector; $n],
            velocity: [Vector; $n],
            angle: [f32; $n],
            spin: [f32; $n],
            radius: [f32; $n],
            alpha: [u8; $n],
            tile: [i16; $n],
            timer: [i16; $n],
            phase: [i16; $n],
        }
        impl $name {
            pub(super) fn particles(&mut self) -> Particles<'_> {
                Particles {
                    position: &mut self.position,
                    velocity: &mut self.velocity,
                    angle: &mut self.angle,
                    spin: &mut self.spin,
                    radius: &mut self.radius,
                    alpha: &mut self.alpha,
                    tile: &mut self.tile,
                    timer: &mut self.timer,
                    phase: &mut self.phase,
                }
            }
        }
    };
}
fire_slots!(Fire, 32);
fire_slots!(OniFire, 20);

pub(super) struct Particles<'a> {
    position: &'a mut [Vector],
    velocity: &'a mut [Vector],
    angle: &'a mut [f32],
    spin: &'a mut [f32],
    radius: &'a mut [f32],
    alpha: &'a mut [u8],
    tile: &'a mut [i16],
    timer: &'a mut [i16],
    phase: &'a mut [i16],
}

pub(super) fn rise(position: &mut Vector, velocity: &mut Vector, wind: Option<Vector>) {
    *velocity = scale(*velocity, 0.95);
    velocity[1] -= 0.25;
    if let Some(w) = wind {
        *position = add(*position, w);
    }
    *position = add(*position, *velocity);
}

pub(super) enum Source {
    Gatotu { age: i16, released: bool },
    Muramasa,
    Oni,
}

pub(super) enum Tint {
    Gatotu,
    Muramasa(u16),
    Oni,
}

impl Particles<'_> {
    pub(super) fn advance(
        &mut self,
        rng: &mut Random,
        blades: [Blade; 2],
        wind: Option<Vector>,
        source: Source,
    ) {
        let oni = matches!(source, Source::Oni);
        let (radius, shrink, fade, fast, renew) = match source {
            Source::Gatotu { age, released } => (25., 0.8, 4, age < 35, !released),
            Source::Muramasa | Source::Oni => (20., 0.4, 8, false, true),
        };
        for i in 0..self.phase.len() {
            if self.phase[i] == 0 {
                let (position, offset) =
                    blades[i / (self.phase.len() / 2)].emit(rng, if oni { 0.3 } else { 0.2 });
                self.position[i] = position;
                self.velocity[i] = scale(offset, 0.5);
                if fast {
                    self.velocity[i] = scale(self.velocity[i], 5.);
                }
                self.angle[i] = (rng.unit() - 0.5) * PI;
                self.spin[i] = (rng.unit() - 0.5) * 0.5;
                self.timer[i] = rng.below(if oni { 30 } else { 20 }) as i16;
                self.radius[i] = radius;
                self.alpha[i] = self.timer[i] as u8 * fade;
                self.tile[i] = rng.below(4) as i16;
                self.phase[i] = 1;
            } else {
                rise(&mut self.position[i], &mut self.velocity[i], wind);
                self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if renew {
                    self.phase[i] = 0;
                }
                self.radius[i] -= shrink;
                self.alpha[i] = self.alpha[i].saturating_sub(fade);
                if self.timer[i] % 6 == 0 {
                    self.tile[i] = (self.tile[i] + 1) % 4;
                }
            }
        }
    }
    pub(super) fn draw(&self, view: &mut View, tint: Tint) {
        for i in 0..self.phase.len() {
            if self.phase[i] == 0 || self.timer[i] == 0 {
                continue;
            }
            let color = match tint {
                Tint::Oni => u32::from(self.alpha[i] / 10) << 24 | 0x8358a5,
                Tint::Gatotu => argb(u32::from(self.alpha[i]) << 24 | 0x141215),
                Tint::Muramasa(7) => 0x0c4e9450,
                Tint::Muramasa(_) => 0x067280ff,
            };
            let quad = Vertex::spinning(
                self.angle[i],
                self.radius[i],
                self.tile[i] as u8,
                160.5,
                !matches!(tint, Tint::Gatotu),
            );
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                quad,
                color,
                Material::Add(6),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Haze {
    position: [Vector; 16],
    radius: [f32; 16],
    velocity: [Vector; 16],
    life: [i16; 16],
    phase: [i16; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Muramasa {
    item: u32,
    blades: [Blade; 2],
    fire: Fire,
    haze: Haze,
}

impl Muramasa {
    fn sample(&mut self, ram: &Memory<'_>, weapon: u16) -> Result<()> {
        let last = |item: u32| -> Result<u32> {
            Ok(u32::from(ram.read::<u16>(item + 166)?.wrapping_sub(1) & 7) * 32)
        };
        let offset = last(self.item)?;
        let [base, tip] = ram.read::<[Vector; 2]>(self.item + 664 + offset)?;
        self.blades[0] = Blade::new(base, tip);
        self.blades[1] = if weapon == 4 {
            self.blades[0]
        } else {
            let second = ram.read::<u32>(self.item + 0x250)?;
            // Only the tip follows the second attachment's own cursor.
            Blade::new(
                ram.read(second + 664 + offset)?,
                ram.read(second + 680 + last(second)?)?,
            )
        };
        Ok(())
    }
    fn advance(&mut self, rng: &mut Random, wind: Option<Vector>) {
        self.fire
            .particles()
            .advance(rng, self.blades, wind, Source::Muramasa);
        let h = &mut self.haze;
        for i in 0..16 {
            if h.phase[i] == 0 {
                (h.position[i], h.velocity[i]) = self.blades[i / 8].emit(rng, 0.2);
                h.life[i] = rng.below(20) as i16;
                h.radius[i] = 20.;
                h.phase[i] = 1;
            } else {
                rise(&mut h.position[i], &mut h.velocity[i], wind);
                if h.life[i] != 0 {
                    h.life[i] -= 1;
                } else {
                    h.phase[i] = 0;
                }
                h.radius[i] -= 0.4;
            }
        }
    }
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, item: u32) -> Result<u32> {
    schedule(
        host,
        ram,
        *b"Mura",
        [op::StepMuramasa, op::DrawMuramasa],
        &Muramasa {
            item,
            ..Muramasa::zeroed()
        },
    )
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    if advance && scene.end {
        return Tasks::destroy(ram, id);
    }
    let mut blade = ram.read::<Muramasa>(id + 32)?;
    let weapon = ram.read::<u16>(blade.item + 164)?;
    if !matches!(weapon, 4 | 6 | 7) {
        return Ok(());
    }
    let parent = ram.read::<u32>(blade.item + 580)?;
    if ram.read::<u32>(parent + 212)? & 0x80000000 != 0
        || ram.read::<u32>(parent + 376)? != ram.read::<u32>(host.cues.roles.render)?
    {
        return Ok(());
    }
    if advance {
        blade.sample(ram, weapon)?;
        blade.advance(&mut host.rng, scene.frame.wind_vector(ram)?);
        ram.write(id + 32, bytes_of(&blade))?;
    }
    scene.frame.draw_views(ram, |view| {
        blade.fire.particles().draw(view, Tint::Muramasa(weapon))
    })?;
    let h = blade.haze;
    scene.frame.draw_views(ram, |view| {
        for i in 0..16 {
            if h.phase[i] != 0 {
                view.diamond(
                    Vec3::from_slice(&h.position[i]),
                    h.radius[i],
                    0x80ffffff,
                    &mut host.rng,
                );
            }
        }
    })
}

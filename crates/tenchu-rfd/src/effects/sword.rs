//! Cutscene weapon lights. The Iza light wraps around the eight samples.
//! Ayame's arcs use the pair before the trail when the index is zero.
use super::{Material, Vertex, View, arc, impact::add};
use crate::{
    host::{Host, Memory, op},
    model::{self, weapons},
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Iza {
    item: u32,
    option: i16,
    pad: i16,
    start: Vector,
    end: Vector,
    span: Vector,
    speed: f32,
    center: Vector,
    previous: Vector,
    cut: i16,
    pad2: i16,
    fractions: [f32; 20],
    alpha: u8,
    pad3: u8,
    time: i16,
    phase: i16,
    pad4: i16,
    loops: arc::Loops,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Ayame {
    item: u32,
    model: u32,
    joint: i16,
    cut: i16,
    origin: Vector,
    countdown: i16,
    unused: i16,
    time: i16,
    pad: i16,
    arcs: arc::Discharge,
}

impl Iza {
    fn sample(&mut self, ram: &Memory<'_>) -> Result<()> {
        let [start, end] = weapons::trail_pair(ram, self.item, true)?;
        let offset = arc::scale(arc::difference(end, start), 0.1);
        self.start = add(start, offset);
        self.end = arc::difference(end, arc::scale(offset, 2.));
        Ok(())
    }

    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        self.sample(ram)?;
        self.span = arc::difference(self.end, self.start);
        self.center = add(self.start, arc::scale(self.span, rng.unit()));
        if self.phase == 0 {
            self.fractions = std::array::from_fn(|i| i as f32 / 20.);
            self.alpha = 0;
            self.time = 60;
            self.phase = 1;
        }
        for fraction in &mut self.fractions {
            *fraction += self.speed;
            if *fraction >= 1. {
                *fraction -= 1.;
            }
        }
        if self.alpha < 16 && self.time % 4 == 0 {
            self.alpha += 1;
        }
        if self.time != 0 {
            self.time -= 1;
        }
        self.loops
            .advance(rng, &mut self.center, self.previous, 10.);
        self.previous = self.center;
        Ok(())
    }
    fn draw(&self, view: &mut View) {
        if self.phase != 0 {
            let uv = [224.5, 64.5, 256.5, 95.5].map(|u| u / 256.);
            let color = (u32::from(self.alpha) << 24) | 0x802020;
            for f in self.fractions {
                let point = add(self.start, arc::scale(self.span, f));
                view.billboard(
                    Vec3::from_slice(&point),
                    Vertex::square(8., uv),
                    color,
                    Material::Add(6),
                );
            }
        }
        self.loops.draw(view, 0x802020, 0x04802020);
    }
}

impl Ayame {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        self.origin = model::joint_point(ram, self.model, self.joint as u32)?;
        if self.countdown != 0 {
            self.time -= 1;
        }
        self.arcs.advance(rng, self.origin, |second| {
            let point = if second {
                model::joint_point(ram, self.model, 9)?
            } else {
                weapons::preceding_pair(ram, self.item)?[1]
            };
            Ok((point, 0.125))
        })
    }
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    item: u32,
    model: u32,
    joint: u32,
    cut: i16,
    iza: bool,
) -> Result<u32> {
    let (label, size) = if iza {
        (*b"IzaE", size_of::<Iza>())
    } else {
        (*b"AyaS", size_of::<Ayame>())
    };
    let (step, draw) = if iza {
        (op::StepIza, op::DrawIza)
    } else {
        (op::StepAyameLight, op::DrawAyameLight)
    };
    let callback = crate::tasks::callback(step);
    let alternate = crate::tasks::callback(draw);
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            label,
            size: 32 + size as u32,
            group: 17,
            priority: 23000,
        },
    )?;
    if iza {
        let mut light = Iza {
            item,
            option: 0,
            speed: 0.05,
            cut,
            ..Iza::zeroed()
        };
        light.sample(ram)?;
        ram.write(task + 32, bytes_of(&light))?;
    } else {
        let sparks = Ayame {
            item,
            model,
            joint: joint as i16,
            cut,
            time: 200,
            ..Ayame::zeroed()
        };
        ram.write(task + 32, bytes_of(&sparks))?;
    }
    Ok(task)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    a: u32,
    service: u32,
    scene: &super::story::Scene,
) -> Result<bool> {
    let frame = scene.frame;
    let update = matches!(service, op::StepAyameLight | op::StepIza);
    if matches!(service, op::StepAyameLight | op::DrawAyameLight) {
        let mut sparks = ram.read::<Ayame>(a + 32)?;
        if update {
            if scene.end
                || sparks.time == 0
                || ram.read::<u32>(sparks.model + 212)? & 0x400 != 0
                || sparks.cut != scene.cut
            {
                Tasks::destroy(ram, a)?;
                return Ok(false);
            }
            sparks.advance(ram, &mut host.rng)?;
            ram.write(a + 32, bytes_of(&sparks))?;
        }
        frame.primary(ram, |view| sparks.arcs.draw_sword(view))?;
        return Ok(false);
    }
    let mut light = ram.read::<Iza>(a + 32)?;
    // Iza's serialized loop delays precede phases. On the arm they follow.
    light.loops.swap_timers();
    if update {
        if scene.end || light.cut != scene.cut || !scene.running {
            Tasks::destroy(ram, a)?;
            return Ok(false);
        }
        light.advance(ram, &mut host.rng)?;
    }
    frame.draw_views(ram, |view| light.draw(view))?;
    if update {
        light.loops.swap_timers();
        ram.write(a + 32, bytes_of(&light))?;
    }
    Ok(true)
}

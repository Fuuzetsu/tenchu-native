//! Effects attached to the skill demonstration. Each task keeps its own
//! particles, including those outside the ranges used by the draw loops.
mod fragments;
mod light;
mod overlay;
mod panels;
mod rings;
pub(crate) mod sequence;
mod smoke;
mod symbols;

use super::{Frame, Material, Point, Vertex, View, tag};
use crate::{
    host::Memory,
    math::{IDENTITY, transform, wrap},
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_4, TAU},
};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Display {
    position: [f32; 4],
    player: i16,
    reveal: i16,
    remaining: u32,
    frame: i16,
    reserved: i16,
}

#[derive(Clone, Copy)]
struct Timing {
    duration: i16,
    hold: i16,
    voice: i16,
    period: i16,
}

impl Timing {
    fn new(flags: u32) -> Self {
        if flags & 0x08000000 != 0 {
            Self {
                duration: 1004,
                hold: 650,
                voice: 112,
                period: 17,
            }
        } else {
            Self {
                duration: 1195,
                hold: 780,
                voice: 135,
                period: 20,
            }
        }
    }

    fn transition(self) -> i16 {
        self.hold + 15
    }

    fn flash_time(self) -> i16 {
        self.period * 9
    }
}

fn world(origin: Vec3) -> crate::math::Matrix {
    let mut world = IDENTITY;
    world[3] = [origin.x, -origin.y, origin.z, 1.];
    world
}

pub(crate) fn texture(index: usize) -> u32 {
    if index == 8 { 2 } else { 9 }
}

fn symbol_origin(index: usize) -> [i16; 2] {
    let tile = index.min(7) as i16;
    [tile % 4 * 1024, tile / 4 * 2048]
}

fn symbol_uv(index: usize) -> [f32; 2] {
    symbol_origin(index).map(|value| f32::from(value) / 4096.)
}

pub(crate) fn gauge_region(index: usize, glyph: bool) -> [i16; 4] {
    let [u, v] = symbol_origin(index).map(|value| value + 8);
    let v = if glyph { v + 1024 } else { v };
    [u, v, u + 1008, v + 1008]
}

fn gauge_uv(index: usize, glyph: bool) -> [f32; 4] {
    gauge_region(index, glyph).map(|value| f32::from(value) / 4096.)
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Flash(overlay::Flash),
    Backdrop(overlay::Backdrop),
    Disc(rings::Disc),
    Ring(rings::Ring),
    Symbols(Box<symbols::Wheel>),
    Light(light::Light),
    Fragments(Box<[fragments::Piece]>),
    Smoke(Box<[smoke::Puff]>),
    Panels {
        strips: Box<[panels::Panel]>,
        radius: f32,
    },
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Skills {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    effects: HashMap<u32, (u32, Effect)>,
}

impl Skills {
    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        queue: &mut crate::graphics::queue::Queue,
        [id, addr, flags, _]: [u32; 4],
    ) -> Result<()> {
        let update = flags & 2 != 0;
        let (display, effect) = self.effects.get_mut(&id).ok_or("Unknown RFD skill task")?;
        let display: Display = ram.read(*display + 32)?;
        let expired = match effect {
            Effect::Fragments(_) | Effect::Backdrop(_) => display.frame <= 1,
            Effect::Flash(flash) => flash.done(),
            _ => display.reveal != 0,
        };
        if update && (flags & 1 != 0 || expired) {
            self.effects.remove(&id);
            Tasks::destroy(ram, id)?;
            return Ok(());
        }

        let timing = Timing::new(flags);
        let frame: Frame = ram.read(addr)?;
        let origin = Vec3::from_slice(&display.position);
        let mut view = frame.view(ram, 0)?;
        match effect {
            Effect::Flash(flash) => {
                if update {
                    flash.step(&display, timing);
                }
                flash.draw(&mut view);
            }
            Effect::Backdrop(card) => {
                if (!update || card.step(&display, timing)) && display.reveal != 0 {
                    queue.blend = crate::graphics::queue::Blend::Translucent;
                    queue.select(28)?;
                    queue.textured(&card.packet(), false);
                }
            }
            Effect::Fragments(pieces) => {
                if display.reveal == 0 {
                    return Ok(());
                }
                // The alternate callback also advances the fragments.
                fragments::update(pieces, frame.camera(ram, 0)?, display.frame, rng);
                if display.frame > 15 {
                    fragments::draw(pieces, &mut view);
                }
            }
            Effect::Disc(disc) => {
                if update {
                    disc.step();
                }
                disc.draw(&mut view, origin);
            }
            Effect::Ring(ring) => {
                if update {
                    ring.step(display.frame, rng);
                }
                ring.draw(&mut view, origin);
            }
            Effect::Symbols(symbols) => {
                if update {
                    symbols.step(display.frame, timing, rng);
                }
                symbols.draw(&mut view, origin);
            }
            Effect::Light(light) => {
                if update {
                    light.step(display.frame, timing);
                }
                light.draw(&mut view, display.frame, timing);
            }
            Effect::Smoke(puffs) => {
                if update {
                    for puff in &mut **puffs {
                        puff.step(rng);
                    }
                }
                for puff in puffs.iter().step_by(3) {
                    puff.draw(&mut view, origin);
                }
            }
            Effect::Panels { strips, radius } => {
                if update {
                    for (i, panel) in strips.iter_mut().enumerate() {
                        panel.step(i, display.frame, rng);
                    }
                    if display.frame >= timing.duration - 14 {
                        *radius += 5.;
                    }
                }
                // The outer loop stops at 44, even though all 64 panels update.
                for (i, panel) in strips[..panels::OUTER].iter().enumerate().step_by(2) {
                    panel.draw(&mut view, origin, i, *radius);
                }
            }
        }
        frame.append(ram, &view)
    }
}

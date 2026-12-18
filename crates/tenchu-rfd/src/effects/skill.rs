//! Effects attached to the skill demonstration. Each task keeps its own
//! particles, including those outside the ranges used by the draw loops.
mod fragments;
mod panels;
mod smoke;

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

enum Effect {
    Fragments(Box<[fragments::Piece]>),
    Smoke(Box<[smoke::Puff]>),
    Panels {
        strips: Box<[panels::Panel]>,
        radius: f32,
    },
}

#[derive(Default)]
pub(crate) struct Skills {
    effects: HashMap<u32, (u32, Effect)>,
}

impl Skills {
    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [display, kind, callback, redraw]: [u32; 4],
    ) -> Result<u32> {
        // Preserve the original reservations in the shared task pool.
        let (effect, size, label) = match kind {
            0 => (
                Effect::Fragments(vec![fragments::Piece::default(); 600].into()),
                30652,
                *b"SSDf",
            ),
            1 => (
                Effect::Smoke(vec![smoke::Puff::default(); 50].into()),
                1688,
                *b"SSDs",
            ),
            2 => (
                Effect::Panels {
                    strips: vec![panels::Panel::default(); 64].into(),
                    radius: 40.,
                },
                1512,
                *b"SSDp",
            ),
            _ => return Err("Unknown RFD skill effect".into()),
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate: if matches!(effect, Effect::Fragments(_)) {
                    callback
                } else {
                    redraw
                },
                priority: 23000,
                size,
                group: 3,
                label,
            },
        )?;
        self.effects.insert(id, (display, effect));
        Ok(id)
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        [id, addr, update, flags]: [u32; 4],
    ) -> Result<()> {
        let (display, effect) = self.effects.get_mut(&id).ok_or("Unknown RFD skill task")?;
        let display: Display = ram.read(*display + 32)?;
        let expired = match effect {
            Effect::Fragments(_) => display.frame <= 1,
            Effect::Smoke(_) | Effect::Panels { .. } => display.reveal != 0,
        };
        if update != 0 && (flags & 1 != 0 || expired) {
            self.effects.remove(&id);
            return Tasks::destroy(ram, id);
        }

        let frame: Frame = ram.read(addr)?;
        let origin = Vec3::from_slice(&display.position);
        let mut view = frame.view(ram, 0)?;
        match effect {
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
            Effect::Smoke(puffs) => {
                if update != 0 {
                    for puff in &mut **puffs {
                        puff.step(rng);
                    }
                }
                for puff in puffs.iter().step_by(3) {
                    puff.draw(&mut view, origin);
                }
            }
            Effect::Panels { strips, radius } => {
                if update != 0 {
                    for (i, panel) in strips.iter_mut().enumerate() {
                        panel.step(i, display.frame, rng);
                    }
                    let duration = if flags & 0x08000000 != 0 { 1004 } else { 1195 };
                    if display.frame >= duration - 14 {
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

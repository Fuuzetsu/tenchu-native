//! Scene-only billboards. An alternate task callback resubmits the previous
//! particles without sampling the actor or advancing the random stream.
mod particles;
use super::{Frame, Material, View};
use crate::{
    host::{Host, Memory, op},
    model::{joint, weapons},
    tasks::Spec,
    terrain::normalize,
};
use particles::Sprite;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Sprites(
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")] HashMap<u32, Emitter>,
);

#[derive(serde::Serialize, serde::Deserialize)]
struct Emitter {
    source: Source,
    particles: Box<[Sprite]>,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Source {
    Moth { model: u32, bone: u32, cut: i16 },
    Aura { model: u32, time: i16 },
    Flame { model: u32, bone: u32, time: i16 },
    Curse { attachment: u32, time: u8 },
    Dust { time: i16 },
}

impl Emitter {
    fn draw(&self, view: &mut View) {
        // Head flames keep expired slots. Dark auras only show the first
        // half of the 32 particles updated each tick.
        let (count, row, tint, material) = match self.source {
            Source::Moth { .. } => (8, 160., 0x804010, Material::Add(6)),
            Source::Aura { .. } => (16, 0., 0x0a0a1e, Material::Alpha(6)),
            Source::Flame { .. } => (30, 160., 0x402030, Material::Add(6)),
            Source::Curse { .. } => (32, 160., 0x202020, Material::Subtract(6)),
            Source::Dust { .. } => (60, 0., 0x282820, Material::Alpha(6)),
        };
        let all = matches!(self.source, Source::Flame { .. });
        for sprite in &self.particles[..count] {
            sprite.draw(view, all, row, tint, material);
        }
    }

    fn expired(&self, ram: &Memory<'_>, cut: i16) -> Result<bool> {
        Ok(match self.source {
            Source::Moth { cut: original, .. } => cut != original,
            Source::Aura { model, time } => time == 0 || ram.read::<u32>(model + 212)? & 0x400 != 0,
            Source::Flame { time, .. } | Source::Dust { time } => time == 0,
            Source::Curse { .. } => false,
        })
    }
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    kind: u32,
    model: u32,
    value: u32,
) -> Result<u32> {
    let callback = crate::tasks::callback(op::StepStorySprites);
    let alternate = crate::tasks::callback(op::DrawStorySprites);
    let bone = value & 0xffff;
    let (label, size, count, source) = match kind {
        0 => (
            *b"Moth",
            388,
            8,
            Source::Moth {
                model,
                bone,
                cut: (value >> 16) as i16,
            },
        ),
        1 => (
            *b"DAur",
            1432,
            32,
            Source::Aura {
                model,
                time: value as i16,
            },
        ),
        2 => (
            *b"HdMo",
            1348,
            30,
            Source::Flame {
                model,
                bone,
                time: 60,
            },
        ),
        3 => (
            *b"Curs",
            1448,
            32,
            Source::Curse {
                attachment: model,
                time: 0,
            },
        ),
        4 => (*b"CDus", 2632, 60, Source::Dust { time: 1000 }),
        _ => return Err("Invalid RFD scene sprite".into()),
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            label,
            size,
        },
    )?;
    let particles = vec![Sprite::default(); count].into_boxed_slice();
    host.cut_sprites
        .0
        .insert(task, Emitter { source, particles });
    Ok(task)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    frame: Frame,
    cut: i16,
    advance: bool,
    stop: bool,
) -> Result<()> {
    let Some(emitter) = host.cut_sprites.0.get_mut(&id) else {
        return crate::tasks::Tasks::destroy(ram, id);
    };
    if advance {
        if stop || emitter.expired(ram, cut)? {
            host.cut_sprites.0.remove(&id);
            return crate::tasks::Tasks::destroy(ram, id);
        }
        let rng = &mut host.rng;
        let particles = &mut emitter.particles;
        let wind = frame.wind(ram)?;
        match &mut emitter.source {
            Source::Moth { model, bone, .. } => {
                let center = joint(ram, *model, *bone)?;
                for sprite in particles {
                    sprite.moth(rng, center, wind);
                }
            }
            Source::Aura { model, time } => {
                let center = joint(ram, *model, 9)?;
                for sprite in particles {
                    sprite.aura(rng, center, wind, *time);
                }
                *time = time.wrapping_sub(1);
            }
            Source::Flame { model, bone, time } => {
                let center = joint(ram, *model, *bone)?;
                for sprite in particles {
                    sprite.flame(rng, center, *time);
                }
                *time -= 1;
            }
            Source::Curse { attachment, time } => {
                let [base, end] = weapons::curse_pair(ram, *attachment)?;
                let span = end - base;
                *time = (*time + 1).min(60);
                for sprite in particles {
                    sprite.curse(rng, base, span, *time);
                }
            }
            Source::Dust { time } => {
                let camera = frame.camera(ram, 0)?;
                let center = camera.eye + normalize(camera.target - camera.eye) * 200.;
                let mut last = None;
                for sprite in particles {
                    last = sprite
                        .dust(rng, center, wind, *time, &mut host.collision, &host.terrain)
                        .or(last);
                }
                if let Some(hit) = last {
                    let roles = host.cues.roles;
                    let index = ram.read::<u32>(roles.buffer)? + roles.hit;
                    ram.write(index, bytemuck::bytes_of(&hit))?;
                }
                *time -= 1;
            }
        }
    }
    frame.primary(ram, |view| emitter.draw(view))
}

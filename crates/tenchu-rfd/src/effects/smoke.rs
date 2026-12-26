//! Smoke balls, including gas traps, keep their source point live. The
//! earlier shadow task consumes its growth draw before any puffs reseed.
use super::{Material, Vertex, View, story::Scene};
use crate::{
    host::{Host, Memory, op},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Smoke {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    active: HashMap<u32, Emitter>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Emitter {
    owner: u32,
    source: u32,
    life: u16,
    effect: Effect,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Ball(#[serde(with = "crate::checkpoint::boxed")] Box<[Puff; 40]>),
    Shadow(Shadow),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Puff {
    position: Vec3,
    velocity: Vec3,
    tile: u8,
    radius: f32,
    alpha: u8,
    remaining: u8,
    active: bool,
}

impl Puff {
    fn advance(&mut self, rng: &mut Random, center: Vec3, life: u16) {
        if !self.active {
            self.position = center;
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 20.,
                (rng.unit() - 2.5) * 10.,
                (rng.unit() - 0.5) * 20.,
            );
            self.tile = rng.below(4) as u8;
            self.radius = rng.unit() * 8. + 12.;
            self.alpha = 0;
            self.active = true;
            return;
        }
        if self.velocity.y < -3. {
            self.velocity *= 0.86;
        }
        if self.velocity.y < -5. {
            self.velocity.y += 1.;
        }
        self.position += self.velocity;
        if self.remaining.is_multiple_of(4) {
            self.tile = (self.tile + 1) & 3;
        }
        self.radius += if self.radius < 32. {
            7.
        } else if self.radius < 96. {
            2.
        } else {
            1.
        };
        self.alpha = if self.remaining > 50 {
            self.remaining * 2 - 75
        } else {
            self.remaining / 2
        };
        if self.remaining != 0 {
            self.remaining -= 1;
        } else if life > 90 {
            self.remaining = rng.below(10) as u8 + 70;
            self.active = false;
        }
    }

    fn draw(&self, view: &mut View) {
        if self.active {
            let u = f32::from(self.tile) * 32.;
            let uv = [u + 1., 224., u + 31., 255.].map(|x| x / 256.);
            view.billboard(
                self.position,
                Vertex::square(self.radius, uv),
                (u32::from(self.alpha) << 25) | 0x585246,
                Material::Alpha(6),
            );
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Shadow {
    position: Vec3,
    radius: f32,
    alpha: u8,
}

impl Shadow {
    fn advance(&mut self, rng: &mut Random, source: Vec3, y: f32, life: u16) {
        let y = if y > 0. && y < 10. { 0. } else { y };
        self.position = source.with_y(y);
        if self.alpha == 0 {
            self.radius = 12.;
            if y < 0. && y - source.y != 0. {
                self.radius /= y - source.y;
            }
            self.alpha = 32;
            return;
        }
        if self.radius < 160. {
            self.radius += rng.unit() * 2. + 2.;
        }
        if self.alpha > 1 && life < 100 && life.is_multiple_of(3) {
            self.alpha -= 1;
        }
    }

    fn draw(&self, view: &mut View) {
        let r = self.radius;
        let vertices = [(r, 0.), (0., -r), (0., r), (-r, 0.)];
        view.horizontal(
            self.position.with_y(self.position.y - 5.),
            std::array::from_fn(|i| Vertex {
                x: vertices[i].0,
                y: vertices[i].1,
                u: [224. / 256., 1.][i % 2],
                v: [64. / 256., 96. / 256.][i / 2],
            }),
            (u32::from(self.alpha) << 24) | 0x303030,
            Material::Subtract(6),
        );
    }
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [owner, source, pal, _]: [u32; 4],
) -> Result<u32> {
    let life = if pal != 0 { 300 } else { 360 };
    let puffs = Box::new(std::array::from_fn(|i| Puff {
        remaining: (i * 2) as u8,
        ..Default::default()
    }));
    for (priority, size, label, effect) in [
        (23000, 1784, *b"SBal", Effect::Ball(puffs)),
        (20000, 68, *b"SSha", Effect::Shadow(Shadow::default())),
    ] {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: callback(op::StepSmokeBall),
                alternate: callback(op::DrawSmokeBall),
                priority,
                group: 17,
                label,
                size,
            },
        )?;
        host.smoke.active.insert(
            task,
            Emitter {
                owner,
                source,
                life,
                effect,
            },
        );
    }
    Ok(0)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    scene: &Scene,
    advance: bool,
) -> Result<bool> {
    let Some(emitter) = host.smoke.active.get_mut(&task) else {
        Tasks::destroy(ram, task)?;
        return Ok(false);
    };
    if advance {
        if scene.end
            || emitter.life == 0
            || (emitter.owner != 0 && ram.read::<u32>(emitter.owner + 212)? & 0x400 != 0)
        {
            host.smoke.active.remove(&task);
            Tasks::destroy(ram, task)?;
            return Ok(false);
        }
        let center = Vec3::from_array(ram.read(emitter.source)?);
        match &mut emitter.effect {
            Effect::Ball(puffs) => {
                for puff in puffs.iter_mut() {
                    puff.advance(&mut host.rng, center, emitter.life);
                }
            }
            Effect::Shadow(shadow) => {
                let (y, hit) = host.collision.effect_clearance(&host.terrain, center, 1.);
                if let Some(hit) = hit {
                    let b = host.cues.roles;
                    let index = ram.read::<u32>(b.buffer)? + b.hit;
                    ram.write(index, bytemuck::bytes_of(&hit))?;
                }
                shadow.advance(&mut host.rng, center, y, emitter.life);
            }
        }
        emitter.life -= 1;
    }
    let frame = scene.frame;
    match &emitter.effect {
        Effect::Ball(puffs) => {
            frame.draw_views(ram, |view| {
                // Only the even slots submit quads.
                for puff in puffs.iter().step_by(2) {
                    puff.draw(view);
                }
            })?;
            Ok(false)
        }
        Effect::Shadow(shadow) if shadow.alpha != 0 => {
            frame.draw_views(ram, |view| shadow.draw(view))?;
            Ok(true)
        }
        Effect::Shadow(_) => Ok(false),
    }
}

#[test]
fn final_puffs_keep_moving_at_zero_alpha_without_consuming_another_delay() {
    let mut rng = Random(13);
    let mut puff = Puff::default();
    puff.advance(&mut rng, Vec3::ZERO, 91);
    puff.advance(&mut rng, Vec3::ZERO, 90);
    let seed = rng.0;
    let previous = puff.position;
    puff.advance(&mut rng, Vec3::splat(500.), 89);
    assert!(puff.active && puff.position.y < previous.y);
    assert_eq!(puff.alpha, 0);
    assert_eq!(rng.0, seed);
}

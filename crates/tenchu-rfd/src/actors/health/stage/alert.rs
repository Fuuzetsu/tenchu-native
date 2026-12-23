//! The awareness symbol and sparks have separate lifetimes. The latter
//! consume the gameplay RNG even while a fade hides the overlay.
use super::{Alert, Owner};
use crate::{
    graphics::{
        packet::{TexturedPacket, fixed},
        queue::{Blend, Queue},
    },
    host::Memory,
    math::wrap,
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::PI;
use tenchu_assets::Result;

const DEPTH: i32 = 0xffffef;

fn burning(level: u16, japanese: bool) -> bool {
    level & if japanese { 10 } else { 8 } != 0
}

impl Alert {
    fn change(&mut self, level: u16, japanese: bool) -> bool {
        if self.level == level {
            return false;
        }
        let previous = self.level;
        self.level = level;
        self.phase = 0;
        if japanese {
            !burning(previous, true) && burning(level, true)
        } else {
            burning(level, false)
        }
    }

    fn animate(&mut self, scale: f32, japanese: bool) -> bool {
        if self.phase == 0 {
            match self.level {
                1 => {
                    self.size = 24. * scale;
                    self.pulse = self.size;
                    self.color = 0x408040;
                    self.frames = 50;
                    self.alpha = 100;
                }
                2 => {
                    self.size = 24.;
                    self.pulse = self.size * 1.9;
                    self.color = 0x804080;
                    self.frames = 25;
                    self.alpha = 100;
                }
                4 => {
                    self.size = 24. * 1.3;
                    self.pulse = self.size;
                    self.color = 0x8080;
                    self.frames = 25;
                    self.alpha = 100;
                }
                _ => {
                    self.size = 24. * 1.3;
                    self.pulse = self.size * 2.;
                    self.frames = 16;
                    self.alpha = 128;
                }
            }
            self.phase = 1;
            return self.level == 4;
        }
        if self.phase == 1 {
            self.alpha = match self.level {
                1 => {
                    self.pulse += 0.7;
                    (self.frames << 1) as u8
                }
                2 => (self.frames << 2) as u8,
                4 => {
                    self.pulse += 1.2;
                    (self.frames << 2) as u8
                }
                _ => {
                    if self.frames >= 10 {
                        self.pulse -= 5.4;
                    } else if self.frames >= 5 {
                        self.pulse += 0.5;
                    } else {
                        self.pulse -= 0.5;
                    }
                    if self.frames > 5 {
                        128
                    } else {
                        (self.frames * 20) as u8
                    }
                }
            };
            if self.frames != 0 {
                self.frames -= 1;
            } else if !burning(self.level, japanese) {
                self.phase = 0;
            }
        }
        false
    }

    fn center(&self, scale: f32) -> [i32; 2] {
        [
            (self.x << 4) + 0x6c00,
            fixed(self.y as f32 * scale * 2.) + 0x7900,
        ]
    }

    fn draw(&self, queue: &mut Queue, scale: f32, japanese: bool) -> Result<()> {
        queue.select(1)?;
        queue.blend = Blend::Translucent;
        let [x, y] = self.center(scale);
        let alpha = u32::from(self.alpha) << 24;
        let quad =
            |queue: &mut Queue, left: i32, radius: i32, extent: i32, uv: [i16; 4], rgba: u32| {
                let packet = TexturedPacket::rectangle(
                    [left - radius, y - extent, left + radius, y + extent],
                    uv,
                    DEPTH,
                    rgba,
                );
                queue.textured(&packet, false);
            };
        let symbol = match self.level {
            1 => Some(0xd08),
            2 if !japanese => Some(0xa08),
            4 => Some(0x708),
            _ => None,
        };
        if symbol.is_some() && self.level != 1 {
            quad(
                queue,
                x - 16,
                0x200,
                fixed(32. * scale),
                [0xc08, 0xc08, 0xff8, 0xff8],
                alpha | 0x101010,
            );
        }
        let extent = fixed(self.size * scale);
        if let Some(u) = symbol {
            for color in [0x80202020, alpha | self.color] {
                quad(
                    queue,
                    x,
                    fixed(self.size),
                    extent,
                    [u, 0x408, u + 0x2f0, 0x6f8],
                    color,
                );
            }
        }
        let u = match self.level {
            1 => 8,
            2 => 0x308,
            4 => 0x608,
            8 => 0x908,
            _ => return Ok(()),
        };
        let uv = [u, 0xc08, u + 0x2f0, 0xff8];
        quad(queue, x, fixed(self.size * 0.75), extent, uv, 0x80000000);

        let pulse = self.pulse * 1.5;
        let extent = fixed(pulse * scale);
        if let Some(u) = symbol {
            queue.blend = Blend::Additive;
            let intensity = if self.level == 1 {
                u32::from(self.alpha / 2) << 24
            } else {
                alpha
            };
            quad(
                queue,
                x,
                fixed(pulse) / 2,
                extent / 2,
                [u, 0x708, u + 0x2f0, 0x9f8],
                intensity | self.color,
            );
            queue.blend = Blend::Translucent;
        }
        if self.level == 8 {
            quad(
                queue,
                x,
                fixed(pulse * 0.75),
                extent,
                uv,
                alpha | u32::from(self.alpha / 2),
            );
        }
        Ok(())
    }
}

pub(crate) fn display(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    queue: &mut Queue,
    [task, mode, scale, callbacks]: [u32; 4],
) -> Result<u32> {
    let mut alert: Alert = ram.read(task + 32)?;
    let japanese = mode & 4 != 0;
    let visible = mode & 2 != 0;
    let mut sound = false;
    if mode & 1 != 0 {
        let owner: Owner = ram.read(alert.owner + 32)?;
        if mode & 8 != 0 || owner.closing != 0 {
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        if alert.change(owner.alert, japanese) {
            let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
            let spark = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    priority: 23000,
                    size: 32 + size_of::<Sparks>() as u32,
                    label: *b"Gfir",
                    group: 17,
                },
            )?;
            let effect = Sparks {
                owner: alert.owner,
                source: task,
                remaining: 30,
                ..Sparks::zeroed()
            };
            ram.write(spark + 32, bytes_of(&effect))?;
        }
        if alert.level != 0 && visible {
            sound = alert.animate(owner.scale, japanese);
        }
        ram.write(task + 32, bytes_of(&alert))?;
    }
    if visible && alert.phase != 0 {
        alert.draw(queue, f32::from_bits(scale), japanese)?;
    }
    Ok(u32::from(sound))
}

const COUNT: usize = 40;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sparks {
    owner: u32,
    source: u32,
    x: [f32; COUNT],
    y: [f32; COUNT],
    dx: [f32; COUNT],
    dy: [f32; COUNT],
    angle: [f32; COUNT],
    spin: [f32; COUNT],
    size: [f32; COUNT],
    alpha: [u8; COUNT],
    tile: [i16; COUNT],
    life: [i16; COUNT],
    spawned: [i16; COUNT],
    remaining: i16,
    phase: [i16; COUNT],
    ending: i16,
}

impl Sparks {
    fn advance(&mut self, rng: &mut Random, level: u16, japanese: bool) {
        let active = burning(level, japanese);
        for i in 0..COUNT {
            match self.phase[i] {
                0 => {
                    self.dx[i] = (rng.unit() - 0.5) * 4.;
                    self.dy[i] = (rng.unit() - 0.7) * 5.;
                    if japanese && level & 2 != 0 {
                        self.dx[i] *= 0.55;
                        self.dy[i] *= 0.55;
                    }
                    if self.spawned[i] == 0 {
                        self.dx[i] *= 1.5;
                        self.dy[i] *= 1.5;
                    }
                    self.x[i] = self.dx[i] * 6.;
                    self.y[i] = self.dy[i] * 7. + 5.;
                    self.angle[i] = (rng.unit() - 0.5) * PI;
                    self.spin[i] = (rng.unit() - 0.5) * 0.3;
                    self.life[i] = rng.below(30) as i16;
                    self.size[i] = 36.;
                    self.alpha[i] = (self.life[i] << 3) as u8;
                    self.tile[i] = rng.below(4) as i16;
                    self.spawned[i] = 1;
                    self.phase[i] = 1;
                }
                1 => {
                    self.dx[i] *= 0.95;
                    self.dy[i] *= 0.95;
                    self.dy[i] -= 0.1;
                    self.x[i] += self.dx[i];
                    self.y[i] += self.dy[i];
                    self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else if active {
                        self.phase[i] = 0;
                    }
                    self.size[i] -= 1.;
                    if self.alpha[i] >= 8 {
                        self.alpha[i] -= 8;
                    }
                    if self.life[i] % 6 == 0 {
                        self.tile[i] += 1;
                    }
                    if self.tile[i] > 3 {
                        self.tile[i] = 0;
                    }
                }
                _ => {}
            }
        }
        if !active {
            self.ending = 1;
        }
        if self.ending != 0 && self.remaining != 0 {
            self.remaining -= 1;
        }
    }

    fn draw(&self, queue: &mut Queue, center: [i32; 2], level: u16, japanese: bool) -> Result<()> {
        queue.select(6)?;
        queue.blend = Blend::Additive;
        let (v, rgb) = if japanese {
            (0xa08, if level & 8 != 0 { 0x0a58e4 } else { 0x763228 })
        } else {
            (0x608, 0x808080)
        };
        for i in 0..COUNT {
            if self.phase[i] == 0 {
                continue;
            }
            let x = center[0] + fixed(self.x[i]);
            let y = center[1] + (fixed(self.y[i]) >> 1);
            let cos = fixed(self.angle[i].cos() * self.size[i]);
            let sin = fixed(self.angle[i].sin() * self.size[i]);
            let u = (self.tile[i] << 9) + 8;
            let color = (u32::from(self.alpha[i]) << 24) | rgb;
            let mut packet =
                TexturedPacket::rectangle([0; 4], [u, v, u + 0x1f0, v + 0x1f0], DEPTH, color);
            packet.position = [
                [x - cos, y - (sin >> 1), DEPTH, 0],
                [x + sin, y - (cos >> 1), DEPTH, 0],
                [x - sin, y + (cos >> 1), DEPTH, 0],
                [x + cos, y + (sin >> 1), DEPTH, 0],
            ];
            queue.textured(&packet, false);
        }
        Ok(())
    }
}

pub(crate) fn sparks(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    queue: &mut Queue,
    [task, mode, scale, _]: [u32; 4],
) -> Result<()> {
    let mut effect: Sparks = ram.read(task + 32)?;
    let japanese = mode & 4 != 0;
    let update = mode & 1 != 0;
    if update && (mode & 8 != 0 || effect.remaining == 0) {
        return Tasks::destroy(ram, task);
    }
    let level = ram.read::<u16>(effect.owner + 44)?;
    if update {
        effect.advance(rng, level, japanese);
        ram.write(task + 32, bytes_of(&effect))?;
    }
    if mode & 2 != 0 {
        let source: Alert = ram.read(effect.source + 32)?;
        let layer = std::mem::replace(&mut queue.layer, crate::EffectLayer::AlertHud);
        let result = effect.draw(queue, source.center(f32::from_bits(scale)), level, japanese);
        queue.layer = layer;
        result?;
    }
    Ok(())
}

//! Nine overlapping symbols use different texture layouts on the meter
//! and on the award shown at the center of the screen.
use super::{Award, Burst, Glyph, LAST, POINTS, Stats, World};
use crate::{
    effects::skill,
    graphics::{
        packet::{TexturedPacket, fixed},
        queue::{Blend, Queue},
    },
    host::{Memory, op},
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use std::collections::HashMap;
use tenchu_assets::Result;

mod fragments;
use fragments::Fragments;

impl World {
    pub(super) fn meter(
        &self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        player: i16,
        layout: u32,
        callbacks: u32,
    ) -> Result<u32> {
        if self.disabled() || self.stage == 17 || layout == 2 {
            return Ok(0);
        }
        let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                priority: 23000,
                size: 36,
                group: 3,
                label: *b"SSga",
            },
        )?;
        ram.write(task + 32, bytes_of(&[player, 0]))?;
        Ok(task)
    }
}

pub(crate) fn visible(suspended: bool, [display, mission, fade, hidden]: [u32; 4]) -> bool {
    display & 0x40000 == 0 && mission & 1 == 0 && !suspended && (fade as i32) < 128 && hidden != 1
}

fn background(index: i16, filled: i16, pulse: i16) -> TexturedPacket {
    let alpha = if index < filled {
        40 + 2 * pulse.min(120 - pulse)
    } else {
        32
    };
    let x = (i32::from(index) * 20 + 24) * 16 + 0x6c00;
    let u = index % 8 * 512 + 8;
    let v = index / 8 * 1024 + 8;
    TexturedPacket::rectangle(
        [x, 0x8380, x + 384, 0x8440],
        [u, v, u + 496, v + 496],
        0xfffffe,
        ((alpha as u32) << 24) | 0xc04040,
    )
}

fn fill(index: i16, filled: i16, points: i16, pulse: i16) -> TexturedPacket {
    let mut packet = background(index, filled, pulse);
    let mut colors = [0; 4];
    let crop = if index == filled && points != 0 {
        POINTS as i16 - points
    } else {
        0
    };
    for i in 0..4 {
        packet.position[i][2] = 0xfffffd;
        packet.uv[i][1] += 512;
        if i < 2 {
            packet.position[i][1] += i32::from(crop) * 48;
            packet.uv[i][1] += crop * 128;
        }
    }
    if index < filled {
        colors.fill(0x60808080);
        let glow = 0xff80ffff;
        match pulse {
            57 | 58 => colors[0] = glow,
            59 | 60 => colors[1..3].fill(glow),
            61 | 62 => colors[3] = glow,
            _ => {}
        }
    } else if crop != 0 {
        colors.fill(0x30606060);
    }
    packet.shade(colors);
    packet
}

fn meter(
    ram: &mut Memory<'_>,
    queue: &mut Queue,
    task: u32,
    stats: u32,
    update: bool,
    show: bool,
) -> Result<()> {
    let [player, mut pulse] = ram.read::<[i16; 2]>(task + 32)?;
    if update {
        pulse = pulse.wrapping_sub(1);
        if pulse < 0 {
            pulse += 120;
        }
        ram.write(task + 34, bytes_of(&pulse))?;
    }
    if !show {
        return Ok(());
    }
    let value = ram
        .read::<Stats>(stats + player as u32 * size_of::<Stats>() as u32)?
        .displayed_gauge;
    let filled = (value / POINTS) as i16;
    let points = (value % POINTS) as i16;
    queue.select(8)?;
    queue.blend = Blend::Translucent;
    for i in 0..=LAST {
        queue.textured(&background(i, filled, pulse), false);
    }
    for i in 0..=LAST {
        queue.textured(&fill(i, filled, points, pulse), true);
    }
    Ok(())
}

impl Glyph {
    fn bounds(&self, scale: f32) -> [i32; 4] {
        let x = i32::from(self.x) + 0x79c0;
        let y = i32::from(self.y) + 0x7ec0;
        let extent = i32::from(self.spread) + 1600;
        let h = fixed((extent >> 4) as f32 * scale);
        [x - extent, y - h, x + extent, y + h]
    }
}

impl Burst {
    fn draw(&self, queue: &mut Queue) -> Result<()> {
        queue.select(2)?;
        queue.blend = Blend::Additive;
        queue.begin_fan();
        let rgba = ((u32::from(self.alpha) * 2 / 3) << 24) | 0x888080;
        let [cx, cy] = self.center.map(fixed);
        queue.fan_vertex([cx, cy, 0xfffffd], [3840, 2040], rgba);
        let [x, y] = self.corner.map(fixed);
        for (i, [dx, dy]) in [
            [0, 0],
            [3200, 160],
            [6400, 0],
            [6080, 1600],
            [6400, 3200],
            [3200, 3040],
            [0, 3200],
            [320, 1600],
            [0, 0],
        ]
        .into_iter()
        .enumerate()
        {
            queue.fan_vertex(
                [x + dx, y + dy, 0xfffffd],
                [[3592, 4088][i % 2], 1032],
                rgba,
            );
        }
        Ok(())
    }
}

impl Award {
    fn draw(&self, queue: &mut Queue, scale: f32) -> Result<()> {
        if self.symbols == 0 || self.phase == 0 {
            return Ok(());
        }
        let symbol = self.index as usize;
        let slot = skill::texture(symbol);
        let glow_uv = skill::gauge_region(symbol, false);
        queue.select(slot)?;
        queue.blend = Blend::Translucent;
        let shadow = TexturedPacket::rectangle(
            self.shadow.bounds(scale),
            glow_uv,
            0xfffffc,
            (u32::from(self.shadow.alpha) << 24) | 0x101040,
        );
        queue.textured(&shadow, false);
        if self.symbols == 1 {
            self.burst.draw(queue)?;
        }
        queue.select(slot)?;
        queue.blend = Blend::Additive;
        let h = fixed(100. * scale);
        let glow = TexturedPacket::rectangle(
            [0x7380, 0x7ec0 - h, 0x8000, 0x7ec0 + h],
            glow_uv,
            0xfffffe,
            (u32::from(self.glow.alpha) << 24) | 0x808080,
        );
        queue.textured(&glow, false);
        let glyph = TexturedPacket::rectangle(
            self.glyph.bounds(scale),
            skill::gauge_region(symbol, true),
            0xffffff,
            u32::from_le_bytes([self.glyph.alpha; 4]),
        );
        queue.textured(&glyph, false);
        Ok(())
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Overlay {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    fragments: HashMap<u32, Fragments>,
}

impl Overlay {
    pub(crate) fn run(
        &mut self,
        ram: &mut Memory<'_>,
        queue: &mut Queue,
        rng: &mut Random,
        service: u32,
        [task, data, flags, show]: [u32; 4],
    ) -> Result<()> {
        let update = flags & 1 != 0;
        let end = flags & 2 != 0;
        match service {
            op::GaugeMeter if update && end => Tasks::destroy(ram, task)?,
            op::GaugeMeter => meter(ram, queue, task, data, update, show != 0)?,
            op::GaugeFragments => {
                let mut remaining = ram.read::<i16>(task + 1030)?;
                if update && (end || remaining == 0) {
                    self.fragments.remove(&task);
                    return Tasks::destroy(ram, task);
                }
                let pieces = self.fragments.entry(task).or_default();
                if update {
                    pieces.step(ram.read(task + 32)?, remaining, rng);
                    remaining -= 1;
                    ram.write(task + 1030, bytes_of(&remaining))?;
                }
                if show != 0 {
                    pieces.draw(queue, f32::from_bits(data))?;
                }
            }
            op::GaugeAwardDraw => ram
                .read::<Award>(task + 32)?
                .draw(queue, f32::from_bits(data))?,
            op::GaugeIncreaseDraw => {
                queue.select(8)?;
                queue.blend = Blend::Additive;
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_ninth_symbol_keeps_the_bottom_fixed_and_uses_the_second_row() {
        let quarter = fill(8, 8, 1, 59);
        let three_quarters = fill(8, 8, 3, 59);
        assert_eq!(quarter.uv[0], [8, 1928]);
        assert_eq!(quarter.uv[3], [504, 2040]);
        assert_eq!(quarter.position[3], three_quarters.position[3]);
        assert_eq!(quarter.position[3][1] - quarter.position[0][1], 6 * 8);
        assert_eq!(
            three_quarters.position[3][1] - three_quarters.position[0][1],
            18 * 8
        );
        assert_eq!(quarter.uv[0][1] - three_quarters.uv[0][1], 16 * 16);
    }

    #[test]
    fn overlay_accepts_negative_fades_and_only_the_exact_hide_byte() {
        assert!(visible(false, [0, 0, (-1i32) as u32, 2]));
        assert!(visible(false, [0x20000, 2, 127, 0]));
        assert!(!visible(false, [0, 0, 128, 0]));
        assert!(!visible(false, [0, 0, 127, 1]));
        assert!(!visible(true, [0; 4]));
    }
}

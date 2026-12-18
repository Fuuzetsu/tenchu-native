//! Damage bars and the funds counter share the stage's sprite queue.
//! Paused redraws still share targets and correct a healed previous value.
use super::{Entry, List};
use crate::{
    graphics::{
        packet::Sprite,
        queue::{Blend, Queue},
    },
    host::{Memory, op},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::hud::Atlas};

const CLOSING: u32 = 41;
const FUNDS: u32 = 1400;
const LIMIT: usize = 5;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Display {
    phase: u16,
    index: u16,
    other: u16,
    added: u16,
    owner: u32,
    width: i32,
    player: i32,
    sprite: Sprite,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Funds {
    phase: u16,
    amount: u16,
    owner: u32,
    sprite: Sprite,
}

pub(crate) struct Draw<'a> {
    pub queue: &'a mut Queue,
    pub atlas: &'a Atlas,
}

impl Draw<'_> {
    pub(crate) fn number(
        &mut self,
        sprite: &mut Sprite,
        x: i32,
        y: i32,
        mut value: i32,
        style: i32,
        funds: bool,
    ) {
        let (base, width, height) = match style {
            0 => (0, 11, 6),
            1 => (10, 11, 10),
            _ => (10, 14, 10),
        };
        let mut started = false;
        let mut divisor = if funds { 1000 } else { 100 };
        let last = if funds { 3 } else { 2 };
        for column in 0..=last {
            let digit = value / divisor;
            value %= divisor;
            divisor /= 10;
            if digit == 0 && !started && column != last {
                continue;
            }
            started = true;
            if let Some(region) = self.atlas.digits.get((base + digit) as usize) {
                sprite.region(*region);
            }
            sprite.bounds(x + column * width + 0x6c0, y + 0x790, width, height);
            self.queue.sprite(sprite);
        }
    }

    fn funds(
        &mut self,
        ram: &mut Memory<'_>,
        task: u32,
        actor: u32,
        paused: bool,
        show: bool,
    ) -> Result<()> {
        let mut display: Funds = ram.read(task + 32)?;
        if ram.read::<i8>(display.owner + CLOSING)? != 0 {
            return Tasks::destroy(ram, task);
        }
        let value = ram.read::<i32>(actor + FUNDS)? as u16;
        let sprite = &mut display.sprite;
        if display.phase == 0 {
            sprite.flags = 0x158;
            sprite.rgba = 0x80808080;
            display.amount = value;
            display.phase = 1;
        }
        sprite.bounds(0x788, 0x84c, 48, 24);
        sprite.region(self.atlas.items[57]);
        if !paused {
            let target = i32::from(value as i16);
            if i32::from(display.amount) < target {
                display.amount += 5;
            }
            if i32::from(display.amount) >= target {
                display.amount = value;
            }
        }
        if show {
            self.queue.select(3)?;
            self.queue.blend = Blend::Translucent;
            self.queue.sprite(sprite);
            self.number(sprite, 248, 196, i32::from(display.amount), 2, true);
        }
        ram.write(task + 32, bytes_of(&display))
    }
}

impl Entry {
    fn green(&self) -> bool {
        self.flags & 0x21 == 0x21
    }

    fn loss_color(&mut self, update: bool) -> u32 {
        if self.delay >= 27 {
            if update {
                self.delay -= 1;
            }
            return 0x80000000;
        }
        if update {
            if self.delay != 0 {
                self.delay -= 1;
            } else {
                self.previous -= 1;
            }
            self.intensity = self.intensity.saturating_sub(12);
        }
        let pulse = u32::from(self.intensity);
        if self.green() {
            0x8000ff00 | pulse | (pulse << 16)
        } else {
            0x800000ff | (pulse << 8) | (pulse << 16)
        }
    }

    fn width(&self, health: u16) -> i32 {
        let pixels = 90. / f32::from(self.maximum) * f32::from(health);
        if pixels.is_finite() {
            (pixels as i32).max(1)
        } else {
            1
        }
    }
}

impl Display {
    fn merge(&mut self, pending: &List, list: &mut List) -> Result<()> {
        let count = pending.len()?;
        let mut visible = [Entry::default(); LIMIT];
        let mut len = 0;
        self.other = (count as u16).wrapping_sub(1);
        self.index = 0;
        for entry in pending.entries[..count].iter().rev() {
            if len == LIMIT {
                break;
            }
            if entry.player == self.player || entry.player == 2 {
                visible[len] = *entry;
                len += 1;
            }
            self.index += 1;
            self.other = self.other.wrapping_sub(1);
        }
        if len < LIMIT {
            self.added = len as u16;
            self.index = 0;
            for entry in &list.entries[..list.len()?] {
                self.index += 1;
                if entry.duration == 0 {
                    continue;
                }
                let added = &visible[..self.added as usize];
                self.other = added
                    .iter()
                    .position(|e| e.actor == entry.actor)
                    .unwrap_or(added.len()) as u16;
                if self.other == self.added && len < LIMIT {
                    visible[len] = *entry;
                    len += 1;
                }
            }
        }
        list.count = len as u32;
        list.entries[..len].copy_from_slice(&visible[..len]);
        Ok(())
    }

    fn bar(
        &mut self,
        draw: &mut Draw<'_>,
        entry: &mut Entry,
        split: bool,
        update: bool,
    ) -> Result<()> {
        let columns = if split { 2 } else { 5 };
        let index = i32::from(self.index);
        let x = (index % columns) * 123 + self.player * 320 + 0x6dc;
        let y = ((index / columns + i32::from(split)) << 4) + 0x7ae;
        let alpha = u32::from(entry.duration.min(8)) << 28;
        let sprite = &mut self.sprite;
        sprite.rgba = alpha;
        sprite.region([0x60, 0x740, 0x5b0, 0x7d0]);
        sprite.bounds(x, y, 90, 5);
        draw.queue.sprite(sprite);
        if entry.current > entry.previous {
            entry.previous = entry.current;
        } else if entry.current < entry.previous {
            sprite.rgba = entry.loss_color(update);
            self.width = entry.width(entry.previous);
            sprite.bounds(x, y, self.width, 5);
            sprite.region([0x4a0, 0x500, 0x4d0, 0x530]);
            draw.queue.sprite(sprite);
        }
        if entry.current > 0 {
            self.width = entry.width(entry.current);
            sprite.bounds(x, y, self.width, 5);
            sprite.region([0x60, 0x740, ((self.width + 6) << 4) as i16, 0x7d0]);
            sprite.rgba = alpha | if entry.green() { 0xf000 } else { 0xf0 };
            draw.queue.sprite(sprite);
        }
        sprite.rgba = alpha | 0x808080;
        sprite.bounds(x - 14, y - 8, 112, 16);
        sprite.region([0, 0x800, 0x6f0, 0x9f0]);
        draw.queue.sprite(sprite);
        draw.queue.select(3)?;
        draw.number(
            sprite,
            x - 0x680,
            y - 0x78a,
            i32::from(entry.current),
            0,
            false,
        );
        draw.queue.select(1)?;
        if update {
            entry.duration = entry.duration.wrapping_sub(1);
        }
        Ok(())
    }
}

impl Draw<'_> {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [task, b, c, d]: [u32; 4],
    ) -> Result<()> {
        match op {
            op::HudNumber => {
                let mut sprite = ram.read(task)?;
                let [value, style] = ram.read::<[i32; 2]>(d)?;
                self.number(&mut sprite, b as i32, c as i32, value, style, false);
                ram.write(task, bytes_of(&sprite))
            }
            op::HudFunds => self.funds(ram, task, b, c != 0, d != 0),
            op::HudHealth => {
                let update = d & 1 != 0;
                let split = d & 2 != 0;
                let show = d & 4 != 0;
                let mut display: Display = ram.read(task + 32)?;
                if update {
                    if ram.read::<i8>(display.owner + CLOSING)? != 0 {
                        return Tasks::destroy(ram, task);
                    }
                    if display.phase == 0 {
                        display.sprite.flags = 0x158;
                        display.sprite.corners[0][2] = 0xfffffe;
                        display.phase = 1;
                    }
                }
                let mut pending: List = ram.read(b)?;
                let mut lists = ram.read::<[List; 2]>(c)?;
                if split && display.player == 0 {
                    pending.share(&lists)?;
                }
                let list = lists
                    .get_mut(display.player as usize)
                    .ok_or("Invalid RFD health display player")?;
                if update {
                    display.merge(&pending, list)?;
                }
                if list.count != 0 && show {
                    self.queue.select(1)?;
                    self.queue.blend = Blend::Translucent;
                    display.index = 0;
                    let len = list.len()?;
                    for entry in &mut list.entries[..len] {
                        display.bar(self, entry, split, update)?;
                        display.index += 1;
                    }
                }
                if update && (!split || display.player != 0) {
                    pending.count = 0;
                }
                ram.write(b, bytes_of(&pending))?;
                ram.write(c, bytes_of(&lists))?;
                ram.write(task + 32, bytes_of(&display))
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paused_redraw_preserves_the_first_flash_and_damage_delay() {
        let mut e = Entry {
            previous: 5,
            current: 2,
            delay: 27,
            intensity: 255,
            flags: 33,
            ..Entry::default()
        };
        assert_eq!(e.loss_color(false), 0x80000000);
        assert_eq!(e.loss_color(true), 0x80000000);
        assert_eq!(e.loss_color(false), 0x80ffffff);
        assert_eq!(e.loss_color(true), 0x80f3fff3);
        for _ in 0..25 {
            e.loss_color(true);
        }
        assert_eq!(e.loss_color(false), 0x8000ff00);
        assert_eq!(e.previous, 5);
        e.loss_color(true);
        assert_eq!(e.previous, 4);
    }

    #[test]
    fn a_refresh_promotes_the_target_and_keeps_unexpired_bars_in_order() -> Result<()> {
        let mut pending = List::default();
        let mut old = List::default();
        for (i, actor) in [3, 1, 7, 2, 9].into_iter().enumerate() {
            old.entries[i].actor = actor;
            old.entries[i].duration = u16::from(i != 1);
            old.count += 1;
        }
        for (i, actor) in [7, 6, 5, 4].into_iter().enumerate() {
            pending.entries[i].actor = actor;
            pending.entries[i].player = i as i32 % 3;
            pending.count += 1;
        }
        Display::zeroed().merge(&pending, &mut old)?;
        assert_eq!(old.count, 5);
        assert_eq!(
            old.entries[..5].iter().map(|e| e.actor).collect::<Vec<_>>(),
            [4, 5, 7, 3, 2]
        );
        Ok(())
    }
}

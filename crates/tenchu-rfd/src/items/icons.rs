//! Item icons are drawn in two passes. Playback receives slots in
//! display order, while live icons wrap at the end of the bag.
pub(crate) mod controls;
mod pickups;
use super::{Bag, CAPACITY, REUSABLE, flags, read_bag, stock::Extra};
use crate::{
    graphics::{hud::Hud, packet::Sprite, queue::Blend},
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Display {
    state: i16,
    phase: i16,
    x: u16,
    y: u16,
    reserved: i32,
    texture: u32,
    player: i32,
    owner: u32,
    unused: [u8; 3],
    input_delay: u8,
    pad: i32,
    bag: u32,
    sprite: Sprite,
    shrink: u16,
    shrinking_item: i16,
}

impl Display {
    fn carried(
        &mut self,
        hud: &mut Hud<'_>,
        bag: &mut Bag,
        character: u32,
        recorded: bool,
    ) -> Result<()> {
        let count = usize::from(bag.size);
        let limit = count.min(CAPACITY);
        let start = if recorded { 0 } else { bag.cursor as usize };
        let x = i32::from(self.x);
        let y = i32::from(self.y);
        let sprite = &mut self.sprite;
        hud.queue.select(self.texture)?;
        hud.queue.blend = Blend::Translucent;
        for column in 0..limit {
            let index = (start + column) % count;
            let slot = &mut bag.slots[index];
            if bag.selected != index as i8 {
                slot.radius = 16;
            } else if !recorded && self.shrinking_item == slot.item {
                slot.radius = self.shrink as u8;
                self.shrink = self.shrink.saturating_sub(2);
            } else if slot.radius < 24 {
                slot.radius += 2;
            }
            let r = i32::from(slot.radius);
            sprite.bounds(
                x - column as i32 * 40 + 0x6c0 - r,
                y + 0x790 - r / 2,
                r * 2,
                (r / 2) * 2,
            );
            let tile = if slot.item == 34 && (86..=105).contains(&character) {
                hud.atlas.versus[(character - 86) as usize]
            } else {
                slot.item
            };
            sprite.region(
                *hud.atlas
                    .items
                    .get(tile as usize)
                    .ok_or("Invalid RFD item tile")?,
            );
            sprite.corners[0][2] = 0xffff00;
            hud.queue.sprite(sprite);
        }
        hud.queue.select(3)?;
        for column in 0..limit {
            let slot = bag.slots[(start + column) % count];
            if flags(slot.item) & REUSABLE == 0 {
                hud.number(
                    sprite,
                    x - column as i32 * 40 - 11,
                    y + 5,
                    i32::from(slot.count),
                    0,
                    false,
                );
            }
        }
        Ok(())
    }

    fn extra(
        &mut self,
        hud: &mut Hud<'_>,
        list: &mut Extra,
        op: u32,
        split: bool,
        host: bool,
    ) -> Result<()> {
        let n = usize::from(list.size);
        if n == 0 {
            return Ok(());
        }
        if n > CAPACITY {
            return Err("Invalid RFD extra item count".into());
        }
        let recorded = op == op::RecordedExtra;
        let draw = op != op::AdvanceExtra;
        let sprite = &mut self.sprite;
        if draw {
            hud.queue.blend = Blend::Translucent;
            hud.queue.select(self.texture)?;
            let y = if recorded && (self.player == 0) != host {
                0
            } else {
                i32::from(self.y) + 0x790 + if !recorded && split { 20 } else { -20 }
            };
            sprite.corners[0][0] = -16;
            sprite.corners[1][0] = 16;
            sprite.corners[0][1] = (y - 8) << 4;
            sprite.corners[1][1] = (y + 8) << 4;
        }
        let mut remaining = 0;
        for column in 0..n {
            let mut slot = list.slots[column];
            if draw && (recorded || slot.radius & 1 == 0) {
                // The original accumulates each new horizontal offset on
                // the already shifted coordinates of the preceding icon.
                let x = i32::from(self.x) - column as i32 * 40 + 0x6c0;
                for corner in &mut sprite.corners {
                    corner[0] = corner[0].wrapping_add(x) << 4;
                }
                sprite.region(
                    *hud.atlas
                        .items
                        .get(slot.item as usize)
                        .ok_or("Invalid RFD extra tile")?,
                );
                hud.queue.sprite(sprite);
            }
            if recorded {
                return Ok(());
            }
            // Extra slots use the radius byte as a signed blink counter.
            if slot.count == 0 {
                slot.count = 2;
                slot.radius = slot.radius.wrapping_sub(1);
            } else {
                slot.count -= 1;
            }
            if slot.radius as i8 >= 0 {
                list.slots[remaining] = slot;
                remaining += 1;
            }
        }
        list.size = remaining as u8;
        Ok(())
    }
}

impl Hud<'_> {
    pub(crate) fn icons(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [task, data, split, host]: [u32; 4],
    ) -> Result<()> {
        let mut display: Display = ram.read(task + 32)?;
        match op {
            op::CarriedIcons | op::RecordedIcons => {
                let mut bag = read_bag(ram, display.bag)?;
                display.carried(self, &mut bag, data, op == op::RecordedIcons)?;
                ram.write(display.bag, bytes_of(&bag))?;
            }
            op::ExtraIcons | op::AdvanceExtra | op::RecordedExtra => {
                let mut list: Extra = ram.read(data)?;
                display.extra(self, &mut list, op, split != 0, host != 0)?;
                ram.write(data, bytes_of(&list))?;
            }
            _ => unreachable!(),
        }
        ram.write(task + 32, bytes_of(&display))
    }
}

//! One pickup banner remains on screen for the last tick of its timer.
//! The final item slot in the loadout is shared with the two notice fields.
use super::{CAPACITY, Display, read_bag};
use crate::{
    graphics::{
        hud::Hud,
        packet::Sprite,
        queue::Blend,
        text::{Style, Text},
    },
    host::Memory,
};
use bytemuck::{Zeroable, bytes_of};
use tenchu_assets::Result;

impl Hud<'_> {
    fn pickup_banner(&mut self, x: f32, y: f32, depth: f32) -> Result<()> {
        self.queue.blend = Blend::Translucent;
        self.queue.select(1)?;
        self.queue.screen_sprite(
            [x, y, x + 256., y + 32.],
            depth,
            0x80808080,
            [1., 321., 511., 383.].map(|uv| uv / 512.),
        );
        Ok(())
    }

    pub(crate) fn pickup(
        &mut self,
        ram: &mut Memory<'_>,
        text: &mut Text,
        [task, language, split, japanese]: [u32; 4],
        recorded: bool,
    ) -> Result<()> {
        if recorded {
            return self.pickup_banner(359., 348., 1.);
        }
        let display: Display = ram.read(task + 32)?;
        let mut bag = read_bag(ram, display.bag)?;
        let notice = &mut bag.slots[CAPACITY];
        if notice.item <= 0 {
            return Ok(());
        }
        notice.item -= 1;
        let explosives = notice.count != 0 || notice.radius != 0;
        ram.write(display.bag, bytes_of(&bag))?;

        let offset = if display.player == 0 { 0 } else { 320 };
        if !explosives {
            let (x, y) = if split != 0 {
                (34 + offset, 88)
            } else {
                (359, 348)
            };
            return self.pickup_banner(x as f32, y as f32, 0.111111104);
        }
        let index = match language {
            1 | 6 | 7 => 0,
            2..=5 => language as usize - 1,
            _ => {
                let mut label = Sprite::zeroed();
                label.bounds(500 + 0x6c0, 169 + 0x790, 64, 16);
                label.region([0x400, 0xa00, 0x7f0, 0xbf0]);
                label.rgba = 0x80808080;
                self.queue.blend = Blend::Translucent;
                self.queue.select(3)?;
                self.queue.sprite(&label);
                return Ok(());
            }
        };
        let message = &self.atlas.explosives[index];
        let (x, y) = if split != 0 {
            (19 + offset, 24)
        } else {
            (600 - message.len() as i32 * 10, 173)
        };
        let style = Style {
            x,
            y,
            size: 4,
            color: 0x80808080,
        };
        text.colored(
            self.queue,
            &self.atlas.font,
            message,
            style,
            false,
            japanese != 0,
        )
    }
}

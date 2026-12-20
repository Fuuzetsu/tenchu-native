//! Shared sprite and number drawing for the stage HUD.
use super::{packet::Sprite, queue::Queue};
use tenchu_assets::darkness::hud::Atlas;

pub(crate) struct Hud<'a> {
    pub queue: &'a mut Queue,
    pub atlas: &'a Atlas,
}

impl Hud<'_> {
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
            // During recovery the animated health can still be negative.
            // The Xbox health digits immediately follow the item tiles.
            let index = base + digit;
            let region = if index < 0 {
                self.atlas
                    .items
                    .get((self.atlas.items.len() as i32 + index) as usize)
            } else {
                self.atlas.digits.get(index as usize)
            };
            if let Some(region) = region {
                sprite.region(*region);
            }
            sprite.bounds(x + column * width + 0x6c0, y + 0x790, width, height);
            if index >= 0 && region.is_some() {
                self.queue.digit(sprite);
            } else {
                self.queue.sprite(sprite);
            }
        }
    }
}

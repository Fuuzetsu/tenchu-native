use super::{HudData, Items, Mission, Player, Quad, Result, number, sprite};
use crate::{
    input::Buttons,
    items::{Inventory, Slot},
};
use std::f32::consts::PI;
use tenchu_assets::kurenai::items::BASE;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ItemsDisplay {
    delay: u8,
    repeat_delay: i32,
    shrinking: i16,
    shrink_radius: u16,
    cursor: Cursor,
    visible: bool,
    full: bool,
    selected: bool,
    slots: Vec<(Slot, bool)>,
    acquired: Vec<Option<i16>>,
}

impl Default for ItemsDisplay {
    fn default() -> Self {
        Self {
            delay: 0,
            repeat_delay: 0,
            shrinking: -1,
            shrink_radius: 0,
            cursor: Cursor::default(),
            visible: false,
            full: false,
            selected: false,
            slots: Vec::new(),
            acquired: Vec::new(),
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Cursor {
    moving: bool,
    x: i32,
    initialized: bool,
    angle: f32,
    pulse: f32,
    size: f32,
}

impl Cursor {
    fn tick(&mut self, carry: &mut Inventory) {
        if !self.initialized {
            self.x = 464;
            self.initialized = true;
        }
        let target = 464 - i32::from(carry.last_cursor) * 32;
        self.moving = false;
        let delta = target - self.x;
        if carry.previous == -128 || delta != 0 {
            self.moving = true;
            if carry.previous == -128 || delta.abs() > 32 {
                if carry.previous == -128 {
                    carry.previous = -1;
                }
                self.x = target;
            } else {
                self.x += delta.clamp(-8, 8);
            }
            self.pulse = if self.x == target { 1.4 } else { 0. };
        }
        if self.pulse > 1. {
            self.size = 24. * self.pulse;
            self.pulse -= 0.1;
        } else {
            self.size = 24.;
            if self.x == target {
                self.angle += 8.;
                if self.angle >= 180. {
                    self.angle = -180.;
                } else if self.angle <= -180. {
                    self.angle = 180.;
                }
            }
        }
    }

    fn draw(&self) -> Quad {
        let (s, c) = crate::math::trig::sin_cos(crate::math::wrap(self.angle * PI / 180.));
        let mut quad = sprite(0, [0.; 4], [0., 0., 48., 48.], [128; 4]);
        let r = self.size;
        quad.xy = [[-r, -r], [r, -r], [-r, r], [r, r]].map(|[x, y]| {
            let dx = (c * x - s * y) as i32;
            let dy = (s * x + c * y) as i32;
            [(self.x + dx) as f32, (196 + dy / 2) as f32]
        });
        quad
    }
}

impl ItemsDisplay {
    pub(super) fn tick(
        &mut self,
        m: &mut Mission,
        player: &mut Player,
        items: &Items,
        visible: bool,
        repeat: u16,
    ) -> Result<()> {
        let c = &mut player.actor;
        let carry = &mut c.inventory;
        let paused = m.game.paused || m.game.player_pauses != 0;
        if !paused {
            if carry.full_message_time != 0 {
                carry.full_message_time = carry.full_message_time.wrapping_sub(1);
            }
            if c.action_flags & 0x200000028280 == 0 && m.game.flags & 1 == 0 {
                self.select(
                    carry,
                    &mut c.wound,
                    items,
                    player.input.buttons,
                    repeat,
                    || m.game.sound(crate::audio::Event::Sound(27)),
                )?;
            }
        }
        self.visible = visible;
        self.full =
            (!paused || visible) && carry.full_message_time > 0 && carry.full_message_hidden == 0;
        self.selected = carry.selected != -1;
        if visible {
            self.slots.clear();
            let count = carry.active().len();
            for i in 0..count {
                let item = (carry.cursor as usize + i) % count;
                let slot = &mut carry.slots[item];
                if item != carry.selected as usize {
                    slot.radius = 16;
                } else if self.shrinking == slot.item {
                    slot.radius = self.shrink_radius as u8;
                    if !paused {
                        self.shrink_radius = self.shrink_radius.wrapping_sub(2);
                    }
                } else if slot.radius < 24 && !paused {
                    slot.radius += 2;
                }
                let count = items.get(slot.item).is_some_and(|item| item.flags & 1 == 0);
                self.slots.push((*slot, count));
            }
            self.acquired.clear();
            m.selection.acquired.retain_mut(|item| {
                self.acquired
                    .push((item.blinks % 2 == 0).then_some(item.item));
                if !paused {
                    if item.delay == 0 {
                        item.delay = 2;
                        item.blinks -= 1;
                    } else {
                        item.delay -= 1;
                    }
                }
                item.blinks >= 0
            });
        }
        if !paused {
            self.cursor.tick(carry);
        }
        Ok(())
    }

    fn select(
        &mut self,
        carry: &mut Inventory,
        wound: &mut crate::wounds::Wound,
        items: &Items,
        buttons: Buttons,
        repeat: u16,
        mut sound: impl FnMut(),
    ) -> Result<()> {
        let mut held = 0;
        if self.delay == 0 && self.cursor.moving {
            self.delay = 15;
        } else if self.delay != 0 {
            self.delay -= 1;
            if !self.cursor.moving && buttons.pressed & 1 != 0 {
                held = buttons.pressed;
                self.delay = 0;
            }
        } else {
            held = buttons.held;
        }
        let count = carry.active().len() as i8;
        let direction = match repeat & 0xf000 {
            0x2000 => 1,
            value if value == 0x8000 || held & 1 != 0 => 2,
            0x4000 => {
                if let Some(i) = carry
                    .active()
                    .iter()
                    .position(|slot| i32::from(slot.item) == carry.quick[1])
                {
                    sound();
                    wound.deselect();
                    carry.last_cursor = i as i8;
                    carry.selected = carry.last_cursor;
                    carry.previous = -128;
                }
                3
            }
            0x1000 => {
                sound();
                wound.deselect();
                carry.last_cursor = 0;
                carry.selected = 0;
                carry.previous = -128;
                0
            }
            _ => 0,
        };
        if direction != 0 {
            self.delay = 0;
        }
        if direction != 2 {
            self.repeat_delay = 0;
        }
        if carry.deferred & 0xc0000000 == 0 {
            if (count == 0 || carry.selected != -1)
                && matches!(direction, 1 | 2)
                && wound.select(&mut carry.last_cursor, count, direction == 2)
            {
                // The extra icon doesn't move the disc cursor. Start the same
                // L2 repeat delay that a slide would normally arm next tick.
                self.delay = 15;
                if count != 0 {
                    carry.selected = carry.cursor + carry.last_cursor;
                }
                sound();
            } else if carry.selected == -1 {
                if direction != 0 {
                    sound();
                    carry.last_cursor = if carry.previous >= count {
                        count - 1
                    } else {
                        carry.previous
                    };
                    carry.selected = carry.last_cursor;
                    carry.previous = -128;
                }
            } else {
                match direction {
                    2 if count > 1 => {
                        sound();
                        carry.last_cursor += 1;
                        if carry.last_cursor >= count {
                            carry.last_cursor = 0;
                        }
                    }
                    2 => {
                        if self.repeat_delay == 0 {
                            self.repeat_delay = 15;
                            sound();
                        } else {
                            self.repeat_delay -= 1;
                        }
                    }
                    1 => {
                        sound();
                        carry.last_cursor -= 1;
                        if carry.last_cursor < 0 {
                            carry.last_cursor = count - 1;
                        }
                    }
                    _ => (),
                }
                carry.selected = carry.cursor + carry.last_cursor;
            }
            if carry.selected >= count {
                carry.selected -= count;
            }
        } else if carry.deferred & 0x40000000 != 0 {
            carry.deferred = carry.deferred & 0x3fffffff | 0x80000000;
            self.shrink_radius = 24;
            // The draw task compares this six-bit code to a full item ID.
            self.shrinking = (carry.deferred & 0x3f) as i16;
        } else if self.shrink_radius == 0 {
            carry.deferred &= 0x3fffffff;
            carry.enemy_use(items, (carry.deferred & 0x3f) as i16 + BASE)?;
            self.shrinking = -1;
        }
        Ok(())
    }

    pub(super) fn suspend(&mut self) {
        self.visible = false;
        self.full = false;
    }

    pub(super) fn draw(
        &self,
        data: &HudData,
        wound: &crate::wounds::Wound,
        output: &mut Vec<Quad>,
    ) {
        if self.full {
            output.push(sprite(
                2,
                [256., 166., 512., 182.],
                [0., 160., 256., 192.],
                [128; 4],
            ));
        }
        if !self.visible {
            return;
        }
        for (i, (slot, _)) in self.slots.iter().enumerate() {
            if let Some(uv) = data.icon(slot.item) {
                let x = 464. - i as f32 * 32.;
                let w = (f32::from(slot.radius) * 0.8) as i32 as f32;
                let h = f32::from(slot.radius / 2);
                output.push(sprite(3, [x - w, 196. - h, x + w, 196. + h], uv, [128; 4]));
            }
        }
        for (i, (slot, count)) in self.slots.iter().enumerate() {
            if *count {
                number(
                    output,
                    data,
                    [453 - i as i32 * 32, 201],
                    i32::from(slot.count),
                    false,
                    [128; 4],
                );
            }
        }
        super::wounds::bandages(output, data, wound, self.slots.len());
        let mut bounds = [-12i32, 12];
        for (i, item) in self.acquired.iter().enumerate() {
            if let Some(uv) = item.and_then(|code| data.icon(code)) {
                // _GameGetItemListDisp rescales the already converted endpoints.
                bounds =
                    bounds.map(|x| x.wrapping_add(464 - i as i32 * 32 + 0x700).wrapping_shl(4));
                let [l, r] = bounds.map(|x| (x as u16) as f32 / 16. - 1792.);
                output.push(sprite(3, [l, 172., r, 188.], uv, [128; 4]));
            }
        }
    }

    pub(super) fn draw_cursor(&self, output: &mut Vec<Quad>) {
        if self.selected && self.cursor.initialized {
            output.push(self.cursor.draw());
        }
    }
}

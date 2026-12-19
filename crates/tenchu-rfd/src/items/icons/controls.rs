//! Live cursor motion runs immediately before the inventory input task.
//! The Black button needs a fresh press after a slide. Directional repeat
//! keeps running during the slide.
use super::{Bag, CAPACITY, Display, read_bag};
use crate::{
    Pad,
    graphics::{
        packet::TexturedPacket,
        queue::{Blend, Queue},
    },
    host::Memory,
    math::{self, IDENTITY},
    pool::Pool,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::PI;
use tenchu_assets::Result;

const CLOSING: u32 = 41;
const MOVING: u32 = 42;
const LOADOUT: u32 = 64;
const BLACK: u32 = Pad::BLACK as u32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cursor {
    owner: u32,
    reserved: u32,
    origin: u16,
    pad: u16,
    x: i32,
    y: i32,
    angle: f32,
    quad: TexturedPacket,
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    player: u16,
    owner: u32,
    split: bool,
    [update, redraw, cursor, alternate]: [u32; 4],
) -> Result<()> {
    let x = if split && player == 0 { 288 } else { 592 };
    let y = if split { 26 } else { 196 };
    let icons = Display {
        owner,
        x,
        y,
        player: i32::from(player),
        ..Display::zeroed()
    };
    tasks.display(ram, pool, *b"SEL\0", 33, [update, redraw], &icons)?;
    let mut highlight = Cursor {
        owner,
        origin: x,
        x: i32::from(x),
        y: i32::from(y),
        quad: TexturedPacket::rectangle([0; 4], [0x400, 0x400, 0x700, 0x600], 0xfffffe, 0x80808080),
        ..Cursor::zeroed()
    };
    highlight.quad.flags = 0x158;
    tasks.display(ram, pool, *b"ITEM", 32, [cursor, alternate], &highlight)
}

pub(crate) fn begin(
    ram: &mut Memory<'_>,
    suspended: bool,
    [task, interval, hidden, playback]: [u32; 4],
) -> Result<u32> {
    let mut icons: Display = ram.read(task + 32)?;
    if ram.read::<i8>(icons.owner + CLOSING)? != 0 {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    if suspended || hidden != 0 {
        return Ok(0);
    }
    if icons.phase == 0 {
        ram.write(interval, bytes_of(&15u16))?;
        if playback == 0 {
            icons.input_delay = 0;
        }
        icons.texture = 3;
        icons.sprite.corners[0][..3].copy_from_slice(&[-16, -16, 0xfffffe]);
        icons.sprite.corners[1][..2].copy_from_slice(&[16, 16]);
        icons.sprite.flags = 0x158;
        icons.sprite.rgba = 0x80808080;
        icons.bag = ram.read(icons.owner + LOADOUT)?;
        icons.shrinking_item = -1;
        if playback != 0 {
            let mut bag = read_bag(ram, icons.bag)?;
            for slot in &mut bag.slots[..CAPACITY] {
                slot.radius = 16;
            }
            ram.write(icons.bag, bytes_of(&bag))?;
        }
        icons.phase = 1;
        ram.write(task + 32, bytes_of(&icons))?;
    }
    Ok(1)
}

#[derive(PartialEq, Eq)]
enum Movement {
    Stay,
    Right,
    Left,
    Jump,
}

impl Display {
    fn action(&mut self, moving: bool, buttons: u32, pressed: u32) -> u32 {
        if self.input_delay != 0 {
            self.input_delay -= 1;
            if !moving && pressed & BLACK != 0 {
                self.input_delay = 0;
                return pressed;
            }
        } else if moving {
            self.input_delay = 15;
        } else {
            return buttons;
        }
        0
    }

    fn select(&mut self, bag: &mut Bag, repeat: u32, action: u32, quick: i16) -> bool {
        let mut click = false;
        let direction = match (repeat & 15) as u16 {
            Pad::RIGHT => Movement::Right,
            mask if mask == Pad::LEFT || action & BLACK != 0 => Movement::Left,
            Pad::DOWN => {
                if let Some(index) = bag.find(quick) {
                    click = true;
                    bag.last_cursor = index as i8;
                    bag.selected = bag.last_cursor;
                    bag.previous = 127;
                }
                Movement::Jump
            }
            Pad::UP => {
                click = true;
                bag.last_cursor = 0;
                bag.selected = 0;
                bag.previous = 127;
                Movement::Stay
            }
            _ => Movement::Stay,
        };
        if direction != Movement::Stay {
            self.input_delay = 0;
        }
        let size = bag.size as i8;
        let limit = size.min(CAPACITY as i8);
        if bag.deferred & 0xc0 == 0 {
            if bag.selected == -1 {
                if direction != Movement::Stay {
                    click = true;
                    bag.last_cursor = if bag.previous >= size {
                        limit - 1
                    } else {
                        bag.previous
                    };
                    bag.selected = bag.last_cursor;
                    bag.previous = 127;
                }
            } else {
                match direction {
                    Movement::Left => {
                        click = action & BLACK == 0 || size != 1;
                        if size == limit {
                            bag.last_cursor += 1;
                            if bag.last_cursor >= limit {
                                bag.last_cursor = 0;
                            }
                        } else if bag.last_cursor >= limit - 1 {
                            bag.cursor = (bag.cursor + 1) % size;
                        } else {
                            bag.last_cursor += 1;
                        }
                    }
                    Movement::Right => {
                        click = true;
                        if size == limit {
                            bag.last_cursor -= 1;
                            if bag.last_cursor < 0 {
                                bag.last_cursor = limit - 1;
                            }
                        } else if bag.last_cursor <= 0 {
                            bag.last_cursor = 0;
                            bag.cursor = (bag.cursor - 1).rem_euclid(size);
                        } else {
                            bag.last_cursor -= 1;
                        }
                    }
                    _ => {}
                }
                bag.selected = bag.cursor + bag.last_cursor;
            }
            if bag.selected >= size {
                bag.selected -= size;
            }
        } else if bag.deferred & 0x40 != 0 {
            bag.deferred = (bag.deferred & 0x3f) | 0x80;
            self.shrink = 24;
            self.shrinking_item = i16::from(bag.deferred & 0x3f);
        } else if self.shrink == 0 {
            bag.deferred &= 0x3f;
            bag.consume(i16::from(bag.deferred));
            self.shrinking_item = -1;
        }
        click
    }
}

pub(crate) fn control(
    ram: &mut Memory<'_>,
    wounds: &mut [crate::wounds::Wound; 2],
    [task, actor, repeat, options]: [u32; 4],
) -> Result<u32> {
    if options & 0x10000 != 0 || ram.read::<u32>(actor + 800)? & 0xf0 != 0 {
        return Ok(0);
    }
    let mut icons: Display = ram.read(task + 32)?;
    let moving = ram.read::<u16>(icons.owner + MOVING)? & 1 != 0;
    let action = icons.action(moving, ram.read(actor + 824)?, ram.read(actor + 832)?);
    let mut bag = read_bag(ram, icons.bag)?;
    // Keep the Xbox bag and the quick-item shortcut intact. A bandage
    // occupies one extra stop as the selection wraps around the bag.
    let mut intercepted = false;
    let mut action = action;
    if bag.deferred & 0xc0 == 0
        && let Some(wound) = wounds.get_mut(icons.player as usize)
    {
        if wound.selected() && ram.read::<u32>(actor + 832)? & BLACK == 0 {
            action &= !BLACK;
        }
        let direction = match (repeat & 15) as u16 {
            Pad::RIGHT => Some(-1),
            mask if mask == Pad::LEFT || action & BLACK != 0 => Some(1),
            Pad::UP | Pad::DOWN => Some(0),
            _ => None,
        };
        if let Some(direction) = direction {
            intercepted = wound.select(bag.selected, bag.size as i8, direction) && direction != 0;
            if intercepted {
                icons.input_delay = 0;
            }
        }
    }
    let click = intercepted || icons.select(&mut bag, repeat, action, options as i16);
    ram.write(icons.bag, bytes_of(&bag))?;
    ram.write(task + 32, bytes_of(&icons))?;
    Ok(u32::from(click))
}

impl Cursor {
    fn slide(&mut self, bag: &mut Bag, moving: &mut u16, replay: bool) -> bool {
        if !replay {
            *moving = 0;
        }
        let target = i32::from(self.origin) - i32::from(bag.last_cursor) * 40;
        let jump = bag.previous == 127;
        let click = replay && *moving & 1 == 0 && (jump || self.x != target);
        if jump {
            bag.previous = -1;
            self.x = target;
            *moving |= 1;
        }
        if target != self.x {
            *moving |= 1;
            let delta = target - self.x;
            self.x += if delta.abs() > 40 {
                delta
            } else {
                delta.clamp(-8, 8)
            };
        }
        if replay && self.x == target {
            *moving = 0;
        }
        click
    }

    fn rotate(&mut self, ram: &mut Memory<'_>, projection: u32, pal: bool) -> Result<()> {
        let matrix = math::multiply(math::rotation_z(self.angle * PI / 180.), IDENTITY);
        ram.write(projection, bytes_of(&matrix))?;
        self.angle += if pal { 12. } else { 10. };
        if self.angle >= 180. {
            self.angle = -180.;
        } else if self.angle <= -180. {
            self.angle = 180.;
        }
        for (corner, [x, y]) in
            self.quad
                .position
                .iter_mut()
                .zip([[-28., -10.], [28., -10.], [-28., 30.], [28., 30.]])
        {
            let [x, y, _, _] = math::transform(&matrix, [x, y, 0., 1.]);
            corner[0] = (x as i32 + self.x + 0x6c0) << 4;
            corner[1] = (y as i32 / 2 + self.y + 0x790) << 4;
            corner[2] = 0xffff00;
        }
        Ok(())
    }
}

pub(crate) fn cursor(
    ram: &mut Memory<'_>,
    queue: &mut Queue,
    [task, projection, mode, flags]: [u32; 4],
) -> Result<u32> {
    let mut cursor: Cursor = ram.read(task + 32)?;
    let update = mode != 0;
    if update && ram.read::<i8>(cursor.owner + CLOSING)? != 0 {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    if flags & 1 == 0 {
        return Ok(0);
    }
    let address = ram.read::<u32>(cursor.owner + LOADOUT)?;
    let mut bag = read_bag(ram, address)?;
    let mut click = false;
    if update {
        let mut moving = ram.read(cursor.owner + MOVING)?;
        click = cursor.slide(&mut bag, &mut moving, mode == 2);
        ram.write(cursor.owner + MOVING, bytes_of(&moving))?;
        ram.write(address, bytes_of(&bag))?;
        if bag.selected != -1 {
            cursor.rotate(ram, projection, flags & 2 != 0)?;
        }
        ram.write(task + 32, bytes_of(&cursor))?;
    }
    if bag.selected != -1 {
        queue.select(1)?;
        queue.blend = Blend::Translucent;
        queue.textured(&cursor.quad, false);
    }
    Ok(u32::from(click))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliding_ignores_held_black_but_allows_directional_repeat() {
        let mut display = Display::zeroed();
        let mut bag = Bag {
            size: 3,
            previous: -1,
            ..Bag::zeroed()
        };
        let mut cursor = Cursor::zeroed();
        let mut moving = 0;
        let action = display.action(false, BLACK, BLACK);
        assert!(display.select(&mut bag, 0, action, -1));
        for x in [-8, -16, -24, -32, -40] {
            cursor.slide(&mut bag, &mut moving, false);
            assert_eq!(cursor.x, x);
            let action = display.action(moving != 0, BLACK, 0);
            assert!(!display.select(&mut bag, 0, action, -1));
        }
        cursor.slide(&mut bag, &mut moving, false);
        assert_eq!(moving, 0);
        let held = display.action(false, BLACK, 0);
        assert!(!display.select(&mut bag, 0, held, -1));
        let fresh = display.action(false, BLACK, BLACK);
        assert!(display.select(&mut bag, 0, fresh, -1));
        assert_eq!(bag.selected, 2);
        cursor.slide(&mut bag, &mut moving, false);
        let action = display.action(moving != 0, BLACK, 0);
        assert!(display.select(&mut bag, u32::from(Pad::RIGHT), action, -1));
        assert_eq!(bag.selected, 1);
    }
}

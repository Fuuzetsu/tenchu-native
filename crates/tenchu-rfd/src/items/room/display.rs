//! The marker and stock quantities face the camera. Carried quantities
//! and prices use the fixed point sprite coordinates of the HUD instead.
use super::{scene::Scene, *};
use crate::{
    graphics::{
        packet::Sprite,
        queue::{Blend, Queue},
    },
    items::tables::ICONS,
    math::{self, Matrix, transform},
};
use tenchu_assets::{Result, darkness::hud::ItemRoom};

fn sprite(depth: i32) -> Sprite {
    Sprite {
        rgba: 0x80808080,
        flags: 0x40,
        corners: [[0, 0, depth, 0], [0; 4]],
        ..Default::default()
    }
}

fn digit(q: &mut Queue, tile: &mut Sprite, value: i32) {
    let u = (value * 19 * 16 + 8) as i16;
    tile.region([u, 209 * 16 + 8, u + 18 * 16, 227 * 16 + 8]);
    q.sprite(tile);
}

pub(super) fn funds(q: &mut Queue, [x, y, w, h, value]: [i32; 5]) -> Result<()> {
    let value = value.clamp(0, 99_999_999);
    q.select(3)?;
    let mut tile = sprite(0xffff00);
    let mut decimal = 10_000_000;
    for i in 1..=8 {
        if value >= decimal || decimal == 1 {
            tile.bounds(x + 1728 + i * w, (y >> 1) + 1936, w, h >> 1);
            digit(q, &mut tile, value / decimal % 10);
        }
        decimal /= 10;
    }
    Ok(())
}

fn icon(q: &mut Queue, tile: &mut Sprite, id: usize, top: i16) -> Result<()> {
    let [col, row] = *ICONS.get(id).ok_or("Unknown RFD item room icon")?;
    let u = i16::from(col) * 512 + 8;
    let v = i16::from(row) * 512 + top;
    tile.region([u, v, u + 31 * 16, v + 31 * 16]);
    q.sprite(tile);
    Ok(())
}

fn count(q: &mut Queue, tile: &mut Sprite, value: i32, step: i32) {
    if value >= 10 {
        digit(q, tile, value / 10)
    }
    for p in &mut tile.corners {
        p[0] += step << 4;
    }
    digit(q, tile, value % 10);
}

struct Board {
    inverse: Matrix,
    view: Matrix,
    projection: Matrix,
}

impl Board {
    fn place(&mut self, [x, y, z, _]: [f32; 4], rise: f32) {
        self.inverse[3] = [x, -y + rise, z, 1.];
    }
    fn pixel(&self, point: [f32; 4]) -> [f32; 2] {
        let p = transform(&self.inverse, point);
        let p = transform(&self.view, p);
        let [mut x, mut y, _, w] = transform(&self.projection, p);
        if w != 0. {
            x /= w;
            y /= w;
        }
        [x * 320. + 320., y * (-240.) + 240.]
    }
    fn marker(&self, q: &mut Queue, angle: f32, unlocked: bool) {
        let rotation = math::rotation_z(angle);
        let corners = [[-20., 0.], [20., 0.], [-20., 20.], [20., 20.]];
        let points = corners.map(|[x, y]| self.pixel(transform(&rotation, [x, y, 0., 1.])));
        q.screen_quad(
            points,
            0.1108941,
            if unlocked { 0xff808080 } else { 0x80404040 },
            [223., 145., 129., 191.].map(|v| v / 512.),
        );
    }
    fn stock(&self, q: &mut Queue, value: u16, color: u32) {
        for (x, number) in [(0., value / 10), (10., value % 10)] {
            if x == 0. && number == 0 {
                continue;
            }
            let points = [[x, 0.], [x, 10.], [x + 10., 0.], [x + 10., 10.]]
                .map(|[x, y]| self.pixel([x, y, 0., 1.]));
            let u = f32::from(number) * 19. + 0.5;
            let uv = [[u, 454.], [u, 419.], [u + 18., 454.], [u + 18., 419.]];
            q.screen_tile(
                points,
                0.11105686,
                color,
                uv.map(|[u, v]| [u / 512., v / 512.]),
            );
        }
    }
}

impl Scene {
    pub(super) fn overlay(
        &mut self,
        q: &mut Queue,
        art: &ItemRoom,
        stock: &Inventory,
        bag: &Bag,
        [view, projection]: [Matrix; 2],
    ) -> Result<()> {
        let hero = self.hero;
        let grid = &MENU[hero as usize];
        let positions = &art.positions[hero as usize];
        let room = &mut self.room;
        let cursor = room.cursor as usize;
        let selected = grid[cursor].id as usize;
        let unlocked = stock.entries[selected].flags & UNLOCKED != 0;
        let mut board = Board {
            inverse: math::inverse(&view).ok_or("Singular RFD item room camera")?,
            view,
            projection,
        };
        board.place(positions[cursor], 5.);
        q.blend = Blend::Translucent;
        q.select(1)?;
        board.marker(q, self.angle, unlocked);
        self.angle = math::wrap(self.angle - if unlocked { 0.18 } else { 0.12 });
        let caption = if room.message_time != 0 {
            room.message_time -= 1;
            Some(&art.messages[room.message as usize - 1])
        } else {
            room.message = 0;
            unlocked.then_some(&art.descriptions[selected])
        };
        if let Some(layout) = caption {
            let s = Sprite::from_layout(layout);
            q.select(s.texture as u32)?;
            q.sprite(&s);
        }
        q.select(3)?;
        let mut tile = sprite(0xffc000);
        if unlocked {
            tile.bounds(0x6f0, 0x832, 60, 30);
            icon(q, &mut tile, selected, 16)?;
        }
        let slots = &bag.slots[..bag.size as usize];
        for (i, slot) in slots.iter().enumerate() {
            tile.bounds(2304 - i as i32 * 36, 0x84c, 32, 16);
            icon(q, &mut tile, slot.item as usize, 8)?;
        }
        for (i, cell) in grid.iter().enumerate() {
            if let Some(item) = stock.entries.get(cell.id as usize)
                && item.flags & UNLOCKED != 0
            {
                board.place(positions[i], 2.);
                board.stock(
                    q,
                    item.count,
                    if i == cursor { 0x80808080 } else { 0x80505050 },
                );
            }
        }
        tile.corners[0][2] = 0xffe000;
        for (i, slot) in slots.iter().enumerate() {
            if slot.item != 0 {
                tile.bounds(2312 - i as i32 * 36, 0x85c, 12, 7);
                count(q, &mut tile, slot.count.into(), 10);
            }
        }
        if room.remaining >= 0 {
            tile.bounds(0x822, 0x7bb, 15, 7);
            count(q, &mut tile, room.remaining.into(), 14);
        }
        if hero == Hero::Tesshu {
            if unlocked {
                funds(q, [20, 380, 10, 18, LIMITS[selected].price.into()])?;
            }
            funds(q, [300, 82, 10, 18, room.funds])?;
        }
        for label in &self.labels {
            q.select(label.texture as u32)?;
            q.sprite(label);
        }
        Ok(())
    }
}

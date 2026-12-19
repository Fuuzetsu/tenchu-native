use super::*;
use crate::save::Record;

fn number(q: &mut Queue, tile: &mut Sprite, x: i32, y: i32, digit: i32) {
    let u = (digit * 16) as i16;
    tile.bounds(1728 + x, 1936 + (y >> 1), 16, 8);
    tile.region([u, 196, u + 15, 211].map(|v| v * 16 + 8));
    q.sprite(tile);
}

fn values(
    q: &mut Queue,
    mut tile: Sprite,
    record: Record,
    slide: i32,
    y: i32,
    opacity: u32,
) -> Result<()> {
    tile.corners[0][2] = 0xfff500;
    tile.rgba = opacity << 24 | 0x808080;
    tile.flags = 0x40;
    q.select(tile.texture as u32)?;
    if record.cleared == 0 {
        tile.region([346, 274, 435, 307].map(|v| v * 16 + 8));
        for x in [487, 542] {
            tile.bounds(x + slide + 1728, (y >> 1) + 1936, 64, 12);
            q.sprite(&tile);
        }
    } else {
        let mut x = 481 + slide;
        let mut started = false;
        for unit in [1000, 100, 10, 1] {
            let n = record.score / unit % 10;
            started |= n != 0 || unit == 1;
            if started {
                number(q, &mut tile, x, y, n.clamp(0, 9));
            }
            x += 9;
        }
        x = 539 + slide;
        let time = record.time;
        for (i, n) in [
            time / 36000,
            time / 3600 % 10,
            10,
            time % 3600 / 600,
            time % 3600 / 60 % 10,
            11,
            time % 60 / 6,
        ]
        .into_iter()
        .enumerate()
        {
            let separator = matches!(i, 2 | 5);
            number(
                q,
                &mut tile,
                x,
                y,
                if separator { n } else { n.clamp(0, 9) },
            );
            x += if separator { 3 } else { 9 };
        }
    }
    Ok(())
}

impl Menu {
    fn records(&mut self, progress: &Progress) {
        self.record_count = progress.missions[self.row][..13]
            .iter()
            .take_while(|r| r.rank[0] >= 0)
            .count();
    }

    fn rank_input<S>(&mut self, t: &mut Tick<'_, '_, S>) {
        let held = t.input.held;
        if held & HORIZONTAL != 0 {
            self.column = i32::from(held & u32::from(Pad::LEFT) == 0);
            t.sound(38);
            self.phase = 3;
        }
        if held & u32::from(Pad::UP | Pad::DOWN) != 0 {
            self.scroll_delay = (self.scroll_delay - 1).max(0);
            if self.scroll_delay <= 1 {
                self.scroll_delay = if self.scroll_delay == 0 { 30 } else { 10 };
                let delta = if held & u32::from(Pad::UP) != 0 {
                    -1
                } else {
                    1
                };
                let next = self.scroll + delta;
                if next >= 0 && (delta < 0 || next + 7 < self.record_count as i32) {
                    self.scroll = next;
                    t.sound(38);
                } else {
                    t.sound(20);
                }
            }
        } else {
            self.scroll_delay = 0;
        }
        if cancel(t.input.shared) {
            t.sound(52);
            self.phase = 100;
        }
    }

    pub(super) fn ranks<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        if self.phase == 0 {
            self.records(&t.progress);
            self.slide = 0;
            self.frames = 0;
            self.scroll_delay = 0;
            self.phase = 1;
        }
        match self.phase {
            1 => {
                self.alpha = 128;
                self.frames += 1;
                if self.frames > self.record_count as i16 + 3 {
                    self.frames = -1;
                    self.phase = 2;
                }
            }
            2 => self.rank_input(t),
            3 => {
                self.slide += if self.column != 0 { 24 } else { -24 };
                self.alpha -= 16;
                if self.alpha == 0 {
                    self.phase = 4;
                }
            }
            4 => {
                let len = if t.progress.unlocks & 4 != 0 { 3 } else { 2 };
                self.row = (self.row + if self.column != 0 { 1 } else { len - 1 }) % len;
                self.scroll = 0;
                self.scroll_delay = 0;
                for i in 0..2 {
                    self.sprites[i + 2] =
                        Sprite::from_layout(&t.host.files.hud.options.ranks[12 + 2 * self.row + i]);
                }
                self.records(&t.progress);
                self.slide = if self.column != 0 { -192 } else { 192 };
                self.phase = 5;
            }
            5 => {
                self.slide += if self.column != 0 { 24 } else { -24 };
                self.alpha += 16;
                if self.alpha >= 128 {
                    self.frames = -1;
                    self.phase = 6;
                }
            }
            6 => {
                self.frames -= 1;
                if self.frames < -8 {
                    self.slide = 0;
                    self.alpha = 128;
                    self.phase = 2;
                }
            }
            100 => self.leave(0),
            _ => {}
        }
        let q = &mut t.host.graphics.queue;
        let options = &t.host.files.hud.options;
        let art = &options.ranks;
        for (i, &tile) in self.sprites[..self.count].iter().enumerate() {
            let mut tile = tile;
            if matches!(i, 2 | 3) {
                alpha(&mut tile, self.alpha);
            }
            show(q, &tile)?;
        }
        let start = self.scroll as usize;
        let slide = self.slide;
        let place =
            |tile: &mut Sprite, index: usize| left(tile, (art[index].x + 1728 + slide) << 4);
        if self.row != 2 {
            for (i, enabled) in [start != 0, start + 8 < self.record_count]
                .into_iter()
                .enumerate()
            {
                let mut arrow = Sprite::from_layout(&art[46 + i]);
                place(&mut arrow, 46 + i);
                alpha(
                    &mut arrow,
                    if enabled { self.alpha } else { self.alpha >> 1 },
                );
                show(q, &arrow)?;
            }
        }
        for row in start..(start + 8).min(self.record_count) {
            if self.frames >= 0 {
                self.alpha = ((self.frames - row as i16) * 32).clamp(0, 128) as u32;
            }
            let record = t.progress.missions[self.row][row];
            let y = art[19 + row - start].y;
            if record.skill != 0 {
                let mut icon = Sprite::from_layout(&art[18]);
                place(&mut icon, 18);
                top(&mut icon, y - 14);
                alpha(&mut icon, self.alpha);
                show(q, &icon)?;
            }
            let mut tile = Sprite::from_layout(&art[19 + row]);
            place(&mut tile, 19 + row);
            top(&mut tile, y);
            let label = &art[(19 + i32::from(options.order[self.row][row])) as usize];
            tile.region([
                (label.u << 4) + 8,
                (label.v << 4) + 8,
                ((label.u + label.width) << 4) - 8,
                ((label.v + label.height) << 4) - 8,
            ]);
            alpha(&mut tile, self.alpha);
            show(q, &tile)?;
            for (column, rank) in record.rank.into_iter().enumerate() {
                let index = (if self.row == 2 { 44 } else { 37 }) - i32::from(rank);
                tile =
                    Sprite::from_layout(art.get(index as usize).ok_or("Invalid RFD mission rank")?);
                place(&mut tile, column + 4);
                top(&mut tile, y);
                alpha(&mut tile, self.alpha);
                show(q, &tile)?;
                if row == 12 {
                    break;
                }
            }
            values(
                q,
                tile,
                record,
                self.slide,
                (row - start) as i32 * 34 + 124,
                self.alpha,
            )?;
        }
        Ok(())
    }
}

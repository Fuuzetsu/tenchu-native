use super::*;
use crate::math::wrap;
use tenchu_assets::darkness::hud::RosterEntry;

fn face(layout: &SpriteLayout, index: usize, unlocked: u32) -> Sprite {
    let mut tile = Sprite::from_layout(layout);
    if unlocked & (1 << index) == 0 {
        if matches!(index, 16 | 17) {
            tile.uv = [[0; 2]; 2];
        } else {
            tile.region([6408, 5128, 7288, 6008]);
        }
    }
    tile
}

fn name(tile: &mut Sprite, index: usize, unlocked: bool) {
    if !unlocked {
        tile.uv = [[0; 2]; 2];
        return;
    }
    let (u, v) = match index {
        18 => (400, 48),
        19 => (400, 384),
        i => (i / 9 * 200, i % 9 * 48),
    };
    let (u, v) = (((u as i16) << 4) + 8, ((v as i16) << 4) + 8);
    tile.region([
        u,
        v,
        u + tile.width as i16 - 16,
        v + tile.height as i16 * 2 - 16,
    ]);
}

fn next(grid: &[i8; 24], mut cell: usize, key: u16) -> usize {
    loop {
        cell = match key {
            Pad::LEFT => cell & !3 | (cell + 3) & 3,
            Pad::RIGHT => cell & !3 | (cell + 1) & 3,
            Pad::UP => (cell + 20) % 24,
            _ => (cell + 4) % 24,
        };
        if grid[cell] >= 0 {
            return cell;
        }
    }
}

impl Menu {
    pub(super) fn extras(&self) -> &'static [crate::arena::Fighter] {
        let first = if self.versus {
            tenchu_assets::darkness::arena::GRID_FIGHTERS
        } else {
            3
        };
        &crate::arena::FIGHTERS[first..]
    }

    fn extra_cursor<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>, player: usize) {
        let keys = t.input.pad[player];
        let count = self.extras().len();
        let cursor = &mut self.extra[player];
        if keys.pressed & Pad::Y != 0 {
            *cursor = if cursor.is_some() { None } else { Some(0) };
            t.sound(38);
        } else if let Some(row) = cursor {
            for (key, delta) in [
                (Pad::LEFT, -1),
                (Pad::RIGHT, 1),
                (Pad::UP, -5),
                (Pad::DOWN, 5),
            ] {
                if keys.directions & key != 0 {
                    *row = (*row as i32 + delta).rem_euclid(count as i32) as usize;
                    t.sound(38);
                }
            }
        }
    }

    fn same_fighter(&self) -> bool {
        match self.extra {
            [None, None] => self.cursor[0] == self.cursor[1],
            [a, b] => a == b,
        }
    }

    fn layouts(&self, art: &Multiplayer, extra: i8) -> Vec<SpriteLayout> {
        let mut tiles = if self.versus {
            art.versus.to_vec()
        } else {
            art.coop.to_vec()
        };
        if extra & 1 == 0 {
            tiles[1] = art.alternate[self.versus as usize];
        }
        tiles
    }
    fn entries<'a>(&self, art: &'a Multiplayer) -> &'a [RosterEntry] {
        if self.versus {
            &art.characters
        } else {
            &art.partners
        }
    }
    fn portrait(&self) -> usize {
        if self.versus { 25 } else { 8 }
    }
    fn index(&self, i: usize) -> usize {
        if self.versus {
            self.grid[self.cursor[i]] as usize
        } else {
            self.cursor[i]
        }
    }
    fn texture(&self, i: usize, art: &Multiplayer, extra: i8) -> i32 {
        let index = self.index(i);
        let rikimaru = if self.versus {
            index == 0
        } else {
            art.partners[index].character == 0
        };
        if rikimaru && extra & 1 == 0 {
            103
        } else {
            83 + index as i32
        }
    }
    fn open_roster(&mut self, art: &Multiplayer, progress: &Progress) {
        self.grid = art.grid;
        for (cell, index) in [(16, 16), (19, 17)] {
            self.grid[cell] = if progress.unlocks & (1 << index) != 0 {
                index
            } else {
                -1
            };
        }
        self.cursor = if self.versus { [1, 2] } else { [0, 1] };
        self.confirmed = [false; 2];
        self.extra = [None; 2];
        self.previous = [usize::MAX; 2];
        let n = self.entries(art).len();
        self.tiles = self
            .layouts(art, progress.flags[1])
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if (1..=n).contains(&i) {
                    face(l, i - 1, progress.unlocks)
                } else {
                    Sprite::from_layout(l)
                }
            })
            .collect();
        self.offset = 320;
        self.phase = 1;
    }

    fn converge(&mut self, art: &Multiplayer) {
        let layouts: &[SpriteLayout] = if self.versus { &art.versus } else { &art.coop };
        let end = self.portrait() + 4;
        for (tile, l) in self.tiles[1..end].iter_mut().zip(&layouts[1..]) {
            let mut x = l.x;
            let mut y = l.y;
            if self.phase == 1 {
                let dx = 320 - (x + i32::from(l.width >> 1));
                let dy = 256 - (y + i32::from(l.height >> 1));
                let theta = wrap((dx as f32).atan2(dy as f32));
                x += (-theta.sin() * self.offset as f32) as i32;
                y += (-theta.cos() * self.offset as f32) as i32;
            }
            left(tile, (x + 1728) << 4);
            top(tile, y);
            if self.phase == 10 {
                tile.corners[1][0] = tile.corners[0][0] + (i32::from(l.width) << 4);
                tile.corners[1][1] = tile.corners[0][1] + (i32::from(l.height >> 1) << 4);
            }
        }
        if self.phase == 10 {
            self.phase = 11;
            return;
        }
        self.offset -= if self.versus { 24 } else { 32 };
        if self.offset <= if self.versus { -48 } else { 0 } {
            self.phase = 10;
        }
    }
    fn move_cursor<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>, player: usize) {
        let keys = t.input.pad[player];
        for key in [Pad::LEFT, Pad::RIGHT, Pad::UP, Pad::DOWN] {
            if keys.directions & key == 0 {
                continue;
            }
            let c = self.cursor[player];
            self.cursor[player] = if self.versus {
                next(&self.grid, c, key)
            } else if key == Pad::LEFT {
                (c + 2) % 3
            } else if key == Pad::RIGHT {
                (c + 1) % 3
            } else {
                continue;
            };
            t.sound(38);
        }
        let i = player as i32;
        let c = self.cursor[player] as i32;
        let x = (c & 3) * 52;
        if self.versus {
            let y = (c >> 2) * 52;
            left(&mut self.tiles[player + 21], (x + i * 30 + 182 + 1728) << 4);
            top(&mut self.tiles[player + 21], y + i * 64 + 60);
            left(&mut self.tiles[player + 23], (x + i * 4 + 242 + 1728) << 4);
            top(&mut self.tiles[player + 23], y + i * 40 + 20);
        } else {
            left(&mut self.tiles[player + 4], (x + i * 30 + 208 + 1728) << 4);
            left(&mut self.tiles[player + 6], (x + i * 3 + 269 + 1728) << 4);
        }
    }
    fn choose<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) {
        let portrait = self.portrait();
        for i in 0..2 {
            let keys = t.input.pad[i];
            if keys.cancel() {
                if !self.confirmed[i] {
                    if self.extra[i].take().is_some() {
                        t.sound(52);
                        continue;
                    }
                    self.phase = 200;
                    return;
                }
                t.sound(52);
                self.confirmed[i] = false;
                t.action |= 1 << i;
            }
            if self.confirmed[i] {
                continue;
            }
            self.extra_cursor(t, i);
            if self.extra[i].is_none() {
                self.move_cursor(t, i);
            }
            let index = self.index(i);
            let unlocked = self.extra[i].is_some() || t.progress.unlocks & (1 << index) != 0;
            name(&mut self.tiles[portrait + 2 + i], index, unlocked);
            if !keys.confirm() {
                continue;
            }
            if !unlocked || (!self.versus && self.same_fighter() && self.confirmed[i ^ 1]) {
                t.sound(20);
                continue;
            }
            let art = &t.host.files.hud.multiplayer;
            let x = if self.versus {
                art.versus[portrait + i].x
            } else {
                art.coop[portrait + i].x
            };
            left(&mut self.tiles[portrait + i], (x + 1728) << 4);
            self.tiles[portrait + i].texture = self.texture(i, art, t.progress.flags[1]);
            t.input.flames[i] = [if i == 0 { -20. } else { 20. }, -126.5, -150., 1.];
            t.action |= 4 << i;
            t.host.graphics.overlay.fade.start(4, FROM_WHITE);
            t.sound(39);
            self.confirmed[i] = true;
        }
        if self.confirmed == [true; 2] {
            self.phase = 100;
        }
    }
    fn drop_faces<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let art = &t.host.files.hud.multiplayer;
        let layouts = self.layouts(art, t.progress.flags[1]);
        let n = self.entries(art).len();
        for tile in &mut self.tiles[1..=n + 2] {
            tile.uv = [[0; 2]; 2];
        }
        for (i, layout) in layouts[1..=n].iter().enumerate() {
            let entry = self.entries(&t.host.files.hud.multiplayer)[i];
            self.panels.push(Panel {
                id: t.task(24000, t.input.panel, *b"Pane")?,
                tile: face(layout, i, t.progress.unlocks),
                delay: entry.delay.into(),
                speed: entry.speed.into(),
            });
        }
        self.timer = 20;
        self.offset = 256;
        self.phase = 101;
        Ok(())
    }
    fn leave<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        self.timer -= 1;
        if self.timer > 0 {
            return Ok(());
        }
        let portrait = self.portrait();
        let slide = if self.phase == 101 { self.offset } else { 512 };
        for (i, sign) in [1, -1].into_iter().enumerate() {
            let x = self.tiles[portrait + i].corners[0][0] + sign * slide;
            left(&mut self.tiles[portrait + i], x);
            if self.phase == 102 {
                let name = &mut self.tiles[portrait + 2 + i];
                left(name, name.corners[0][0] + sign * slide);
                t.action |= MOVE_FLAMES;
                t.input.flames[i][0] = sign as f32 * 4.;
            }
        }
        if self.phase == 101 {
            self.offset -= 32;
            if self.offset < 0 {
                self.timer = 60;
                self.phase = 102;
            }
        } else if self.tiles[portrait + 2].corners[0][0] > (2528 << 4) {
            // Keep the original mission and inventory slots valid. The loader
            // applies each extra profile just like an F1 moveset selection.
            let entries = self.entries(&t.host.files.hud.multiplayer);
            let mut characters = [0, 1].map(|i| entries[self.index(i)].character);
            if !self.versus && characters[0] == characters[1] {
                let i = usize::from(self.extra[0].is_none());
                characters[i] = (characters[i] + 1) % 3;
            }
            for (address, character) in t.input.characters.into_iter().zip(characters) {
                t.ram.write(address, bytes_of(&character))?;
            }
            t.action |= 3 | CLEAR_REPEAT;
            self.phase = 0;
            self.screen = Screen::Stage;
        }
        Ok(())
    }
    fn draw_faces<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let art = &t.host.files.hud.multiplayer;
        let portrait = self.portrait();
        for i in 0..2 {
            if self.confirmed[i] {
                continue;
            }
            let id = portrait + i;
            let target = (if self.versus {
                art.versus[id].x
            } else {
                art.coop[id].x
            } + 1728)
                << 4;
            let mut x = self.tiles[id].corners[0][0];
            if self.cursor[i] != self.previous[i] {
                x = target + if i == 0 { -4096 } else { 4096 };
            }
            if t.progress.unlocks & (1 << self.index(i)) != 0 {
                x = if i == 0 {
                    (x + 512).min(target)
                } else {
                    (x - 512).max(target)
                };
            }
            self.tiles[id].texture = self.texture(i, art, t.progress.flags[1]);
            left(&mut self.tiles[id], x);
            self.previous[i] = self.cursor[i];
        }
        let q = &mut t.host.graphics.queue;
        q.blend = Blend::Translucent;
        // The host draws an extra fighter's live disc portrait and label
        // in place of the grid pointer, artwork and name for that player.
        for (index, tile) in self.tiles.iter().enumerate() {
            if (portrait - 4..portrait + 4).contains(&index)
                && self.extra[(index + 4 - portrait) % 2].is_some()
            {
                continue;
            }
            show(q, tile)?;
        }
        if t.input.missing != 0 {
            if !self.warning {
                Dialog::open(t.ram, t.input.dialog, t.input.warning, 0x8fffffd, 10)?;
                self.warning = true;
            } else if Dialog::draw(q, t.ram, t.input.dialog)? {
                show(q, &Sprite::from_layout(&art.missing))?;
            }
        } else {
            self.warning = false;
        }
        Ok(())
    }
    pub(super) fn roster<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        if self.phase == 0 {
            t.host.graphics.overlay.fade.finish(FROM_BLACK);
            self.open_roster(&t.host.files.hud.multiplayer, &t.progress);
        }
        match self.phase {
            1 => self.converge(&t.host.files.hud.multiplayer),
            10 | 11 => {
                if self.phase == 10 {
                    self.converge(&t.host.files.hud.multiplayer);
                }
                self.choose(t);
            }
            100..=102 => {
                if self.phase == 100 {
                    self.drop_faces(t)?;
                }
                self.leave(t)?;
            }
            200 | 201 => {
                if self.phase == 200 && t.fade_music()? {
                    t.host.graphics.overlay.fade.start(20, TO_BLACK);
                    self.phase = 201;
                }
                if self.phase == 201 && t.host.graphics.overlay.fade.complete() {
                    t.action |= 3 | STOP_WIND;
                    return self.close(t, 2);
                }
            }
            _ => unreachable!(),
        }
        self.draw_faces(t)
    }
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn both_pads_can_select_extra_fighters() -> Result<()> {
    use crate::{Game, fixtures, tests::disc};
    for coop in [false, true] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.advance_to_title()?;
        game.set_multiplayer_unlocked(true);
        let mut step = 0;
        for tick in 0..3200 {
            let state = *game.state();
            if state.playing() && state.mission_time > 230 {
                break;
            }
            let mut pads = fixtures::split_pads(&state, tick, coop);
            if state.mode == 7 {
                pads[0].buttons = 0;
                pads[1].buttons &= Pad::START;
            }
            if let Some(picker) = game.fighter_picker() {
                pads = [Pad::default(); 2];
                if tick.is_multiple_of(10) {
                    let buttons = match step {
                        0 => [Pad::Y; 2],
                        1 => {
                            assert_eq!(picker.cursor, [Some(0); 2]);
                            [Pad::B, 0]
                        }
                        2 => {
                            assert_eq!(picker.cursor, [None, Some(0)]);
                            [Pad::Y, 0]
                        }
                        3 if coop => [Pad::A; 2],
                        4 if coop => {
                            assert_eq!(picker.confirmed, [true, false]);
                            [0, Pad::RIGHT]
                        }
                        3 => [0, Pad::RIGHT],
                        _ => {
                            assert_eq!(picker.cursor, [Some(0), Some(1)]);
                            [Pad::A; 2]
                        }
                    };
                    step += 1;
                    for (pad, key) in pads.iter_mut().zip(buttons) {
                        pad.buttons = key;
                    }
                }
            }
            game.tick([Some(pads[0]), Some(pads[1]), None, None])?;
        }
        assert!(game.state().playing());
        assert_eq!(
            game.state().players.map(|p| p.model),
            if coop { [30, 23] } else { [18, 19] }
        );
    }
    Ok(())
}

use super::*;

fn move_stage(mut cursor: usize, previous: usize, directions: u16, progress: &Progress) -> usize {
    for (key, step) in [(Pad::UP, -1), (Pad::DOWN, 1)] {
        if directions & key == 0 {
            continue;
        }
        loop {
            cursor = cursor.wrapping_add_signed(step);
            match progress.extra.get(cursor) {
                Some(row) if row.rank[0] < 0 => continue,
                None => cursor = previous,
                _ => {}
            }
            break;
        }
    }
    cursor
}

impl Progress {
    pub(super) fn unlock_stages(&mut self) {
        for row in &mut self.extra {
            row.rank[0] = row.rank[0].max(0);
        }
    }
}

impl Menu {
    fn ranks(&mut self, progress: &Progress) {
        for (tile, row) in self.tiles[7..13].iter_mut().zip(&progress.extra) {
            tile.rgba = if row.rank[0] < 0 {
                0x00808080
            } else {
                0x80808080
            };
        }
    }
    fn slide(&mut self, art: &Multiplayer) {
        for ((tile, l), &direction) in self.tiles.iter_mut().zip(&art.stage).zip(&art.slide) {
            let offset = match direction {
                0 => 0,
                1 => -self.offset,
                _ => self.offset,
            };
            let x = (l.x + offset + 1728) << 4;
            tile.corners[0][0] = x;
            tile.corners[1][0] = x + (i32::from(l.width) << 4);
        }
    }

    fn preview<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let [first, second] = &mut t.input.pad;
        if first.codes & super::super::ALL_MISSIONS != 0 {
            t.progress.unlock_stages();
            first.codes &= !super::super::ALL_MISSIONS;
            t.ram.write(t.input.progress, bytes_of(&t.progress))?;
        }
        // The offline unlock can be switched off while this screen is open.
        if t.progress.extra[self.cursor[0]].rank[0] < 0 {
            self.cursor[0] = 0;
            self.previous[0] = 0;
        }
        self.ranks(&t.progress);
        let keys = Keys {
            directions: first.directions | second.directions,
            pressed: first.pressed | second.pressed,
            ..*first
        };
        let row = if t.host.tools.waves.is_some() && !self.versus {
            self.initial_stage
        } else {
            move_stage(
                self.cursor[0],
                self.previous[0],
                keys.directions,
                &t.progress,
            )
        };
        self.cursor[0] = row;
        if row != self.previous[0] {
            t.sound(38);
        }
        top(&mut self.tiles[6], row as i32 * 40 + 102);
        self.tiles[14].texture = if t.progress.extra[row].rank[0] < 0 {
            111
        } else {
            row as i32 + 105
        };
        let art = &t.host.files.hud.multiplayer;
        self.tiles[5] = Sprite::from_layout(&art.descriptions[row]);
        if self.versus {
            if keys.directions & (Pad::LEFT | Pad::LEFT_TRIGGER) != 0 {
                self.time = (self.time + 3) % 4;
            }
            if keys.directions & (Pad::RIGHT | Pad::RIGHT_TRIGGER) != 0 {
                self.time = (self.time + 1) % 4;
            }
            if self.time != self.last_time {
                self.tiles[19] = Sprite::from_layout(&art.times[self.time]);
                t.sound(38);
            }
        } else {
            self.tiles[5].texture += 1;
        }
        if keys.confirm() {
            t.sound(39);
            t.host.graphics.overlay.fade.start(4, FROM_WHITE);
            self.offset = 120;
            self.phase = 100;
        } else if keys.cancel() {
            t.sound(52);
            self.offset = 0;
            self.phase = 200;
        } else {
            self.previous[0] = row;
            self.last_time = self.time;
        }
        Ok(())
    }

    pub(super) fn stages<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        if self.phase == 0 {
            let art = &t.host.files.hud.multiplayer;
            self.tiles = art.stage.iter().map(Sprite::from_layout).collect();
            self.ranks(&t.progress);
            if self.versus {
                self.tiles[1] = Sprite::from_layout(&art.headers[0]);
                self.tiles[15] = Sprite::from_layout(&art.headers[1]);
                self.tiles[5].texture += 1;
            }
            t.action |= STAGE_SELECT;
            self.previous[0] = self.initial_stage;
            self.cursor[0] = self.initial_stage;
            self.last_time = 0;
            self.time = 0;
            self.offset = 320;
            self.phase = 1;
        }
        match self.phase {
            1 => {
                self.slide(&t.host.files.hud.multiplayer);
                self.timer = 0;
                self.offset -= 32;
                if self.offset <= 0 {
                    self.phase = 10;
                }
            }
            10 | 11 => {
                if self.phase == 10 {
                    self.slide(&t.host.files.hud.multiplayer);
                }
                self.preview(t)?;
            }
            100 => {
                let marker = &mut self.tiles[13];
                left(marker, (self.offset + 148 + 1728) << 4);
                top(marker, self.cursor[0] as i32 * 40 + 70 - (self.offset << 1));
                self.offset -= 15;
                if self.offset < 0 {
                    self.phase = 101;
                }
            }
            101 | 102 => {
                if self.phase == 101 && t.fade_music()? {
                    self.timer = 50;
                    self.phase = 102;
                }
                if self.phase == 102 {
                    self.timer -= 1;
                    if self.timer < 0 {
                        t.host.graphics.overlay.fade.start(20, TO_BLACK);
                        self.phase = 103;
                    }
                }
            }
            103 => {
                if t.host.graphics.overlay.fade.complete() {
                    let stage =
                        t.host.files.hud.multiplayer.stages[self.versus as usize][self.cursor[0]];
                    t.ram.write(t.input.time, bytes_of(&(self.time as i16)))?;
                    t.ram.write(t.input.stage, bytes_of(&stage))?;
                    bits(t.ram, t.input.flags, 0, 0x4000000)?;
                    t.ram.write(t.input.both, bytes_of(&0i32))?;
                    t.action |= CLEAR_REPEAT;
                    return self.close(t, 1);
                }
            }
            200 => {
                self.slide(&t.host.files.hud.multiplayer);
                self.offset += 40;
                if self.offset >= 320 {
                    t.action |= CLEAR_REPEAT;
                    self.phase = 0;
                    self.screen = Screen::Roster;
                }
            }
            _ => unreachable!(),
        }
        let q = &mut t.host.graphics.queue;
        q.blend = Blend::Translucent;
        if t.host.tools.waves.is_some() && !self.versus {
            // The baked description promises five rounds. The custom overlay
            // shows the name and actual length instead.
            draw(q, &self.tiles[..5])?;
            draw(q, &self.tiles[6..16])?;
        } else {
            draw(q, &self.tiles[..if self.versus { 20 } else { 16 }])?;
        }
        draw(q, &self.tiles[20..22])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires TENCHU_RFD_DISC"]
    fn unlocked_local_pairs_can_play_the_last_stage_without_changing_ranks() -> Result<()> {
        use crate::{Game, fixtures, tests::disc};
        for coop in [false, true] {
            let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
            game.advance_to_title()?;
            game.set_multiplayer_unlocked(true);
            let mut checked = false;
            for tick in 0..3200 {
                let state = *game.state();
                if state.playing() {
                    break;
                }
                let mut pads = fixtures::split_pads(&state, tick, coop);
                if let Some(menu) = &game.host.multiplayer
                    && menu.screen == Screen::Stage
                    && matches!(menu.phase, 10 | 11)
                {
                    pads = [Pad::default(); 2];
                    if menu.cursor[0] == 5 && !checked {
                        game.set_multiplayer_unlocked(false);
                        game.tick([Some(pads[0]), Some(pads[1]), None, None])?;
                        assert_eq!(game.host.multiplayer.as_ref().unwrap().cursor[0], 0);
                        game.set_multiplayer_unlocked(true);
                        checked = true;
                        continue;
                    }
                    if tick % 20 == 0 {
                        pads[0].buttons = if menu.cursor[0] == 5 {
                            Pad::A
                        } else {
                            Pad::DOWN
                        };
                    }
                }
                game.tick([Some(pads[0]), Some(pads[1]), None, None])?;
                assert!(!game.take_solo_request());
            }
            assert!(checked && game.state().playing());
            assert_eq!(game.state().stage, if coop { 21 } else { 11 });
            assert_eq!(game.state().player_ports, [0, 1]);
        }
        Ok(())
    }

    #[test]
    fn stage_gaps_and_endpoints() {
        let mut progress = Progress::default();
        progress.extra[3].rank[0] = 1;
        assert_eq!(move_stage(0, 0, Pad::DOWN, &progress), 3);
        assert_eq!(move_stage(3, 3, Pad::DOWN, &progress), 3);
        assert_eq!(move_stage(3, 3, Pad::UP, &progress), 0);
        let mut unlocked = progress;
        unlocked.unlock_stages();
        for row in 1..6 {
            assert_eq!(move_stage(row - 1, row - 1, Pad::DOWN, &unlocked), row);
        }
        assert_eq!(unlocked.extra[3].rank[0], 1);
        assert_eq!(move_stage(0, 0, Pad::DOWN, &progress), 3);
    }
}

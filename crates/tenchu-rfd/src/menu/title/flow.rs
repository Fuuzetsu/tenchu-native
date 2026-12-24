//! The two title animations enter the same list and music transitions
//! at different phase numbers. Input during a scroll is ignored.
use super::*;

fn advance(index: i16, step: i16, last: i16) -> i16 {
    (index + step).rem_euclid(last + 1)
}

impl Title {
    fn scroll(&mut self, limit: i16, rest: u32) {
        self.progress += 11;
        self.scroll += if self.scroll > 0 { 5 } else { -5 };
        if self.progress >= 64 {
            let sign = self.scroll.signum();
            self.scroll = 5 * sign;
            self.previous = advance(self.previous, -sign, limit);
            if self.previous == self.cursor {
                self.scroll = 0;
                self.phase = rest;
            }
            self.progress = 0;
        }
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn select(&mut self, result: i32, mode: u8) -> Result<()> {
        self.ram.write(self.input.next, &[mode])?;
        self.menu.result = result;
        self.host.input.choose_port(self.ram, self.input.ports)
    }
    fn choose(&mut self, result: i32, mode: u8) -> Result<()> {
        self.select(result, mode)?;
        self.menu.phase = 100;
        Ok(())
    }
    fn list(&mut self, player: u32, leave: u32) -> Result<()> {
        let limit = self.input.limit as i16;
        let directions = self.input.directions;
        for (mask, step) in [(Pad::UP, -1), (Pad::DOWN, 1)] {
            if directions & u32::from(mask) != 0 {
                self.menu.scroll = -5 * step;
                self.menu.previous = self.menu.cursor;
                self.menu.cursor = advance(self.menu.cursor, step, limit);
                self.sound(38, 1);
            }
        }
        if self.menu.cursor == 1 && !self.pair {
            if directions & u32::from(Pad::DOWN) != 0 {
                self.menu.cursor += 1;
            } else if directions & u32::from(Pad::UP) != 0 {
                self.menu.cursor -= 1;
            } else {
                self.skip_pair();
            }
        }
        if directions & u32::from(Pad::UP | Pad::DOWN) != 0 {
            self.menu.phase += 1;
        } else if self.pressed & self.input.confirm != 0 {
            self.sound(39, 2);
            match self.menu.cursor {
                0 => {
                    self.ram.write(self.input.stage, &[0; 2])?;
                    self.choose(1, 1)?;
                    self.action = SPACE_WARNING;
                }
                1 if self.host.tools.unlock_multiplayer && !self.host.input.has_pair() => {
                    self.host.tools.solo_requested = true;
                }
                1 => {
                    if !self.japanese {
                        self.menu.result = 1;
                    }
                    self.menu.phase = player;
                }
                2 => {
                    self.menu.music = 28;
                    self.action = SPACE_WARNING;
                    self.menu.phase = leave;
                }
                3 => {
                    self.menu.music = 26;
                    self.menu.phase = leave;
                }
                4 if limit == 5 => {
                    self.ram.write(self.input.stage, bytes_of(&17i16))?;
                    self.choose(2, 1)?;
                }
                4 | 5 => {
                    self.set_flags(SPLIT)?;
                    self.choose(5, 2)?;
                    self.sound(39, 2);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn skip_pair(&mut self) {
        self.menu.scroll = 5;
        self.menu.previous = 1;
        self.menu.cursor = 0;
        self.menu.phase += 1;
    }

    fn choose_players(&mut self, rest: u32, display: i8) -> Result<()> {
        self.pair = self.host.input.has_pair();
        for mask in [Pad::UP, Pad::DOWN] {
            if self.input.directions & u32::from(mask) != 0 {
                self.menu.cursor ^= 1;
                self.sound(38, 1);
            }
        }
        if self.pressed & self.input.confirm != 0 {
            self.set_flags(SPLIT)?;
            self.choose(1, if self.menu.cursor != 0 { 3 } else { 2 })?;
            self.sound(39, 2);
        } else if self.pressed & self.input.cancel != 0 || !self.pair {
            self.menu.cursor = i16::from(self.pair);
            self.menu.display = display;
            self.menu.phase = rest;
            if !self.pair {
                self.skip_pair();
            }
        }
        Ok(())
    }

    fn depart(&mut self, base: u32, close: u32, next: u32) -> Result<bool> {
        let finish = base == 100;
        let frames = if finish && self.menu.result != -2 {
            90
        } else {
            30
        };
        if self.menu.phase == base {
            if self.input.saving != 0 {
                return Ok(true);
            }
            if !finish {
                self.mode(15)?;
            }
            match self.host.audio.song() {
                Song::Playing => self.menu.phase += 1,
                Song::Stopped => {
                    self.menu.phase = close;
                    return Ok(true);
                }
                _ => return Ok(true),
            }
        }
        let phase = self.menu.phase;
        if phase == base + 1 {
            let rate = if finish { 550 } else { 1100 };
            let mode = self.ram.read::<u16>(self.input.clock.mode)?;
            let pal = self.ram.read::<u32>(self.input.clock.flags)? & 0x8000000;
            if self.music(op::FadeMusic, [rate, mode.into(), pal, 0])? {
                self.host.graphics.overlay.fade.start(frames, TO_BLACK);
                self.menu.phase += 1;
            }
        } else if phase == base + 2 {
            if self.host.graphics.overlay.fade.complete() {
                self.menu.phase += 1;
            }
        } else if phase == base + 3 {
            self.set_flags(LOADING)?;
            match self.host.audio.song() {
                Song::Stopped => self.menu.phase += 1,
                Song::Idle => self.menu.phase = next,
                _ => {}
            }
            return Ok(finish);
        } else if phase == base + 4 {
            if self.music(op::CloseSong, [0; 4])? {
                self.menu.phase = next;
            }
            return Ok(finish);
        } else if phase == close {
            if self.music(op::CloseSong, [0; 4])? {
                self.host.graphics.overlay.fade.start(frames, TO_BLACK);
                self.menu.phase += 1;
            }
        } else if phase == close + 1 && self.host.graphics.overlay.fade.complete() {
            self.menu.phase = next;
        }
        Ok(true)
    }
    fn finish(&mut self) -> Result<bool> {
        self.ram
            .write(self.menu.choice, bytes_of(&self.menu.result))?;
        Tasks::destroy(self.ram, self.task)?;
        Ok(false)
    }
    fn submenu(&mut self, start: u32, rest: u32) -> Result<bool> {
        if self.menu.phase == start {
            self.set_flags(LOADING)?;
            if !self.music(op::LoadSong, [u32::from(self.menu.music), 1, 0, 0])? {
                return Ok(false);
            }
            self.menu.submenu = 0;
            self.menu.hidden = i8::from(self.japanese);
            self.action = if self.menu.music == 28 {
                OPTIONS
            } else {
                TUTORIAL
            };
            self.menu.phase += 1;
        }
        if self.menu.phase == start + 1 {
            if !self.music(op::PlaySong, [0; 4])? {
                return Ok(false);
            }
            self.menu.phase += 1;
        }
        if self.menu.phase == start + 2 {
            if self.menu.submenu != 0 {
                self.menu.phase += 1;
            }
            return Ok(false);
        }
        if self.menu.phase == start + 3 {
            if self.host.audio.song() != Song::Idle {
                return Ok(false);
            }
            if self.menu.submenu == 2 {
                self.ram.write(self.input.stage, bytes_of(&28i16))?;
                self.select(4, 1)?;
                return self.finish();
            }
            self.menu.phase += 1;
        }
        if self.menu.phase == start + 4 {
            if !self.music(op::LoadSong, [2, 0, 0, 0])? {
                return Ok(false);
            }
            self.host.graphics.overlay.fade.finish(TO_BLACK);
            self.menu.phase += 1;
        }
        if self.music(op::PlaySong, [0; 4])? {
            self.host.graphics.overlay.fade.start(30, FROM_BLACK);
            self.menu.start = self.now;
            self.mode(1)?;
            self.menu.hidden = 0;
            self.menu.phase = rest;
        }
        Ok(true)
    }
    pub(super) fn flow(&mut self) -> Result<bool> {
        let (rest, player, display) = if self.japanese {
            (30, 40, 3)
        } else {
            (4, 10, 2)
        };
        let leave = player + 10;
        let close = leave + 10;
        let launch = close + 10;
        if self.menu.phase == player {
            self.menu.cursor = 0;
            self.menu.display = display + 1;
            self.menu.phase += 1;
        }
        let phase = self.menu.phase;
        if !self.japanese && (phase == rest || phase == player + 1) && self.expired() {
            self.timeout();
        } else if phase == rest {
            self.list(player, leave)?;
        } else if phase == rest + 1 {
            self.menu.scroll(self.input.limit as i16, rest);
        } else if phase == player + 1 {
            self.choose_players(rest, display)?;
        } else if (leave..=close + 1).contains(&phase) {
            return self.depart(leave, close, launch);
        } else if (launch..=launch + 5).contains(&phase) {
            return self.submenu(launch, rest);
        } else if (100..=111).contains(&phase) {
            return self.depart(100, 110, 120);
        } else if phase == 120 {
            self.set_flags(LOADING)?;
            if !self.japanese {
                self.host.release_group(self.ram, "title_E.con")?;
            }
            return self.finish();
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skipping_the_two_player_row_takes_two_scrolls() {
        let mut menu = Title {
            cursor: 2,
            previous: 0,
            scroll: -5,
            phase: 5,
            ..Title::zeroed()
        };
        for _ in 0..6 {
            menu.scroll(4, 4);
        }
        assert_eq!(
            (menu.previous, menu.phase, menu.scroll, menu.progress),
            (1, 5, -5, 0)
        );
        for _ in 0..6 {
            menu.scroll(4, 4);
        }
        assert_eq!(
            (menu.previous, menu.phase, menu.scroll, menu.progress),
            (2, 4, 0, 0)
        );
        assert_eq!(advance(0, -1, 5), 5);
    }
}

use super::*;

impl Menu {
    fn arrows(&mut self, index: usize, y: i32, phase: i32) {
        for tile in &mut self.sprites[index..index + 2] {
            top(tile, y);
            tile.rgba = 0x80808080;
        }
        self.phase = phase;
    }

    fn pick_page<S>(&mut self, t: &mut Tick<'_, '_, S>, first: usize) -> Result<()> {
        let jp = t.jp();
        let (audio, controls) = if jp { (4, 5) } else { (2, 3) };
        let page = match self.cursor {
            0 => 5,
            1 => {
                self.arrows(first, if jp { 112 } else { 110 }, 3);
                return Ok(());
            }
            2 if jp => {
                self.arrows(first, 136, 4);
                return Ok(());
            }
            x if x == audio => 6,
            x if x == controls => 7,
            5 | 8 => 8,
            6 => {
                self.phase = 20;
                return Ok(());
            }
            7 => 9,
            _ => {
                self.arrows(first, if jp { 160 } else { 182 }, if jp { 5 } else { 4 });
                return Ok(());
            }
        };
        if matches!(page, 7 | 8) {
            t.host.input.choose_port(t.ram, t.input.ports)?;
        }
        self.page = page;
        self.phase = 10;
        Ok(())
    }

    fn adjust<S>(&mut self, t: &mut Tick<'_, '_, S>, first: usize) {
        let pad = t.input.shared;
        let regional = self.phase == 4 && t.jp();
        if self.phase == 3 {
            t.cycle(&mut self.difficulty, 3);
        } else if t.input.edge & HORIZONTAL != 0 {
            if regional {
                self.regional ^= 1;
            } else {
                self.stealth ^= 1;
            }
            t.sound(22);
        }
        let back = cancel(pad);
        if !back && !pad.confirm() {
            return;
        }
        for tile in &mut self.sprites[first..first + 2] {
            tile.rgba = 0x808080;
        }
        t.sound(if back { 52 } else { 39 });
        let (pending, saved) = if self.phase == 3 {
            (&mut self.difficulty, &mut t.save.difficulty)
        } else if regional {
            (&mut self.regional, &mut t.save.settings[3])
        } else {
            (&mut self.stealth, &mut t.save.settings[0])
        };
        if back {
            *pending = *saved;
        } else {
            *saved = *pending;
            if regional {
                t.action |= REGION;
            }
        }
        self.phase = 2;
    }

    pub(super) fn home(&mut self, t: &mut Tick<'_, '_, impl ReadAt>) -> Result<()> {
        let jp = t.jp();
        let first = if jp { 18 } else { 17 };
        let len = if jp { 9 } else { 8 };
        let pad = t.input.shared;
        if self.phase == 0 {
            self.difficulty = t.save.difficulty;
            self.stealth = t.save.settings[0];
            self.regional = t.save.settings[3];
            self.alpha = 0;
            let art = t.host.files.hud.options.layout(0, jp);
            for i in 0..2 {
                let tile = &mut self.sprites[first + i];
                *tile = Sprite::from_layout(&art[25 + i]);
                tile.rgba = 0x808080;
            }
            self.phase = 1;
        }
        match self.phase {
            1 => self.fade_in(),
            2 => {
                t.navigate(&mut self.cursor, len, pad);
                highlight(&mut self.sprites[2..2 + len], self.cursor);
                if cancel(pad) {
                    t.sound(52);
                    self.phase = 100;
                } else {
                    if pad.confirm() {
                        t.sound(39);
                        self.pick_page(t, first)?;
                    }
                    self.column = self.cursor as i32;
                }
            }
            3..=5 => self.adjust(t, first),
            10 => {
                alpha(&mut self.sprites[self.cursor + 2], 64);
                self.row = 0;
                self.scroll = 0;
                self.screen(Screen::Leave);
            }
            20 | 21 => {
                let fade = &mut t.host.graphics.overlay.fade;
                if self.phase == 20 {
                    fade.start(20, TO_BLACK);
                    self.phase = 21;
                }
                if fade.complete() {
                    self.screen(Screen::Brightness);
                }
            }
            100 | 101 => {
                if self.phase == 100 {
                    let pal = t.ram.read::<u32>(t.input.flags)? & PAL;
                    if t.host
                        .request(t.ram, op::FadeMusic, [1100, t.input.mode, pal, 0])?
                        != 0
                    {
                        t.host.graphics.overlay.fade.start(30, TO_BLACK);
                        self.phase = 101;
                    }
                }
                if self.phase == 101 && t.host.graphics.overlay.fade.complete() {
                    t.host.release_group(t.ram, ARCHIVE)?;
                    t.ram.write(self.result, bytes_of(&1u32))?;
                    Tasks::destroy(t.ram, self.task)?;
                    self.task = 0;
                    return Ok(());
                }
            }
            _ => {}
        }
        let art = t.host.files.hud.options.layout(0, jp);
        let q = &mut t.host.graphics.queue;
        top(&mut self.sprites[0], self.cursor as i32 * 24 + 52);
        let base = self.alpha << 24 | 0x808080;
        let mut field = |i, offset: usize, value: i8, row| {
            let mut tile = Sprite::from_layout(
                &art[offset + value as usize * 2 + usize::from(self.cursor == row)],
            );
            tile.rgba = base;
            self.sprites[i] = tile;
        };
        field(15, 15, self.difficulty, 1);
        if jp {
            field(16, 21, self.regional, 2);
        }
        field(first - 1, 21, self.stealth, if jp { 3 } else { 4 });
        if jp {
            top(&mut self.sprites[17], 150);
        }
        draw(q, &self.sprites[..first + 2])?;
        let lines = if jp { 2 } else { 3 };
        let i = 27 + self.cursor * lines;
        help(q, &art[i..i + lines])
    }

    pub(super) fn save_menu(&mut self, t: &mut Tick<'_, '_, impl ReadAt>) -> Result<()> {
        let pad = t.input.shared;
        if self.phase == 0 {
            self.auto_save = t.save.settings[1];
            self.alpha = 0;
            for i in 10..=11 {
                self.sprites[i] = Sprite::from_layout(&t.host.files.hud.options.save[i + 3]);
                self.sprites[i].rgba = 0x808080;
            }
            self.phase = 1;
        }
        match self.phase {
            1 => self.fade_in(),
            2 => {
                t.navigate(&mut self.row, 3, pad);
                highlight(&mut self.sprites[2..5], self.row);
                if cancel(pad) {
                    t.sound(52);
                    self.page = 3;
                    for port in t.ram.read::<[u32; 2]>(t.input.ports)? {
                        if port < 2 {
                            t.host.request(
                                t.ram,
                                op::Vibrate,
                                [port, 0, 0, Pulse::Options as u32],
                            )?;
                        }
                    }
                    t.ram.write(t.input.ports, bytes_of(&[-2i32; 2]))?;
                    self.phase = 100;
                } else {
                    if pad.confirm() {
                        t.sound(39);
                        if self.row == 2 {
                            for tile in &mut self.sprites[10..12] {
                                tile.rgba = 0x80808080;
                            }
                            self.phase = 10;
                        } else {
                            self.page = 11;
                            self.phase = 100;
                        }
                    }
                    self.column = self.row as i32;
                }
            }
            10 => {
                if t.input.edge & HORIZONTAL != 0 {
                    self.auto_save ^= 1;
                    t.sound(22);
                }
                if cancel(pad) || pad.confirm() {
                    for tile in &mut self.sprites[10..12] {
                        tile.rgba = 0x808080;
                    }
                    if cancel(pad) {
                        self.auto_save = t.save.settings[1];
                        t.sound(52);
                    } else {
                        t.save.settings[1] = self.auto_save;
                        t.sound(39);
                    }
                    self.phase = 2;
                }
            }
            100 => {
                alpha(&mut self.sprites[self.row + 2], 64);
                self.screen(Screen::Leave);
            }
            _ => {}
        }
        let art = &t.host.files.hud.options.save;
        let q = &mut t.host.graphics.queue;
        top(&mut self.sprites[0], self.row as i32 * 30 + 52);
        self.sprites[9] =
            Sprite::from_layout(&art[9 + self.auto_save as usize * 2 + usize::from(self.row == 2)]);
        self.sprites[9].rgba = self.alpha << 24 | 0x808080;
        draw(q, &self.sprites[..self.count + 3])?;
        let at = 15 + self.row * 2;
        help(q, &art[at..at + 2])
    }

    pub(super) fn transfer<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        match self.phase {
            0 => {
                t.action |= if self.row == 0 { SAVE } else { LOAD };
                self.phase = 1;
            }
            1 if t.input.saving == 0 => self.phase = 2,
            2 => {
                if self.row != 0 {
                    t.action |= APPLY;
                }
                self.leave(10);
            }
            _ => {}
        }
        draw(&mut t.host.graphics.queue, &self.sprites[..self.count])
    }

    pub(super) fn brightness<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        match self.phase {
            0 | 1 => {
                let fade = &mut t.host.graphics.overlay.fade;
                if self.phase == 0 {
                    self.sprites[0] = Sprite::from_layout(&t.host.files.hud.options.brightness);
                    fade.start(10, FROM_BLACK);
                    self.phase = 1;
                }
                if fade.complete() {
                    self.phase = 2;
                }
            }
            2 if cancel(t.input.shared) => {
                t.sound(52);
                self.phase = 3;
            }
            3 | 4 => {
                let fade = &mut t.host.graphics.overlay.fade;
                if self.phase == 3 {
                    fade.start(15, TO_BLACK);
                    self.phase = 4;
                }
                if fade.complete() {
                    fade.start(15, FROM_BLACK);
                    self.column = -1;
                    self.page = 0;
                    self.screen(Screen::Enter);
                }
            }
            _ => {}
        }
        show(&mut t.host.graphics.queue, &self.sprites[0])
    }
}

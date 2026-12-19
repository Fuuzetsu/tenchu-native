use super::*;

impl Menu {
    fn skill_count(&self) -> usize {
        if self.row == 2 { 8 } else { 11 }
    }

    fn skill_names<S>(&mut self, t: &Tick<'_, '_, S>, initial: bool) {
        let art = &t.host.files.hud.options.skills;
        for i in 0..self.skill_count() {
            let tile = &mut self.sprites[10 + i];
            *tile = Sprite::from_layout(&art[9 + self.row * 11 + i]);
            if initial {
                tile.rgba = 0x404040;
            }
            if t.progress.missions[self.row][i].skill == 0 {
                tile.region([8, 297 * 16 + 8, 320 * 16 - 8, 330 * 16 - 8]);
            }
        }
    }

    fn focus_skills(&mut self, characters: usize, focus: bool) {
        let count = self.skill_count();
        for tile in &mut self.sprites[3..3 + characters] {
            tile.rgba = (tile.rgba & 0xff000000) | if focus { 0x404040 } else { 0x808080 };
        }
        for tile in &mut self.sprites[10..10 + count] {
            tile.rgba = (tile.rgba & 0xff000000) | if focus { 0x808080 } else { 0x404040 };
        }
        self.focus = focus;
    }

    fn panel(&mut self, showing: bool) {
        self.showing = showing;
        self.focus = !showing;
        self.sprites[2].rgba = if showing { 0x80808080 } else { 0x808080 };
        for tile in &mut self.sprites[7..9] {
            tile.rgba = if showing { 0x808080 } else { 0x80808080 };
        }
    }

    pub(super) fn skills<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let characters = if t.progress.unlocks & 4 != 0 { 3 } else { 2 };
        let pad = t.input.shared;
        if self.phase == 0 {
            self.skill_names(t, true);
            self.frames = 1;
            self.focus = false;
            self.showing = false;
            self.phase = 1;
        }
        match self.phase {
            1 => {
                let end = 10 + self.frames as usize;
                for tile in &mut self.sprites[10..end] {
                    tile.rgba = (tile.rgba + 0x10000000).min(0x30404040);
                }
                if self.sprites[end - 1].rgba == 0x30404040 {
                    self.phase = 10;
                } else {
                    self.frames = (self.frames + 1).min(11);
                }
            }
            10 => {
                t.navigate(&mut self.row, characters, pad);
                for i in 0..characters {
                    alpha(
                        &mut self.sprites[i + 3],
                        if i == self.row { 128 } else { 48 },
                    );
                }
                self.skill_names(t, false);
                if cancel(pad) {
                    t.sound(52);
                    self.page = 4;
                    self.phase = 100;
                } else if pad.confirm() {
                    self.focus_skills(characters, true);
                    t.sound(39);
                    self.column = 0;
                    self.phase = 11;
                }
            }
            11 => {
                let count = self.skill_count();
                let mut i = self.column as usize;
                t.navigate(&mut i, count, pad);
                self.column = i as i32;
                for tile in &mut self.sprites[10..10 + count] {
                    alpha(tile, 48);
                }
                let unlocked = t.progress.missions[self.row][i].skill != 0;
                if pad.confirm() {
                    if unlocked {
                        self.panel(true);
                        t.sound(39);
                        self.phase = 12;
                    } else {
                        t.host.audio.stereo(20, Some(2), false, [0x3fff; 2]);
                    }
                } else if cancel(pad) {
                    self.focus_skills(characters, false);
                    t.sound(52);
                    self.phase = 10;
                } else if unlocked {
                    alpha(&mut self.sprites[i + 10], 128);
                }
            }
            12 if cancel(pad) => {
                self.panel(false);
                t.sound(52);
                self.phase = 11;
            }
            100 => {
                alpha(&mut self.sprites[self.row + 3], 48);
                self.screen(Screen::Leave);
            }
            _ => {}
        }

        let y = if self.showing { 0 } else { self.row as i32 };
        top(&mut self.sprites[0], y * 53 + 63);
        if self.focus {
            top(&mut self.sprites[6], self.column * 33 + 23);
            self.sprites[6].rgba = 0x80808080;
            self.sprites[0].rgba = 0x80404040;
        } else {
            self.sprites[6].rgba = 0x808080;
            self.sprites[0].rgba = 0x80808080;
        }
        let q = &mut t.host.graphics.queue;
        if self.showing {
            draw(q, &self.sprites[..3])?;
            let art = &t.host.files.hud.options;
            let i = self.row * 11 + self.column as usize;
            q.blend = Blend::Clamped;
            help(q, &[art.panels[i], art.panels[i + 30]])?;
            q.blend = Blend::Translucent;
            show(q, &Sprite::from_layout(&art.frame))
        } else {
            draw(q, &self.sprites[..self.count])?;
            draw(q, &self.sprites[10..10 + self.skill_count()])
        }
    }
}

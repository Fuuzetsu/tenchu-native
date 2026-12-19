use super::*;

pub(super) struct Repeat {
    task: u32,
    interval: i16,
    frames: i16,
}

impl Menu {
    fn start_sound<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let [callback, size] = t.input.repeat;
        let task = t.host.tasks.schedule(
            t.ram,
            &mut t.host.pool,
            Spec {
                callback,
                size,
                priority: 30010,
                group: 2,
                alternate: 0,
                label: *b"SELo",
            },
        )?;
        let interval = if t.ram.read::<u32>(t.input.flags)? & PAL != 0 {
            23 * 50 / 60 + 1
        } else {
            23
        };
        self.sounds.push(Repeat {
            task,
            interval,
            frames: 0,
        });
        Ok(())
    }

    pub(super) fn repeat<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        held: u32,
    ) -> Result<()> {
        let i = self
            .sounds
            .iter()
            .position(|sound| sound.task == task)
            .ok_or("Missing RFD volume preview")?;
        if held & HORIZONTAL == 0 {
            self.sounds.swap_remove(i);
            return Tasks::destroy(ram, task);
        }
        let sound = &mut self.sounds[i];
        if sound.frames == 0 {
            host.audio.stereo(27, Some(2), false, [0x3fff; 2]);
            sound.frames = sound.interval;
        }
        sound.frames -= 1;
        Ok(())
    }

    fn audio_row<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let pad = t.input.shared;
        t.navigate(&mut self.row, 3, pad);
        highlight(&mut self.sprites[2..6], self.row);
        if cancel(pad) {
            t.sound(52);
            self.phase = 100;
            return Ok(());
        }
        let art = &t.host.files.hud.options.sound;
        for i in 16..=17 {
            self.sprites[i] = Sprite::from_layout(&art[i + 10 + 2 * self.row]);
        }
        if self.row < 2 {
            let keys = t.input.held;
            let effects = self.row == 1;
            let item = if effects {
                &mut t.save.effects_volume
            } else {
                &mut t.save.music_volume
            };
            let mut value = *item;
            if keys & u32::from(Pad::LEFT) != 0 {
                value = (value - 1).max(0);
            }
            if keys & u32::from(Pad::RIGHT) != 0 {
                value = (value + 1).min(100);
            }
            if pad.confirm() {
                value = 100;
            }
            *item = value;
            t.action |= APPLY;
            let i = self.row + 8;
            let x = ((art[i].x + 1728) << 4) + ((i32::from(value) * 176) << 4) / 100;
            left(&mut self.sprites[i], x);
            if effects {
                if self.previous & HORIZONTAL == 0 && keys & HORIZONTAL != 0 {
                    self.start_sound(t)?;
                }
                self.previous = keys;
            }
        } else if pad.confirm() {
            for tile in &mut self.sprites[16..18] {
                tile.rgba = 0x80808080;
            }
            t.sound(39);
            self.phase = 20;
        }
        self.column = self.row as i32;
        Ok(())
    }

    fn voice<S>(&mut self, t: &mut Tick<'_, '_, S>) {
        let pad = t.input.shared;
        let n = if matches!(t.input.region, 1 | 2 | 6) {
            3
        } else {
            2
        };
        t.cycle(&mut self.voice, n);
        if cancel(pad) {
            self.voice = t.save.voice;
            t.sound(52);
        } else if pad.confirm() {
            if self.voice == 2 && t.save.flags & 1 == 0 {
                t.host.audio.stereo(20, Some(2), false, [0x3fff; 2]);
                return;
            }
            t.sound(39);
            t.save.voice = self.voice;
            t.action |= APPLY | VOICES;
        } else {
            return;
        }
        for tile in &mut self.sprites[16..18] {
            tile.rgba = 0x808080;
        }
        self.phase = 2;
    }

    pub(super) fn volume<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        if self.phase == 0 {
            for i in 16..=17 {
                self.sprites[i] = Sprite::from_layout(&t.host.files.hud.options.sound[i + 10]);
            }
            self.voice = t.save.voice;
            self.alpha = 0;
            self.phase = 1;
        }
        // The Xbox menu skips the output mode and goes straight to voices.
        match self.phase {
            1 => {
                self.fade_in();
                for i in [8, 9, 16, 17] {
                    self.sprites[i].rgba = self.alpha << 24 | 0x808080;
                }
                if self.phase == 2 {
                    self.previous = t.input.held;
                }
            }
            2 => self.audio_row(t)?,
            20 => self.voice(t),
            100 => {
                alpha(&mut self.sprites[self.row + 2], 64);
                self.leave(1);
            }
            _ => {}
        }
        let art = &t.host.files.hud.options.sound;
        let q = &mut t.host.graphics.queue;
        top(&mut self.sprites[0], self.row as i32 * 30 + 52);
        let tile = &mut self.sprites[12];
        tile.uv[0][1] = if self.row < 2 { 220 * 16 + 8 } else { 8 };
        tile.uv[1][1] = tile.uv[0][1] + (tile.height * 2 - 16) as i16;
        let voice = self.voice as usize + usize::from(self.voice == 2 && t.save.flags & 1 != 0);
        self.sprites[15] = Sprite::from_layout(&art[18 + voice * 2 + usize::from(self.row == 2)]);
        self.sprites[15].rgba = self.alpha << 24 | 0x808080;
        for (i, tile) in self.sprites[..self.count + 4].iter().enumerate() {
            if !matches!(i, 5 | 14) {
                show(q, tile)?;
            }
        }
        let start = 34 + self.row * 3;
        help(q, &art[start..start + 3])
    }
}

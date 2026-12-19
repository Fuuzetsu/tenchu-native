use super::*;

#[derive(Default)]
pub(super) struct Controls {
    row: usize,
    mode: u8,
    vibration: i8,
    camera: i8,
    binding: usize,
    by_action: [usize; 8],
}

impl Controls {
    fn select<S>(&mut self, t: &mut Tick<'_, '_, S>, port: usize) -> Result<()> {
        match self.row {
            8 => self.mode = 2,
            9 => self.mode = 3,
            10 => {
                let defaults = SaveData::default();
                t.save.controls[port][..8].copy_from_slice(&defaults.controls[port][..8]);
                self.vibration = defaults.vibration[port];
                t.save.vibration[port] = self.vibration;
                self.camera = defaults.manual_camera[port];
                t.save.manual_camera[port] = self.camera;
            }
            _ => {
                for (i, &action) in t.save.controls[port][..8].iter().enumerate() {
                    *self
                        .by_action
                        .get_mut(action as usize)
                        .ok_or("Invalid RFD controller action")? = i;
                }
                self.binding = self.by_action[self.row];
                self.mode = 1;
            }
        }
        Ok(())
    }

    fn edit(&mut self, t: &mut Tick<'_, '_, impl ReadAt>, port: usize) -> Result<()> {
        let pad = t.input.primary;
        match self.mode {
            1 => {
                for (key, step) in [(Pad::LEFT, 7), (Pad::RIGHT, 1)] {
                    if pad.directions & key != 0 {
                        self.binding = (self.binding + step) % 8;
                        t.sound(22);
                    }
                }
            }
            2 | 3 if t.input.stick & HORIZONTAL != 0 => {
                if self.mode == 2 {
                    self.vibration ^= 1;
                    if self.vibration != 0 {
                        t.host
                            .request(t.ram, op::Vibrate, [0, 100, 10, Pulse::Options as u32])?;
                    }
                } else {
                    self.camera ^= 1;
                }
                t.sound(22);
            }
            _ => {}
        }
        if pad.confirm() {
            match self.mode {
                1 => {
                    if let Some(i) = self.by_action.iter().position(|&n| n == self.binding) {
                        self.by_action.swap(self.row, i);
                    }
                    for (action, &button) in self.by_action.iter().enumerate() {
                        t.save.controls[port][button] = action as i8;
                    }
                }
                2 => {
                    if self.vibration != 0 {
                        t.host
                            .request(t.ram, op::Vibrate, [0, 120, 30, Pulse::Options as u32])?;
                    }
                    t.save.vibration[port] = self.vibration;
                }
                _ => t.save.manual_camera[port] = self.camera,
            }
            t.sound(39);
            self.mode = 0;
        } else if cancel(pad) {
            self.vibration = t.save.vibration[port];
            self.camera = t.save.manual_camera[port];
            t.sound(52);
            self.mode = 0;
        }
        Ok(())
    }
}

impl Menu {
    pub(super) fn controls(&mut self, t: &mut Tick<'_, '_, impl ReadAt>) -> Result<()> {
        let port = t.ram.read::<u32>(t.input.ports)? as usize;
        if port >= 4 {
            return Err("Invalid RFD control menu port".into());
        }
        let pad = t.input.primary;
        if self.phase == 0 {
            self.alpha = 0;
            self.controls = Controls {
                vibration: t.save.vibration[port],
                camera: t.save.manual_camera[port],
                ..Default::default()
            };
            self.phase = 1;
        }
        match self.phase {
            1 => self.fade_in(),
            2 if self.controls.mode == 0 => {
                t.navigate(&mut self.controls.row, 11, pad);
                if cancel(pad) {
                    t.sound(52);
                    self.phase = 100;
                } else if pad.confirm() {
                    t.sound(39);
                    self.controls.select(t, port)?;
                }
            }
            2 => self.controls.edit(t, port)?,
            100 => {
                t.action |= STOP;
                self.phase = 101;
            }
            101 => {
                self.leave(2);
                t.ram.write(t.input.ports, bytes_of(&[-2i32; 2]))?;
            }
            _ => {}
        }

        let art = &t.host.files.hud.options.controls;
        let q = &mut t.host.graphics.queue;
        let c = &self.controls;
        draw(q, &self.sprites[..5])?;
        for (i, &original) in self.sprites[5..16].iter().enumerate() {
            let mut tile = original;
            alpha(&mut tile, if c.row == i { 128 } else { 64 });
            show(q, &tile)?;
        }
        let opacity = |i| {
            if c.row == i {
                self.alpha
            } else {
                self.alpha >> 1
            }
        };
        for i in 0..8 {
            let mut tile = Sprite::from_layout(&art[i + 27]);
            // After clearing the ports the retail lookup lands in the
            // zero-filled prefix preceding the save for this last frame.
            let action = if self.screen == Screen::Leave {
                0
            } else {
                t.save.controls[port][i] as usize
            };
            top(
                &mut tile,
                art.get(action + 5).ok_or("Invalid RFD button label")?.y,
            );
            alpha(&mut tile, opacity(action));
            if c.row == action && c.mode != 0 {
                tile.uv[0][0] = (art[c.binding + 27].u << 4) + 8;
                tile.uv[1][0] = tile.uv[0][0] + tile.width as i16 - 16;
            }
            show(q, &tile)?;
        }
        let mut vibration = Sprite::from_layout(&art[35 + usize::from(c.vibration != 0)]);
        alpha(&mut vibration, opacity(8));
        show(q, &vibration)?;
        let mut camera = Sprite::from_layout(&art[38 + usize::from(c.camera != 0)]);
        top(&mut camera, art[14].y);
        alpha(&mut camera, opacity(9));
        show(q, &camera)?;
        if c.mode != 0 {
            let mut tile = Sprite::from_layout(&art[37]);
            top(&mut tile, art[c.row + 5].y);
            show(q, &tile)?;
        }
        Ok(())
    }
}

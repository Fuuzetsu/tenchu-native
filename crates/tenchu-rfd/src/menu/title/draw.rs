use super::*;
use crate::graphics::queue::{Blend, Queue};

pub(super) fn submit(q: &mut Queue, s: &Sprite) -> Result<()> {
    q.select(s.texture as u32)?;
    q.sprite(s);
    Ok(())
}

pub(super) fn alpha(opacity: f32) -> u32 {
    ((opacity * 128.) as u32) << 24
}

impl Title {
    fn prompt(&mut self) {
        if self.blink != 0 {
            self.opacity += 3.;
            if self.opacity >= 128. {
                self.opacity = 128.;
                self.blink = 0;
            }
        } else {
            self.opacity -= 3.;
            if self.opacity <= 0. {
                self.opacity = 0.;
                self.blink = 1;
            }
        }
        self.sprites[5].rgba = ((self.opacity as u32) << 24) | 0x808080;
    }

    fn rows(&mut self, q: &mut Queue, japanese: bool, limit: i16, pair: bool) -> Result<()> {
        let (first, top, opacity) = if japanese {
            (1, 277, self.opacity)
        } else {
            (6, 210, 1.)
        };
        let (enter, leave, hidden) = if self.scroll > 0 {
            (0, 3, 4)
        } else {
            (4, 1, 0)
        };
        for row in 0..5 {
            let choice = (self.previous + row - 2).rem_euclid(limit + 1);
            let index = first + choice + i16::from(limit == 4 && choice == 4);
            let s = &mut self.sprites[index as usize];
            let y = (i32::from((row * 30 + self.scroll + top) >> 1) + 1936) << 4;
            s.corners[0][1] = y;
            s.corners[1][1] = y + s.height;
            let tint = if choice == 1 && !pair {
                0x404040
            } else {
                0x808080
            };
            s.rgba = if self.display == 1 {
                if row == 0 || row == 4 {
                    0x808080
                } else {
                    s.rgba
                }
            } else if self.scroll != 0 {
                if row == enter || row == leave {
                    let amount = if row == enter {
                        self.progress
                    } else {
                        64 - self.progress
                    };
                    (((f32::from(amount) * opacity) as u32) << 24) | (s.rgba & tint)
                } else if row == hidden {
                    0x808080
                } else {
                    0x40000000 | tint
                }
            } else if row == 0 || row == 4 {
                0x808080
            } else if self.previous == choice && !japanese {
                0x80808080
            } else {
                alpha(if self.previous == choice {
                    opacity
                } else {
                    opacity * 0.5
                }) | tint
            };
            submit(q, s)?;
        }
        Ok(())
    }
    fn players(&mut self, q: &mut Queue, first: usize, opacity: f32) -> Result<()> {
        for i in 0..2 {
            let s = &mut self.sprites[first + i];
            s.rgba = alpha(if i == self.cursor as usize {
                opacity
            } else {
                opacity * 0.5
            }) | 0x808080;
            submit(q, s)?;
        }
        Ok(())
    }
    fn draw_japanese(&mut self, q: &mut Queue, cursor: [i32; 2], pair: bool) -> Result<()> {
        if self.hidden != 0 {
            return Ok(());
        }
        q.blend = Blend::Translucent;
        if !matches!(self.display, 2..=4) {
            return Ok(());
        }
        let tint = alpha(self.opacity) | 0x808080;
        self.sprites[0].rgba = if self.display == 2 { tint } else { 0x80808080 };
        submit(q, &self.sprites[0])?;
        if self.display == 3 {
            self.rows(q, true, self.limit.into(), pair)?;
            for s in &mut self.sprites[11..=12] {
                s.rgba = tint;
                submit(q, s)?;
            }
        } else if self.display == 4 {
            self.players(q, 8, self.opacity)?;
            let s = &mut self.sprites[10];
            let x = (cursor[self.cursor as usize] + 1728) << 4;
            let y = (((i32::from(self.cursor) * 30 + 276) >> 1) + 1936) << 4;
            s.corners[0][0] = x;
            s.corners[1][0] = (x as f32 + s.width as f32 * 0.7) as i32;
            s.corners[0][1] = y;
            s.corners[1][1] = (y as f32 + s.height as f32 * 0.7) as i32;
            s.rgba = tint;
            submit(q, s)?;
        }
        Ok(())
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn draw(&mut self) -> Result<()> {
        let q = &mut self.host.graphics.queue;
        let m = &mut self.menu;
        if self.japanese {
            return m.draw_japanese(q, self.host.files.hud.title.cursor, self.pair);
        }
        q.blend = Blend::Translucent;
        submit(q, &m.sprites[0])?;
        match m.display {
            0 => {
                m.prompt();
                submit(q, &m.sprites[5])?;
            }
            1 | 2 => {
                m.rows(q, false, self.input.limit as i16, self.pair)?;
                for s in &m.sprites[15..=17] {
                    submit(q, s)?;
                }
            }
            3 => {
                m.players(q, 13, 1.)?;
                submit(q, &m.sprites[15])?;
            }
            _ => {}
        }
        Ok(())
    }
}

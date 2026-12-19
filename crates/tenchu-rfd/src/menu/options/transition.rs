use super::*;

const SLIDE: i32 = 452 << 4;
const ROW: i32 = 240 << 4;

fn shift(out: &mut Sprite, dx: i32) {
    left(out, out.corners[0][0] + dx);
}

fn wipe(out: &mut Sprite, dx: i32) {
    out.corners[0][0] += dx;
    out.uv[0][0] += dx as i16;
}

fn expand(out: &mut Sprite, axis: usize, step: i32) {
    out.corners[0][axis] -= step;
    out.corners[1][axis] += step;
}

fn move_in(out: &mut Sprite, base: &Sprite, kind: i16) {
    match kind {
        1 if out.corners[0][0] > base.corners[0][0] => expand(out, 0, out.width / 2 / 8),
        2 if out.corners[0][1] > base.corners[0][1] => expand(out, 1, out.height / 2 / 8),
        3 if out.corners[0][0] > base.corners[0][0] => wipe(out, -SLIDE / 8),
        4 if out.corners[0][0] > base.corners[0][0] => shift(out, -SLIDE / 8),
        6 | 7 | 9 if out.delay != 0 => out.delay -= 1,
        5 | 7 if out.rgba < base.rgba => {
            out.rgba = out.rgba.wrapping_add((base.rgba & 0xff000000) / 8)
        }
        6 | 9 if ((out.rgba >> 24) as i32) < out.height => {
            shift(out, -ROW / 8);
            out.rgba = out.rgba.wrapping_add(((out.height as u32) << 24) / 8);
        }
        _ => {}
    }
}

fn move_out(out: &mut Sprite, base: &Sprite, kind: i16) {
    match kind {
        1 if out.corners[0][0] < out.corners[1][0] => expand(out, 0, -(out.width / 2 / 8)),
        2 if out.corners[0][1] < out.corners[1][1] => expand(out, 1, -(out.height / 2 / 8)),
        3 if out.corners[0][0] < base.corners[0][0] + SLIDE => wipe(out, SLIDE / 8),
        4 if out.corners[0][0] < base.corners[0][0] + SLIDE => shift(out, SLIDE / 8),
        5..=7 | 9 if out.rgba > (base.rgba & 0xffffff) => {
            if kind != 5 {
                shift(out, -(60 << 4) / 8);
            }
            out.rgba = out.rgba.wrapping_sub((base.rgba & 0xff000000) / 8);
        }
        8 => out.rgba = base.rgba & 0xffffff,
        _ => {}
    }
}

impl Menu {
    pub(super) fn transition<S>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        let art = &t.host.files.hud.options;
        let page = &art.pages[self.page];
        let entering = self.screen == Screen::Enter;
        if self.phase == 0 {
            if entering {
                self.count = page.count;
                self.layout = self.page;
                let layouts = art.layout(self.layout, t.jp());
                for (i, out) in self.sprites[..self.count].iter_mut().enumerate() {
                    let mut layout = layouts[i];
                    if self.page == 7 && i == 4 {
                        layout.u = 150 + (t.ram.read::<i32>(t.input.ports)? << 4) as i16;
                    }
                    *out = Sprite::from_layout(&layout);
                    let [kind, delay] = page.incoming[i];
                    match kind {
                        1 => expand(out, 0, -(out.width / 2)),
                        2 => expand(out, 1, -(out.height / 2)),
                        3 => wipe(out, SLIDE),
                        4 => shift(out, SLIDE),
                        5 => alpha(out, 0),
                        6 | 9 => {
                            shift(out, ROW);
                            let mark = match self.page {
                                0..=4 => self.cursor,
                                7 => 1,
                                _ => self.row,
                            };
                            out.height = if mark == delay as usize {
                                128
                            } else {
                                (out.rgba >> 24) as i32
                            };
                            out.delay = delay.into();
                            alpha(out, 0);
                        }
                        7 => {
                            let y = if self.page < 5 {
                                self.cursor * 24
                            } else {
                                self.row * 30
                            };
                            for p in &mut out.corners {
                                p[1] += ((y >> 1) as i32) << 4;
                            }
                            alpha(out, 0);
                            out.delay = delay.into();
                        }
                        8 => {
                            let volume = if delay != 0 {
                                t.save.effects_volume
                            } else {
                                t.save.music_volume
                            };
                            shift(out, ((i32::from(volume) * 176) << 4) / 100);
                            alpha(out, 0);
                        }
                        _ => {}
                    }
                }
                self.frames = page.duration;
            } else {
                self.frames = 9;
            }
            self.phase = 1;
        }
        let layouts = art.layout(self.layout, t.jp());
        for (i, out) in self.sprites[..self.count].iter_mut().enumerate() {
            let kind = if entering {
                page.incoming[i][0]
            } else {
                page.outgoing[i][0]
            };
            if kind == 9 && t.progress.unlocks & 4 == 0 {
                continue;
            }
            let base = Sprite::from_layout(&layouts[i]);
            if entering {
                move_in(out, &base, kind);
            } else {
                move_out(out, &base, kind);
            }
        }
        self.frames -= 1;
        if self.frames <= 0 {
            if entering {
                self.screen(match self.page {
                    0..=4 => Screen::Home,
                    5 => Screen::Ranks,
                    6 => Screen::Volume,
                    7 => Screen::Controls,
                    8 | 10 => Screen::Save,
                    9 => Screen::Skills,
                    _ => Screen::Transfer,
                });
            } else {
                self.column = -1;
                self.screen(Screen::Enter);
            }
        }
        draw(&mut t.host.graphics.queue, &self.sprites[..self.count])
    }
}

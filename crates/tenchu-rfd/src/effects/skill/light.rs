use super::*;
use crate::effects::screen::Tile;

#[derive(Default)]
pub(super) struct Light {
    size: f32,
    alpha: u8,
    symbol: usize,
    frames: i16,
    phase: u8,
}

impl Light {
    pub(super) fn step(&mut self, frame: i16, timing: Timing) {
        let period = timing.period;
        match self.phase {
            0 if frame <= timing.duration - timing.voice => {
                self.size = 300.;
                self.alpha = 20;
                self.frames = timing.flash_time();
                self.phase = 1;
            }
            1 => {
                if self.frames > 3 {
                    self.frames -= 1;
                } else {
                    self.phase = 2;
                }
                let tick = self.frames % period;
                if tick == 0 {
                    self.size = 300.;
                    self.alpha = 20;
                    self.symbol += 1;
                }
                if tick > period * 3 / 4 {
                    self.size -= 40.;
                    self.alpha = self.alpha.wrapping_add(20);
                } else if tick <= period / 2 {
                    self.size += 5.;
                    if self.alpha >= 10 {
                        self.alpha -= 10;
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn draw(&self, view: &mut View, frame: i16, timing: Timing) {
        let start = timing.duration - timing.voice;
        if self.phase == 0 || !(start - timing.flash_time()..start).contains(&frame) {
            return;
        }
        for (foreground, tag, rgb) in [
            (false, tag::ORTHO_TEXTURE, 0x802020),
            (true, tag::ORTHO_TEXTURE_ADD, 0x648a44),
        ] {
            let glyph = foreground && self.frames >= timing.period / 2;
            let vertices = Vertex::square(self.size, gauge_uv(self.symbol, glyph));
            let tiles = vertices.map(|v| Tile {
                position: [320. + v.x, 220. + v.y, 0., 1.],
                color: (u32::from(self.alpha) << 24) | rgb,
                uv: [v.u, v.v],
            });
            let first = view.screen_header(tag, 0., Some(texture(self.symbol)));
            view.words.extend_from_slice(bytemuck::cast_slice(&tiles));
            view.words[first] = (view.words.len() - first) as u32;
        }
    }
}

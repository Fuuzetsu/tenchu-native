//! The background updates just before the score screen. A skip therefore
//! affects the next tick, even when the tally changes on the current tick.
use super::*;
use crate::graphics::{
    overlay::FROM_WHITE,
    packet::{TexturedPacket, fixed},
};

const FULL: i32 = 0x800000;

fn tint(intensity: i32, opacity: i32) -> u32 {
    let component = (intensity as u32 >> 16) & 0xff;
    ((opacity as u32 & 0xff0000) << 8) | (component * 0x10101)
}

pub(super) struct Backdrop {
    pub task: u32,
    rank: usize,
    phase: u8,
    intensity: i32,
    opacity: i32,
    scroll: f32,
    background: i32,
    portrait: i32,
    delay: i32,
    layers: [Sprite; 3],
}

impl Backdrop {
    pub fn new(task: u32, rank: usize, art: &Results) -> Self {
        let mut layers = art.tesshu.each_ref().map(Sprite::from_layout);
        layers[0].region([268, 135, 308, 162].map(|v| v * 16 + 8));
        Self {
            task,
            rank,
            phase: 1,
            intensity: 0,
            opacity: if rank == 1 { FULL } else { 0 },
            scroll: 0.,
            background: 640 << 4,
            portrait: 640 << 4,
            delay: 0,
            layers,
        }
    }

    pub fn show<S>(&mut self, host: &mut Host<S>, skip: bool) -> Result<()> {
        match self.rank {
            1 => self.tesshu(host, skip),
            5 => self.master(host, skip),
            _ => self.stage(host, skip),
        }
    }

    fn master<S>(&mut self, host: &mut Host<S>, skip: bool) -> Result<()> {
        if self.phase == 1 {
            if skip {
                host.graphics.overlay.fade.start(10, FROM_WHITE);
                self.intensity = FULL;
                self.phase = 2;
            } else {
                self.intensity += 0x6666;
                if self.intensity > FULL {
                    self.intensity = FULL;
                    self.phase = 2;
                }
            }
        }
        let q = &mut host.graphics.queue;
        let mask = tint(self.intensity, FULL);
        let mut quad = TexturedPacket::rectangle(
            [1728, 1936, 2368, 2160].map(|v| v << 4),
            [0; 4],
            0xff1000,
            mask,
        );
        quad.shade([mask; 4]);
        quad.coordinates([self.scroll, 0., self.scroll + 1., 0.582]);
        q.select(69)?;
        q.textured(&quad, true);
        self.scroll -= 0.0005;
        if self.scroll <= 0. {
            self.scroll += 1.;
        }
        let mut tile = Sprite::from_layout(&host.files.hud.results.grand_master);
        tile.rgba = mask;
        q.select(70)?;
        q.sprite(&tile);
        Ok(())
    }

    fn stage<S>(&mut self, host: &mut Host<S>, skip: bool) -> Result<()> {
        match self.phase {
            1 | 2 if skip => {
                self.portrait = 0;
                self.phase = 3;
            }
            1 => {
                self.intensity += 0xc000;
                if self.intensity > FULL {
                    self.intensity = FULL;
                    self.delay = 170;
                    self.phase = 2;
                }
            }
            2 => {
                self.delay -= 1;
                if self.delay < 0 {
                    self.phase = 3;
                }
            }
            3 => {
                if skip {
                    self.portrait = 0;
                }
                self.portrait -= 50 << 4;
                if self.portrait < 0 {
                    self.background = 0;
                    self.portrait = 0;
                    self.intensity = FULL;
                    self.opacity = FULL;
                    host.graphics.overlay.fade.start(20, FROM_WHITE);
                    self.phase = 4;
                }
            }
            _ => {}
        }
        self.background = (self.background - 29).max(0);
        for (i, layout) in host.files.hud.results.stage.iter().enumerate() {
            let (dx, shade) = if i < 10 {
                (-self.background, self.intensity)
            } else {
                (self.portrait, self.opacity)
            };
            let mut tile = Sprite::from_layout(layout);
            for p in &mut tile.corners {
                p[0] += dx;
            }
            tile.rgba = tint(shade, FULL);
            draw::show(&mut host.graphics.queue, &tile)?;
        }
        Ok(())
    }

    fn tesshu<S>(&mut self, host: &mut Host<S>, skip: bool) -> Result<()> {
        let art = &host.files.hud.results.tesshu;
        match self.phase {
            1..=3 if skip => {
                host.graphics.overlay.fade.start(10, FROM_WHITE);
                self.phase = 10;
            }
            1 => {
                self.intensity += 0x11111;
                if self.intensity >= FULL {
                    self.intensity = FULL;
                    self.scroll = 4.;
                    self.phase = 2;
                }
            }
            2 => {
                if self.layers[1].corners[0][1] > (1936 - 75) << 4 {
                    self.scroll -= 0.051;
                }
                for tile in &mut self.layers[1..] {
                    for p in &mut tile.corners {
                        p[1] += fixed(self.scroll) >> 1;
                    }
                }
                if self.layers[1].corners[0][1] >= 1936 << 4 {
                    for (tile, source) in self.layers[1..].iter_mut().zip(&art[1..]) {
                        *tile = Sprite::from_layout(source);
                        for p in &mut tile.corners {
                            p[1] += 448 << 3;
                        }
                    }
                    self.delay = 1600;
                    self.scroll = 0.5;
                    self.phase = 3;
                }
            }
            3 => {
                self.opacity = (self.opacity - 0x11111).max(0);
                let tile = &mut self.layers[0];
                *tile = Sprite::from_layout(&art[0]);
                for (coord, offset) in tile.uv.iter_mut().flatten().zip([268, 135, -331, -285]) {
                    *coord += (self.delay * offset / 100) as i16;
                }
                if self.delay < 80 {
                    self.scroll -= 0.0015;
                }
                self.delay -= fixed(self.scroll);
                if self.delay <= 0 {
                    self.phase = 10;
                }
            }
            10 => {
                self.layers[0] = Sprite::from_layout(&art[0]);
                self.intensity = FULL;
                self.opacity = 0;
                self.phase = 11;
            }
            _ => {}
        }
        for (i, tile) in self.layers.iter_mut().enumerate() {
            tile.rgba = tint(self.intensity, if i == 0 { FULL } else { self.opacity });
            draw::show(&mut host.graphics.queue, tile)?;
        }
        Ok(())
    }
}

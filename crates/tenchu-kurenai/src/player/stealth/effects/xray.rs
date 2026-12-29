//! The eight layouts reachable through createXrayDisp.
mod draw;
use super::{GameControl, Sound, layer::Layer};
use crate::math::wrap;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::stealth::Tables;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Xray {
    kind: u8,
    frames: i16,
    origin: [f32; 2],
    size: [f32; 2],
    base: Layer,
    moving: Layer,
    second: Layer,
    mask: Layer,
}

impl Xray {
    pub(super) fn new(tables: &Tables, requested: i16) -> Self {
        let kind = if (0..=7).contains(&requested) {
            requested as u8
        } else {
            0
        };
        let tile = tables.xray[usize::from(kind)];
        let r = tile.rate;
        let w = tile.size[0] * 0.5 * r;
        let h = tile.size[1] * 0.5 * r;
        let mut base = Layer {
            w,
            h,
            ..Default::default()
        };
        let mut p = Layer {
            scale: 1.,
            ..Default::default()
        };
        let mut second = Layer {
            scale: 1.,
            ..Default::default()
        };
        match kind {
            0 => {
                base.y = -20. * r;
                p.y = 20. * r;
                p.w = 128.;
                p.h = 192.;
                p.timer = 1;
                second.y = -15. * r;
                second.dy = 8.;
                second.w = 4. * r;
                second.h = 16. * r;
                second.timer = 30;
            }
            1 => {
                p.x = 83. * r;
                p.y = 4. * r;
                p.dx = -50.;
                p.w = 10. * r;
                p.h = 50. * r;
                p.timer = 10;
            }
            2 => {
                base.y = 4. * r;
                p.timer = 15;
            }
            3 => {
                base.w = 0.3;
                base.h = 0.3;
                p.timer = 2;
            }
            4 => {
                base.x = 15. * r;
                base.y = -4. * r;
                p.x = -2. * r;
                p.y = 6.2 * r;
                p.pivot = [19. * r, 7. * r];
                p.dx = -12. * r / 2.;
                p.dy = 10. * r / 2.;
                p.w = 32. * r;
                p.h = 18. * r;
                p.timer = 7;
            }
            5 => {
                base.y = 8.3 * r;
                p.w = 32. * r;
                p.h = 32. * r;
                p.timer = 40;
                second.y = -800.;
                second.dy = 50.;
                second.w = 80.;
                second.h = 400.;
                second.timer = 15;
            }
            6 => {
                base.y = -140. * r;
                base.dy = 32.;
                p.y = -102. * r + 32. - 1.;
                p.dy = 32.;
                p.w = 32. * r;
                p.h = 19. * r;
                p.timer = 14;
            }
            7 => {
                base.y = 10. * r;
                p.y = 25. * r;
                p.pivot[1] = 33. * r;
                p.dy = 18.;
                p.dx = 18.;
                p.w = 32. * r;
                p.h = 33. * r;
                p.timer = 13;
            }
            _ => unreachable!(),
        }
        Self {
            kind,
            frames: [50, 40, 30, 20, 20, 40, 30, 30][usize::from(kind)],
            origin: tile.origin,
            size: tile.size,
            base,
            moving: p,
            second,
            mask: Layer {
                w,
                h,
                ..Default::default()
            },
        }
    }

    pub(super) fn tick(&mut self, game: &mut GameControl, released: bool) -> bool {
        if released || self.frames == 0 {
            return false;
        }
        self.frames -= 1;
        if self.base.phase == 0 {
            self.base.phase = 1;
            self.moving.phase = 1;
            self.second.phase = 1;
            return true;
        }
        match self.kind {
            3 => {
                self.base.w *= 1.4;
                self.base.h *= 1.4;
            }
            6 if self.frames >= 15 => self.base.y += self.base.dy,
            _ => (),
        }
        self.move_first(game);
        self.move_second(game);
        true
    }

    fn move_first(&mut self, game: &mut GameControl) {
        let p = &mut self.moving;
        match (p.phase, self.kind) {
            (1, 1) => {
                p.angle = -FRAC_PI_2;
                if p.timer == 5 {
                    game.sound(Sound::Sound(0x20));
                }
                if p.timer != 0 {
                    p.x += p.dx;
                }
                advance(p, 5);
            }
            (1, 2 | 3) => {
                if p.timer != 0 {
                    p.timer -= 1;
                }
                if p.timer == 1 {
                    game.sound(Sound::Sound(if self.kind == 2 { 0x10 } else { 0x1f }));
                }
            }
            (1, 4) => {
                if p.timer != 0 && p.timer <= 2 {
                    if p.timer == 2 {
                        game.sound(Sound::Sound(0x10));
                    }
                    p.angle = wrap(p.angle + 1.0367256 / 2.);
                    p.x += p.dx;
                    p.y += p.dy;
                }
                advance(p, 3);
            }
            (1, 5) if p.timer != 0 => {
                p.scale = match p.timer {
                    26 => 1.06,
                    22 => 0.96,
                    _ => 1.,
                };
                p.timer -= 1;
            }
            (1, 6) => {
                if p.timer != 0 {
                    p.y += p.dy;
                }
                if p.timer == 4 {
                    game.sound(Sound::Sound(0x24));
                }
                advance(p, 3);
            }
            (1, 7) => {
                if p.timer == 0 {
                    game.sound(Sound::Sound(0x11));
                }
                advance(p, 1);
            }
            (2, 1) if p.timer != 0 => {
                p.angle = -FRAC_PI_2;
                p.x -= p.dx * 0.05;
                p.timer -= 1;
            }
            (2, 4) if p.timer != 0 => {
                p.angle = wrap(p.angle - 0.09424778 / 2.);
                p.timer -= 1;
            }
            (2, 6) => advance(p, 11),
            (3, 6) if p.timer != 0 => p.timer -= 1,
            (2, 7) => {
                if p.timer != 0 {
                    p.angle = wrap(p.angle - 1.0367256);
                    p.x += p.dx;
                    p.y += p.dy;
                    p.timer -= 1;
                } else {
                    // The intermediate waiting phase is skipped by this layout.
                    p.timer = 1;
                    p.phase = 4;
                }
            }
            (4, 7) => {
                if p.timer != 0 {
                    p.angle = wrap(p.angle - 0.691_150_4);
                }
                advance(p, 7);
            }
            (5, 7) if p.timer != 0 => {
                p.angle = wrap(p.angle + 0.18849556 / 7.);
                p.timer -= 1;
            }
            _ => (),
        }
    }

    fn move_second(&mut self, game: &mut GameControl) {
        let p = &mut self.second;
        match (p.phase, self.kind) {
            (1, 0) => {
                if p.timer == 10 {
                    game.sound(Sound::Sound(0x1e));
                }
                if p.timer != 0 && p.timer <= 10 {
                    p.y += p.dy;
                }
                advance(p, 0);
            }
            (1, 5) => {
                if p.timer != 0 {
                    p.y += p.dy;
                }
                advance(p, 5);
            }
            (2, 5) if p.timer != 0 => {
                p.y -= p.dy * 0.05;
                p.timer -= 1;
            }
            _ => (),
        }
    }
}

fn advance(p: &mut Layer, next: i16) {
    if p.timer != 0 {
        p.timer -= 1;
    } else {
        p.timer = next;
        p.phase += 1;
    }
}

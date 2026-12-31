use super::{GameControl, Sound, plate};
use crate::random::Random;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::ui::{Blend, Quad, RANBU, RELOADED};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Cut {
    Enemy {
        frames: i16,
        x: i16,
        y: i16,
        tile: i16,
    },
    Ranbu(Box<super::ranbu::Ranbu>),
    Xray(Box<super::xray::Xray>),
    Slash(i16),
    Vertical(i16),
}

impl Cut {
    pub(super) fn enemy(
        side: i16,
        frames: i16,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) -> Option<Self> {
        let x = match side {
            0 => random.integer(192, timer()),
            1 | 2 => random.integer(64, timer()) + 128 * i32::from(side - 1),
            _ => return None,
        } as i16;
        let y = random.integer(64, timer()) as i16;
        let tile = random.integer(5, timer()) as i16 & 3;
        Some(Self::Enemy { frames, x, y, tile })
    }

    pub(super) fn tick(
        &mut self,
        game: &mut GameControl,
        held: bool,
        released: bool,
        effects: &mut Vec<u16>,
    ) -> bool {
        let (frames, cue) = match self {
            Self::Ranbu(r) => return r.tick(game, released, effects),
            Self::Xray(x) => return x.tick(game, released),
            Self::Enemy { .. } if held => return false,
            Self::Enemy { frames, .. } => (frames, None),
            Self::Slash(f) => (f, Some((19, 0x1f))),
            Self::Vertical(f) => (f, Some((29, 0x4d))),
        };
        if *frames == 0 {
            return false;
        }
        *frames = frames.wrapping_sub(1);
        if let Some((at, sound)) = cue
            && at == *frames
        {
            game.sound(Sound::Sound(sound));
        }
        true
    }

    pub(super) fn draw(&self, episode: i16, index: usize, curtains: bool, out: &mut Vec<Quad>) {
        plate(out, [0, 0, 0, 255], Blend::Alpha);
        match *self {
            Self::Ranbu(ref r) => r.draw(index, out),
            Self::Xray(ref x) => x.draw(out),
            Self::Enemy { x, y, tile, .. } => {
                let size = if tile == 0 { 64 } else { 128 };
                out.push(sprite(
                    RANBU[index],
                    [x, y, 320, 320],
                    [(tile & 1) * 128, (tile >> 1) * 128, size, size],
                ));
            }
            Self::Slash(frames) => {
                if frames < 14 {
                    plate(out, [64, 0, 0, 128 - frames as u8 * 9], Blend::Alpha);
                }
                if frames >= 11 {
                    let page = RELOADED + if episode == 33 { 4 } else { 5 };
                    let tile = 27 - frames;
                    out.push(sprite(
                        page,
                        [0, -16, 512, 512],
                        [(tile & 3) * 64, (tile >> 2) * 64, 64, 64],
                    ));
                }
            }
            Self::Vertical(frames) => {
                let page = vertical_page(episode);
                let y = match frames {
                    30.. => -21,
                    25.. => -21 + (frames - 30) * 9,
                    20.. => -41 - frames,
                    _ => -61,
                };
                out.push(sprite(page, [0, y, 512, 576], [128, 0, 128, 144]));
                out.push(sprite(page, [0, 0, 512, 448], [0, 16, 128, 112]));
                if frames < 28 {
                    let size = f32::from((28 - frames) * 6 + 30);
                    let alpha = if frames > 25 {
                        (28 - frames) as u8 * 64
                    } else {
                        128
                    };
                    out.push(rotated(
                        page,
                        [132., 130.],
                        [64., 128., 64., 64.],
                        size,
                        0.,
                        alpha,
                        Blend::Add,
                    ));
                }
                if curtains {
                    out.extend(crate::messages::trim());
                }
            }
        }
    }
}

fn vertical_page(episode: i16) -> usize {
    RELOADED + if episode == 33 { 2 } else { 5 }
}

// tnDispSprite decrements both dimensions before halving the screen height.
fn sprite(page: usize, [x, y, w, h]: [i16; 4], [u, v, tw, th]: [i16; 4]) -> Quad {
    Quad::rect(
        page,
        [x, y, x + w - 1, y + ((h - 1) >> 1)].map(f32::from),
        [u, v, u + tw - 1, v + th - 1].map(|p| f32::from(p) + 0.5),
        [128; 4],
        Blend::Alpha,
    )
}

fn rotated(
    page: usize,
    [cx, cy]: [f32; 2],
    [u, v, w, h]: [f32; 4],
    size: f32,
    angle: f32,
    alpha: u8,
    blend: Blend,
) -> Quad {
    let mut q = Quad::rect(
        page,
        [-size, -size, size, size],
        [u + 0.5, v + 0.5, u + w + 0.5, v + h + 0.5],
        [128, 128, 128, alpha],
        blend,
    );
    super::transform(&mut q, [cx, cy], angle);
    q
}

pub(super) fn columns(episode: i16, frames: i16, out: &mut Vec<Quad>) {
    if frames == 164 {
        return;
    }
    let count = 16 - ((frames - 30) / 8 % 17).max(0);
    for i in 0..count {
        let x = if i < 8 { 384. } else { 320. };
        let v = if i < 8 { 192. } else { 224. };
        let offset = f32::from(i & 7);
        let alpha = if i == count - 1 && frames > 30 {
            (((165 - frames) & 7) << 4) as u8
        } else {
            128
        };
        out.push(rotated(
            vertical_page(episode),
            [x, 56. + offset * 16.],
            [offset * 32., v, 32., 32.],
            20.,
            FRAC_PI_2,
            alpha,
            Blend::Alpha,
        ));
    }
}

//! Frame overlays are queued around the history pass. The deferred
//! indicator also suppresses the split-screen divider for that frame.
use super::{
    packet::{BLEND, FIXED, Sprite},
    queue::{Blend, Queue},
};
use crate::{host::op, math};
use bytemuck::Zeroable;
use tenchu_assets::Result;

pub(crate) const TO_BLACK: u32 = 0;
pub(crate) const FROM_BLACK: u32 = 1;
pub(crate) const FROM_WHITE: u32 = 3;
pub(crate) const TO_HALF_BLACK: u32 = 4;
pub(crate) const FROM_HALF_BLACK: u32 = 5;
const SPLIT: u32 = 0x04000000;
const PAUSED: u32 = 0x80000000;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Fade {
    frames: i32,
    step: f32,
    mode: u32,
    opacity: f32,
}

impl Fade {
    pub(crate) fn start(&mut self, frames: i32, mode: u32) {
        self.frames = frames;
        self.mode = mode;
        match mode {
            FROM_BLACK | FROM_WHITE | FROM_HALF_BLACK => {
                self.opacity = if mode == FROM_HALF_BLACK { 64. } else { 128. };
                self.step = -self.opacity / frames as f32;
            }
            TO_HALF_BLACK => {
                self.opacity = 0.;
                self.step = (64. - self.opacity) / frames as f32;
            }
            _ => self.step = (128. - self.opacity) / frames as f32,
        }
    }

    pub(crate) fn finish(&mut self, mode: u32) {
        self.frames = 0;
        self.mode = mode & 3;
    }

    pub(crate) fn complete(&self) -> bool {
        self.frames < 0
    }

    fn draw(&mut self, paused: bool) -> (i16, Option<u32>) {
        if !paused && self.frames >= 0 {
            if self.frames > 0 {
                self.opacity += self.step;
            } else {
                // Completion takes one tick beyond the last increment.
                self.opacity = match self.mode {
                    mode if mode & 1 != 0 => 0.,
                    TO_HALF_BLACK => 64.,
                    _ => 128.,
                };
            }
            self.frames -= 1;
        }
        let alpha = (self.opacity + 0.5) as i16;
        let color = (self.opacity.to_bits() != 0).then(|| {
            let a = (f32::from(alpha) / 128. * 255.) as i16;
            ((a as u32) << 24) | if self.mode & 2 != 0 { 0xffffff } else { 0 }
        });
        (alpha, color)
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Overlay {
    pub(crate) fade: Fade,
    dimmer: f32,
    pending: Option<u32>,
    phase: f32,
    menu_phase: f32,
    strength: f32,
    indicator: Option<Sprite>,
}

fn cover(queue: &mut Queue, rgba: u32, depth: i32) {
    queue.rectangle(
        [[0x6c00, 0x7880, depth, 0], [0x9400, 0x8780, 0, 0]],
        rgba,
        BLEND,
    );
}

impl Overlay {
    pub(crate) fn indicator(
        &mut self,
        queue: &mut Queue,
        op: u32,
        [x, y, restart, gray]: [u32; 4],
    ) {
        let strength = if op == op::FadeIndicator {
            if self.strength <= 1. {
                self.phase = 0.;
                return;
            }
            self.strength *= 0.8;
            self.strength
        } else {
            let menu = op == op::PulseMenuIndicator;
            let phase = if menu {
                &mut self.menu_phase
            } else {
                &mut self.phase
            };
            if restart != 0 {
                *phase = 0.;
                return;
            }
            let strength = (phase.sin() * 128.).abs();
            *phase = math::wrap(*phase + 0.034906585);
            if !menu {
                self.strength = strength;
            }
            strength
        };
        queue.blend = Blend::Translucent;
        let level = (strength as u32) & 255;
        let mut sprite = Sprite {
            rgba: if gray != 0 {
                0x80000000 | (level * 0x10101)
            } else {
                (level << 24) | 0x808080
            },
            flags: FIXED | BLEND,
            uv: [[8, 8], [0xb88, 0x718]],
            ..Sprite::zeroed()
        };
        sprite.bounds(x as i32 + 1728, y as i32 + 1936, 184, 57);
        sprite.corners[0][2] = 0x2ffffff;
        self.indicator = Some(sprite);
    }

    fn frame(&mut self, queue: &mut Queue, [game, mission, mode, online]: [u32; 4]) -> i16 {
        queue.blend = Blend::Translucent;
        if mission & 0x901 == 1 {
            let depth = 0xfffffc as f32 / 150994944.;
            queue.screen_rectangle([0., 0., 640., 64.], depth, 0xff000000);
            queue.screen_rectangle([0., 384., 640., 480.], depth, 0xff000000);
        }
        if game & SPLIT != 0
            && matches!(mode, 2 | 3 | 11)
            && online == 0
            && self.indicator.is_none()
        {
            queue.rectangle(
                [[0x7ff0, 0x7900, 0xfff000, 0], [0x8010, 0x8900, 0xfff000, 0]],
                0x80000000,
                0,
            );
        }
        let (alpha, color) = self.fade.draw(game & PAUSED != 0);
        if color.is_some() {
            self.pending = color;
        }
        if self.dimmer.to_bits() != 0 {
            cover(queue, (self.dimmer as i32 as u32) << 25, 0xfffffe);
        }
        alpha
    }

    pub(super) fn request(&mut self, queue: &mut Queue, op: u32, args: [u32; 4]) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::StartFade => self.fade.start(a as i32, b),
            op::FinishFade => self.fade.finish(a),
            op::FadeComplete => return Ok(u32::from(self.fade.complete())),
            op::SetDimmer => self.dimmer = f32::from_bits(a) * 128.,
            op::PulseIndicator..=op::FadeIndicator => self.indicator(queue, op, args),
            op::SetRamp => {
                let mask = if b & SPLIT == 0 { 8 } else { 0x100 << (c & 1) };
                return Ok(if d != 0 { a | mask } else { a & !mask });
            }
            op::FrameSettings => {
                let ramp = u32::from(a & 0x308 != 0);
                let history = if a & 1 != 0 {
                    2 | (u32::from(128u8.wrapping_sub((b >> 2) as u8)) << 8)
                } else {
                    0
                };
                return Ok(ramp | history);
            }
            op::FrameEffects => return Ok(self.frame(queue, args) as u32),
            op::SubmitFade => {
                if a == 0
                    && let Some(rgba) = self.pending.take()
                {
                    queue.blend = Blend::Translucent;
                    cover(queue, rgba, 0x1ffffff);
                }
            }
            op::SubmitIndicator => {
                if let Some(sprite) = self.indicator.take() {
                    queue.blend = Blend::Translucent;
                    queue.select(5)?;
                    queue.sprite(&sprite);
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_black_snaps_one_tick_late_and_finish_masks_half_mode() {
        let mut fade = Fade::default();
        fade.start(2, TO_HALF_BLACK);
        assert_eq!(fade.draw(false), (32, Some(0x3f000000)));
        assert_eq!(fade.draw(true), (32, Some(0x3f000000)));
        assert_eq!(fade.draw(false), (64, Some(0x7f000000)));
        assert!(!fade.complete());
        assert_eq!(fade.draw(false), (64, Some(0x7f000000)));
        assert!(fade.complete());
        fade.finish(TO_HALF_BLACK);
        assert_eq!(fade.draw(false), (128, Some(0xff000000)));
        fade.start(0, FROM_WHITE);
        assert_eq!(fade.draw(true), (128, Some(0xffffffff)));
        assert_eq!(fade.draw(false), (0, None));
        fade.opacity = -0.;
        assert_eq!(fade.draw(false), (0, Some(0xffffff)));
    }
}

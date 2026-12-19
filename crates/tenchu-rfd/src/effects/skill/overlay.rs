use super::*;
use crate::graphics::packet::TexturedPacket;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Flash {
    alpha: u8,
    frames: i16,
    phase: i16,
}

impl Flash {
    pub(super) fn done(&self) -> bool {
        self.phase >= 10 && self.frames == 0
    }

    pub(super) fn step(&mut self, display: &Display, timing: Timing) {
        if display.reveal != 0 && self.phase < 10 {
            self.phase = 11;
            self.frames = 15;
        }
        match self.phase {
            0 if display.frame <= timing.duration - timing.voice => {
                self.frames = timing.flash_time();
                self.phase = 1;
            }
            1 => {
                let tick = self.frames % timing.period;
                self.alpha = ((tick - timing.period / 2).max(0) * 20) as u8;
                if self.frames != 0 {
                    self.frames -= 1;
                } else {
                    self.phase = 2;
                }
            }
            2 => {
                self.alpha = 0;
                if display.frame <= timing.transition() + 60 {
                    self.frames = 0;
                    self.phase = 3;
                }
            }
            3 => {
                self.alpha = (self.frames << 2) as u8;
                if self.frames < 60 {
                    self.frames += 1;
                }
            }
            11 => {
                self.alpha = if self.frames > 10 {
                    255
                } else {
                    (self.frames * 24) as u8
                };
                if self.frames != 0 {
                    self.frames -= 1;
                }
            }
            _ => {}
        }
    }

    pub(super) fn draw(&self, view: &mut View) {
        if self.phase != 0 {
            view.screen_quad(0, (u32::from(self.alpha) << 24) | 0x808080, true);
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Backdrop {
    alpha: u8,
    active: bool,
}

impl Backdrop {
    pub(super) fn step(&mut self, display: &Display, timing: Timing) -> bool {
        if !self.active {
            self.active = display.reveal != 0;
            return false;
        }
        // The first part of the reveal is above hold. Its negative
        // difference deliberately wraps into the eight-bit opacity.
        self.alpha = if display.frame >= timing.hold - 15 {
            ((timing.hold - display.frame) << 3) as u8
        } else if display.frame < 15 {
            (display.frame << 3) as u8
        } else {
            128
        };
        true
    }

    pub(super) fn packet(&self) -> TexturedPacket {
        TexturedPacket::rectangle(
            [0x6c00, 0x7900, 0x9400, 0x8700],
            [8, 8, 10232, 7160],
            0xffffff,
            (u32::from(self.alpha) << 24) | 0x808080,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_starts_opaque_above_the_hold_point_and_waits_one_tick_for_the_card() {
        for flags in [0, 0x08000000] {
            let timing = Timing::new(flags);
            let display = Display {
                frame: timing.transition(),
                reveal: 1,
                ..Display::zeroed()
            };
            let mut flash = Flash::default();
            let mut card = Backdrop::default();
            assert!(!card.step(&display, timing));
            assert!(card.step(&display, timing));
            assert_eq!(card.alpha, 136);
            for tick in 0..15 {
                assert!(!flash.done());
                flash.step(&display, timing);
                if tick < 5 {
                    assert_eq!(flash.alpha, 255);
                } else if tick == 5 {
                    assert_eq!(flash.alpha, 240);
                }
            }
            assert!(flash.done());
            assert_eq!(flash.alpha, 24);
        }
    }
}

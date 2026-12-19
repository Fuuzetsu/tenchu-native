use super::{Point, View};
use crate::graphics::queue::{Blend, Queue};
use glam::Vec3;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Timed {
    hold: i16,
    fade: i16,
    alpha: u8,
    step: u8,
    phase: Phase,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Phase {
    Start,
    Hold,
    Fade,
    Done,
}

impl Timed {
    pub fn new(hold: i16, fade: i16) -> Self {
        Self {
            hold,
            fade,
            alpha: 255,
            step: 0,
            phase: Phase::Start,
        }
    }

    pub fn done(&self) -> bool {
        matches!(self.phase, Phase::Done)
    }

    pub fn advance(&mut self, pal: bool) {
        if matches!(self.phase, Phase::Start) {
            if pal {
                for timer in [&mut self.hold, &mut self.fade] {
                    if *timer > 1 {
                        *timer = (i32::from(*timer) * 50 / 60) as i16;
                    }
                }
            }
            self.phase = Phase::Hold;
        }
        if matches!(self.phase, Phase::Hold) {
            self.hold = self.hold.wrapping_sub(1);
            if self.hold > 0 {
                return;
            }
            if self.fade <= 0 {
                self.phase = Phase::Done;
                return;
            }
            self.step = (255 / self.fade) as u8;
            self.phase = Phase::Fade;
        }
        if matches!(self.phase, Phase::Fade) {
            self.fade -= 1;
            if self.fade < 0 {
                self.phase = Phase::Done;
            } else {
                self.alpha -= self.step;
            }
        }
    }

    pub fn draw(&self, view: &mut View) {
        if !self.done() {
            view.screen_quad(0xffffff, (u32::from(self.alpha) << 24) | 0x808080, true);
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Cut {
    source: Vec3,
    duration: i16,
    pub life: i16,
    size: i32,
    alpha: Option<u8>,
}

impl Cut {
    pub fn new(source: Vec3, duration: i16) -> Self {
        let duration = duration.wrapping_add(25);
        Self {
            source,
            duration,
            life: duration,
            size: 0,
            alpha: None,
        }
    }

    pub fn advance(&mut self) -> bool {
        if self.alpha.is_none() {
            self.alpha = Some(0);
            return true;
        }
        let elapsed = i32::from(self.duration) - i32::from(self.life);
        if elapsed <= 15 {
            self.size += 640;
        }
        self.alpha = Some(if elapsed < 15 {
            (elapsed * 8) as u8
        } else if self.life > 10 {
            240
        } else {
            (i32::from(self.life) * 24) as u8
        });
        false
    }

    pub fn draw(&self, view: &mut View, queue: &mut Queue) {
        let Some(alpha) = self.alpha else {
            return;
        };
        if self.life > 10 {
            let size = self.size as f32 / 16.;
            let mut world = view.facing(self.source);
            world[3][3] = 1.;
            view.enqueue(
                0.,
                super::Material::Add(6),
                world,
                std::array::from_fn(|i| Point {
                    position: [[-size, size][i % 2], [-size, size][i / 2], 0.],
                    color: 0xf0ffffff,
                    uv: [[224.5, 255.5][i % 2] / 256., [64.5, 95.5][i / 2] / 256.],
                }),
            );
        }
        queue.blend = Blend::Additive;
        queue.screen_rectangle(
            [0., 0., 640., 480.],
            0xffffff as f32 / 150994944.,
            (u32::from(alpha) << 24) | 0xffffff,
        );
    }
}

#[test]
fn flash_enters_the_first_fade_on_the_last_hold_tick_and_keeps_integer_remainder() {
    let mut flash = Timed::new(2, 4);
    let alphas: [u8; 5] = std::array::from_fn(|_| {
        flash.advance(false);
        flash.alpha
    });
    assert_eq!(alphas, [255, 192, 129, 66, 3]);
    assert!(!flash.done());
    flash.advance(false);
    assert!(flash.done());
}

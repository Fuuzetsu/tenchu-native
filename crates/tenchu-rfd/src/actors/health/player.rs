//! The thin damage trail has its own clock. Its paused callback replays the
//! last quad even when the live bar is suppressed by the stage overlay.
use crate::{
    graphics::{hud::Hud, packet::Sprite, queue::Blend},
    host::{Memory, op},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Gauge {
    phase: u16,
    hidden: u16,
    flash: i16,
    fade: i16,
    x: i32,
    y: i32,
    owner: u32,
    health: f32,
    reserved: u32,
    frames: u16,
    player: u16,
    sprite: Sprite,
}

impl Gauge {
    pub(super) fn new(owner: u32, player: u16, health: f32, x: i32, y: i32) -> Self {
        Self {
            owner,
            player,
            health,
            x,
            y,
            ..Self::zeroed()
        }
    }

    fn update(&mut self, before: f32, after: f32, visible: bool) -> bool {
        if self.phase == 0 {
            self.sprite.flags = 0x158;
            self.sprite.corners[0][2] = 0xfffffe;
            self.frames = 0;
            self.phase = 1;
        }
        if after > self.health && before == after {
            self.health += 1.;
        } else {
            self.health = after;
        }
        if self.health > 100. {
            self.health = 100.;
        }
        if !visible {
            return false;
        }
        self.hidden = u16::from(after <= 0.);
        if self.hidden != 0 {
            return false;
        }
        self.sprite.rgba = if after <= 20. {
            if self.frames > 4 {
                self.frames = 0;
            }
            self.frames += 1;
            if self.frames <= 2 {
                0x80808080
            } else {
                0x50808080
            }
        } else {
            0x80808080
        };
        true
    }

    fn draw(&mut self, hud: &mut Hud<'_>, ram: &Memory<'_>, status: u16) -> Result<()> {
        hud.queue.select(1)?;
        hud.queue.blend = Blend::Translucent;
        let sprite = &mut self.sprite;
        if self.hidden == 0 {
            let width = (0.88 * self.health).max(1.) as i32;
            sprite.bounds(self.x + 1728, self.y + 1936, width, 8);
            sprite.region([4 << 4, 98 << 4, ((4 + width) << 4) as i16, 109 << 4]);
            sprite.rgba = if status & 16 == 0 && status & 33 != 0 {
                0x8000f000
            } else {
                0x800000f0
            };
            sprite.corners[0][2] = 0xffffef;
            hud.queue.sprite(sprite);
            sprite.rgba = 0x80808080;
        }
        hud.queue.select(3)?;
        hud.number(
            sprite,
            self.x + 56,
            self.y + 9,
            self.health as i32,
            0,
            false,
        );
        if ram.read::<u16>(self.owner + 44)? == 1 {
            let distance = ram.read::<f32>(self.owner + 56)?;
            hud.number(sprite, self.x - 37, self.y + 8, distance as i32, 1, false);
        }
        Ok(())
    }

    fn trail(&mut self, after: f32, status: &mut u16) -> bool {
        match self.phase {
            0 => {
                self.sprite.flags = 0x148;
                self.sprite.corners[0][2] = 0xfffffe;
                self.frames = 0;
                self.phase = 1;
            }
            1 => {
                if self.health > after {
                    self.frames = 30;
                    self.flash = 0;
                    self.phase = 2;
                } else {
                    self.health = after;
                    return false;
                }
            }
            2 => {
                if self.frames == 0 {
                    self.health -= 1.;
                } else {
                    self.frames -= 1;
                }
                if self.health <= after {
                    self.health = after;
                    self.phase = 1;
                    self.hidden = 1;
                    *status &= !0x30;
                    return false;
                }
            }
            _ => {}
        }

        self.hidden = 0;
        self.sprite.rgba = if self.flash < 2 {
            self.flash += 1;
            self.fade = 255;
            0x80000000
        } else {
            self.fade = (self.fade - 12).max(0);
            let fade = self.fade as u32;
            if *status & 32 != 0 {
                0x8000ff00 | fade | (fade << 16)
            } else {
                0x800000ff | (fade << 8) | (fade << 16)
            }
        };
        let left = (0.88 * after).max(0.) as i32;
        let right = (0.88 * self.health) as i32;
        if self.health < 0. {
            self.health = 0.;
        }
        self.sprite.bounds(self.x + left, self.y, right - left, 8);
        self.sprite.region([0x4a0, 0x500, 0x4d0, 0x530]);
        true
    }
}

impl Hud<'_> {
    pub(crate) fn player_gauge(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [task, meters, status, mode]: [u32; 4],
    ) -> Result<()> {
        let mut bar: Gauge = ram.read(task + 32)?;
        let update = mode & 1 != 0;
        let visible = mode & 2 != 0;
        if update && ram.read::<i8>(bar.owner + 41)? != 0 {
            return Tasks::destroy(ram, task);
        }
        let [before, after] = ram.read::<[f32; 2]>(meters)?;
        let mut bits = ram.read::<u16>(status)?;
        if op == op::PlayerGauge {
            let draw = if update {
                bar.update(before, after, visible)
            } else {
                after > 0. && visible
            };
            if draw {
                bar.draw(self, ram, bits)?;
            }
        } else {
            let draw = if update {
                let draw = bar.trail(after, &mut bits);
                ram.write(status, bytes_of(&bits))?;
                draw && visible
            } else {
                bar.hidden == 0
            };
            if draw {
                self.queue.blend = Blend::Translucent;
                self.queue.select(1)?;
                self.queue.sprite(&bar.sprite);
            }
        }
        ram.write(task + 32, bytes_of(&bar))
    }
}

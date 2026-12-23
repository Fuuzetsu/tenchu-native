use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

pub(crate) fn clear(ram: &mut Memory<'_>, actor: u32, status: u32) -> Result<()> {
    let player = u32::from(ram.read::<u8>(actor + 915)?);
    let mut timers = Timers {
        effects: ram.read(actor + 1366)?,
        player_status: if crate::arena::is_player(player as u8) {
            ram.read(status + 2 * player)?
        } else {
            0
        },
        ..Timers::default()
    };
    timers.clear();
    ram.write(actor + 1366, &[timers.effects])?;
    ram.write(actor + 920, &[0; 4])?;
    ram.write(actor + 900, bytes_of(&timers.effect))?;
    if crate::arena::is_player(player as u8) {
        ram.write(status + 2 * player, bytes_of(&timers.player_status))?;
    }
    Ok(())
}

const CAMOUFLAGE: u8 = 8;
const DISGUISE: u8 = 32;

pub(crate) fn level(state: u32, status: u8) -> u32 {
    if state & 0x200000 != 0 {
        3
    } else if state & 0x40000800 != 0 || status & CAMOUFLAGE != 0 {
        2
    } else if status & DISGUISE != 0 {
        1
    } else {
        0
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy, Pod, Zeroable)]
pub(super) struct Timers {
    pub state: u32,
    pub health: f32,
    pub effect: i16,
    pub delay: i16,
    pub strength: i16,
    pub appearance: i16,
    pub fade: i16,
    pub gold: i16,
    pub enrage: i16,
    pub grab: i16,
    pub damage: i16,
    pub player_status: u16,
    pub status: u8,
    pub effects: u8,
    pub flash_frames: u16,
}

pub(super) const CLEAR_SOURCE: u32 = 1;
pub(super) const END_GOLD: u32 = 2;
pub(super) const FLASH: u32 = 4;
pub(super) const RESTORE: u32 = 8;
pub(super) const REVEAL: u32 = 16;
pub(super) const HIDE: u32 = 32;

impl Timers {
    pub fn clear(&mut self) {
        self.effects &= !3;
        self.effect = 0;
        self.player_status &= !1;
    }

    pub fn advance(&mut self, pal: bool) -> u32 {
        let mut actions = 0;
        if self.effects & 3 != 0 {
            self.player_status |= 1;
            // This test is post-decrement. An effect at zero lasts a tick
            // longer than strength or camouflage at zero.
            if self.effect < 0 {
                self.clear();
                actions |= CLEAR_SOURCE;
            } else {
                self.effect -= 1;
            }
            if self.delay > 0 && self.state & 0x2000 == 0 {
                self.delay -= 1;
            }
        }
        if self.status & 4 != 0 {
            self.strength = self.strength.wrapping_sub(1);
            if self.strength < 0 {
                self.status &= !4;
            }
        }
        if self.status & 2 != 0 && self.health > 1. {
            self.status &= !2;
            self.gold = 0;
            actions |= END_GOLD;
        }
        self.flash_frames = if pal { 75 } else { 90 };
        if self.status & DISGUISE != 0 {
            match self.appearance {
                0 => actions |= FLASH,
                -1 => {
                    actions |= RESTORE;
                    self.status &= !DISGUISE;
                }
                _ => {}
            }
            self.appearance = self.appearance.wrapping_sub(1);
        }
        if self.status & CAMOUFLAGE != 0 {
            self.fade = self.fade.wrapping_sub(1);
            if self.fade < 0 {
                self.status &= !CAMOUFLAGE;
                actions |= REVEAL;
            } else {
                actions |= HIDE;
            }
        }
        for timer in [&mut self.enrage, &mut self.grab, &mut self.damage] {
            if *timer > 0 {
                *timer -= 1;
            }
        }
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effect_at_zero_survives_the_disguise_flash() {
        let mut t = Timers {
            effects: 6,
            status: DISGUISE | CAMOUFLAGE,
            delay: 3,
            ..Default::default()
        };
        assert_eq!(t.advance(false), FLASH | REVEAL);
        assert_eq!(
            (t.effect, t.delay, t.effects, t.player_status),
            (-1, 2, 6, 1)
        );
        assert_eq!(t.advance(false), CLEAR_SOURCE | RESTORE);
        assert_eq!(
            (t.effect, t.delay, t.effects, t.player_status),
            (0, 1, 4, 0)
        );
        assert_eq!((t.appearance, t.status), (-2, 0));
    }
}

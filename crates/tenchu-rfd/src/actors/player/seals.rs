//! BS06 encounter AI and playable attacks.
mod cast;
mod combo;
mod movement;
use super::{
    sequence::{HIT_PLAYER, NEXT_WINDOW},
    warp::DEPART,
    *,
};
use crate::Pad;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    combo: u32,
    alternate: u32,
    delayed: u32,
    read: u32,
    guard: u32,
    poll: u32,
    next: u32,
    negative: u32,
    positive: u32,
    landing: u32,
    fall: u32,
    windows: u32,
    japanese: u32,
}

type Point = [f32; 4];
const PRESSED: u32 = 832;
const MOTION_FRAME: u32 = MODEL + 84;
const FRAME: u32 = MODEL + 96;
const POSITION: u32 = MODEL + 112;
const ANCHORED: u32 = 0x10;
const SOUND: u32 = 28;
const COMBAT: u32 = 1228;
const BUTTONS: u32 = 824;
const STAGE_POSITION: u32 = 600;
const BEHAVIOR_PHASE: u32 = 1276;

impl Player<'_, '_> {
    fn seal_hooks(&self) -> Result<Hooks> {
        self.ram.read(self.scene.args[2])
    }

    pub(super) fn unanchor(&mut self) -> Result<()> {
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, false)?;
        }
        Ok(())
    }

    pub(super) fn seal_guard(&mut self) -> Result<u32> {
        if self.scene.enemies == 0 {
            let button = if self.rng.below(100) < 80 { Pad::B } else { 0 };
            self.write(BUTTONS, u32::from(button))?;
        }
        Ok(0)
    }

    pub(super) fn seal_chain(&mut self) -> Result<u32> {
        let phase = self.read::<u16>(BEHAVIOR_PHASE)?;
        match phase {
            0 | 1 => {
                if phase == 0 {
                    let body = self.read::<u32>(140)?;
                    let hit = self.has(STATE, 0x100)?
                        && body != 0
                        && (1..=4).contains(&self.ram.read::<i16>(body + 132)?);
                    self.write(HIT_PLAYER, i16::from(hit))?;
                    if hit {
                        self.write(BEHAVIOR_PHASE, 1u16)?;
                    }
                }
                let window = self.read::<u32>(NEXT_WINDOW)?;
                if self.read::<i32>(MODEL + 96)? >= i32::from(self.ram.read::<i16>(window)?) {
                    let chance = if self.read::<i16>(HIT_PLAYER)? != 0 {
                        95
                    } else {
                        50
                    };
                    if self.rng.below(100) > chance {
                        self.write(BEHAVIOR_PHASE, 100u16)?;
                    } else {
                        self.write(BUTTONS, u32::from(Pad::X))?;
                        self.write(BEHAVIOR_PHASE, 2u16)?;
                    }
                }
            }
            2 if self.read::<i16>(PHASE)? > 2 => self.write(BEHAVIOR_PHASE, 100u16)?,
            100 => self.change(COMBAT, 0x10000, 0)?,
            _ => {}
        }
        Ok(0)
    }
}

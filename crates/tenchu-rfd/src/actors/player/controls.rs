//! The stage keeps the previous camera basis when a held direction crosses
//! a region boundary. Passage controls follow the camera yaw immediately.
use super::{actions, commands, equipment};
use crate::{
    host::{Memory, op},
    input::remap,
    math::wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::{FRAC_PI_4, TAU};
use tenchu_assets::Result;

const BUTTONS: u32 = 824;
const STICK_HEADING: u32 = 836;
const LAST_HEADING: u32 = 928;
const CAMERA_HEADING: u32 = 1204;
const HOLD: u32 = 1288;
const WHITE: u32 = 0x2000;
const LATCH: u32 = 1244;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PadState {
    buttons: [u32; 3],
    axes: u32,
    heading: f32,
    speed: i16,
    manual: u8,
    joint: u8,
    locks: u32,
    layout: u32,
    suppressed: i32,
    camera: i32,
    cut: i32,
}

impl PadState {
    fn reset(&mut self) {
        self.buttons = [0; 3];
        self.neutral();
    }
    fn neutral(&mut self) {
        self.speed = 0;
        self.axes = 0x04040404;
    }
    fn apply(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        crawl: bool,
        tweaks: &crate::Tweaks,
        orbit: Option<f32>,
    ) -> Result<bool> {
        let id = ram.read::<u8>(actor + 915)?;
        if crate::arena::locked(self.locks, id) {
            self.reset();
            if !crawl && self.joint != 0 {
                self.buttons[1] = ram.read(actor + BUTTONS + 4)?;
            }
        } else {
            if self.layout == 0 {
                self.buttons = ram.read(actor + BUTTONS)?;
                self.speed = ram.read(actor + 844)?;
                self.axes = ram.read(actor + 840)?;
            } else {
                let layout = crate::input::movement_layout(ram.read(self.layout)?, tweaks);
                for buttons in &mut self.buttons {
                    *buttons = remap(*buttons, layout)?;
                }
            }
            if !crawl {
                if self.manual != 0 {
                    let mut latch = ram.read::<u16>(actor + LATCH)?;
                    if self.buttons[2] & WHITE != 0 {
                        latch ^= 1;
                        ram.write(actor + LATCH, bytes_of(&latch))?;
                    }
                    if latch != 0 {
                        self.buttons[0] |= WHITE;
                    }
                }
                if self.locks & 32 != 0 {
                    for word in &mut self.buttons {
                        *word &= !0xe800;
                    }
                }
            }
        }
        let suppress = !crawl && self.suppressed != 0 && id == 0;
        if suppress {
            self.reset();
        }
        if self.camera == 1 {
            self.buttons[0] &= if crawl { !0xf000 } else { !15 };
            self.neutral();
        }
        ram.write(actor + BUTTONS, bytes_of(&self.buttons))?;
        ram.write(actor + 840, bytes_of(&self.axes))?;
        ram.write(actor + 844, bytes_of(&self.speed))?;
        if let Some(basis) = orbit.filter(|_| id == 0 && !crawl && self.layout != 0) {
            ram.write(actor + HOLD, &[0; 4])?;
            ram.write(actor + CAMERA_HEADING, bytes_of(&basis))?;
            ram.write(actor + LAST_HEADING, bytes_of(&self.heading))?;
            self.relative(ram, actor, basis)?;
        } else {
            self.orient(ram, actor, crawl)?;
        }
        Ok(suppress)
    }

    fn orient(&self, ram: &mut Memory<'_>, actor: u32, crawl: bool) -> Result<()> {
        let basis = if crawl {
            let camera = ram.read::<u32>(ram.read(actor + 936)?)?;
            ram.read(camera + 20)?
        } else if ram.read::<i32>(actor + HOLD)? == 1 {
            let old = ram.read::<f32>(actor + LAST_HEADING)?;
            if wrap(old - self.heading).abs() > FRAC_PI_4 || self.speed == 0 {
                ram.write(actor + HOLD, &[0; 4])?;
                commands::camera(ram, actor)?
            } else {
                return self.relative(ram, actor, ram.read(actor + CAMERA_HEADING)?);
            }
        } else if self.cut != 0 {
            return ram.write(actor + HOLD, bytes_of(&1i32));
        } else {
            commands::camera(ram, actor)?
        };
        ram.write(actor + CAMERA_HEADING, bytes_of(&basis))?;
        ram.write(actor + LAST_HEADING, bytes_of(&self.heading))?;
        self.relative(ram, actor, basis)
    }

    fn relative(&self, ram: &mut Memory<'_>, actor: u32, basis: f32) -> Result<()> {
        let yaw = if self.heading == TAU {
            ram.read(actor + 292)?
        } else {
            wrap(basis - self.heading)
        };
        ram.write(actor + STICK_HEADING, bytes_of(&yaw))
    }
}

pub(crate) fn recharge(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    let kind = ram.read::<u32>(a + 816)?;
    let state = ram.read::<u32>(a + 800)?;
    let recover_impact = ram.read::<i32>(a + 808)? != 29;
    let mut restore = |at: u32, limit: u32| -> Result<()> {
        let v = ram.read::<i16>(a + at)?.wrapping_add(1);
        let cap = i32::from(ram.read::<i16>(kind + limit)?) * 8;
        let v = i32::from(v).min(cap) as i16;
        ram.write(a + at, bytes_of(&v))
    };
    if recover_impact {
        restore(88, 94)?;
    }
    if state & 0x1000 == 0 {
        restore(1200, 100)?;
    }
    if state & 0x08000000 == 0 {
        let stamina = ram.read::<i16>(a + 1358)?;
        if stamina < 6000 {
            ram.write(a + 1358, bytes_of(&(stamina + if pal { 36 } else { 30 })))?;
        }
    }
    Ok(())
}

fn button_b([mut window, mut delay]: [i8; 2], pressed: bool, pal: bool) -> [i8; 2] {
    let (duration, cooldown) = if pal { (5, 21) } else { (6, 26) };
    if delay <= 0 {
        if pressed {
            return [duration, cooldown];
        }
    } else {
        delay = if pressed { cooldown } else { delay - 1 };
        if window > 0 {
            window -= 1;
        }
    }
    [window, delay]
}

pub(crate) fn effect(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    let phase = ram.read::<u8>(a + 1375)?;
    let active = ram.read::<u32>(a + 800)? & 0x100 != 0;
    if phase == 1 {
        if !active {
            ram.write(a + 1375, &[0])?;
        }
    } else if active {
        ram.write(a + 1410, bytes_of(&if pal { 16i16 } else { 20 }))?;
        ram.write(a + 1375, &[phase.wrapping_add(1)])?;
    }
    Ok(())
}

pub(crate) fn enemy(ram: &mut Memory<'_>, a: u32) -> Result<u32> {
    if ram.read::<u32>(a + 796)? & 32 != 0 || ram.read::<u32>(a + 800)? & 0x200 != 0 {
        return Ok(0);
    }
    let mut input = ram.read::<u32>(a + 1196)?;
    while input != 0 {
        let bit = input.trailing_zeros();
        input &= input - 1;
        let action = match bit {
            0..=2 => 57 + bit,
            8 | 9 => 35 + bit - 8,
            16..=19 => 19 + bit - 16,
            20 => 32,
            24..=27 => [64, 66, 67, 65][(bit - 24) as usize],
            31 => 94,
            _ => continue,
        };
        actions::set(ram, a, action)?;
        return Ok(1);
    }
    Ok(0)
}

pub(super) fn drain(
    ram: &mut Memory<'_>,
    a: u32,
    pal: bool,
    [status, before, after]: [u32; 3],
) -> Result<()> {
    if !matches!(equipment(ram, a)?, 4 | 6)
        || ram.read::<u32>(a + 808)? == 90 && ram.read::<u16>(a + 1360)? == 10003
    {
        return Ok(());
    }
    let previous = ram.read::<f32>(a + 72)?;
    if previous >= 2. {
        let id = u32::from(ram.read::<u8>(a + 915)?);
        let health = previous - 1. / if pal { 50. } else { 60. };
        ram.write(a + 84, bytes_of(&previous))?;
        ram.write(a + 72, bytes_of(&health))?;
        let bit = if ram.read::<u8>(a + 1366)? & 3 != 0 {
            33
        } else {
            16
        };
        let value = ram.read::<u16>(status + 2 * id)? | bit;
        ram.write(status + 2 * id, bytes_of(&value))?;
        ram.write(before + 4 * id, bytes_of(&previous))?;
        ram.write(after + 4 * id, bytes_of(&health))?;
    }
    Ok(())
}

pub(crate) fn advance_b(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    let pressed = ram.read::<u32>(a + 832)? & 0x200 != 0;
    let next = button_b(ram.read(a + 846)?, pressed, pal);
    ram.write(a + 846, bytes_of(&next))
}

pub(crate) fn step(
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
    tweaks: &crate::Tweaks,
    orbit: Option<f32>,
) -> Result<u32> {
    match service {
        op::StagePad => {
            return Ok(u32::from(ram.read::<PadState>(b)?.apply(
                ram,
                a,
                c != 0,
                tweaks,
                orbit,
            )?));
        }
        op::EquipmentDrain => drain(ram, a, b != 0, ram.read(c)?)?,
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_direction_across_a_cut_keeps_the_old_basis_at_exactly_45_degrees() -> Result<()> {
        let mut ram = Memory(&mut [0; 1800]);
        let a = 64;
        let mut pad = PadState {
            heading: FRAC_PI_4,
            speed: 2,
            cut: 1,
            ..PadState::zeroed()
        };
        ram.write(a + STICK_HEADING, bytes_of(&1.25f32))?;
        ram.write(a + CAMERA_HEADING, bytes_of(&1.5f32))?;
        ram.write(a + 936, bytes_of(&1408u32))?;
        ram.write(1408, bytes_of(&1440u32))?;
        ram.write(1440 + 20, bytes_of(&0.1f32))?;
        pad.orient(&mut ram, a, false)?;
        assert_eq!(ram.read::<f32>(a + STICK_HEADING)?, 1.25);
        pad.cut = 0;
        pad.orient(&mut ram, a, false)?;
        assert_eq!(ram.read::<f32>(a + STICK_HEADING)?, 1.5 - FRAC_PI_4);
        pad.speed = 0;
        pad.orient(&mut ram, a, false)?;
        assert_eq!(ram.read::<f32>(a + STICK_HEADING)?, 0.1 - FRAC_PI_4);
        assert_eq!(ram.read::<i32>(a + HOLD)?, 0);
        Ok(())
    }

    #[test]
    fn repeated_b_renews_only_the_cooldown() {
        let first = button_b([0, 0], true, true);
        let wait = button_b(first, false, true);
        assert_eq!(button_b(wait, true, true), [3, 21]);
        assert_eq!(button_b([0, 1], true, false), [0, 26]);
    }
}

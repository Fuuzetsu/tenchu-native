//! Unlike a fall, a jump subtracts the current lift before changing it.
//! Steering adds a second component even on some jumps with no stick input.
use super::*;
use std::f32::consts::PI;

pub(super) const LAUNCH: u32 = 924;
pub(super) const MODE: u32 = 1744 + 60;
pub(super) const WALL: u32 = 1744 + 16;
pub(super) const NO_DRIFT: u32 = 16;
pub(super) const DOWN: u32 = 0x40000;

pub(crate) fn advance(ram: &mut Memory<'_>, [a, rebound, pal, _]: [u32; 4]) -> Result<()> {
    let rebound = rebound != 0;
    let [gravity, speed, mut lift, drag] = ram.read::<[f32; 4]>(a + 880)?;
    let min = if pal != 0 { -35. } else { -45. };
    if lift < min {
        lift = min;
    }
    let y = ram.read::<f32>(a + 636)? - lift;
    lift -= if pal != 0 { gravity * 6. / 5. } else { gravity };
    ram.write(a + 636, bytes_of(&y))?;
    ram.write(a + 888, bytes_of(&lift))?;
    if y > 0. {
        let flip = ram.read::<u32>(a + 808)? == 36;
        let clear = if flip && !rebound { 0x100080 } else { 0x100000 };
        flags(
            ram,
            a + FLAGS,
            clear,
            DOWN | if flip { 0x400000 } else { 0 },
        )?;
    }
    let launch = ram.read::<f32>(a + LAUNCH)?;
    let boost = if ram.read::<i16>(a + 1370)? > 0 {
        1.09
    } else {
        1.
    };
    strikes::movement(ram, a, launch, speed * boost)?;
    ram.write(a + 884, bytes_of(&(speed * drag)))?;
    let heading = if ram.read::<i16>(a + 844)? > 0 {
        ram.read(a + 836)?
    } else if rebound || ram.read::<u32>(a + MODE)? & NO_DRIFT == 0 {
        launch
    } else {
        return Ok(());
    };
    let steer = if rebound { 4.5 } else { 3.6 };
    strikes::movement(ram, a, heading, steer * drag)
}

pub(crate) fn dual(ram: &mut Memory<'_>, a: u32, skills: u32) -> Result<bool> {
    if ram.read::<u32>(a + 828)? & 0x300 != 0x300 {
        return Ok(false);
    }
    let kind = ram.read::<u32>(a + 816)?;
    let hero = ram.read::<u8>(kind)?;
    let action = match hero {
        0..=2 => {
            let player = u32::from(ram.read::<u8>(a + 915)?);
            if !crate::arena::is_player(player as u8) {
                return Ok(false);
            }
            let active = ram.read::<u16>(skills + player * 2)?;
            if hero == 2 && active & 0x800 != 0 {
                56
            } else if hero != 2
                && active & 0x200 != 0
                && ram.read::<f32>(a + 72)? >= 2.
                && matches!(equipment(ram, a)?, 1 | 20)
            {
                57
            } else {
                return Ok(false);
            }
        }
        87 | 90 | 92..=94 | 98..=100 | 102 | 104 if equipment(ram, a)? != 17 => 57,
        91 | 96 => 57,
        _ => return Ok(false),
    };
    actions::set(ram, a, action)?;
    Ok(true)
}

pub(super) fn rebound(ram: &mut Memory<'_>, scene: &Scene, a: u32) -> Result<bool> {
    if ram.read::<u16>(a + 1408)? & 2 != 0
        || ram.read::<u32>(a + 808)? != 35
        || ram.read::<u32>(a + 832)? & 0x100 == 0
        || ram.read::<u32>(a + FLAGS)? & (0x8000 | LANDED) != 0x8000
        || ram.read::<u32>(a + STATE)? & 4 != 0
    {
        return Ok(false);
    }
    let [x, _, z] = ram.read::<[f32; 3]>(a + 744)?;
    ram.write(a + WALL, bytes_of(&math::wrap(target::heading(x, z) + PI)))?;
    target::idle(ram, a, scene.idle)?;
    actions::set(ram, a, 37)?;
    flags(ram, a + FLAGS, 0, 0x100000)?;
    Ok(true)
}

// Both a landing and the end of an evasion allow a skill to override A.
pub(in crate::actors) fn jump_input(ram: &mut Memory<'_>, a: u32, skills: u32) -> Result<bool> {
    if dual(ram, a, skills)? {
        return Ok(true);
    }
    if ram.read::<u32>(a + 828)? & 0x100 == 0 {
        return Ok(false);
    }
    let moving = ram.read::<i16>(a + 844)? > 0;
    let next = if ram.read::<u32>(a + 824)? & 0x8000 != 0 {
        if moving { 19 } else { 36 }
    } else if moving {
        let yaw = ram.read::<f32>(a + 836)?;
        ram.write(a + HEADING, bytes_of(&yaw))?;
        31
    } else {
        30
    };
    actions::set(ram, a, next)?;
    Ok(true)
}

impl Air<'_, '_> {
    pub(super) fn landing_input(&mut self, scene: &Scene, a: u32) -> Result<bool> {
        let buttons = self.ram.read::<u32>(a + 824)?;
        let action = if crate::arena::is_player(self.ram.read::<u8>(a + 915)?) {
            if buttons & 0x4000 != 0 {
                self.play(scene, a, 135, 4)?;
                16
            } else {
                return jump_input(self.ram, a, scene.skills);
            }
        } else if self.ram.read::<u32>(a + 828)? & 0x100 == 0 {
            return Ok(false);
        } else if buttons & 0x4000 != 0 {
            flags(self.ram, a + STATE, 2, 0)?;
            17
        } else {
            let input = self.ram.read::<u32>(a + 1196)?;
            if input & 0x100 != 0 {
                35
            } else if input & 0x200 != 0 {
                36
            } else if buttons & 1 != 0 {
                31
            } else if buttons & 2 != 0 {
                32
            } else {
                30
            }
        };
        actions::set(self.ram, a, action)?;
        Ok(true)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn downward_limit_applies_to_displacement_before_gravity_and_flip_turn() -> Result<()> {
        for (pal, expected, next) in [(0, 45., -45.5), (1, 35., -35.6)] {
            let mut ram = Memory(&mut [0; 2048]);
            let a = 64;
            ram.write(a + FLAGS, bytes_of(&0x100080u32))?;
            ram.write(a + 808, bytes_of(&36u32))?;
            ram.write(a + 880, bytes_of(&[0.5f32, 0., -50., 0.]))?;
            advance(&mut ram, [a, 0, pal, 0])?;
            assert_eq!(ram.read::<f32>(a + 636)?, expected);
            assert_eq!(ram.read::<f32>(a + 888)?, next);
            assert_eq!(ram.read::<u32>(a + FLAGS)?, 0x440000);
        }
        Ok(())
    }

    #[test]
    fn standing_jump_can_be_steered_and_rebound_drifts_without_input() -> Result<()> {
        let a = 64;
        let mut ram = Memory(&mut [0; 2048]);
        ram.write(a + MODE, bytes_of(&NO_DRIFT))?;
        ram.write(a + 892, bytes_of(&0.5f32))?;
        advance(&mut ram, [a, 0, 0, 0])?;
        assert_eq!(ram.read::<[f32; 3]>(a + 632)?, [0.; 3]);
        advance(&mut ram, [a, 1, 0, 0])?;
        assert_eq!(ram.read::<f32>(a + 640)?, -2.25);
        ram.write(a + 844, bytes_of(&1i16))?;
        ram.write(a + 836, bytes_of(&std::f32::consts::FRAC_PI_2))?;
        advance(&mut ram, [a, 0, 0, 0])?;
        assert_eq!(ram.read::<f32>(a + 632)?, -1.8);
        Ok(())
    }

    #[test]
    fn wrath_checks_health_and_weapon_but_enrage_checks_its_own_skill() -> Result<()> {
        let a = 64;
        let kind = 2048;
        let skills = 2400;
        let mut ram = Memory(&mut [0; 4096]);
        ram.write(a + 816, bytes_of(&kind))?;
        ram.write(kind + 20, bytes_of(&3000u32))?;
        ram.write(a + 876, bytes_of(&2500u32))?;
        ram.write(a + 828, bytes_of(&0x300u32))?;
        ram.write(a + 915, &[1])?;
        ram.write(skills, bytes_of(&[0u16, 0x200]))?;
        ram.write(2664, bytes_of(&20u16))?;
        ram.write(a + 72, bytes_of(&1.99f32))?;
        assert!(!dual(&mut ram, a, skills)?);
        ram.write(a + 72, bytes_of(&2f32))?;
        assert!(dual(&mut ram, a, skills)?);
        assert_eq!(ram.read::<u32>(a + 808)?, 57);
        ram.write(2664, bytes_of(&17u16))?;
        assert!(!dual(&mut ram, a, skills)?);
        ram.write(kind, &[2])?;
        assert!(!dual(&mut ram, a, skills)?);
        ram.write(a + 72, bytes_of(&1f32))?;
        ram.write(skills + 2, bytes_of(&0x800u16))?;
        assert!(dual(&mut ram, a, skills)?);
        assert_eq!(ram.read::<u32>(a + 808)?, 56);
        Ok(())
    }
}

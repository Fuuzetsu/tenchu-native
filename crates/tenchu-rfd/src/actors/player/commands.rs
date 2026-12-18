//! The digital history includes this tick. Stick commands start at the
//! preceding sample, relative to either the last full deflection or the view.
use super::*;
use std::f32::consts::TAU;
use tenchu_assets::darkness::motions::commands::{
    ALTERNATE, ButtonCommand, Commands, DIGITAL, STANDARD, StickCommand,
};

const BUTTON_HISTORY: u32 = 1664;
const HEADINGS: u32 = 1192;
const QUEUED: u32 = 1196;

pub(crate) fn reset(ram: &mut Memory<'_>, history: u32, group: u32) -> Result<()> {
    ram.write(history + 8, &[0; 4])?;
    if group == 0 {
        ram.write(history, bytes_of(&DIGITAL))?;
        ram.write(history + 16, &[0; 64])
    } else {
        let table = if group == 1 { ALTERNATE } else { STANDARD };
        ram.write(history + 4, bytes_of(&table))?;
        ram.write(history + 16, bytes_of(&[TAU; 60]))
    }
}

pub(crate) fn camera(ram: &Memory<'_>, actor: u32) -> Result<f32> {
    let slot = ram.read::<u32>(actor + 936)?;
    let view = ram.read::<u32>(slot)?;
    let [x, _, z] = ram.read::<[f32; 3]>(view)?;
    let [tx, _, tz] = ram.read::<[f32; 3]>(view + 64)?;
    let (dx, dz) = (tx - x, tz - z);
    if dx == 0. && dz == 0. {
        ram.read(view + 20)
    } else {
        Ok(wrap(dx.atan2(dz)))
    }
}

fn group(state: u32, recent: u32) -> (usize, u32) {
    if state & 10 != 0 {
        (3, 0x1000000)
    } else if recent & X != 0 {
        (1, 1)
    } else if recent & A != 0 {
        (2, 0x100)
    } else {
        (0, 0x10000)
    }
}

fn digital_matches(pattern: &ButtonCommand, ring: &[u8; 64], cursor: usize) -> bool {
    let mut next = 0;
    for age in 0..usize::from(pattern.frames) {
        if ring[(cursor + 64 - age) % 64] == pattern.keys[next] {
            next += 1;
            if next == pattern.keys.len() {
                return true;
            }
        }
    }
    false
}

fn stick_matches(
    pattern: &StickCommand,
    ring: &[f32; 60],
    cursor: usize,
    facing: Option<(f32, f32)>,
) -> bool {
    let mut reference = TAU;
    let mut next = 0;
    for age in 1..=usize::from(pattern.frames) {
        let sample = ring[(cursor + 60 - age) % 60];
        let valid = sample != TAU && sample != 2. * TAU;
        if facing.is_none() && reference == TAU {
            if valid {
                reference = sample;
            }
            continue;
        }
        let expected = pattern.headings[next];
        let matches = if expected == TAU {
            sample == TAU
        } else if !valid {
            false
        } else {
            let delta = if let Some((view, body)) = facing {
                wrap(wrap(view - sample) - body).abs()
            } else {
                wrap(sample - reference)
            };
            wrap(delta - expected).abs() < pattern.tolerance
        };
        if matches {
            next += 1;
            if next == pattern.headings.len() {
                return true;
            }
        }
    }
    false
}

fn button_action(mut matches: u32, buttons: u32) -> Option<u32> {
    while matches != 0 {
        let bit = matches.trailing_zeros();
        matches &= matches - 1;
        match bit {
            0 | 2 if buttons & 2 != 0 => return Some(58),
            1 if buttons & 1 != 0 => return Some(59),
            3 if buttons & 4 != 0 => return Some(55),
            4 if buttons & 8 != 0 => return Some(56),
            8 | 9 if buttons & 1 != 0 => return Some(35 + bit - 8),
            16..=19 => return Some(19 + bit - 16),
            24..=27 => return Some([64, 66, 67, 65][(bit - 24) as usize]),
            _ => {}
        }
    }
    None
}

impl Player<'_, '_> {
    pub(super) fn digital(&mut self, commands: &Commands) -> Result<u32> {
        let [held, recent, ..] = self.scene.args;
        let cursor = self.read::<u32>(BUTTON_HISTORY + 8)? as usize;
        let mut ring = self.read::<[u8; 64]>(BUTTON_HISTORY + 16)?;
        *ring.get_mut(cursor).ok_or("Invalid RFD button history")? = held as u8;
        let state = self.read::<u32>(STATE)?;
        let (group, mask) = group(state, recent);
        let mut matches = 0;
        for (i, pattern) in commands.buttons[group].iter().enumerate() {
            if digital_matches(pattern, &ring, cursor) {
                matches |= mask << i;
            }
        }
        self.write(BUTTON_HISTORY + 16, ring)?;
        self.write(BUTTON_HISTORY + 4, [matches, (cursor as u32 + 1) % 64])?;
        self.write(QUEUED, matches)?;
        if state & 0x200 == 0
            && !self.has(FLAGS, 32)?
            && let Some(action) = button_action(matches, self.read(HELD)?)
        {
            self.action(action)?;
            return Ok(1);
        }
        Ok(0)
    }

    fn match_directions(&mut self, commands: &Commands, heading: f32) -> Result<u32> {
        let history = self.read::<u32>(HEADINGS)?;
        let [table, index] = self.ram.read::<[u32; 2]>(history + 4)?;
        let tables = match table {
            ALTERNATE => &commands.alternate,
            STANDARD => &commands.standard,
            _ => return Err("Invalid RFD command table".into()),
        };
        let mut ring = self.ram.read::<[f32; 60]>(history + 16)?;
        let cursor = index as usize;
        *ring
            .get_mut(cursor)
            .ok_or("Invalid RFD direction history")? = if self.read::<i16>(STICK_SPEED)? == 2 {
            heading
        } else {
            TAU
        };
        let (group, mask) = group(self.read(STATE)?, self.read(RECENT)?);
        let mut matches = 0;
        for (i, pattern) in tables[group].iter().enumerate() {
            let facing = if pattern.trigger {
                if !self.has(HELD, RIGHT)? {
                    continue;
                }
                Some((camera(self.ram, self.actor)?, self.read::<f32>(52)?))
            } else {
                None
            };
            if stick_matches(pattern, &ring, cursor, facing) {
                matches |= mask << i;
            }
        }
        self.ram.write(history, bytes_of(&matches))?;
        self.ram.write(history + 8, bytes_of(&((index + 1) % 60)))?;
        self.ram.write(history + 16, bytes_of(&ring))?;
        Ok(matches)
    }

    pub(super) fn combo(&mut self, action: u32) -> Result<bool> {
        let mask = if action == 58 {
            match self.kind::<u8>(0)? {
                0 if equipment(self.ram, self.actor)? == 5 => return Ok(false),
                2 if !self.skill(0x40)? => return Ok(false),
                _ => {}
            }
            3
        } else {
            4
        };
        if self.available(action)? && self.has(QUEUED, mask)? {
            self.action(action)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn directions(&mut self, commands: &Commands) -> Result<u32> {
        let [heading, locks, ..] = self.scene.args;
        if locks & 1u32.wrapping_shl(u32::from(self.read::<u8>(915)?)) != 0 {
            self.write(QUEUED, 0u32)?;
            return Ok(0);
        }
        let matches = self.match_directions(commands, f32::from_bits(heading))?;
        self.write(QUEUED, matches)?;
        if matches == 0
            || self.has(STATE, 0x200)?
            || self.has(FLAGS, 32)?
            || self.has(HELD, WHITE)?
        {
            return Ok(0);
        }
        let trigger = self.has(HELD, RIGHT)?;
        // Retail selects 58 twice. This also sets previousAction to 58.
        let (action, turn) = if matches & 3 != 0 && self.combo(58)? {
            (58, !trigger)
        } else if matches & 4 != 0 && self.available(59)? && !trigger {
            (59, true)
        } else if matches & 8 != 0 && trigger && self.skill(0x80)? {
            (56, false)
        } else if matches & 16 != 0 && self.available(59)? {
            (59, false)
        } else if matches & 0x100 != 0 && self.available(36)? {
            (36, !trigger)
        } else {
            return Ok(0);
        };
        if turn {
            self.write(HEADING, self.read::<f32>(STICK)?)?;
        }
        self.action(action)?;
        Ok(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_waits_a_tick_but_buttons_include_the_current_sample() {
        let mut keys = [0; 64];
        keys[0] = 1;
        keys[62] = 1;
        let double = ButtonCommand {
            frames: 3,
            keys: vec![1, 0, 1],
        };
        assert!(digital_matches(&double, &keys, 0));
        let mut ring = [TAU; 60];
        ring[0] = 0.4;
        ring[58] = 0.4;
        let flick = StickCommand {
            trigger: false,
            frames: 3,
            tolerance: 0.1,
            headings: vec![TAU, 0.],
        };
        assert!(!stick_matches(&flick, &ring, 0, None));
        assert!(stick_matches(&flick, &ring, 1, None));
        ring[59] = 2. * TAU;
        assert!(!stick_matches(&flick, &ring, 1, None));
    }

    #[test]
    fn camera_relative_scan_folds_body_angle_before_applying_strict_tolerance() {
        let mut ring = [TAU; 60];
        ring[59] = 0.25;
        let pattern = StickCommand {
            trigger: true,
            frames: 1,
            tolerance: 0.25,
            headings: vec![0.75],
        };
        assert!(stick_matches(&pattern, &ring, 0, Some((0.0, 0.5))));
        assert!(!stick_matches(&pattern, &ring, 0, Some((0.0, 0.75))));
    }

    #[test]
    fn camera_uses_positive_z_and_falls_back_to_yaw_only_when_vertical() -> Result<()> {
        let mut ram = Memory(&mut [0; 1408]);
        let actor = 64;
        ram.write(actor + 936, bytes_of(&1024u32))?;
        ram.write(1024, bytes_of(&1040u32))?;
        ram.write(1040 + 20, bytes_of(&1.5f32))?;
        ram.write(1040 + 64, bytes_of(&[0f32, 3., 1.]))?;
        assert_eq!(camera(&ram, actor)?, 0.);
        ram.write(1040 + 72, bytes_of(&0f32))?;
        assert_eq!(camera(&ram, actor)?, 1.5);
        Ok(())
    }
}

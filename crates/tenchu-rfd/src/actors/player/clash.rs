//! A blade clash is initiated by player zero. Both actors count presses,
//! but only the leader rolls the outcome and breaks the pair.
use super::*;
use crate::{
    actors::stealth,
    host::Host,
    tasks::{Spec, Tasks},
};
use std::f32::consts::{FRAC_PI_6, PI};

const ACTIVE: u32 = 0x400000;
const CONTACT: u32 = 0x100000;
const OTHER: u32 = WORK;
const PRESSES: u32 = WORK + 4;
const TIME: u32 = WORK + 8;
const OUTCOME: u32 = WORK + 16;
const FLASH_PHASE: u32 = WORK + 20;
const FLASH_DELAY: u32 = WORK + 24;
const SOUND_DELAY: u32 = WORK + 28;
const RECOVERY: u32 = WORK + 32;
const FRAME: u32 = MODEL + 96;
const COMBAT: u32 = 1228;
const PRESSED: u32 = 832;
const SOUND: u32 = 28;
pub(super) const FLASH: u32 = 77;

fn eligible(ram: &Memory<'_>, a: u32) -> Result<bool> {
    Ok(ram.read::<u32>(a + FLAGS)? & 0x1000 != 0 && ram.read::<u32>(a + 148)? & CONTACT != 0)
}

fn face_to_face(
    origin: [f32; 3],
    body: [f32; 3],
    reach: f32,
    radius: f32,
    heading: f32,
    other: f32,
) -> bool {
    if (origin[1] - body[1]).abs() > 3. {
        return false;
    }
    let x = body[0] - origin[0];
    let z = body[2] - origin[2];
    let limit = reach + radius;
    if x * x + z * z > limit * limit {
        return false;
    }
    let angle = wrap(other - heading);
    (angle <= -2.0943952 || angle >= 2.0943952)
        && (-FRAC_PI_6..=FRAC_PI_6).contains(&target::relative(x, z, heading))
}

fn start(ram: &mut Memory<'_>, a: u32, other: u32, lead: bool) -> Result<()> {
    actions::set(ram, a, 74)?;
    ram.write(a + OTHER, bytes_of(&other))?;
    if lead {
        strikes::end(ram, a)?;
    } else {
        ram.write(a + 1160, bytes_of(&[a, other]))?;
        flags(ram, a + COMBAT, 0, 64)?;
        flags(ram, a + FLAGS, 0, 0x2000)?;
    }
    if ram.read::<u16>(a + MODEL + 216)? != 15 {
        strikes::visibility(ram, a + MODEL, true, false)?;
    }
    if lead {
        ram.write(a + 1160, bytes_of(&[other, a]))?;
    }
    Ok(())
}

impl<S> Host<S> {
    pub(crate) fn check_clash(
        &mut self,
        ram: &mut Memory<'_>,
        [a, bodies, count, index]: [u32; 4],
    ) -> Result<u32> {
        if ram.read::<u8>(a + 915)? != 0 || !eligible(ram, a)? {
            return Ok(0);
        }
        let reach = ram.read::<f32>(a + 64)? + 80.;
        let origin = ram.read(a + 32)?;
        let heading = ram.read(a + HEADING)?;
        for i in 0..(count as i16).max(0) as u32 {
            let other = ram.read::<u32>(bodies + 4 * i)?;
            if other == 0
                || !eligible(ram, other)?
                || !face_to_face(
                    origin,
                    ram.read(other + 32)?,
                    reach,
                    ram.read(other + 64)?,
                    heading,
                    ram.read(other + HEADING)?,
                )
            {
                continue;
            }
            if self.rng.below(100) > 50 {
                flags(ram, other + 148, CONTACT, 0)?;
                continue;
            }
            if self.collision.actor_sight(ram, a, other, 6, index)? {
                continue;
            }
            start(ram, a, other, true)?;
            start(ram, other, a, false)?;
            return Ok(1);
        }
        Ok(0)
    }
    pub(super) fn watch_clash(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        callback: u32,
    ) -> Result<()> {
        let spec = Spec {
            callback,
            priority: 9101,
            size: 36,
            label: *b"TubC",
            group: 2,
            alternate: 0,
        };
        let id = self.tasks.schedule(ram, &mut self.pool, spec)?;
        ram.write(id + 32, bytes_of(&actor))
    }
}

pub(crate) fn watch(ram: &mut Memory<'_>, task: u32, ending: bool) -> Result<()> {
    if !ending {
        let actor = ram.read::<u32>(task + 32)?;
        if ram.read::<u32>(actor + ANIMATION)? == 181 {
            return Ok(());
        }
        strikes::effect(ram, actor + MODEL, false, true)?;
    }
    Tasks::destroy(ram, task)
}

fn odds(difference: i32) -> i32 {
    let bias = match difference.unsigned_abs() {
        0..=2 => 0,
        3..=5 => 10,
        6..=8 => 20,
        9..=11 => 30,
        _ => 40,
    };
    if difference < 0 { 50 - bias } else { 50 + bias }
}

impl Player<'_, '_> {
    fn start_clash(&mut self, lead: bool) -> Result<u32> {
        self.change(FLAGS, 0, if lead { 32 } else { 0xa0 })?;
        self.change(MOTION, 1, 0)?;
        if lead {
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
        } else {
            actions::behavior(self.ram, self.actor, 9)?;
        }
        strikes::end(self.ram, self.actor)?;
        self.write(CAMERA, [49i32, 16])?;
        if !lead {
            self.write(STATE, ACTIVE)?;
            let other = self.read::<u32>(OTHER)?;
            let mut position = self.ram.read::<[f32; 4]>(other + MODEL + 112)?;
            let angle = wrap(self.ram.read::<f32>(other + HEADING)? + PI);
            self.write(HEADING, angle)?;
            position[0] += angle.sin() * 110.;
            position[2] += angle.cos() * 110.;
            self.write(MODEL + 112, position)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(181, 0)?;
        if lead {
            self.write(STATE, ACTIVE)?;
            self.change(COMBAT, 0, 64)?;
            self.write(WORK + 12, 40i32)?;
            Ok(FLASH)
        } else {
            self.change(FLAGS, 0x2000, 0)?;
            self.phase(1)?;
            Ok(0)
        }
    }
    fn pair_clash(&mut self) -> Result<()> {
        let other = self.read(OTHER)?;
        stealth::link(self.ram, self.actor, other)?;
        let [x, _, z] = self.read::<[f32; 3]>(600)?;
        let [tx, _, tz] = self.ram.read::<[f32; 3]>(other + 600)?;
        self.write(HEADING, wrap((x - tx).atan2(z - tz)))?;
        self.phase(1)?;
        self.write(SOUND_DELAY, 30i32)
    }
    fn countdown(&mut self, field: u32) -> Result<i32> {
        let before = self.read::<i32>(field)?;
        self.write(field, before.wrapping_sub(1))?;
        Ok(before)
    }
    fn clash_flash(&mut self) -> Result<()> {
        match self.read::<i32>(FLASH_PHASE)? {
            0 => {
                self.write(FLASH_DELAY, 5i32)?;
                self.write(FLASH_PHASE, 1i32)?;
            }
            1 => {}
            _ => return Ok(()),
        }
        if self.countdown(FLASH_DELAY)? < 0 {
            strikes::effect(self.ram, self.actor + MODEL, true, true)?;
            self.write(FLASH_PHASE, 2i32)?;
        }
        Ok(())
    }
    fn count_press(&mut self) -> Result<()> {
        if self.has(PRESSED, X)? {
            self.write(PRESSES, self.read::<i32>(PRESSES)?.wrapping_add(1))?;
        }
        Ok(())
    }
    fn lead_clash(&mut self, phase: i16, resume: u32) -> Result<u32> {
        let other = self.read::<u32>(OTHER)?;
        if phase == 1 {
            self.write(FLASH_PHASE, 0i32)?;
            self.write(PRESSES, 0i32)?;
            self.write(TIME, if self.scene.pal != 0 { 100i32 } else { 120 })?;
            self.phase(2)?;
        }
        if phase <= 2 {
            if resume == SOUND {
                let delay = self.rng.below(8) + 70;
                self.write(SOUND_DELAY, delay)?;
            } else if self.countdown(SOUND_DELAY)? < 0 {
                return self.call_out(SOUND, 66);
            }
            self.clash_flash()?;
            if self.ram.read::<u32>(other + STATE)? & ACTIVE == 0 {
                self.play(183, 0)?;
                self.change(STATE, ACTIVE, 0)?;
                self.write(LANDING, 19u8)?;
                strikes::effect(self.ram, self.actor + MODEL, false, true)?;
                self.phase(6)?;
                return Ok(0);
            }
            if self.countdown(TIME)? > 0 {
                self.count_press()?;
                return Ok(0);
            }
            self.phase(3)?;
        }
        let margin = self
            .read::<i32>(PRESSES)?
            .wrapping_sub(self.ram.read(other + PRESSES)?);
        let won = self.rng.below(100) < odds(margin);
        self.play(if won { 182 } else { 183 }, 0)?;
        self.change(STATE, ACTIVE, 0)?;
        self.ram
            .write(other + OUTCOME, bytes_of(&(if won { 3i32 } else { 2 })))?;
        self.write(LANDING, if won { 18u8 } else { 19 })?;
        stealth::unpair(self.ram, self.actor)?;
        self.phase(if won { 4 } else { 6 })?;
        Ok(0)
    }
    fn follow_clash(&mut self, phase: i16) -> Result<()> {
        if phase == 1 {
            self.write(OUTCOME, 0i32)?;
            self.write(PRESSES, 0i32)?;
            self.phase(2)?;
        }
        let won = match self.read::<i32>(OUTCOME)? {
            1 => return self.phase(1),
            2 => true,
            3 => false,
            status => {
                if status == 0 {
                    self.count_press()?;
                }
                let other = self.read::<u32>(OTHER)?;
                if self.ram.read::<u32>(other + STATE)? & ACTIVE != 0 {
                    return Ok(());
                }
                false
            }
        };
        self.play(if won { 182 } else { 183 }, 0)?;
        self.change(COMBAT, 64, 0)?;
        self.write(LANDING, if won { 18u8 } else { 19 })?;
        self.write(RECOVERY, if won { 5i32 } else { 16 })?;
        self.phase(if won { 3 } else { 5 })
    }
    fn finish_clash(&mut self, lead: bool, phase: i16, resume: u32) -> Result<u32> {
        let start = if lead { 4 } else { 3 };
        let frame = self.read::<i32>(FRAME)?;
        if phase == start {
            if lead {
                self.write(CAMERA, 0i32)?;
            }
            if resume == SOUND {
                self.phase(phase + 1)?;
            } else if frame >= 16 {
                return self.call_out(SOUND, 27);
            }
        }
        if phase <= start + 1 && frame >= i32::from(self.kind::<i16>(10)?) && self.has(RECENT, X)? {
            if lead {
                self.change(COMBAT, 64, 0)?;
            } else {
                self.change(MOTION, 0, 0x100)?;
            }
            self.action(60)?;
            return Ok(0);
        }
        if lead {
            self.write(CAMERA, 0i32)?;
        }
        if self.has(FLAGS, ENDED)? {
            if lead {
                self.change(COMBAT, 64, 0)?;
            }
            actions::release(self.ram, self.actor, false)?;
            if !lead {
                self.change(MOTION, 0, 0x100)?;
            }
            self.finish(self.read(LANDING)?)?;
        }
        Ok(0)
    }
    pub(super) fn clash(&mut self, service: u32, resume: u32) -> Result<u32> {
        let lead = if service == op::BladeClash {
            let lead = self.read::<u8>(915)? == 0;
            if resume == 0 {
                self.write(UPDATE, self.scene.args[usize::from(!lead)])?;
            }
            lead
        } else {
            service == op::LeadClash
        };
        match (lead, self.read::<i16>(PHASE)?) {
            (true, 0) if resume == FLASH => return self.call_out(SOUND, 56),
            (true, 0) if resume == SOUND => self.pair_clash()?,
            (_, 0) => return self.start_clash(lead),
            (true, phase @ 1..=3) => return self.lead_clash(phase, resume),
            (false, phase @ 1..=2) => self.follow_clash(phase)?,
            (true, phase @ 4..=6) | (false, phase @ 3..=5) => {
                return self.finish_clash(lead, phase, resume);
            }
            _ => {}
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_two_press_advantage_is_still_a_coin_toss() {
        assert_eq!(odds(-2), 50);
        assert_eq!(odds(2), 50);
        assert_eq!(odds(3), 60);
        assert_eq!(odds(-3), 40);
        assert_eq!(odds(11), 80);
        assert_eq!(odds(12), 90);
        assert_eq!(odds(-120), 10);
    }

    #[test]
    fn both_height_and_reach_limits_allow_equality() {
        let near = |y, z| face_to_face([0.; 3], [0., y, z], 90., 10., 0., PI);
        assert!(near(3., -100.));
        assert!(!near(3.0001, -100.));
        assert!(!near(3., -100.01));
        assert!(!near(0., 99.));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_clash_watcher_can_retire_after_its_owner_is_gone() -> Result<()> {
        let mut ram = Memory(&mut [0; 64]);
        ram.write(40, bytes_of(&u32::MAX))?;
        ram.write(18, bytes_of(&u16::MAX))?;
        watch(&mut ram, 8, true)?;
        assert_ne!(ram.read::<u16>(18)?, u16::MAX);
        Ok(())
    }
}

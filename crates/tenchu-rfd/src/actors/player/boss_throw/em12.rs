//! EM12 and type 68 share the jump and escape rules. Only type 68
//! deals its hits directly, without running the paired event tracks.
use super::*;
use crate::{actors::Actors, items::world};
use tenchu_assets::darkness::motions::Bites;

const CALL: u32 = 156;
const BAIT_EFFECT: u32 = 157;
pub(in crate::actors::player) const CUT: u32 = 158;
const DROP: u32 = 888;
const DECAY: u32 = 884;
const ACCELERATION: u32 = 880;
const DELAY: u32 = 1212;
const CYCLES: u32 = 1782;
const PRESSES: u32 = 1804;
const ANIMAL_ITEM: u32 = 804;

fn lost_target(ram: &mut Memory<'_>, actor: u32, victim: u32, phase: i16) -> Result<bool> {
    if matches!(phase, 0 | 5) {
        return Ok(false);
    }
    let other = ram.read::<i16>(victim + PHASE)?;
    Ok(other > 1
        && (other == 4 || grab::released(ram, op::GrabTargetReleased, actor, victim)? != 0))
}

pub(in crate::actors::player) fn bite<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    world: u32,
) -> Result<bool> {
    let phase = ram.read::<i16>(actor + PHASE)?;
    let frame = ram.read::<i32>(actor + FRAME)?;
    let victim = ram.read(actor + SUBJECT)?;
    if !(phase == 1 && frame > 29 || phase == 3 && frame > 58)
        || lost_target(ram, actor, victim, phase)?
    {
        return Ok(false);
    }
    damage_captive(host, ram, actor, victim, 5., 0, scene.args[1])?;
    cut_vector(ram, actor, world)?;
    Ok(true)
}

impl Player<'_, '_> {
    fn leap_step(&mut self) -> Result<()> {
        let delay = self.read::<i16>(DELAY)?;
        let mut time = f32::from(delay);
        if self.scene.pal != 0 {
            time *= 1.2;
        }
        let height = -(self.read::<f32>(DROP)? - self.read::<f32>(ACCELERATION)? * time * time);
        self.write(636, height)?;
        self.write(DELAY, delay.wrapping_add(1))?;
        self.slide_forward(self.read(DECAY)?)?;
        if self.read::<i16>(FRAMES)? == 0 && height > 0. {
            self.change(FLAGS, 0, 0x40000)?;
            self.write(FRAMES, 1i16)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn em12_leap(
        &mut self,
        actors: &mut Actors,
        resume: u32,
    ) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(STATE, 0x300u32)?;
                self.change(FLAGS, 0, 0x80)?;
                actions::behavior(self.ram, self.actor, 6)?;
                strikes::end(self.ram, self.actor)?;
                self.play(116, 0)?;
                self.change(MOTION, 0, 1)?;
                self.write(DECAY, 6f32)?;
                self.write(DROP, 7f32)?;
                self.write(ACCELERATION, 0.02f32)?;
                self.write(DELAY, 0i16)?;
                self.write(FRAMES, 0i16)?;
                self.phase(1)?;
            }
            1 if resume == CALL => self.phase(2)?,
            1 => {
                self.slide_forward(self.read(DECAY)?)?;
                if self.has(FLAGS, ENDED)? {
                    self.play(117, 0)?;
                    let context: StrikeContext = self.ram.read(self.scene.args[1])?;
                    actors.begin(
                        self.ram,
                        self.actor,
                        strikes::Strike {
                            hit: strikes::Damage {
                                mask: 0x50000,
                                power: 10.,
                                flags: 0,
                            },
                            impact: 0,
                            final_phase: context.final_phase as i16,
                            codes: context.codes,
                            gauge: context.gauge,
                        },
                    )?;
                    self.change(COMBAT, 0, 64)?;
                    self.write(DECAY, 12f32)?;
                    return Ok(CALL);
                }
            }
            2 if self.has(FLAGS, 0x20000)? => {
                self.change(FLAGS, 0x60000, 0)?;
                self.change(MOTION, 1, 0)?;
                self.write(POSITION, self.read::<[f32; 4]>(680)?)?;
                self.play(118, 0)?;
                strikes::end(self.ram, self.actor)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.write(DROP, 0f32)?;
                self.write(ACCELERATION, 0f32)?;
                self.change(COMBAT, 64, 0)?;
                self.phase(3)?;
            }
            2 => self.leap_step()?,
            3 => {
                self.write(DECAY, self.read::<f32>(DECAY)? * 0.89)?;
                self.leap_step()?;
                if self.has(FLAGS, ENDED)? {
                    self.turn(FRAC_PI_2)?;
                    self.change(STATE, 0x200, 0)?;
                    self.change(MOTION, 16, 0)?;
                    self.finish(69)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn em12_bait(
        &mut self,
        data: &Bites,
        resume: u32,
    ) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.change(FLAGS, 64, 32)?;
            self.write(STATE, 0x40000u32)?;
            actions::behavior(self.ram, self.actor, 8)?;
            self.reset_anchors()?;
            self.play(52, 0)?;
            self.write(CAMERA, 0i32)?;
            self.write(WORK, if self.kind::<u8>(0)? == 79 { 2i32 } else { 0 })?;
            self.phase(1)?;
            return Ok(0);
        }
        let alternate = self.read::<i32>(WORK)? == 2;
        let [take, eat] = data.bait[usize::from(alternate)];
        let frame = self.read::<i32>(FRAME)?;
        if phase == 1 && frame >= take {
            if resume == 0 {
                world::give(
                    self.ram,
                    self.read(ANIMAL_ITEM)?,
                    self.actor,
                    self.scene.args[0],
                )?;
                if alternate {
                    self.channel(1, 7, 1)?;
                    return self.call_out(SOUND, 0xc17);
                }
            }
            phase += 1;
            self.phase(phase)?;
        }
        if matches!(phase, 1 | 2) && frame >= eat {
            if resume != BAIT_EFFECT {
                world::retire_held(self.ram, self.actor)?;
                let effect = if self.rng.below(3) == 1 { 4 } else { 15 };
                return self.call_out(BAIT_EFFECT, effect);
            }
            self.write(1346, 1u8)?;
            phase += 1;
            self.phase(phase)?;
            self.channel(1, 2, 1)?;
        }
        if (1..=3).contains(&phase) && self.has(HELD, B)? {
            actions::release(self.ram, self.actor, false)?;
            self.action(0)?;
            self.change(STATE, 0x40000, 0)?;
        } else if (1..=4).contains(&phase) && self.has(FLAGS, ENDED)? {
            self.change(FLAGS, 32, 0)?;
            self.change(STATE, 0x40000, 0)?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(46)?;
        }
        Ok(0)
    }

    fn bite_flags(&mut self) -> Result<()> {
        self.write(STATE, 0x4000000u32)?;
        self.change(FLAGS, 0, 32)?;
        self.change(COMBAT, 0, 64)?;
        self.change(MOTION, 1, 0)
    }

    fn bite_end(&mut self) -> Result<()> {
        if self.has(FLAGS, ENDED)? {
            actions::release(self.ram, self.actor, false)?;
            self.finish(59)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn em12_grab(
        &mut self,
        special: bool,
        resume: u32,
    ) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        let victim = self.read(SUBJECT)?;
        if resume == 0 && lost_target(self.ram, self.actor, victim, phase)? {
            self.play(191, 0)?;
            self.change(COMBAT, 64, 0)?;
            self.phase(5)?;
            return Ok(0);
        }
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.bite_flags()?;
                self.reset_anchors()?;
                self.play(189, 0)?;
                self.phase(1)?;
            }
            1 | 2 => {
                if phase == 1 && (!special || resume == CUT) {
                    phase += 1;
                    self.phase(phase)?;
                }
                if !special && resume == 0 {
                    return self.motion_events(8);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(190, 0)?;
                    self.phase(phase + 1)?;
                }
            }
            3 if !special && resume == 0 => return self.motion_events(9),
            3 if resume == CUT => self.phase(4)?,
            5 => {
                if !special && resume == 0 {
                    return self.motion_events(12);
                }
                self.bite_end()?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn bite_escape(&mut self, special: bool, data: &Bites) -> Result<()> {
        let count = self.read::<i16>(CYCLES)?.wrapping_add(1);
        self.write(CYCLES, count)?;
        if count % 2 == 0 {
            let group = match self.read::<u32>(PRESSES)? {
                0..=4 => 0,
                5..=9 => 1,
                10..=19 => 2,
                _ => 3,
            };
            let roll = self.rng.below(100) as i16;
            if roll < data.escape(special, count / 2)?[group] {
                self.shared(194, 0)?;
                self.phase(4)?;
            }
            self.change(FLAGS, ENDED, 0)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn em12_held(
        &mut self,
        special: bool,
        data: &Bites,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let holder = self.read::<u32>(TARGET)?;
        if resume == 0 && matches!(phase, 2 | 3) {
            if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0 {
                self.shared(194, 0)?;
                self.change(COMBAT, 64, 0)?;
                self.phase(4)?;
                return Ok(0);
            }
            if !special {
                let kind = self.ram.read::<u32>(holder + 816)?;
                let scripts = self.ram.read::<u32>(kind + 32)?;
                return self.events(self.ram.read(scripts + if phase == 2 { 40 } else { 44 })?);
            }
        }
        match phase {
            0 => self.phase(1)?,
            1 => {
                self.bite_flags()?;
                if special {
                    self.change(FLAGS, 0x2000, 0)?;
                }
                self.write(CAMERA, [49i32, 29])?;
                self.write(POSITION, self.ram.read::<[f32; 4]>(holder + POSITION)?)?;
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + HEADING)? + PI))?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(192, 0)?;
                self.write(CYCLES, 0i16)?;
                self.write(PRESSES, 0u32)?;
                stealth::link(self.ram, holder, self.actor)?;
                self.phase(2)?;
            }
            2 if self.has(FLAGS, ENDED)? || resume == SOUND => {
                if resume != SOUND {
                    self.shared(193, 0)?;
                    if !special {
                        return self.call_out(SOUND, 0xc15);
                    }
                }
                self.phase(3)?;
            }
            3 => {
                if resume != SOUND {
                    if self.has(832, 0xf00)? {
                        self.write(PRESSES, self.read::<u32>(PRESSES)?.wrapping_add(1))?;
                    }
                    if self.read::<f32>(72)? < 1. {
                        self.action(23)?;
                        return Ok(0);
                    }
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    if !special {
                        return self.call_out(SOUND, 0xc15);
                    }
                }
                self.bite_escape(special, data)?;
            }
            4 | 5 => {
                if phase == 4 {
                    stealth::unpair(self.ram, self.actor)?;
                    self.phase(5)?;
                }
                self.bite_end()?;
            }
            _ => {}
        }
        Ok(0)
    }
}

#[test]
#[ignore = "requires an RFD Xbox disc"]
fn escape_lookup_covers_even_a_hold_with_every_failed_roll() -> Result<()> {
    let files = crate::tests::files_from_disc()?;
    for (special, last) in [(false, 26), (true, 22)] {
        let mut minimum = 0;
        for attempt in 1..=last {
            let row = files.bites.escape(special, attempt)?;
            // A roll of 99 can only fail in columns below 100. The
            // next attempt has at least as many presses as this one.
            while minimum < 4 && row[minimum] >= 100 {
                minimum += 1;
            }
            assert_eq!(minimum == 4, attempt == last);
        }
    }
    Ok(())
}

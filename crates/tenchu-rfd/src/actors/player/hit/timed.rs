//! Repeated damage from actor effects, including the airborne reaction.
use super::*;
use crate::{
    actors::{damage, health},
    host::Host,
};

const VOICE: u32 = 27;
const EFFECTS: u32 = 1366;
const WAIT: u32 = 902;

pub(crate) fn check(ram: &mut Memory<'_>, [actor, mission, game, _]: [u32; 4]) -> Result<u32> {
    let effect = ram.read::<u8>(actor + EFFECTS)? & 3;
    if effect == 0
        || mission & 0x8000 != 0
        || game & 0x2000000 != 0
        || ram.read::<i16>(actor + WAIT)? > 0
    {
        return Ok(0);
    }
    let blocked = if ram.read::<u32>(actor + 808)? == 100 {
        0x1cd0c0
    } else {
        0x41cd0c0
    };
    if ram.read::<u32>(actor + STATE)? & blocked != 0
        || ram.read::<u32>(actor + FLAGS)? & 0x10000 != 0
    {
        return Ok(0);
    }
    let sourced = effect & 2 != 0;
    actions::set(ram, actor, if sourced { 91 } else { 69 })?;
    let delay = if game & 0x8000000 != 0 { 75i16 } else { 90 };
    ram.write(
        actor + WAIT,
        bytes_of(&(if sourced { delay * 2 } else { delay })),
    )?;
    Ok(4)
}

pub(in crate::actors::player) fn hurt<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    context: u32,
    sourced: bool,
) -> Result<bool> {
    let [scene, queue, status] = ram.read::<[u32; 3]>(context)?;
    actions::behavior(ram, actor, 6)?;
    ram.write(actor + CAMERA, &[0; 4])?;
    if !sourced {
        flags(ram, actor + MODEL + 212, 0, 0x40000000)?;
    }
    strikes::end(ram, actor)?;
    if ram.read::<u32>(actor + COMBAT)? & 0x8000 != 0 && ram.read::<u16>(actor + MODEL + 216)? != 15
    {
        strikes::visibility(ram, actor + MODEL, true, false)?;
    }
    if sourced {
        flags(ram, actor + MODEL + 212, 0, 0x40000000)?;
    }
    strikes::guard(ram, actor, false)?;
    flags(ram, actor + FLAGS, IN_EVENT, 0xa0)?;
    flags(ram, actor + MOTION, 0, 1)?;
    ram.write(actor + HEADING - 4, &[0; 4])?;
    ram.write(actor + REACTION_DELAY, &[0; 2])?;
    let source = if sourced { ram.read(actor + 920)? } else { 0 };
    let player = ram.read::<u8>(actor + 915)?;
    let effect = if sourced {
        host.tools
            .waves
            .as_ref()
            .and_then(|w| w.poison_damage(player))
    } else {
        None
    };
    let dead =
        damage::damage_actor(host, ram, [actor, source, 5f32.to_bits(), scene], effect)? != 0;
    if crate::arena::is_player(player) {
        let at = status + u32::from(player) * 2;
        let value = ram.read::<u16>(at)?;
        ram.write(at, bytes_of(&((value & !16) | 32)))?;
    } else {
        ram.read::<health::Queue>(queue)?
            .display(ram, actor, source, true, 33)?;
    }
    Ok(dead)
}

impl Player<'_, '_> {
    fn effect_launch(&mut self, sourced: bool) -> Result<u32> {
        self.write(STATE, 0x3200u32)?;
        self.begin_hit(true)?;
        self.write(SOURCE, self.actor)?;
        self.write(LAUNCH, [30u32, 31, 43, 44])?;
        self.write(KNOCKED_DOWN, 1u32)?;
        self.write(DROP_ACCELERATION, [1f32, 15., 13., 0.92])?;
        self.write(DRIFT, 0f32)?;
        self.write(LANDING_ACTION, self.scene.args[0])?;
        self.write(POST, self.scene.args[1])?;
        self.write(launch::LAUNCH_HEADING, self.read::<f32>(HEADING)?)?;
        self.write(LANDING_PHASE, 0i32)?;
        self.change(COMBAT, 0, 8)?;
        self.phase(if sourced { 2 } else { 4 })?;
        self.call_out(VOICE, 10)
    }
    fn effect_pose(&mut self, sourced: bool) -> Result<()> {
        let voice = self.scene.args[0];
        // The unsourced airborne branch leaves its local unset. All three
        // heroes use the grounded ten-frame blend in the reference build.
        let (clip, blend) = match (voice, sourced) {
            (10, false) => (29, 10),
            (10, true) => (29, 0),
            (_, false) => (177, 10),
            (12, true) => (178, 0),
            _ => (5, 0),
        };
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(clip, blend)?;
        self.channel(0, 3, 1)?;
        self.channel(1, 5, 1)?;
        if !sourced {
            self.change(FLAGS, 0x2000000, 0)?;
        }
        Ok(())
    }
    fn effect_recover(&mut self, sourced: bool) -> Result<()> {
        actions::finish(self.ram, self.actor)?;
        self.change(FLAGS, 32, 0)?;
        self.change(MOTION, 1, 0)?;
        self.change(STATE, 0x1000, 0)?;
        actions::release(self.ram, self.actor, sourced)?;
        self.finish(11)
    }
    pub(in crate::actors::player) fn timed_hit(
        &mut self,
        sourced: bool,
        resume: u32,
        dead: bool,
    ) -> Result<u32> {
        if resume == VOICE {
            self.effect_pose(sourced)?;
            return Ok(0);
        }
        let phase = self.read::<i16>(PHASE)?;
        match (sourced, phase) {
            (_, 0) => {
                if self.has(STATE, 0x200)? {
                    return self.effect_launch(sourced);
                }
                if self.has(FLAGS, ANCHORED)? {
                    actions::release(self.ram, self.actor, true)?;
                }
                self.write(STATE, 0x3000u32)?;
                if dead {
                    self.change(FLAGS, 0, IN_EVENT)?;
                }
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
                return self.call_out(VOICE, if dead { 12 } else { 8 });
            }
            (false, 4) | (true, 2) => return Ok(LAND),
            (false, 1..=3) | (true, 1) => {
                if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    5.,
                    0.2,
                    self.scene.pal != 0,
                )? == 0
                {
                    return Ok(0);
                }
                if !sourced && phase == 1 {
                    self.play(178, 0)?;
                    self.phase(2)?;
                } else if !sourced && phase == 3 {
                    self.effect_recover(false)?;
                } else if self.has(FLAGS, IN_EVENT)? && self.read::<f32>(72)? < 1. {
                    self.write(CAMERA, 52i32)?;
                    self.play(180, 0)?;
                    self.write(STATE, 0x80u32)?;
                    self.action(24)?;
                } else if sourced {
                    self.effect_recover(true)?;
                } else {
                    self.play(179, 0)?;
                    self.phase(3)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_effects_choose_the_longer_sourced_reaction() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let a = 64;
        ram.write(a + EFFECTS, &[3])?;
        ram.write(a + WAIT, bytes_of(&(-1i16)))?;
        ram.write(a + PHASE, bytes_of(&[6i16, 4]))?;
        assert_eq!(check(&mut ram, [a, 0, 0x8000000, 0])?, 4);
        assert_eq!(ram.read::<i16>(a + WAIT)?, 150);
        assert_eq!(ram.read::<u32>(a + 808)?, 91);
        assert_eq!(ram.read::<[i16; 2]>(a + PHASE)?, [0, 0]);
        assert_eq!(check(&mut ram, [a, 0, 0, 0])?, 0);
        Ok(())
    }

    #[test]
    fn action_100_ignores_only_one_of_the_blocking_state_bits() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let a = 64;
        ram.write(a + EFFECTS, &[1])?;
        ram.write(a + STATE, bytes_of(&0x4000000u32))?;
        assert_eq!(check(&mut ram, [a, 0, 0, 0])?, 0);
        ram.write(a + 808, bytes_of(&100u32))?;
        ram.write(a + STATE, bytes_of(&0x4000080u32))?;
        assert_eq!(check(&mut ram, [a, 0, 0, 0])?, 0);
        ram.write(a + STATE, bytes_of(&0x4000000u32))?;
        assert_eq!(check(&mut ram, [a, 0, 0, 0])?, 4);
        assert_eq!(ram.read::<[u32; 2]>(a + 808)?, [69, 100]);
        assert_eq!(ram.read::<i16>(a + WAIT)?, 90);
        Ok(())
    }
}

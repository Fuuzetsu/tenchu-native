//! A single-player stealth kill holds the previous frame until the attacker
//! leaves the paired action. A forced exit also finishes the victim's fall.
use super::{super::Actors, attempt::equipment, *};
use crate::{
    files::Files,
    model::{channels, motion},
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable};

const ENVIRONMENT: u32 = 1;
const GAUGE: u32 = 2;
const FLASH: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(in crate::actors) struct Players {
    pub(in crate::actors) actors: [u32; 2],
    pub(in crate::actors) before: u32,
    pub(in crate::actors) after: u32,
}

impl Players {
    pub(in crate::actors) fn heal(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        actor: u32,
        mut amount: f32,
    ) -> Result<()> {
        if actor == 0 || !self.actors.contains(&actor) {
            return Ok(());
        }
        match equipment(ram, actor)? {
            6 if amount < 20. => amount *= 0.625,
            4 | 6 => {}
            _ => return Ok(()),
        }
        if ram.read::<u32>(actor + 800)? & 0x80 != 0 || ram.read::<f32>(actor + 72)? < 1. {
            return Ok(());
        }
        amount += rng.unit() * 4. - 2.;
        let index = u32::from(ram.read::<u8>(actor + 915)?) * 4;
        let old = ram.read::<f32>(self.after + index)?;
        ram.write(actor + 84, bytes_of(&old))?;
        let mut current = old + amount;
        if current > 100. {
            current = 100.;
        }
        ram.write(self.after + index, bytes_of(&current))?;
        ram.write(actor + 72, bytes_of(&current))?;
        ram.write(self.before + index, bytes_of(&current))
    }
}

pub(crate) fn heal(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    [actor, amount, context, _]: [u32; 4],
) -> Result<()> {
    let players: Players = ram.read(context)?;
    players.heal(ram, rng, actor, f32::from_bits(amount))
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Context {
    players: Players,
    resources: u32,
    files: u32,
    split: u32,
    end: u32,
    screen: u32,
    blend: u32,
    timer: u32,
    alternate: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Effect {
    actor: u32,
    victim: u32,
    blend: u32,
    action: u32,
    phase: i16,
    gauge: i16,
    delay: i16,
    healed: i16,
    health: f32,
}

impl Effect {
    fn finish<S>(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        files: &Files<S>,
        world: &Context,
    ) -> Result<()> {
        let actor = self.actor;
        let victim = self.victim;
        if ram.read::<f32>(actor + 72)? > self.health {
            self.healed = 1;
        }
        if ram.read::<u32>(actor + 808)? != self.action && ram.read::<u16>(victim + 1408)? & 32 == 0
        {
            if ram.read::<u32>(victim + 808)? != 24 {
                let position = ram.read::<[f32; 4]>(victim + 600)?;
                ram.write(victim + 160 + 112, bytes_of(&position))?;
                motion::play_action(
                    ram,
                    &files.rig,
                    [world.resources, world.files],
                    victim,
                    216,
                    0,
                )?;
                actions::set(ram, victim, 24)?;
            }
            self.delay = 2;
        } else if ram.read::<u32>(actor + 800)? & 64 == 0 {
            if self.healed == 0 {
                world.players.heal(ram, rng, actor, 40.)?;
            }
            self.delay = 0;
        } else {
            return Ok(());
        }
        channels::request(
            ram,
            &files.expressions,
            op::BlendChannel,
            [victim + 160, 2, 0, 1f32.to_bits()],
        )?;
        self.phase = 2;
        Ok(())
    }
}

impl Actors {
    pub(crate) fn stealth_effect<S>(
        &mut self,
        ram: &mut Memory<'_>,
        files: &Files<S>,
        rng: &mut Random,
        [task, context, resume, _]: [u32; 4],
    ) -> Result<u32> {
        let world: Context = ram.read(context)?;
        let mut effect: Effect = ram.read(task + 32)?;
        if world.end != 0 {
            if resume == 0 {
                return Ok(ENVIRONMENT);
            }
            effect.phase = 100;
        }
        if effect.phase == 0 {
            if world.split == 0 {
                effect.blend = 96;
                flags(ram, world.screen, 7, 1)?;
                ram.write(world.blend, bytes_of(&effect.blend))?;
            }
            ram.write(task + 4, bytes_of(&world.alternate))?;
            effect.healed = 0;
            effect.phase = 1;
            effect.health = ram.read(effect.actor + 72)?;
        } else if effect.phase == 1 {
            effect.finish(ram, rng, files, &world)?;
        }
        if resume == GAUGE {
            effect.phase = 3;
        }
        if effect.phase == 3 {
            effect.delay = effect.delay.wrapping_sub(1);
        }
        let next = match effect.phase {
            2 if resume != ENVIRONMENT => ENVIRONMENT,
            2 => {
                self.allow_events();
                GAUGE
            }
            3 if effect.delay > 0 => FLASH,
            3 | 100 => {
                flags(ram, world.timer, 1, 0)?;
                Tasks::destroy(ram, task)?;
                0
            }
            _ => 0,
        };
        ram.write(task + 32, bytes_of(&effect))?;
        Ok(next)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn rejected_healing_preserves_the_roll_and_the_hud_supplies_the_starting_health() -> Result<()>
    {
        let mut ram = Memory(&mut [0; 2600]);
        let actor = 16;
        let item = 1900u32;
        let players = Players {
            actors: [0, actor],
            before: 2200,
            after: 2220,
        };
        ram.write(actor + 915, &[1])?;
        ram.write(actor + 876, bytes_of(&item))?;
        ram.write(actor + 72, bytes_of(&50f32))?;
        ram.write(players.after + 4, bytes_of(&70f32))?;
        let mut rng = Random(1);
        players.heal(&mut ram, &mut rng, actor, 40.)?;
        ram.write(item + 164, bytes_of(&6u16))?;
        ram.write(actor + 800, bytes_of(&0x80u32))?;
        players.heal(&mut ram, &mut rng, actor, 40.)?;
        assert_eq!(rng.0, 1);
        assert_eq!(ram.read::<f32>(actor + 72)?, 50.);
        ram.write(actor + 800, &[0; 4])?;
        players.heal(&mut ram, &mut rng, actor, 8.)?;
        assert_eq!(rng.0, 0x0029_e2c0);
        assert_eq!(ram.read::<f32>(actor + 84)?, 70.);
        for address in [actor + 72, players.before + 4, players.after + 4] {
            assert_eq!(ram.read::<f32>(address)?, f32::from_bits(0x4292_0290));
        }
        players.heal(&mut ram, &mut rng, actor, 20.)?;
        assert!(ram.read::<f32>(actor + 72)? > 91.);
        players.heal(&mut ram, &mut rng, actor, 40.)?;
        assert_eq!(ram.read::<[f32; 2]>(players.after)?, [0., 100.]);
        Ok(())
    }
}

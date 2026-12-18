//! Filter the collision roster in its original order. The victim is already
//! prepared when the partner gets a chance to turn this into a joint kill.
use super::{
    super::{Actors, effects},
    selection::{Conditions, Style},
    *,
};
use crate::{
    collision::Stage,
    model::channels,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::darkness::expressions::Expressions;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Setup {
    conditions: Conditions,
    status: u32,
    timer: u32,
    callback: u32,
    action: u32,
    gauge: u32,
}

pub(in crate::actors) fn equipment(ram: &Memory<'_>, actor: u32) -> Result<u16> {
    let item = ram.read::<u32>(actor + 876)?;
    ram.read(item + 164)
}

fn eligible(ram: &Memory<'_>, actor: u32, victim: u32) -> Result<bool> {
    if victim == 0 {
        return Ok(false);
    }
    let category = ram.read::<i16>(victim + 132)?;
    if !matches!(category, 1..=4 | 1000..=5099)
        || ram.read::<f32>(victim + 72)? < 1.
        || ram.read::<u32>(victim + 800)? & 0x44882c0 != 0
    {
        return Ok(false);
    }
    Ok(category < 3000 || matches!(equipment(ram, actor)?, 4 | 6))
}

pub(crate) fn prepare(
    ram: &mut Memory<'_>,
    expressions: &Expressions,
    [victim, action, actor, status]: [u32; 4],
) -> Result<u32> {
    let model = victim + 160;
    ram.write(model + 380, &[0; 2])?;
    ram.write(victim + 136, &[0])?;
    let health = ram.read::<u32>(victim + 72)?;
    ram.write(victim + 84, bytes_of(&health))?;
    ram.write(victim + 72, &[0; 4])?;
    flags(ram, victim + FLAGS, 0, 32)?;
    channels::request(ram, expressions, op::PlayChannel, [model, 1, 2, 0])?;
    channels::request(ram, expressions, op::PlayChannel, [model, 0, 0, 0])?;
    let kind = ram.read::<u32>(actor + 816)?;
    let bank = ram.read::<u32>(kind + 28)?;
    ram.write(victim + 820, bytes_of(&bank))?;
    ram.write(victim + OTHER, bytes_of(&actor))?;
    flags(ram, victim + 1228, 0x80000000, 0)?;
    ram.write(model + 104, &[0; 8])?;
    actions::behavior(ram, victim, 6)?;
    flags(ram, victim + 800, 0, 0x80000)?;
    effects::clear(ram, victim, status)?;
    // Borrow the attacker's action without recording a previous action on the victim.
    let callback = actions::handler(ram, actor, 20, action)?;
    ram.write(victim + 780, bytes_of(&callback))?;
    ram.write(victim + 808, bytes_of(&action))?;
    ram.write(victim + PHASE, &[0; 4])?;
    Ok(1)
}

fn reset_hands(ram: &mut Memory<'_>, expressions: &Expressions, actor: u32) -> Result<()> {
    for channel in [2, 3] {
        channels::request(
            ram,
            expressions,
            op::BlendChannel,
            [actor + 160, channel, 0, 1f32.to_bits()],
        )?;
    }
    flags(ram, actor + FLAGS, 64, 0)?;
    let change = ram.read::<u16>(actor + 1408)? & !32;
    ram.write(actor + 1408, bytes_of(&change))
}

pub(crate) fn choose(
    ram: &mut Memory<'_>,
    expressions: &Expressions,
    stage: &mut Stage,
    terrain: &Terrain,
    [actor, targets, count, context]: [u32; 4],
) -> Result<u32> {
    let mut setup: Setup = ram.read(context)?;
    for i in 0..count as i32 {
        let victim = ram.read::<u32>(targets + 4 * i as u32)?;
        if !eligible(ram, actor, victim)? {
            continue;
        }
        let style = setup
            .conditions
            .classify(ram, stage, terrain, victim, actor)?;
        flags(ram, actor + FLAGS, 64, 0)?;
        setup.action = match style {
            Style::None => continue,
            Style::Rear => 38,
            Style::Left => 42,
            Style::Right => 44,
            Style::Front => 40,
            Style::Above => 46,
            Style::Step => 48,
        };
        setup.gauge = if style == Style::Rear { 6 } else { 4 };
        for subject in [victim, actor] {
            ram.write(subject + 1160, bytes_of(&[victim, actor]))?;
        }
        ram.write(actor + OTHER, bytes_of(&victim))?;
        flags(ram, actor + 800, 0, 64)?;
        reset_hands(ram, expressions, actor)?;
        prepare(
            ram,
            expressions,
            [victim, setup.action + 1, actor, setup.status],
        )?;
        reset_hands(ram, expressions, victim)?;
        ram.write(context, bytes_of(&setup))?;
        return Ok(victim);
    }
    Ok(0)
}

impl Actors {
    pub(crate) fn solo_stealth(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        [actor, victim, context, _]: [u32; 4],
    ) -> Result<()> {
        let setup: Setup = ram.read(context)?;
        actions::set(ram, actor, setup.action)?;
        flags(ram, actor + FLAGS, 0x100000, 0xa0)?;
        let [subject, target] = ram.read::<[u32; 2]>(actor + 1160)?;
        pair(ram, target, subject)?;
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: setup.callback,
                priority: 20000,
                size: 60,
                label: *b"ST_B",
                alternate: 0,
                group: 2,
            },
        )?;
        if task != 0 {
            self.blockers = self.blockers.wrapping_add(1);
            ram.write(task + 32, bytes_of(&[actor, victim]))?;
            ram.write(task + 44, bytes_of(&setup.action))?;
            ram.write(task + 48, bytes_of(&[0i16, setup.gauge as i16]))?;
            flags(ram, setup.timer, 0, 1)?;
        }
        Ok(())
    }
}

//! Damage and kill credit use the original contact. A weapon may award
//! a kill to its owner, but only a direct hit can heal the attacker.
mod dispatch;
mod reaction;
use super::{
    actions, flags, gauge,
    stealth::{attempt::equipment, monitor::Players, selection},
};
use crate::{
    host::{Host, Memory, op},
    items::{pickup, world},
    model::cloth,
    results::Stats,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const HEALTH: u32 = 72;
const PREVIOUS: u32 = 84;
const CATEGORY: u32 = 132;
const MODEL: u32 = 160;
const PLAYER: u32 = 915;
const COMBAT: u32 = 1228;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Scene {
    gauge: gauge::World,
    players: Players,
    status: u32,
    revive: u32,
    cloth: u32,
    difficulty: i32,
    alert: i32,
    flags: u32,
}

#[derive(Default)]
struct Credit {
    actor: u32,
    gauge: i16,
}

impl Credit {
    fn contact(
        ram: &Memory<'_>,
        target: u32,
        source: u32,
        category: i16,
        silent: bool,
        amount: &mut f32,
    ) -> Result<Self> {
        if source == 0 {
            return Ok(Self::default());
        }
        let (actor, gauge) = match pickup::classify(category) {
            1 => match category {
                10032 | 10047 => (0, 2),
                10018 | 10031 => (ram.read(source + 576)?, 2),
                _ => {
                    let kill = silent
                        && matches!(category, 10001 | 10007 | 10055)
                        && !matches!(ram.read::<u16>(target + MODEL + 216)?, 43 | 54);
                    if kill {
                        *amount = 10000.;
                    }
                    (ram.read(source + world::OWNER)?, if kill { 1 } else { 2 })
                }
            },
            2 => {
                let owner = match category {
                    12000 | 13002..=13007 | 13009 | 13010 => return Ok(Self::default()),
                    11000 => ram.read(source + 1760)?,
                    13000 => ram.read(source + 176)?,
                    13001 => ram.read(source + 160)?,
                    _ => ram.read(source + world::OWNER)?,
                };
                (owner, 3)
            }
            _ => {
                if silent {
                    *amount = 10000.;
                }
                let lighter = matches!(equipment(ram, source)?, 17 | 21)
                    && ram.read::<u32>(source + 148)? & 0xf0000 == 0;
                (source, if lighter { 2 } else { 3 })
            }
        };
        Ok(Self { actor, gauge })
    }
}

impl Scene {
    fn silent(&self, ram: &Memory<'_>, actor: u32, source: u32) -> Result<bool> {
        if ram.read::<u32>(actor + COMBAT)? & 0x8000 != 0 || self.alert >= 8 {
            return Ok(false);
        }
        let class = selection::model_class(
            ram,
            actor,
            self.gauge.stage as u32,
            self.gauge.flags & 0x4000000 != 0,
            self.players.actors[0],
        )?;
        // This read also occurs for smaller bodies that aren't actors.
        if source != 0 && ram.read::<u16>(source + MODEL + 216)? == 71 {
            return Ok(false);
        }
        Ok(class != 0 && self.flags & 0x20 == 0)
    }

    fn score<S>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        target: u32,
        credit: Credit,
        silent: bool,
    ) -> Result<()> {
        if credit.actor == 0 || target == credit.actor {
            return Ok(());
        }
        let Some(index) = self.players.actors.iter().position(|&a| a == credit.actor) else {
            return Ok(());
        };
        let address = self.gauge.stats + (index * size_of::<Stats>()) as u32;
        let mut stats: Stats = ram.read(address)?;
        let innocent = matches!(ram.read::<i16>(target + CATEGORY)?, 100..=999);
        if innocent {
            stats.innocents = stats.innocents.wrapping_add(1);
        } else if silent {
            stats.stealth_kills = stats.stealth_kills.wrapping_add(1);
        } else {
            stats.kills = stats.kills.wrapping_add(1);
            ram.write(target + 1404, &[0; 4])?;
        }
        ram.write(address, bytes_of(&stats))?;
        if !innocent && silent {
            host.actors.award(
                ram,
                &mut host.tasks,
                &mut host.pool,
                &self.gauge,
                credit.gauge,
                index as i16,
            )?;
        }
        Ok(())
    }

    fn player_hit<S>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        actor: u32,
        index: u32,
        mut lethal: bool,
    ) -> Result<bool> {
        let mut health = ram.read::<f32>(actor + HEALTH)?;
        if ram.read::<i8>(self.revive + index)? != 0 && health <= 0. {
            health = ram.read(actor + 80)?;
            ram.write(actor + HEALTH, bytes_of(&health))?;
            lethal = false;
        }
        let status = self.status + index * 2;
        let bits = if ram.read::<u8>(actor + 1366)? & 3 != 0 {
            33
        } else {
            ram.read::<u16>(status)? | 16
        };
        ram.write(status, bytes_of(&bits))?;
        let previous = ram.read::<f32>(actor + PREVIOUS)?;
        ram.write(self.players.before + index * 4, bytes_of(&previous))?;
        ram.write(self.players.after + index * 4, bytes_of(&health))?;
        ram.write(actor + 906, &[0; 2])?;
        let model = ram.read(actor + MODEL + 384)?;
        cloth::enable(ram, &mut host.rng, self.cloth, model, 0)?;
        flags(ram, actor + MODEL + 212, 0x80000000, 0)?;
        Ok(lethal)
    }

    pub(crate) fn defeat<S>(
        mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        actor: u32,
        source: u32,
    ) -> Result<()> {
        let l = host.layout;
        self.players.actors = ram.read(l.players)?;
        self.gauge.skills = ram.read(l.active_skills)?;
        self.gauge.stage = i32::from(ram.read::<u16>(l.stage)?);
        self.gauge.flags = ram.read(l.flags)?;
        self.gauge.end = ram.read::<u32>(host.sky_data.signals)? & 1;
        self.difficulty = i32::from(ram.read::<i8>(l.difficulty)?);
        self.alert = i32::from(ram.read::<u16>(l.actors + 666)?);
        self.flags = 0x30;
        self.apply(host, ram, actor, source, 1000000., None)?;
        Ok(())
    }

    pub(crate) fn apply<S>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        actor: u32,
        source: u32,
        mut amount: f32,
        effect: Option<crate::waves::Damage>,
    ) -> Result<bool> {
        let index = u32::from(ram.read::<u8>(actor + PLAYER)?);
        let player = crate::arena::is_player(index as u8);
        match (self.difficulty, player) {
            (0, true) | (2, false) => amount *= 0.8,
            (2, true) | (0, false) => amount *= 1.3,
            _ => {}
        }
        ram.write(actor + 1416, bytes_of(&source))?;
        let category = if source == 0 {
            -1i16
        } else {
            ram.read(source + CATEGORY)?
        };
        ram.write(actor + 1420, bytes_of(&category))?;
        let mut health = ram.read::<f32>(actor + HEALTH)?;
        if health < 1. {
            ram.write(actor + HEALTH, &[0; 4])?;
            ram.write(actor + PREVIOUS, &[0; 4])?;
            return Ok(true);
        }
        let silent = self.silent(ram, actor, source)?;
        let credit = Credit::contact(ram, actor, source, category, silent, &mut amount)?;
        if ram.read::<u32>(actor + COMBAT)? & 2 == 0 {
            ram.write(actor + PREVIOUS, bytes_of(&health))?;
            let loss = (host.rng.unit() * 0.3 + 0.7) * amount;
            if !(player && host.tools.tweaks.god_mode) {
                let loss = if player
                    && loss > 0.
                    && let Some(rule) =
                        effect.or_else(|| host.tools.waves.as_ref()?.damage(credit.actor))
                {
                    rule.apply(loss)
                } else {
                    loss
                };
                let escalation = host.tools.tweaks.damage_escalation;
                let loss = if player && loss > 0. && escalation.enabled() {
                    host.tools.guards.scale(credit.actor, loss, escalation)
                } else {
                    loss
                };
                let loss = if player && source != actor {
                    host.tools.stances[index as usize].damage(
                        host.tools.tweaks.sheathing,
                        loss,
                        health,
                    )
                } else {
                    loss
                };
                health -= loss;
                if player
                    && health >= 1.
                    && loss > 0.
                    && source != actor
                    && host.tools.tweaks.bleeding.enabled
                    && ram.read::<u32>(actor + 796)? & 0x10000 == 0
                {
                    host.tools.wounds[index as usize].hit(category);
                }
                ram.write(actor + HEALTH, bytes_of(&health))?;
            }
        } else {
            flags(ram, actor + COMBAT, 2, 0)?;
        }
        let lethal = health < 1.;
        if lethal {
            if !player {
                ram.write(actor + 1224, &[0; 2])?;
            }
            ram.write(actor + HEALTH, &[0; 4])?;
            actions::behavior(ram, actor, 6)?;
            self.score(host, ram, actor, credit, silent)?;
            if self.flags & 0x10 == 0 {
                self.players
                    .heal(ram, &mut host.rng, source, if silent { 40. } else { 20. })?;
            }
        }
        if player {
            if lethal {
                host.tools.wounds[index as usize].heal(false);
            }
            return self.player_hit(host, ram, actor, index, lethal);
        }
        Ok(lethal)
    }
}

pub(crate) fn damage_actor<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, source, amount, scene]: [u32; 4],
    effect: Option<crate::waves::Damage>,
) -> Result<u32> {
    if matches!(ram.read::<i16>(actor + CATEGORY)?, 3000..=5099) {
        let health = ram.read::<f32>(actor + HEALTH)?;
        ram.write(actor + PREVIOUS, bytes_of(&health))?;
        return Ok(0);
    }
    ram.write(actor + 1168, bytes_of(&source))?;
    Ok(ram
        .read::<Scene>(scene)?
        .apply(host, ram, actor, source, f32::from_bits(amount), effect)?
        .into())
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [actor, source, c, d]: [u32; 4],
) -> Result<u32> {
    match op {
        op::DamageActor => damage_actor(host, ram, [actor, source, c, d], None),
        op::ApplyDamage => Ok(ram
            .read::<Scene>(d)?
            .apply(host, ram, actor, source, f32::from_bits(c), None)?
            .into()),
        op::ProtectedDamage => Ok(reaction::protected(host, ram, actor, source)?.to_bits()),
        op::DispatchDamage => dispatch::process(host, ram, [actor, source, c, d]),
        op::HitRecoil => {
            reaction::recoil(ram, actor, source)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

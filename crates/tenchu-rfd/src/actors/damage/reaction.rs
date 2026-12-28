//! Pick the reaction before switching actions. Several attacks change
//! health even when the victim stays in the current animation.
use super::*;
use crate::{
    actors::{actor_damage_category, health::Queue, strikes},
    math,
};
use std::f32::consts::{FRAC_PI_2, TAU};

const STATE: u32 = 800;
const FLAGS: u32 = 796;
const GUARD_ACTIVE: u32 = 0x10000;
const SERIAL: u32 = 948;
const GUARD_TIME: u32 = 1200;
const FRAME: u32 = 1202;
const RECOIL: u32 = 1208;
const PRE_ACTION: u32 = 776;
const DAMAGE: u32 = 76;
const DAMAGE_FLAGS: u32 = 148;
const ON_CEILING: u32 = 0x8000000;
const PRONE: u32 = 0x400;
const RISING: u32 = 0x10000000;
const KNOCKED_BACK: u32 = 0x2000000;
const PAIRED: u32 = 0x200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, bytemuck::CheckedBitPattern)]
#[repr(i32)]
pub(super) enum Hit {
    // These blocks resume after the sound and contact effects.
    Recoil = -4,
    Spark = -3,
    ShowHealth = -2,
    Ignore = -1,
    Flinch = 0,
    Defeat = 1,
    Repeat = 2,
    Prone = 3,
    Launch = 4,
    KnockBack = 5,
    RepeatKnockBack = 6,
    ResumeKnockBack = 9,
    Wall = 10,
    PairedAttack = 11,
    Fire = 12,
    Barrier = 14,
    Spin = 15,
    Drop = 16,
    PairedVictim = 17,
    PairedFinish = 18,
    EffectsOnly = 19,
}
use Hit::*;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Context {
    pub(super) damage: Scene,
    pub(super) health: Queue,
    pub(super) idle: u32,
    recoil: u32,
    index: u32,
}

pub(super) fn protected<S>(
    host: &Host<S>,
    ram: &Memory<'_>,
    actor: u32,
    source: u32,
) -> Result<f32> {
    let mut armored = ram.read::<u8>(actor + 914)? & 1 != 0;
    if crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?)
        && let Some(setting) = host.tools.tweaks.armor
    {
        armored = setting;
    }
    let raw = ram.read::<f32>(source + DAMAGE)?;
    if !armored {
        return Ok(raw);
    }
    let bits = ram.read::<u32>(source + DAMAGE_FLAGS)?;
    Ok(raw
        * match bits {
            0x440000 => 0.5,
            _ if bits & 0xf0000 == 0x30000 => 0.3,
            _ => 0.7,
        })
}

pub(super) fn recoil(ram: &mut Memory<'_>, actor: u32, idle: u32) -> Result<()> {
    let phase = ram.read::<f32>(actor + RECOIL)?;
    let step = math::wrap(phase).sin() * 6.;
    let next = phase + FRAC_PI_2;
    ram.write(actor + RECOIL, bytes_of(&next))?;
    strikes::movement(ram, actor, ram.read(actor + MODEL + 132)?, step)?;
    if next >= 2. * TAU {
        ram.write(actor + PRE_ACTION, bytes_of(&idle))?;
    }
    Ok(())
}

pub(super) fn feedback(
    ram: &mut Memory<'_>,
    actor: u32,
    source: u32,
    context: Context,
    mode: i32,
) -> Result<Hit> {
    let serial = i32::from(ram.read::<u16>(source + 152)?);
    ram.write(actor + SERIAL, bytes_of(&serial))?;
    if mode == ShowHealth as i32 {
        context.health.display(ram, actor, source, true, 0)?;
        return Ok(Ignore);
    }
    if mode == Recoil as i32 && ram.read::<u32>(actor + PRE_ACTION)? == context.idle {
        ram.write(actor + RECOIL, &[0; 4])?;
        ram.write(actor + PRE_ACTION, bytes_of(&context.recoil))?;
    }
    Ok(EffectsOnly)
}

struct Contact<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    context: Context,
    actor: u32,
    source: u32,
    category: i16,
    model: u16,
    state: u32,
    bits: u32,
    raw: f32,
}

pub(super) fn select<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    source: u32,
    context: Context,
) -> Result<Hit> {
    let mut contact = Contact {
        actor,
        source,
        context,
        category: ram.read(source + CATEGORY)?,
        model: ram.read(actor + MODEL + 216)?,
        state: ram.read(actor + STATE)?,
        bits: ram.read(source + DAMAGE_FLAGS)?,
        raw: ram.read(source + DAMAGE)?,
        host,
        ram,
    };
    if crate::arena::is_player(contact.read::<u8>(PLAYER)?) {
        return contact.player();
    }
    match contact.model {
        40 | 42 | 53 if contact.bits & 0x800 == 0 => contact.armored(),
        41 | 55..=57 => contact.heavy(),
        27 => contact.guard_limit(true),
        50 => contact.guard_limit(false),
        18 => contact.double_guard(),
        47..=49 => contact.knockback_first(),
        58 => contact.paired_guard(),
        71 => Ok(Flinch),
        _ => contact.enemy(),
    }
}

fn ordinary(lethal: bool) -> Hit {
    if lethal { Defeat } else { Flinch }
}

fn barrier(state: u32) -> Hit {
    if state & 0x19080 != 0 {
        Ignore
    } else {
        Barrier
    }
}

impl<S> Contact<'_, '_, S> {
    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.actor + offset)
    }
    fn write<T: Pod>(&mut self, offset: u32, value: T) -> Result<()> {
        self.ram.write(self.actor + offset, bytes_of(&value))
    }
    fn apply(&mut self, amount: f32) -> Result<bool> {
        self.context
            .damage
            .apply(self.host, self.ram, self.actor, self.source, amount, None)
    }
    fn take(&mut self, amount: f32, reaction: Hit) -> Result<Hit> {
        self.apply(amount)?;
        Ok(reaction)
    }
    fn reduce_guard(&mut self) -> Result<i16> {
        let left = self
            .read::<i16>(GUARD_TIME)?
            .wrapping_sub(self.ram.read(self.source + 90)?);
        self.write(GUARD_TIME, left)?;
        Ok(left)
    }
    fn guards(&mut self) -> Result<bool> {
        if self.read::<u32>(FLAGS)? & GUARD_ACTIVE == 0 {
            return Ok(false);
        }
        let left = self.reduce_guard()?;
        Ok(self.raw < 40. && left > 0)
    }
    fn blocked(&mut self) -> Result<bool> {
        if !actor_damage_category(self.category) {
            return Ok(false);
        }
        Ok(self.ram.read::<f32>(self.source + HEALTH)? < 1.
            || self.host.collision.actor_sight(
                self.ram,
                self.source,
                self.actor,
                1,
                self.context.index,
            )?)
    }
    fn paired(&self) -> bool {
        self.bits & PAIRED != 0 && self.state & PRONE == 0
    }

    fn prone(&mut self, amount: f32) -> Result<Hit> {
        if self.bits & 8 == 0 {
            return Ok(Ignore);
        }
        self.take(amount, Prone)
    }

    fn low_contact(&self) -> Result<bool> {
        Ok(self.read::<f32>(604)? > self.ram.read::<f32>(self.source + 36)? - 20.)
    }
    fn repeated(&self, player: bool) -> Hit {
        if !player && self.bits == 5 {
            KnockBack
        } else {
            RepeatKnockBack
        }
    }
    fn interrupted(&self, player: bool) -> Result<Option<Hit>> {
        if self.state & RISING != 0 {
            if player && self.bits & 4 != 0 {
                return Ok(Some(KnockBack));
            }
            if self.low_contact()? {
                return Ok(Some(Ignore));
            }
            if self.bits & 4 != 0 {
                return Ok(Some(KnockBack));
            }
            if self.bits & 0x1012 == 0 {
                return Ok(Some(ResumeKnockBack));
            }
        } else if self.state & KNOCKED_BACK != 0 {
            if self.low_contact()? {
                return Ok(Some(Ignore));
            }
            if self.bits & 0x1012 == 0 {
                return Ok(Some(self.repeated(player)));
            }
        } else if self.delayed()? {
            return Ok(Some(Ignore));
        }
        Ok(None)
    }
    fn delayed(&self) -> Result<bool> {
        Ok(self.state & 0x1000 != 0 && self.read::<i16>(1766)? > 0)
    }
    fn airborne(&self, otherwise: Hit) -> Hit {
        if self.state & 0x204 != 0 {
            Launch
        } else {
            otherwise
        }
    }
    fn standard(&mut self, amount: f32, player: bool) -> Result<Hit> {
        if let Some(hit) = self.interrupted(player)? {
            if hit != Ignore {
                self.apply(amount)?;
            }
            return Ok(hit);
        }
        let lethal = self.apply(amount)?;
        if player {
            self.resolve_player(lethal)
        } else {
            self.resolve_enemy(lethal && self.bits & 0x1012 == 0)
        }
    }
    fn resolve_player(&self, lethal: bool) -> Result<Hit> {
        if !lethal {
            if self.bits & 16 != 0 {
                return Ok(Wall);
            }
            if self.bits & 0x402 != 0 {
                return Ok(Launch);
            }
            if self.bits & 4 != 0 {
                return Ok(KnockBack);
            }
            if self.bits & 0x1000 != 0 {
                return Ok(Spin);
            }
            if self.bits & 0x2000 != 0 {
                return Ok(
                    if self.ram.read::<f32>(self.source + HEALTH)? < 1.
                        || self.state & 0x24488ac0 != 0
                    {
                        Ignore
                    } else {
                        PairedVictim
                    },
                );
            }
            if self.bits & 32 != 0 {
                return Ok(barrier(self.state));
            }
            if self.read::<u32>(808)? == 71 {
                return Ok(Repeat);
            }
        }
        Ok(self.airborne(ordinary(lethal)))
    }
    fn resolve_enemy(&mut self, lethal: bool) -> Result<Hit> {
        if actor_damage_category(self.category) {
            self.ram.write(self.source + 906, &[0; 2])?;
        }
        Ok(match self.bits {
            v if v & 16 != 0 => Wall,
            v if v & 2 != 0 => Launch,
            v if v & 4 != 0 => KnockBack,
            v if v & 0x1000 != 0 => Spin,
            v if v & 32 != 0 => barrier(self.state),
            v => self.airborne(if v & 0x400 != 0 {
                Fire
            } else {
                ordinary(lethal)
            }),
        })
    }

    fn finish_pair(&mut self, amount: f32, player: bool) -> Result<Option<Hit>> {
        if self.category != 3 {
            return Ok((self.state & 0x88284 == 0).then_some(PairedFinish));
        }
        if self.state & 0x88480 != 0 {
            return Ok(Some(Ignore));
        }
        let threshold = if player { amount } else { 89. };
        let hit = if !player && self.model == 19 {
            self.take(amount, Launch)?
        } else if self.read::<f32>(HEALTH)? > threshold || self.state & 0x200 != 0 {
            self.take(amount, Spin)?
        } else {
            PairedFinish
        };
        Ok(Some(hit))
    }

    fn player(&mut self) -> Result<Hit> {
        if self.bits & 0xf0000 == 0x60000 && self.ram.read::<u32>(self.source + 1164)? == self.actor
        {
            return Ok(Ignore);
        }
        let amount = protected(self.host, self.ram, self.actor, self.source)?;
        if self.guards()? {
            if self.apply(self.raw)? {
                return self.resolve_player(true);
            }
            return Ok(Recoil);
        }
        if self.state & ON_CEILING != 0 {
            return self.take(amount, Drop);
        }
        if self.state & PRONE != 0 {
            return self.prone(amount);
        }
        if self.bits & PAIRED != 0 {
            if self.model == 43 {
                return self.take(50., Launch);
            }
            if self.bits & 2 != 0 {
                if self.blocked()? {
                    return Ok(Ignore);
                }
                if let Some(hit) = self.finish_pair(amount, true)? {
                    return Ok(hit);
                }
            } else {
                if actor_damage_category(self.category) {
                    if self.ram.read::<f32>(self.source + HEALTH)? < 1. {
                        return Ok(Ignore);
                    }
                    let profile = self.ram.read::<u32>(self.source + 816)?;
                    if self.ram.read::<u8>(profile + 1)? == 27 {
                        let [x, _, z] = self.read::<[f32; 3]>(600)?;
                        if self.context.damage.gauge.stage == 5
                            && !(x > 4930. && x < 6350. && z > -4850. && z < -3650.)
                        {
                            return self.take(amount, Wall);
                        }
                        return Ok(PairedAttack);
                    }
                    if self.host.collision.actor_sight(
                        self.ram,
                        self.source,
                        self.actor,
                        1,
                        self.context.index,
                    )? {
                        return Ok(Ignore);
                    }
                }
                return Ok(PairedAttack);
            }
        }
        self.standard(amount, true)
    }

    fn enemy(&mut self) -> Result<Hit> {
        if self.paired() {
            if self.blocked()? {
                return Ok(Ignore);
            }
            if self.model == 43 {
                return self.take(self.raw, Launch);
            }
            if self.bits & 2 == 0 {
                return Ok(PairedAttack);
            }
            if let Some(hit) = self.finish_pair(self.raw, false)? {
                return Ok(hit);
            }
        }
        if self.guards()? {
            if self.apply(self.raw)? {
                return self.resolve_enemy(true);
            }
            return Ok(Recoil);
        }
        if self.state & PRONE != 0 {
            return self.prone(self.raw);
        }
        self.standard(self.raw, false)
    }

    fn armored(&mut self) -> Result<Hit> {
        self.write(PREVIOUS, self.read::<f32>(HEALTH)?)?;
        if self.read::<u32>(FLAGS)? & GUARD_ACTIVE != 0 {
            return Ok(ShowHealth);
        }
        if self.state & PRONE != 0 {
            return Ok(if self.bits & 8 != 0 { Prone } else { Ignore });
        }
        if let Some(hit) = self.interrupted(false)? {
            return Ok(hit);
        }
        // These enemies check the delay even during knockback.
        if self.delayed()? {
            return Ok(Ignore);
        }
        let lethal = self.read::<f32>(HEALTH)? < 1.;
        self.resolve_enemy(lethal && self.bits & 0x1012 == 0)
    }

    fn heavy(&mut self) -> Result<Hit> {
        if self.bits & 0x800 != 0 {
            return Ok(ordinary(self.apply(self.raw)?));
        }
        let health = self.read::<f32>(HEALTH)?;
        self.write(PREVIOUS, health)?;
        if self.state & 0x100 != 0 {
            return Ok(ShowHealth);
        }
        if self.state & PRONE != 0 {
            return Ok(if self.bits & 8 != 0 { Prone } else { Ignore });
        }
        if self.bits & 32 != 0 {
            return Ok(Ignore);
        }
        Ok(self.airborne(ordinary(health < 1.)))
    }

    fn knockback_first(&mut self) -> Result<Hit> {
        if self.state & PRONE != 0 {
            return self.prone(self.raw);
        }
        if self.state & KNOCKED_BACK != 0 {
            if self.low_contact()? {
                return Ok(Ignore);
            }
            if self.bits & 0x1012 == 0 {
                return self.take(self.raw, self.repeated(false));
            }
        }
        let hit = ordinary(self.apply(self.raw)?);
        Ok(match self.bits {
            v if v & 4 != 0 => KnockBack,
            v if v & 2 != 0 => Launch,
            v if v & 0x1000 != 0 => Spin,
            v if v & 32 != 0 => barrier(self.state),
            _ => self.airborne(hit),
        })
    }

    fn paired_guard(&mut self) -> Result<Hit> {
        if self.paired() {
            if self.blocked()? {
                return Ok(Ignore);
            }
            if self.bits & 2 == 0 {
                return Ok(PairedAttack);
            }
            if self.state & 0x88684 != 0 {
                return Ok(Ignore);
            }
            if self.category != 3 {
                return Ok(PairedFinish);
            }
            return Ok(ordinary(self.apply(self.raw)?));
        }
        if self.state & PRONE != 0 {
            return self.prone(self.raw);
        }
        let hit = ordinary(self.apply(self.raw)?);
        if self.bits & 32 != 0 {
            return Ok(barrier(self.state));
        }
        Ok(self.airborne(hit))
    }

    fn guard_pair(&mut self, finish: bool) -> Result<Option<Hit>> {
        if !self.paired() {
            return Ok(None);
        }
        if self.blocked()? {
            return Ok(Some(Ignore));
        }
        if self.bits & 2 == 0 {
            return Ok(Some(PairedAttack));
        }
        let eligible = if self.category == 3 {
            finish && self.state & 0x88680 == 0 && self.read::<f32>(HEALTH)? <= 89.
        } else {
            self.state & 0x88684 == 0
        };
        Ok(eligible.then_some(PairedFinish))
    }

    fn reset_guard(&mut self, grace: bool) -> Result<Hit> {
        if self.bits & 0x12c6 != 0 {
            flags(self.ram, self.source + DAMAGE_FLAGS, 0, 1)?;
            if grace {
                let pal = self.context.damage.gauge.flags & 0x8000000 != 0;
                self.write(1412, if pal { 10i16 } else { 12 })?;
            }
        }
        let profile = self.read::<u32>(816)?;
        let duration = self.ram.read::<i16>(profile + 100)?;
        self.write(GUARD_TIME, duration.wrapping_mul(8))?;
        Ok(Flinch)
    }

    fn guard_limit(&mut self, boss: bool) -> Result<Hit> {
        let custom = self
            .host
            .tools
            .waves
            .as_ref()
            .is_some_and(|waves| waves.contains(self.actor));
        if boss && self.bits & 0x800 == 0 && !custom {
            return Ok(ShowHealth);
        }
        if !boss && let Some(hit) = self.guard_pair(false)? {
            return Ok(hit);
        }
        if self.apply(self.raw)? {
            return Ok(self.airborne(Defeat));
        }
        self.write(PREVIOUS, self.read::<f32>(HEALTH)?)?;
        let flinch = if self.state & 0x1000 != 0 {
            let frame = self.read::<i16>(FRAME)?.wrapping_add(1);
            self.write(FRAME, frame)?;
            frame >= 4
        } else {
            let broke = self.reduce_guard()? < 0 || self.raw > 40. || self.read::<i16>(FRAME)? > 3;
            if broke {
                self.write(FRAME, 0i16)?;
            }
            broke
        };
        if flinch {
            return self.reset_guard(!boss);
        }
        Ok(if boss { ShowHealth } else { Spark })
    }

    fn double_guard(&mut self) -> Result<Hit> {
        if let Some(hit) = self.guard_pair(true)? {
            return Ok(hit);
        }
        if self.apply(self.raw)? {
            return Ok(self.airborne(Defeat));
        }
        // The second hit on a held guard consumes another damage roll.
        if self.guards()? {
            return Ok(if self.apply(self.raw)? {
                Defeat
            } else {
                Recoil
            });
        }
        self.reset_guard(true)
    }
}

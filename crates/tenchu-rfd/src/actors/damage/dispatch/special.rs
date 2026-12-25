//! Special contacts can consume a projectile, set an action directly
//! or hand the modified hit back to the normal damage rules.
use super::*;
use crate::items::flight::place;

const ON_CEILING: u32 = 0x8000000;
const GUARD_ACTIVE: u32 = 0x10000;
const AIRBORNE: u32 = 0x200;

pub(super) enum Contact {
    Actor,
    Normal,
    Reacted,
    Ignore,
}
use Contact::{Actor, Ignore, Normal, Reacted};

#[derive(PartialEq, Eq)]
enum Resistance {
    TakesDamage,
    Immune,
    Reject,
}

impl<S> Collision<'_, '_, S> {
    fn character(&self) -> Result<u8> {
        self.ram.read(self.read::<u32>(816)?)
    }
    fn resistance(&self) -> Result<Resistance> {
        Ok(match self.read::<i16>(CATEGORY)? {
            3000..=5099 => Resistance::Immune,
            9200 if self.character()? == 37 => Resistance::Reject,
            _ => Resistance::TakesDamage,
        })
    }
    fn barrier_proof(&self) -> Result<bool> {
        Ok(matches!(self.character()?, 62 | 73..=75 | 100))
    }
    fn guarding(&self) -> Result<bool> {
        Ok(self.read::<i16>(CATEGORY)? == 9200 || self.read::<u32>(FLAGS)? & GUARD_ACTIVE != 0)
    }
    fn mark_source(&mut self) -> Result<()> {
        self.write(PITCH, 0f32)?;
        self.stamp()
    }
    fn react(&mut self, number: u32) -> Result<Contact> {
        actions::set(self.ram, self.actor, number)?;
        Ok(Reacted)
    }
    fn apply_item(&mut self, amount: f32) -> Result<bool> {
        self.scene
            .reaction
            .damage
            .apply(self.host, self.ram, self.actor, self.body, amount, None)
    }
    fn resisted_damage(&mut self, amount: f32) -> Result<()> {
        if self.resistance()? == Resistance::TakesDamage {
            self.apply_item(amount)?;
        } else {
            self.write(PREVIOUS, self.read::<f32>(HEALTH)?)?;
        }
        Ok(())
    }
    fn hook(&mut self, state: u32) -> Result<Contact> {
        if self.source::<u32>(world::FLAGS)? & world::TRIGGERED != 0 {
            return Ok(Ignore);
        }
        let owner = self.source::<u32>(world::OWNER)?;
        if owner == self.actor || state & 0x10000000 != 0 {
            return Ok(Ignore);
        }
        if actor_damage_category(self.ram.read(owner + CATEGORY)?) {
            self.ram.write(owner + 906, &[0; 2])?;
        }
        if state & ON_CEILING != 0 {
            return Ok(Normal);
        }
        self.mark_source()?;
        if self.guarding()? {
            return Ok(Normal);
        }
        actions::set(self.ram, self.actor, 79)?;
        flags(self.ram, self.body + world::FLAGS, 0, world::TRIGGERED)?;
        self.ram.write(self.body + 137, &[0])?;
        if self.ram.read::<u8>(self.read::<u32>(816)? + 1)? == 58 {
            return Ok(Normal);
        }
        world::schedule(self.ram, self.body, self.scene.hook)?;
        Ok(Reacted)
    }

    fn blast(&mut self, code: i16, state: u32) -> Result<Contact> {
        let wall = matches!(code, 10018 | 10042);
        if code == 10054 && self.source::<u32>(world::OWNER)? == self.actor {
            return Ok(Ignore);
        }
        self.mark_source()?;
        if !wall {
            self.write(REACTION, 1u8)?;
        }
        let amount = if code == 10054 {
            let damage = self.source::<f32>(76)?;
            if matches!(self.read::<i16>(CATEGORY)?, 9000..=9999) {
                damage * 0.5
            } else {
                damage
            }
        } else {
            place::blast(self.ram, self.actor, self.body)?
        };
        if state & ON_CEILING != 0 {
            self.apply_item(amount)?;
            return self.react(88);
        }
        if self.guarding()? {
            self.ram.write(self.body + 76, bytes_of(&amount))?;
            return Ok(Normal);
        }
        self.resisted_damage(amount)?;
        let launch = code == 10054
            || crate::arena::is_player(self.read::<u8>(PLAYER)?)
            || self.read::<f32>(HEALTH)? < 1.
            || state & AIRBORNE != 0
            || amount > 20.;
        self.react(if !launch {
            83
        } else if wall {
            81
        } else {
            73
        })
    }

    fn trap(&mut self, state: u32) -> Result<Contact> {
        if state & AIRBORNE != 0
            || self.read::<u32>(808)? == 89
            || self.source::<u32>(world::HIT_BODY)? != 0
        {
            return Ok(Ignore);
        }
        flags(self.ram, self.body + world::FLAGS, 0, world::TRIGGERED)?;
        self.ram
            .write(self.body + world::HIT_BODY, bytes_of(&self.actor))?;
        self.mark_source()?;
        self.write(REACTION, 0u8)?;
        // Even a rejected victim has already been bound to the trap.
        let defeated = match self.resistance()? {
            Resistance::TakesDamage => self.apply_item(self.source(76)?)?,
            Resistance::Immune => {
                self.write(PREVIOUS, self.read::<f32>(HEALTH)?)?;
                false
            }
            Resistance::Reject => return Ok(Ignore),
        };
        if !defeated {
            return self.react(89);
        }
        actions::set(self.ram, self.actor, 23)?;
        if crate::arena::is_player(self.read::<u8>(PLAYER)?) {
            self.write(136, 0u8)?;
        }
        Ok(Reacted)
    }

    fn barrier(&mut self, code: i16, state: u32) -> Result<Contact> {
        if !matches!(code, 10043 | 13005)
            && (self.barrier_proof()?
                || self.resistance()? != Resistance::TakesDamage
                || self.read::<u16>(MODEL + 216)? == 27
                || self.read::<u32>(FLAGS)? & GUARD_ACTIVE != 0)
        {
            return Ok(Ignore);
        }
        if code != 13005 && self.source::<u32>(world::OWNER)? == self.actor {
            return Ok(Ignore);
        }
        if state & 0x11080 != 0 || self.read::<f32>(HEALTH)? < 1. {
            return Ok(Ignore);
        }
        self.react(68)
    }

    fn caught(&mut self) -> Result<Contact> {
        let owner = self.source::<u32>(world::OWNER)?;
        if owner == self.actor {
            return Ok(Ignore);
        }
        actions::behavior(self.ram, owner, 6)?;
        actions::set(self.ram, owner, 33)?;
        self.ram
            .write(owner + 1160, bytes_of(&[self.actor, owner]))?;
        actions::behavior(self.ram, self.actor, 6)?;
        self.change(FLAGS, 0x160000, 0)?;
        self.borrow_action(owner, 34)?;
        self.idle()?;
        self.borrow_bank(owner)?;
        self.write(1781, 0u8)?;
        self.write(762, 0u32)?;
        self.change(FLAGS, 0, 0xa0)?;
        self.paired_channels()?;
        strikes::end(self.ram, self.actor)?;
        world::retire(self.ram, self.body)?;
        Ok(Reacted)
    }

    fn projectile(&mut self, code: i16) -> Result<Contact> {
        let owner = self.source::<u32>(world::OWNER)?;
        if owner == self.actor
            && (!matches!(code, 10005 | 10006)
                || self.source::<u32>(world::FLAGS)? & world::IGNORE_OWNER != 0)
        {
            return Ok(Ignore);
        }
        if code == 10055 {
            self.write(920, owner)?;
        }
        self.mark_source()?;
        world::retire(self.ram, self.body)?;
        Ok(Normal)
    }

    pub(super) fn special(&mut self) -> Result<Contact> {
        let code = self.source::<i16>(CATEGORY)?;
        let state = self.read::<u32>(STATE)?;
        // These contacts run all or part of their logic before testing
        // whether the victim is prone or already parrying.
        match code {
            10001 => self.mark_source()?,
            10008 => {
                world::retire(self.ram, self.body)?;
                return Ok(
                    if self.resistance()? == Resistance::TakesDamage && !self.barrier_proof()? {
                        Normal
                    } else {
                        Ignore
                    },
                );
            }
            10023 | 10027 => {
                self.mark_source()?;
                if self.source::<u32>(world::OWNER)? == self.actor {
                    return Ok(Ignore);
                }
                world::retire(self.ram, self.body)?;
                return Ok(Normal);
            }
            13002 => {
                let bits = self.source::<u16>(184)? | 16;
                self.ram.write(self.body + 184, bytes_of(&bits))?;
            }
            13010 => {
                self.write(PITCH, 0f32)?;
                self.apply_item(self.source(76)?)?;
                return self.react(73);
            }
            13007 => {
                if state & 0x1019480 != 0 {
                    return Ok(Ignore);
                }
                self.mark_source()?;
                return Ok(Normal);
            }
            13004 => {
                self.write(PITCH, 0f32)?;
                if self.character()? == 10 || state & 0x81640 != 0 {
                    return Ok(Ignore);
                }
                if self.host.story_room()
                    && !crate::scenery::hands::catch(self.ram, self.body, self.actor)?
                {
                    return Ok(Ignore);
                }
                actions::set(self.ram, self.actor, 89)?;
                let bits = self.source::<u16>(570)? | 1;
                self.ram.write(self.body + 570, bytes_of(&bits))?;
                return Ok(Reacted);
            }
            _ => {}
        }
        let busy = state & 0x1000400 != 0;
        match code {
            10001
            | 10002
            | 10005
            | 10006
            | 10009..=10011
            | 10015
            | 10018
            | 10022
            | 10030..=10032
            | 10041..=10043
            | 10050
            | 10054
            | 10055
            | 10059
            | 11000
            | 12000
            | 13000..=13003
            | 13005
            | 13006
                if busy =>
            {
                Ok(Ignore)
            }
            10001 => self.caught(),
            10002 => self.hook(state),
            10018 | 10042 | 13002 | 10009 | 10010 | 10030 | 10050 | 10054 => {
                self.blast(code, state)
            }
            10055 | 10005 | 10006 => self.projectile(code),
            10041 => self.trap(state),
            10011 | 10022 | 10059 | 10043 | 13005 => self.barrier(code, state),
            13006 => Ok(if state & AIRBORNE != 0 {
                Ignore
            } else {
                Normal
            }),
            10031 => {
                if self.source::<u32>(576)? == self.actor || self.read::<u8>(914)? & 1 != 0 {
                    return Ok(Ignore);
                }
                self.write(PITCH, 0f32)?;
                Ok(Normal)
            }
            12000 => {
                if self.read::<i16>(1414)? >= 3 {
                    return Ok(Ignore);
                }
                if self.guarding()? {
                    return Ok(Normal);
                }
                self.write(PITCH, 0f32)?;
                self.resisted_damage(self.source(76)?)?;
                self.react(if state & ON_CEILING != 0 { 88 } else { 73 })
            }
            11000 => {
                if state & ON_CEILING != 0 {
                    return Ok(Normal);
                }
                self.write(PITCH, 0f32)?;
                Ok(if self.source::<u32>(SOURCE)? == self.actor {
                    Ignore
                } else {
                    Normal
                })
            }
            13000 | 13001 | 10015 => {
                self.mark_source()?;
                let offset = match code {
                    13000 => 176,
                    13001 => 160,
                    _ => world::OWNER,
                };
                if self.source::<u32>(offset)? == self.actor {
                    return Ok(Ignore);
                }
                match code {
                    13000 => self.ram.write(self.body + 184, bytes_of(&1i16))?,
                    13001 => self.ram.write(self.body + 168, &[1])?,
                    _ => {}
                }
                Ok(Normal)
            }
            10032 | 13003 => {
                self.mark_source()?;
                Ok(Normal)
            }
            _ => Ok(Actor),
        }
    }
}

//! Resolve one incoming collision. Effects that leave the current
//! action running return zero, including a hit absorbed by a guard.
use super::{
    reaction::{self, Hit, Hit::*},
    *,
};
use crate::{
    actors::{actor_damage_category, guard, player::hit::credit, strikes},
    host::op,
    math,
    model::channels,
};
use std::f32::consts::{FRAC_PI_2, PI};

mod special;
use special::Contact;
const HANDLED: u32 = 2;
const DECIDE: u32 = 3;
const SOUND: u32 = 4;
const CANCEL: u32 = 5;
const CONTACT: u32 = 6;
const PUPPET: u32 = 7;
const PAIRED: u32 = 8;
const FLASH: u32 = 9;
const BREATH: u32 = 10;
const TIMED: u32 = 11;

const FINAL_PHASE: u32 = 0;
const REAR: u32 = 1;
const PARRY: u32 = 2;
const ALREADY: u32 = 3;

const FLAGS: u32 = 796;
const STATE: u32 = 800;
const RENDER: u32 = MODEL + 212;
const SERIAL: u32 = 948;
const ATTACHMENT: u32 = 876;
const TARGET: u32 = 1164;
const SOURCE: u32 = 1760;
const REACTION: u32 = 1780;
const COUNT: u32 = 1804;
const PITCH: u32 = MODEL + 128;
const HEADING: u32 = MODEL + 132;
const IN_EVENT: u32 = 0x2000;
const GUARD_FLASH: u32 = 0x800000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    reaction: reaction::Context,
    guard: guard::Setup,
    body: u32,
    paired: u32,
    puppet: u32,
    mission: u32,
    final_phase: u32,
    hook: u32,
    subject: u32,
    value: u32,
}

fn apply_weapon(
    ram: &mut Memory<'_>,
    body: u32,
    swings: Option<&mut [crate::bodies::Swing]>,
) -> Result<()> {
    if ram.read::<u32>(body + 148)? & 0xf0000 != 0 {
        return Ok(());
    }
    let (bit, factor) = match equipment(ram, body)? {
        4 | 6 => (0x800, 1.75),
        7 => (0x100, 0.6),
        _ => return Ok(()),
    };
    if let Some(swings) = swings
        && !crate::bodies::Swing::apply_modifier(swings, body, ram.read(body + 152)?)
    {
        return Ok(());
    }
    flags(ram, body + 148, 0, bit)?;
    let amount = ram.read::<f32>(body + 76)? * factor;
    ram.write(body + 76, bytes_of(&amount))
}

struct Collision<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    actor: u32,
    body: u32,
    scene: Scene,
    output: u32,
}

pub(super) fn process<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, address, event, _]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(address)?;
    let output = address + std::mem::offset_of!(Scene, subject) as u32;
    let body = scene.body;
    let mut hit = Collision {
        host,
        ram,
        actor,
        body,
        scene,
        output,
    };
    match event {
        0 => hit.begin(),
        DECIDE => hit.resolve_guard(),
        SOUND => hit.deflected(scene.subject, scene.value),
        CANCEL => {
            if scene.final_phase == 0 {
                hit.block(86)
            } else {
                Ok(0)
            }
        }
        CONTACT => {
            let next =
                reaction::feedback(hit.ram, actor, body, scene.reaction, scene.value as i32)?;
            hit.respond(next)
        }
        PUPPET => {
            let next = bytemuck::checked::try_cast(scene.subject as i32)
                .map_err(|_| "Invalid RFD puppet reaction")?;
            hit.install(next)
        }
        FLASH => hit.paired_finish(scene.subject),
        TIMED => hit.display(),
        _ => unreachable!(),
    }
}

impl<S> Collision<'_, '_, S> {
    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.actor + offset)
    }
    fn write<T: Pod>(&mut self, offset: u32, value: T) -> Result<()> {
        self.ram.write(self.actor + offset, bytes_of(&value))
    }
    fn change(&mut self, offset: u32, clear: u32, set: u32) -> Result<()> {
        flags(self.ram, self.actor + offset, clear, set)
    }
    fn source<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.body + offset)
    }
    fn event(&mut self, command: u32, subject: u32, value: u32) -> Result<u32> {
        self.ram.write(self.output, bytes_of(&[subject, value]))?;
        Ok(command)
    }
    fn pal(&self) -> bool {
        self.scene.reaction.damage.gauge.flags & 0x8000000 != 0
    }
    fn stamp(&mut self) -> Result<()> {
        self.write(SERIAL, i32::from(self.source::<u16>(152)?))
    }
    fn record(&mut self) -> Result<()> {
        credit::record(
            self.ram,
            self.actor,
            self.body,
            false,
            self.scene.reaction.health,
        )
    }
    fn select(&mut self, id: u32) -> Result<u32> {
        actions::set(self.ram, self.actor, id)?;
        actions::behavior(self.ram, self.actor, 6)?;
        Ok(HANDLED)
    }

    fn begin(&mut self) -> Result<u32> {
        if self.read::<u32>(FLAGS)? & IN_EVENT != 0
            || self.read::<i16>(1412)? > 0
            || self.read::<u32>(STATE)? & 0x88000 != 0
            || self.body == 0
            || self.read::<i8>(138)? == 0
            || self.read::<i32>(SERIAL)? == i32::from(self.source::<u16>(152)?)
        {
            return Ok(0);
        }
        let direct = actor_damage_category(self.source(CATEGORY)?);
        if self.scene.final_phase != 0 {
            if direct && self.source::<u32>(148)? & 0xf0000 != 0x60000 {
                return self.deflect(self.body, FINAL_PHASE);
            }
            return Ok(0);
        }
        if self.read::<i16>(CATEGORY)? == 3400 {
            return if direct { self.strike() } else { self.damage() };
        }
        match self.special()? {
            Contact::Normal => return self.damage(),
            Contact::Reacted => {
                self.record()?;
                if crate::arena::is_player(self.read::<u8>(PLAYER)?) {
                    let instance = self.read(MODEL + 384)?;
                    cloth::enable(
                        self.ram,
                        &mut self.host.rng,
                        self.scene.reaction.damage.cloth,
                        instance,
                        0,
                    )?;
                    self.change(RENDER, 0x80000000, 0)?;
                }
                return Ok(HANDLED);
            }
            Contact::Ignore => return Ok(0),
            Contact::Actor => {}
        }
        if self.read::<u16>(MODEL + 216)? == 103 && self.read::<i32>(792)? == 114 {
            let incoming = self.read::<u32>(144)?;
            if incoming != 0 {
                let [x, _, z] = self.read::<[f32; 3]>(32)?;
                let [sx, _, sz] = self.ram.read::<[f32; 3]>(incoming + 32)?;
                let angle = math::wrap((-(x - sx)).atan2(-(z - sz)) - (self.read::<f32>(52)? + PI));
                if angle.abs() < FRAC_PI_2
                    && self.ram.read::<u32>(incoming + 148)? & 0xf0000 != 0x60000
                {
                    return self.deflect(incoming, REAR);
                }
            }
        }
        self.strike()
    }

    fn strike(&mut self) -> Result<u32> {
        apply_weapon(
            self.ram,
            self.body,
            self.host.actors.swings.as_mut().map(|s| &mut s[..]),
        )?;
        match self.scene.guard.test(self.ram, self.actor, self.body)? {
            Some(guard::DECIDE) => Ok(DECIDE),
            Some(check) => self.guarded(check),
            None => self.resolve_guard(),
        }
    }

    fn resolve_guard(&mut self) -> Result<u32> {
        // A guard held without a weapon may still move and dodge. Keep the
        // original facing, attack category and automatic armor checks.
        if !self.host.tools.tweaks.unarmed_guard
            && self.read::<u32>(824)? & u32::from(crate::Pad::B) != 0
            && self
                .host
                .tools
                .stances
                .get(usize::from(self.read::<u8>(PLAYER)?))
                .is_some_and(|s| s.stowed())
        {
            return self.damage();
        }
        let check =
            self.scene
                .guard
                .resolve(self.ram, &mut self.host.rng, self.actor, self.body)?;
        self.guarded(check)
    }
    fn guarded(&mut self, check: u32) -> Result<u32> {
        if check == guard::MISSED {
            return self.damage();
        }
        self.ram.write(self.body + 906, &[0; 2])?;
        match check {
            guard::PARRIED => self.deflect(self.body, PARRY),
            guard::PARRYING if self.read::<u16>(MODEL + 216)? == 21 => Ok(0),
            guard::PARRYING => self.deflect(self.body, ALREADY),
            guard::BLOCKED | guard::BROKEN => {
                self.change(RENDER, 0, GUARD_FLASH)?;
                self.block(if check == guard::BROKEN { 82 } else { 29 })
            }
            _ => unreachable!(),
        }
    }

    fn deflect(&mut self, foe: u32, why: u32) -> Result<u32> {
        let bits = guard::deflect(self.ram, foe, self.actor)?;
        if bits != 0 {
            credit::apply(self.ram, foe, self.actor, bits, self.scene.reaction.health)?;
            return self.event(SOUND, foe, why);
        }
        self.deflected(foe, why)
    }

    fn deflected(&mut self, foe: u32, why: u32) -> Result<u32> {
        actions::behavior(self.ram, foe, 6)?;
        match why {
            FINAL_PHASE => self.event(CANCEL, self.ram.read(foe + ATTACHMENT)?, foe + MODEL),
            PARRY => {
                let item = if equipment(self.ram, self.actor)? == 3 {
                    0
                } else {
                    self.read(ATTACHMENT)?
                };
                self.event(CANCEL, item, self.actor + MODEL)
            }
            REAR => {
                self.change(RENDER, 0, GUARD_FLASH)?;
                Ok(0)
            }
            ALREADY => Ok(0),
            _ => unreachable!(),
        }
    }

    fn block(&mut self, id: u32) -> Result<u32> {
        self.record()?;
        self.stamp()?;
        let [x, _, z] = self.read::<[f32; 3]>(32)?;
        let [sx, _, sz] = self.source::<[f32; 3]>(32)?;
        self.write(HEADING, math::wrap(math::wrap((x - sx).atan2(z - sz))))?;
        self.select(id)
    }

    fn damage(&mut self) -> Result<u32> {
        let hit = reaction::select(
            self.host,
            self.ram,
            self.actor,
            self.body,
            self.scene.reaction,
        )?;
        self.respond(hit)
    }

    fn display(&mut self) -> Result<u32> {
        self.scene
            .reaction
            .health
            .display(self.ram, self.actor, self.body, true, 0)?;
        Ok(0)
    }

    fn respond(&mut self, hit: Hit) -> Result<u32> {
        match hit {
            Recoil | Spark | ShowHealth => return self.event(CONTACT, 0, hit as u32),
            Ignore => return Ok(0),
            EffectsOnly => {
                if !matches!(self.read::<i16>(CATEGORY)?, 3000..=5099)
                    && self.source::<u32>(148)? & 0x100 != 0
                {
                    return self.event(TIMED, credit::owner(self.ram, self.body)?, 0);
                }
                return self.display();
            }
            _ => {}
        }
        self.record()?;
        if self.source::<u32>(148)? & 0x4000 != 0
            && self.scene.mission & 2 == 0
            && self.read::<f32>(HEALTH)? >= 1.
            && self.ram.read::<i16>(self.scene.puppet)? == 0
        {
            self.ram.write(self.scene.puppet, bytes_of(&1i16))?;
            self.write(156, 1u8)?;
            return self.event(PUPPET, hit as u32, if self.pal() { 400 } else { 480 });
        }
        self.install(hit)
    }

    fn install(&mut self, hit: Hit) -> Result<u32> {
        self.stamp()?;
        match hit {
            PairedAttack => return self.paired_attack(),
            PairedFinish => return self.begin_finish(),
            _ => self.write(PITCH, 0f32)?,
        }
        if matches!(
            hit,
            Flinch | Repeat | Fire | Launch | Spin | Drop | KnockBack
        ) {
            self.write(REACTION, 1u8)?;
        }
        let id = match hit {
            Flinch => 71,
            Defeat => {
                // The low byte of the original 0x100 mask is always zero.
                self.write(REACTION, 0u8)?;
                if crate::arena::is_player(self.read::<u8>(PLAYER)?) {
                    self.write(136, 0u8)?;
                }
                23
            }
            Repeat => {
                let frame = self.read::<i16>(1782)?.wrapping_add(1);
                self.write(1782, frame)?;
                if frame >= 4 || self.read::<f32>(HEALTH)? < 1. {
                    return self.select(73);
                }
                return Ok(HANDLED);
            }
            Fire => 83,
            Prone => 72,
            Launch => 73,
            Spin => 85,
            Drop => {
                self.select(88)?;
                self.change(FLAGS, 0x2000000, 0)?;
                return Ok(HANDLED);
            }
            KnockBack => {
                self.write(COUNT, 0u32)?;
                75
            }
            RepeatKnockBack | ResumeKnockBack => {
                if hit == ResumeKnockBack {
                    self.write(REACTION, 0u8)?;
                }
                self.write(COUNT, self.read::<u32>(COUNT)?.wrapping_add(1))?;
                75
            }
            Wall => 81,
            PairedVictim => return self.paired_victim(),
            Barrier => {
                self.select(68)?;
                let target = self.read::<u32>(TARGET)?;
                if self.ram.read::<i16>(target + CATEGORY)? == 13000 {
                    let owner = self.ram.read::<u32>(target + 176)?;
                    let profile = self.ram.read::<u32>(owner + 816)?;
                    if matches!(self.ram.read::<u8>(profile)?, 31 | 91) {
                        return self.event(BREATH, 0, if self.pal() { 100 } else { 120 });
                    }
                }
                return Ok(HANDLED);
            }
            _ => unreachable!(),
        };
        self.select(id)
    }

    fn idle(&mut self) -> Result<()> {
        self.write(784, self.scene.reaction.idle)?;
        self.write(776, self.scene.reaction.idle)
    }
    fn borrow_bank(&mut self, partner: u32) -> Result<()> {
        let profile = self.ram.read::<u32>(partner + 816)?;
        self.write(820, self.ram.read::<u32>(profile + 28)?)?;
        self.write(SOURCE, partner)
    }
    fn borrow_action(&mut self, partner: u32, id: u32) -> Result<()> {
        self.write(780, actions::handler(self.ram, partner, 20, id)?)?;
        self.write(808, id)
    }
    fn paired_victim(&mut self) -> Result<u32> {
        let holder = self.read(TARGET)?;
        if self.ram.read::<i16>(self.scene.paired)? <= 0 {
            self.change(FLAGS, 0x2000040, 0xa0)?;
            self.borrow_bank(holder)?;
            self.borrow_action(holder, 39)?;
            self.idle()?;
            self.write(762, 0i16)?;
            self.change(RENDER, 0x200000, 0)?;
            strikes::end(self.ram, self.actor)?;
            self.write(764, 0i16)?;
        }
        Ok(HANDLED)
    }

    fn paired_channels(&mut self) -> Result<()> {
        for (slot, index) in [(1, 2), (0, 0)] {
            channels::request(
                self.ram,
                op::PlayChannel,
                [self.actor + MODEL, slot, index, 0],
            )?;
        }
        Ok(())
    }

    fn paired_attack(&mut self) -> Result<u32> {
        let mut partner = self.read::<u32>(TARGET)?;
        let bits = self.source::<u32>(148)?;
        let (attack, victim) = if bits & 1 != 0 {
            (52, 53)
        } else if bits & 0xf0000 != 0 {
            if self.ram.read::<i16>(partner + CATEGORY)? == 13000 {
                partner = self.ram.read(partner + 176)?;
            }
            return self.event(PAIRED, partner, 0);
        } else {
            self.idle()?;
            (38, 39)
        };
        actions::set(self.ram, partner, attack)?;
        actions::behavior(self.ram, partner, 6)?;
        self.write(MODEL + 380, 0u16)?;
        self.change(FLAGS, 0, 0xa0)?;
        self.paired_channels()?;
        self.borrow_bank(partner)?;
        self.write(1781, 0u8)?;
        actions::behavior(self.ram, self.actor, 6)?;
        self.borrow_action(partner, victim)?;
        self.idle()?;
        self.write(762, 0u32)?;
        self.change(FLAGS, 0x2080040, 0)?;
        self.write(SOURCE, self.read::<u32>(TARGET)?)?;
        strikes::end(self.ram, self.actor)?;
        self.change(RENDER, 0x200000, 0)?;
        self.change(STATE, 0, 0x80000)?;
        self.ram.write(
            partner + 1160,
            bytes_of(&[self.actor, self.read::<u32>(TARGET)?]),
        )?;
        flags(self.ram, partner + FLAGS, 64, IN_EVENT)?;
        strikes::end(self.ram, partner)?;
        Ok(HANDLED)
    }
    fn begin_finish(&mut self) -> Result<u32> {
        let finisher = self.read::<u32>(TARGET)?;
        self.ram
            .write(finisher + 1160, bytes_of(&[self.actor, finisher]))?;
        self.ram.write(finisher + 764, bytes_of(&1i16))?;
        flags(self.ram, finisher + FLAGS, 64, 0)?;
        self.event(FLASH, finisher, 0)
    }
    fn paired_finish(&mut self, finisher: u32) -> Result<u32> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.borrow_bank(finisher)?;
        self.write(1160, [self.actor, finisher])?;
        self.write(1781, 0u8)?;
        self.borrow_action(finisher, 53)?;
        self.change(COMBAT, 0, 64)?;
        self.change(STATE, 0, 0x80000)?;
        self.write(762, 0u32)?;
        self.change(FLAGS, 0x2080040, IN_EVENT)?;
        strikes::end(self.ram, self.actor)?;
        self.change(RENDER, 0x200000, 0)?;
        self.idle()?;
        Ok(HANDLED)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn weapon_power_is_shared_by_all_victims_of_one_swing() -> Result<()> {
    let mut bytes = [0; 2048];
    let mut ram = Memory(&mut bytes);
    let mut swings = Default::default();
    let swings: &mut [crate::bodies::Swing; 2] = &mut swings;
    let actor = 100;
    let item = 1200u32;
    ram.write(actor + 876, bytes_of(&item))?;
    for (serial, gear, power) in [(49999u16, 4u16, 17.5f32), (0, 7, 6.)] {
        swings[1].start(actor, serial);
        ram.write(actor + 152, bytes_of(&serial))?;
        ram.write(item + 164, bytes_of(&gear))?;
        ram.write(actor + 76, bytes_of(&10f32))?;
        for _ in 0..3 {
            apply_weapon(&mut ram, actor, Some(swings))?;
            assert_eq!(ram.read::<f32>(actor + 76)?, power);
        }
    }
    Ok(())
}

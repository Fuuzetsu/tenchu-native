//! Boss and duel combat. Most responses use the same range tables and
//! movement commands as guards, but their follow-ups are character specific.
mod attack;
mod decision;
mod follow;
mod travel;
use super::*;
use crate::{host::op, items};
use tenchu_assets::darkness::layout::combat::BossTable::{self, *};

const OPTION: u32 = 1320;
const CHOSEN: u32 = 1322;
const BLOCKED: u32 = 1330;
const BLENDING: u32 = 4;

struct Combat {
    near: f32,
    far: f32,
    pursue: f32,
    jump: bool,
    context: u32,
    defender: u32,
}
type Boss<'a, 'm, S> = Fight<'a, 'm, S, BossTable, Combat>;

fn table(id: u32, opponent: u8, split: bool) -> Result<BossTable> {
    Ok(match id {
        4 => Bs00,
        5 => Bs16,
        6 => Bs17,
        7 => Bs01,
        8..=10 => match opponent {
            26 => Bs02B,
            27 => Bs02C,
            _ => Bs02A,
        },
        11 if opponent == 0 => Bs03A,
        11 => Bs03B,
        12 => Bs04,
        13 => Bs05,
        14 if split => Bs05AlternateB,
        14 => Bs05AlternateA,
        15 if opponent == 0 => Bs06A,
        15 => Bs06B,
        16 => Bs18,
        17 => Bs08A,
        18 => Bs08B,
        19 => Bs10,
        20 => Bs11,
        21 => Bs13,
        22 => Bs19,
        55 => Pl20,
        56 => Pl01,
        57 => Pl02,
        71 => Bs21,
        72 => Bs22,
        _ => return Err(format!("Invalid RFD boss response {id}")),
    })
}

fn combat(kind: BossTable, context: u32, defender: u32) -> Combat {
    let (near, far, pursue, jump) = match kind {
        Bs00 => (300., 1800., 1000., true),
        Bs16 => (300., 800., 250., true),
        Bs17 => (350., 800., 300., true),
        Bs01 => (360., 600., 400., true),
        Bs02A | Bs02B | Bs02C => (360., 450., 340., false),
        Bs03A | Bs03B => (360., 1800., 800., true),
        Bs04 => (600., 1800., 800., false),
        Bs05 | Bs05AlternateA | Bs05AlternateB => (350., 600., 300., true),
        Bs06A | Bs06B => (500., 1800., 1200., false),
        Bs18 => (350., 600., 340., true),
        Bs08A | Bs08B => (350., 1400., 600., true),
        Bs10 => (350., 450., 450., false),
        Bs11 => (600., 2000., 800., false),
        Bs13 => (220., 320., 210., true),
        Bs19 => (300., 600., 400., true),
        Bs21 => (300., 450., 380., true),
        Bs22 => (350., 450., 300., true),
        Pl20 => (260., 800., 260., true),
        Pl01 => (360., 450., 340., true),
        Pl02 => (300., 800., 280., true),
    };
    Combat {
        near,
        far,
        pursue,
        jump,
        context,
        defender,
    }
}

fn prepare(ram: &mut Memory<'_>, a: u32, id: u32, target: u32, context: u32) -> Result<u32> {
    if id == 21 {
        return Ok(1);
    }
    let pending = ram.read::<u32>(context + 64)?;
    ram.write(pending, bytes_of(&a))?;
    if ram.read::<u32>(context + 28)? & 4 != 0 {
        return Ok(0);
    }
    if ram.read::<u32>(target + 800)? & 0x80 != 0 {
        ram.write(a + PHASE, bytes_of(&0u16))?;
        ram.write(a + TIMER, bytes_of(&0i32))?;
        return Ok(0);
    }
    if !matches!(id, 17 | 18) {
        attention::save_visible(ram, a)?;
    }
    Ok(if id == 19 { 2 } else { 1 })
}

impl<S: ReadAt> Host<S> {
    pub(in crate::enemy) fn boss_fight(
        &mut self,
        ram: &mut Memory<'_>,
        [a, id, context, step]: [u32; 4],
    ) -> Result<u32> {
        let target = ram.read::<u32>(a + TARGET)?;
        match step {
            0 => return prepare(ram, a, id, target, context),
            2 => return self.boss_item(ram, a, id, context),
            3 => {
                match id {
                    7 => {
                        ram.write(a + 766, bytes_of(&0i16))?;
                        ram.write(a + PHASE, bytes_of(&10u16))?;
                    }
                    8..=10 => ram.write(a + OPTION, bytes_of(&0i16))?,
                    55..=57 => ram.write(a + PHASE, bytes_of(&35u16))?,
                    _ => {}
                }
                return Ok(0);
            }
            _ => {}
        }
        if id == 21 {
            attention::save_visible(ram, a)?;
        }
        let flags = ram.read::<u32>(a + COMBAT)?;
        if flags & INHIBIT != 0 {
            return Ok(0);
        }
        let pal = ram.read::<u32>(context)? != 0;
        let kind = table(
            id,
            ram.read::<u8>(ram.read::<u32>(target + 816)?)?,
            ram.read::<u32>(context + 60)? != 0,
        )?;
        if !matches!(kind, Bs08A | Bs08B | Bs18 | Bs13) {
            let timeout = if pal && kind != Bs10 { 50 } else { 60 };
            let range = if kind == Bs10 { 500. } else { 1500. };
            let response =
                tactics::react_to_aim(ram, a, &mut self.rng, range, timeout, context, None)?;
            if response == u32::MAX {
                ram.write(context + 36, bytes_of(&2u32))?;
            }
            if response != 0 {
                return Ok(0);
            }
        }
        let mut fight = Boss {
            kind,
            ranges: combat(kind, context, ram.read(target + 800)?),
            actor: a,
            target,
            combat: flags,
            pal,
            weights: pod_read_unaligned(self.files.bosses.get(kind)),
            flags: ram.read(a + 796)?,
            distance: ram.read(a + DISTANCE)?,
            phase: ram.read(a + PHASE)?,
            timer: ram.read(a + TIMER)?,
            input: ram.read(a + INPUT)?,
            queued: ram.read(a + QUEUE)?,
            variant: ram.read(a + 766)?,
            buttons: 0,
            game: self,
            ram,
        };
        fight.decide()?;
        fight.apply()
    }

    fn boss_item(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        id: u32,
        context: u32,
    ) -> Result<u32> {
        let item = ram.read::<u32>(context + 52)?;
        if item & 0x100 != 0 {
            if matches!(id, 8..=10) {
                flags(ram, actor + 796, 0x2000, 0)?;
            }
            flags(ram, actor + COMBAT, INHIBIT, 0)?;
        }
        let code = items::BASE as u32 + (item & 255);
        ram.write(actor + 934, bytes_of(&(code as i16)))?;
        if id == 7 {
            self.discard_boss_item(ram, actor, code)?;
        }
        items::bridge::request(
            &mut self.tools,
            ram,
            op::AddItem,
            [actor + items::BAG, code, 1, 0],
        )
    }

    fn discard_boss_item(&mut self, ram: &mut Memory<'_>, a: u32, code: u32) -> Result<()> {
        items::bridge::request(
            &mut self.tools,
            ram,
            op::DiscardItem,
            [a + items::BAG, code, 0, 0],
        )?;
        Ok(())
    }
}

impl<S: ReadAt> Boss<'_, '_, S> {
    fn discard(&mut self, index: u32) -> Result<()> {
        self.game
            .discard_boss_item(self.ram, self.actor, items::BASE as u32 + index)
    }

    fn item(&mut self, index: u32) -> Result<()> {
        self.ram.write(self.ranges.context + 52, bytes_of(&index))
    }

    fn voice(&mut self, id: u32) -> Result<()> {
        self.ram.write(self.ranges.context + 36, bytes_of(&id))
    }

    fn tactic(&mut self, slot: usize) -> Result<i32> {
        self.select_range(slot, self.ranges.near, self.ranges.far)
    }
    fn sidestep(&mut self) {
        self.input = tactics::sidestep(&mut self.game.rng);
        self.phase = 30;
        self.timer = if matches!(self.kind, Bs02A | Bs02B | Bs02C) && self.pal {
            100
        } else {
            120
        };
    }
    fn darken(&mut self) -> Result<()> {
        self.ram.write(self.actor + 324, bytes_of(&0f32))
    }
}

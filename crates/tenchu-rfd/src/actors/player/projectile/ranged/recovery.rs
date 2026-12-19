//! Drinking and releasing the bottle are two different frame checks.
//! Food ends at the bite without handing the item to the throw routine.
use super::*;
use crate::actors::{effects, health::Queue};

const USING: u32 = 0x100000;
const AMOUNT: u32 = WORK + 40;
const STATUS: u32 = 914;
const STRENGTH: u32 = 904;
const GOLD: u32 = 1242;
const HEAL: u32 = 71;
const VIOLET: u32 = 72;
const RED: u32 = 73;
const GOLDEN: u32 = 74;
const DRINK: u32 = 75;

impl Player<'_, '_> {
    fn eat(&mut self, item: u32, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(CLIP, 53i16)?;
                self.write(ITEM, item as u16)?;
                self.write(AMOUNT, if item == 46 { 50f32 } else { 30. })?;
                self.write(STATE, USING)?;
                self.play(53, 0)?;
                let action: Throw = self.ram.read(self.scene.args[2])?;
                self.hold_projectile(&action, item, 0)?;
                self.write(
                    RELEASE,
                    if self.throw_model(53)? == 6 {
                        82u16
                    } else {
                        90
                    },
                )?;
                self.phase(1)?;
                return Ok(0);
            }
            1 if resume == HEAL => {
                self.change(STATE, USING, 0)?;
                world::retire_held(self.ram, self.actor)?;
                self.phase(2)?;
            }
            1 if self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) => {
                let queue: Queue = self.ram.read(self.scene.args[0])?;
                let amount = self.read(AMOUNT)?;
                queue.restore(self.ram, self.actor, amount)?;
                return Ok(HEAL);
            }
            1 | 2 => {}
            _ => return Ok(0),
        }
        if self.has(FLAGS, ENDED)? {
            self.finish(41)?;
        }
        Ok(0)
    }

    fn prepare_potion(&mut self, item: u32) -> Result<()> {
        self.write(STATE, USING)?;
        self.write(CLIP, 53i16)?;
        self.write(ITEM, item as u16)?;
        let ayame = self.throw_model(53)? == 6;
        self.write(RELEASE, if ayame { 133u16 } else { 111 })?;
        self.write(SHOW, if ayame { 82i16 } else { 63 })?;
        self.write(AIM_TIME, 0i32)?;
        self.write(LANDING, 41u8)
    }

    fn boost(&mut self, gold: bool, held: bool, queue: &Queue) -> Result<u32> {
        let mask = if gold { 2 } else { 4 };
        self.write(STATUS, self.read::<u8>(STATUS)? | mask)?;
        if gold {
            self.write(84, self.read::<f32>(72)?)?;
            self.write(72, 1f32)?;
            queue.change(self.ram, self.actor)?;
        } else {
            self.change(STATE, USING, 0)?;
        }
        if !held {
            return Ok(0);
        }
        self.held_flags(0, world::CONSUMED)?;
        let (time, aura) = if gold { (GOLD, 1236) } else { (STRENGTH, 896) };
        if self.read::<i16>(time)? < 3 {
            self.write(aura, 0u32)?;
        }
        self.write(time, if self.scene.pal != 0 { 750i16 } else { 900 })?;
        Ok(if gold { GOLDEN } else { RED })
    }

    fn drink(
        &mut self,
        item: u32,
        resume: u32,
        wounds: &mut [crate::wounds::Wound; 2],
    ) -> Result<u32> {
        let held = self.read::<u32>(HELD_ITEM)? != 0;
        let queue: Queue = self.ram.read(self.scene.args[0])?;
        match item {
            3 => {
                if resume == 0 {
                    queue.restore(self.ram, self.actor, 10000.)?;
                    if let Some(wound) = wounds.get_mut(usize::from(self.read::<u8>(915)?)) {
                        wound.heal(true);
                    }
                    return Ok(HEAL);
                }
                if held {
                    self.held_flags(0, world::CONSUMED)?;
                }
            }
            4 => {
                if resume == 0 {
                    effects::clear(self.ram, self.actor, queue.status)?;
                    self.change(STATE, USING, 0)?;
                    if held {
                        return Ok(VIOLET);
                    }
                } else if resume == VIOLET {
                    self.held_flags(0, world::CONSUMED)?;
                }
            }
            14 | 58 if resume == 0 => {
                let effect = self.boost(item == 58, held, &queue)?;
                if effect != 0 {
                    return Ok(effect);
                }
            }
            _ => {}
        }
        if matches!(item, 3 | 58) {
            self.change(STATE, USING, 0)?;
        }
        self.write(AIM_TIME, 1i32)?;
        Ok(if matches!(item, 4 | 14) { DRINK } else { 0 })
    }

    pub(in crate::actors::player) fn recovery(
        &mut self,
        resume: u32,
        wounds: &mut [crate::wounds::Wound; 2],
    ) -> Result<u32> {
        let item = self.scene.args[1];
        if matches!(item, 46 | 48) {
            return self.eat(item, resume);
        }
        if matches!(resume, SOUND | PLAY) {
            return self.hand_item(true, resume);
        }
        match self.read::<i16>(PHASE)? {
            0 => self.prepare_potion(item)?,
            1 | 2
                if self.read::<i32>(FRAME)? >= i32::from(self.read::<i16>(SHOW)?)
                    && self.read::<i32>(AIM_TIME)? == 0 =>
            {
                let next = self.drink(item, resume, wounds)?;
                if next != 0 {
                    return Ok(next);
                }
            }
            _ => {}
        }
        self.hand_item(true, 0)
    }
}

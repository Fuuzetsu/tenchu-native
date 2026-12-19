//! Guards use the same items for a timed defeat and EM04's blast rush.
//! Self damage records the guard as the source but credits its target.
use super::*;
use crate::{
    actors::{damage, health},
    host::Host,
    items::{spawn::Factory, world},
};

const FRAME: u32 = MODEL + 96;
const ACTION_ITEM: u32 = 1392;
const OTHER_ITEM: u32 = 804;
const DELAY: u32 = 1212;
const ATTACHMENT: u32 = 876;
const COMBAT: u32 = 1228;
const ENEMY: u32 = 1268;
const SPEED: u32 = 892;
const TIMER: u32 = sequence::COUNTERS + 4;
const STEP: u32 = TIMER + 2;
const CUT: u32 = 151;
const LARGE_BLAST: u32 = 152;
pub(super) const BLAST: u32 = 153;

fn weapon(ram: &Memory<'_>, actor: u32) -> Result<u16> {
    ram.read(ram.read::<u32>(actor + ATTACHMENT)? + 164)
}

pub(super) fn hurt<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    item: bool,
) -> Result<()> {
    ram.write(actor + WORK + 16, bytes_of(&actor))?;
    ram.write(actor + 148, &[0; 4])?;
    ram.write(actor + 76, bytes_of(&1000f32))?;
    let enemy = ram.read(actor + ENEMY)?;
    damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, enemy, 1000f32.to_bits(), scene.args[1]],
    )?;
    let queue: health::Queue = ram.read(scene.args[2])?;
    let show = item || ram.read::<u8>(actor + 1366)? & 3 != 0;
    queue.display(ram, actor, 0, false, u32::from(show))
}

pub(super) fn prepare<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    service: u32,
    scene: &Scene,
) -> Result<()> {
    let phase = ram.read::<i16>(actor + PHASE)?;
    if !(1..=3).contains(&phase) {
        return Ok(());
    }
    let frame = ram.read::<i32>(actor + FRAME)?;
    if frame < i32::from(ram.read::<i16>(actor + DELAY)?) {
        return Ok(());
    }
    if service == op::GuardSelfHit {
        if phase == 1 {
            hurt(host, ram, actor, scene, false)?;
            let effect = match weapon(ram, actor)? {
                12 | 15 => {
                    ram.write(actor + DELAY, bytes_of(&150i16))?;
                    8i16
                }
                17 => {
                    ram.write(actor + DELAY, bytes_of(&156i16))?;
                    10
                }
                _ => 0,
            };
            ram.write(actor + FRAMES, bytes_of(&effect))?;
            ram.write(actor + PHASE, bytes_of(&2i16))?;
        }
        return Ok(());
    }
    let factory: Factory = ram.read(ram.read(scene.args[0])?)?;
    if phase == 1 {
        ram.write(actor + ACTION_ITEM, &[0; 4])?;
        let item = factory.spawn(ram, actor, 10003, 0)?;
        ram.write(actor + ACTION_ITEM, bytes_of(&item))?;
        if item != 0 {
            flags(ram, item + world::FLAGS, 0, world::CONSUMED)?;
        }
        ram.write(actor + DELAY, bytes_of(&135i16))?;
        ram.write(actor + PHASE, bytes_of(&2i16))?;
        if frame < 135 {
            return Ok(());
        }
    }
    if phase <= 2 {
        factory.drop_held(ram, &mut host.rng, ram.read(actor + ACTION_ITEM)?)?;
        ram.write(actor + DELAY, bytes_of(&180i16))?;
        ram.write(actor + PHASE, bytes_of(&3i16))?;
        if frame < 180 {
            return Ok(());
        }
    }
    hurt(host, ram, actor, scene, true)?;
    ram.write(actor + PHASE, bytes_of(&4i16))
}

impl Player<'_, '_> {
    fn give_blast_items(&mut self, twin: bool) -> Result<()> {
        let factory: Factory = self.ram.read(self.ram.read(self.scene.args[0])?)?;
        self.write(ACTION_ITEM, 0u32)?;
        if twin {
            self.write(OTHER_ITEM, 0u32)?;
        }
        let item = factory.spawn(self.ram, self.actor, 10009, 11)?;
        self.write(ACTION_ITEM, item)?;
        if twin {
            let other = factory.spawn(self.ram, self.actor, 10009, 11)?;
            self.write(OTHER_ITEM, other)?;
            if other != 0 {
                self.ram.write(other + world::JOINT, bytes_of(&5i16))?;
            }
        }
        Ok(())
    }

    fn retire_blast_items(&mut self) -> Result<()> {
        let first = self.read::<u32>(ACTION_ITEM)?;
        if first != 0 {
            world::retire(self.ram, first)?;
            self.write(ACTION_ITEM, 0u32)?;
        }
        world::retire_held(self.ram, self.actor)
    }

    fn guard_start(&mut self, service: u32) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.play(224, 8)?;
        self.change(MOTION, 0, 1)?;
        let (index, delay) = match service {
            op::GuardSelfHit => match weapon(self.ram, self.actor)? {
                24 => (1, 88i16),
                17 | 21 => (2, 75),
                0 => (3, 120),
                _ => (0, 110),
            },
            op::GuardItemDefeat => (4, 51),
            _ if self.read::<u16>(MODEL + 216)? == 43 => (6, 65),
            _ => (5, 52),
        };
        let tracks = self.ram.read::<u32>(self.scene.args[0] + 4)?;
        self.write(EVENTS, self.ram.read::<u32>(tracks + 4 * index)?)?;
        self.write(DELAY, delay)?;
        actions::start(self.ram, self.actor)?;
        if service == op::GuardItemDefeat {
            self.write(ACTION_ITEM, 0u32)?;
        }
        self.phase(1)
    }

    fn guard_fuse(&mut self, phase: i16, frame: i32) -> Result<()> {
        if phase == 1 && frame >= i32::from(self.read::<i16>(DELAY)?) {
            self.give_blast_items(false)?;
            self.write(
                DELAY,
                if self.read::<u16>(MODEL + 216)? == 43 {
                    170i16
                } else {
                    150
                },
            )?;
            self.phase(2)?;
        }
        if phase <= 2 && frame >= i32::from(self.read::<i16>(DELAY)?) {
            self.retire_blast_items()?;
            self.write(
                DELAY,
                if self.read::<u16>(MODEL + 216)? == 43 {
                    180i16
                } else {
                    150
                },
            )?;
            self.phase(3)?;
        }
        Ok(())
    }

    pub(super) fn guard_defeat(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.guard_start(service)?;
            return Ok(0);
        }
        if !((1..=3).contains(&phase) || service == op::GuardItemDefeat && phase == 4) {
            return Ok(0);
        }
        let blast = service == op::GuardBlastDefeat;
        if resume != PLAY {
            let frame = self.read::<i32>(FRAME)?;
            if blast {
                self.guard_fuse(phase, frame)?;
            } else if service == op::GuardSelfHit
                && phase == 2
                && frame >= i32::from(self.read::<i16>(DELAY)?)
            {
                if resume == 0 && self.read::<i16>(FRAMES)? != 0 {
                    let yaw = self.read::<f32>(HEADING)?;
                    let cut = [-yaw.sin(), 0., -yaw.cos(), 0.];
                    self.ram.write(
                        self.world + std::mem::offset_of!(Scene, point) as u32,
                        bytes_of(&cut),
                    )?;
                    return Ok(CUT);
                }
                self.phase(3)?;
            }
            return self.events(self.read(EVENTS)?);
        }
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            2.,
            0.7,
            self.scene.pal != 0,
        )? != 0
        {
            if blast {
                return Ok(BLAST);
            }
            actions::finish(self.ram, self.actor)?;
            self.write(STATE, 0x80u32)?;
            self.action(24)?;
        }
        Ok(0)
    }

    fn em04_prepare(&mut self, blast: bool) -> Result<()> {
        self.change(STATE, 0, 0x100)?;
        self.change(FLAGS, 0, 32)?;
        self.change(COMBAT, 0, 0x10000)?;
        self.write(TIMER, [0i16; 2])?;
        self.write(FRAMES, 0i16)?;
        self.write(SPEED, if blast { 7f32 } else { 25. })?;
        if blast {
            self.change(MOTION, 1, 0)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(if blast { 191 } else { 121 }, 6)?;
        if blast {
            self.give_blast_items(true)?;
        }
        self.phase(1)
    }

    pub(super) fn em04_rush(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=3).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.em04_prepare(false)?;
        }
        if phase <= 1 {
            target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(122, 0)?;
            self.phase(2)?;
        }
        if phase <= 2 {
            if resume == 0 {
                return self.motion_events(14);
            }
            let speed = self.read::<f32>(SPEED)?;
            self.slide_forward(speed)?;
            self.write(SPEED, speed * 0.9)?;
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(123, 0)?;
            self.phase(3)?;
        }
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, 0x10000, 0)?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(52)?;
        }
        Ok(0)
    }

    fn blast_transition(&mut self) -> Result<Option<u32>> {
        let pal = self.scene.pal != 0;
        let mask = if target::player(self.ram, self.actor)? {
            target::request(
                self.ram,
                self.bodies,
                op::StickTurn,
                [self.actor, 0.05235988f32.to_bits(), 0, 0],
            )?;
            0x3000000
        } else {
            target::turn_toward(self.ram, self.actor, pal)?;
            0x1000000
        };
        self.slide_forward(self.read(SPEED)?)?;
        if self.has(FLAGS, 0x8000)? {
            let blocked = self.read::<i16>(STEP)?.wrapping_add(1);
            self.write(STEP, blocked)?;
            if blocked > if pal { 8 } else { 10 } {
                return Ok(Some(3));
            }
        }
        if self.has(COMBAT, mask)? {
            return Ok(Some(3));
        }
        let timer = self.read::<i16>(TIMER)?.wrapping_add(1);
        self.write(TIMER, timer)?;
        Ok((timer >= if pal { 100 } else { 120 }).then_some(4))
    }

    pub(super) fn blast_rush(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 3 {
            self.phase(4)?;
            return Ok(0);
        }
        if !(0..=2).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.em04_prepare(true)?;
        }
        if phase <= 1 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(192, 3)?;
            self.phase(2)?;
        }
        if resume == LARGE_BLAST {
            self.phase(self.scene.args[0] as i16)?;
            return Ok(0);
        }
        let Some(next) = self.blast_transition()? else {
            return Ok(0);
        };
        self.retire_blast_items()?;
        self.call_out(LARGE_BLAST, next)
    }
}

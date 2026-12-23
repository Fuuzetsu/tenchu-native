//! Local enemy AI and recorded actors share area checks and the final pose.
//! Only the normal callback advances the actor or consumes an input.
mod movement;
use super::{area, attention};
use crate::{
    actors::{flags, player::controls, shape, visibility},
    effects::transitions,
    host::{Host, Memory},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const REMOVE: u32 = 1;
const AREA: u32 = 2;
const TIMERS: u32 = 3;
const STAGE: u32 = 4;
const DAMAGE: u32 = 5;
const EFFECT: u32 = 6;
const ITEM: u32 = 7;
const EXIT: u32 = 8;
const MANUAL: u32 = 9;
const BEHAVIOR: u32 = 10;
const VOICE: u32 = 11;
const ACTIONS: u32 = 12;
const AMBIENT: u32 = 13;
const FALL: u32 = 14;
const TERRAIN: u32 = 15;
const SIGHT: u32 = 16;
const DRAW: u32 = 17;
const REPLAY: u32 = 18;
const ANIMATE: u32 = 19;

const POSITION: u32 = 32;
const MODEL: u32 = 160;
const MODEL_ID: u32 = 376;
const STAGE_POS: u32 = 600;
const MOVEMENT: u32 = 632;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const ACTION: u32 = 808;
const ALERT: u32 = 1224;
const COMBAT: u32 = 1228;
const TARGET: u32 = 1268;
const DISTANCE: u32 = 1304;
const REMOVE_REQUEST: u32 = 1347;
const VISIBLE: u32 = 0x80000000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    players: [u32; 2],
    stage: u32,
    mission: u32,
    locks: u32,
    frame: u32,
    demo: u32,
    shutdown: u32,
    split: u32,
    pal: u32,
    level: i32,
    mode: i32,
    manual: [u32; 3],
    playback: u32,
    remote: u32,
    redraw: u32,
    reaction: u32,
    types: u32,
    status: u32,
    index: u32,
}

struct Tick<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    actor: u32,
    scene: Scene,
    world: u32,
}

impl<S> Host<S> {
    pub(super) fn enemy_tick(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, world, resume, reply]: [u32; 4],
    ) -> Result<u32> {
        let scene = ram.read(world)?;
        Tick {
            host: self,
            ram,
            actor,
            scene,
            world,
        }
        .advance(resume, reply)
    }
}

impl<S> Tick<'_, '_, S> {
    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.actor + offset)
    }
    fn write<T: Pod>(&mut self, offset: u32, value: T) -> Result<()> {
        self.ram.write(self.actor + offset, bytes_of(&value))
    }
    fn change(&mut self, offset: u32, clear: u32, set: u32) -> Result<()> {
        flags(self.ram, self.actor + offset, clear, set)
    }
    fn event(&self) -> Result<bool> {
        Ok(self.ram.read::<u32>(self.scene.mission)? & 1 != 0)
    }
    fn in_range(&self, limit: f32, alert: bool) -> Result<bool> {
        Ok(area::in_range(
            self.read(DISTANCE)?,
            limit,
            self.read::<u16>(1302)? != 0,
            self.read::<u16>(ALERT)? != 0,
            alert,
            self.host.tools.tweaks.keep_active,
        ))
    }

    fn advance(&mut self, resume: u32, reply: u32) -> Result<u32> {
        match resume {
            0 if self.scene.redraw != 0 => Ok(AREA),
            0 if self.ram.read::<u32>(self.scene.demo)? & 1 != 0 => Ok(0),
            0 if self.scene.shutdown != 0 || self.read::<u8>(REMOVE_REQUEST)? != 0 => Ok(REMOVE),
            REMOVE if self.scene.shutdown != 0 || reply != 0 => Ok(0),
            0 | REMOVE => {
                if self.scene.remote == 0 {
                    self.distances()?;
                }
                Ok(AREA)
            }
            AREA if self.scene.redraw != 0 => {
                if self.scene.remote == 0
                    && self.scene.level != 3
                    && self.host.tasks.gameplay_suspended()
                {
                    return Ok(0);
                }
                Ok(if self.in_range(3500., false)? {
                    DRAW
                } else {
                    0
                })
            }
            AREA if self.scene.remote != 0 => Ok(if self.scene.playback != 0 {
                REPLAY
            } else {
                ANIMATE
            }),
            REPLAY => Ok(ANIMATE),
            ANIMATE => {
                shape::update(self.ram, self.actor)?;
                self.pose()
            }
            AREA => {
                if self.ram.read::<u32>(self.scene.demo)? & 1 != 0 {
                    return Ok(0);
                }
                controls::recharge(self.ram, self.actor, self.scene.pal != 0)?;
                controls::advance_b(self.ram, self.actor, self.scene.pal != 0)?;
                self.write(MOVEMENT, [0f32; 4])?;
                Ok(TIMERS)
            }
            TIMERS if self.scene.remote != 0 => Ok(0),
            TIMERS => {
                self.write(616, self.read::<[f32; 4]>(STAGE_POS)?)?;
                if self.host.tools.tweaks.stealth {
                    self.forget()?;
                }
                attention::remember(self.ram, self.actor)?;
                Ok(STAGE)
            }
            STAGE if reply == 0 => Ok(DAMAGE),
            DAMAGE if reply == 0 => Ok(EFFECT),
            EFFECT if reply == 0 => Ok(ITEM),
            STAGE | DAMAGE | EFFECT | ITEM => self.react(resume, reply),
            EXIT => self.decide(),
            BEHAVIOR => {
                if self.scene.reaction == 0
                    && !matches!(self.read::<i32>(ACTION)?, 76 | 77)
                    && !self.host.tools.tweaks.stealth
                    && self.host.hear(
                        self.ram,
                        self.actor,
                        self.scene.stage,
                        self.scene.pal != 0,
                    )? == 2
                {
                    return Ok(VOICE);
                }
                self.input()
            }
            VOICE => self.input(),
            MANUAL => Ok(ACTIONS),
            ACTIONS => self.movement(),
            AMBIENT => {
                self.change(COMBAT, 0x3101000, 0)?;
                if self.in_range(1000., false)? {
                    self.host
                        .bodies
                        .resolve(self.ram, self.actor, false, self.scene.split != 0)?;
                }
                Ok(FALL)
            }
            FALL => self.fall(),
            TERRAIN => self.observe(),
            SIGHT => {
                self.change(COMBAT, VISIBLE, if reply == 0 { 0 } else { VISIBLE })?;
                self.pose()
            }
            DRAW if self.scene.redraw != 0 => Ok(0),
            DRAW => self.finish(),
            _ => Err("Invalid RFD enemy callback".into()),
        }
    }

    fn forget(&mut self) -> Result<()> {
        let alert = self.read::<u16>(ALERT)?;
        if alert < 16 && self.read::<u32>(FLAGS)? & 0x2000 == 0 {
            self.change(COMBAT, VISIBLE | 0x100 | 0x1000000, 0)?;
            if alert != 0 {
                self.write(ALERT, 0u16)?;
                self.write(1276, 0u16)?;
                self.write(1280, 0i32)?;
            }
        }
        Ok(())
    }

    fn react(&mut self, resume: u32, reply: u32) -> Result<u32> {
        if resume == DAMAGE {
            let hit = self.read(1336)?;
            flags(self.ram, self.scene.stage + 0x290, 0, hit)?;
            let alert = self.read::<u16>(ALERT)?;
            if alert & 2 != 0 {
                self.write(1280, 0i32)?;
            } else if alert & 8 == 0 {
                self.write(ALERT, 2u16)?;
                self.write(1280, 0i32)?;
                self.write(1276, 0u16)?;
            }
        }
        if reply != 0 {
            if self.read::<u16>(MODEL_ID)? == 71 {
                self.ram.write(self.scene.stage + 0x2d0, &[0; 2])?;
                self.write(REMOVE_REQUEST, 1u8)?;
                transitions::cloud(self.host, self.ram, self.ram.read(self.actor + POSITION)?)?;
                return Ok(0);
            }
            self.scene.reaction = reply;
            self.ram.write(
                self.world + std::mem::offset_of!(Scene, reaction) as u32,
                bytes_of(&reply),
            )?;
        }
        if reply & 8 == 0 && (reply != 0 || matches!(self.read::<i32>(ACTION)?, 53 | 76 | 77 | 87))
        {
            return Ok(EXIT);
        }
        self.decide()
    }
    fn clear(&mut self) -> Result<()> {
        self.write(1668, 0u32)?;
        self.write(1196, 0u32)?;
        self.write(824, 0u32)
    }
    fn decide(&mut self) -> Result<u32> {
        if self.event()? {
            return self.movement();
        }
        self.clear()?;
        if self.scene.mode > 1 {
            self.write(824, self.scene.manual)?;
            return Ok(MANUAL);
        }
        if !self.in_range(3500., true)? {
            return Ok(ACTIONS);
        }
        if self.ram.read::<u8>(self.scene.stage + 0x2d9)? & 1 == 0 {
            return Ok(BEHAVIOR);
        }
        self.input()
    }
    fn input(&mut self) -> Result<u32> {
        if self.ram.read::<u32>(self.scene.locks)? & 4 != 0 {
            self.clear()?;
            self.write(1292, 0u32)?;
        }
        self.write(828, [self.read::<u32>(824)?; 2])?;
        if self.scene.reaction == 0
            && controls::enemy(self.ram, self.actor)? != 0
            && self.host.tools.tweaks.executions.chance != 0
            && matches!(self.read::<u32>(ACTION)?, 57..=59)
            && self.scene.playback == 0
            && self.scene.remote == 0
            && self.scene.shutdown == 0
            && self.ram.read::<u32>(self.scene.locks)? & 4 == 0
            && self.ram.read::<u8>(self.scene.stage + 0x2d9)? & 1 == 0
        {
            let victim = self.read::<u32>(TARGET)?;
            if victim != 0
                && (self.scene.players.contains(&victim)
                    || self.host.tools.arena.is_some()
                        && self.host.bodies.roster().0.contains(&victim))
            {
                crate::actors::stealth::attempt::execute(
                    self.host,
                    self.ram,
                    self.actor,
                    victim,
                    [self.scene.types, self.scene.status, self.scene.index],
                )?;
            }
        }
        Ok(ACTIONS)
    }
}

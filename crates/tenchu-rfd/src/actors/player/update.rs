//! The normal, passage and revival players share a stage task. A change
//! of task during an action only changes the path on the following tick.
use super::{CAMERA, FLAGS, LOCK, MODEL, STATE, actions, controls, flags, strikes};
use crate::{
    host::Memory,
    lighting::bank::Bank,
    model::{Rig, motion},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const STAGE: u32 = 0;
const CRAWL: u32 = 1;
const REVIVE: u32 = 2;

const PAD: u32 = 1;
const AMBIENT: u32 = 2;
const TIMERS: u32 = 3;
const RESPONSE: u32 = 4;
const DAMAGE: u32 = 5;
const EFFECT: u32 = 6;
const ITEM: u32 = 7;
const CLASH: u32 = 8;
const DIRECTION: u32 = 9;
const EXIT: u32 = 10;
const LOCK_ON: u32 = 11;
const ACTIONS: u32 = 12;
const REVIVAL: u32 = 13;
const FALL: u32 = 14;
const TERRAIN: u32 = 15;
const LIGHTS: u32 = 16;
const DRAW: u32 = 17;
const HIGHLIGHT: u32 = 18;
const AREA: u32 = 19;
const SAVE: u32 = 20;

const CENTER: u32 = 600;
const PREVIOUS: u32 = 616;
const MOVEMENT: u32 = 632;
const COMBAT: u32 = 1228;
const POSITION: u32 = MODEL + 112;
const VIEW: u32 = 1188;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    mode: u32,
    redraw: u32,
    pal: u32,
    game: u32,
    stage: i32,
    mission: u32,
    normal: [u32; 2],
    event: u32,
    meters: [u32; 3],
    resources: [u32; 2],
    split: u32,
}

struct Tick<'a, 'm> {
    ram: &'a mut Memory<'m>,
    lights: &'a Bank,
    bodies: &'a crate::bodies::Contacts,
    rig: &'a Rig,
    scene: Scene,
    actor: u32,
}

pub(crate) fn step(
    ram: &mut Memory<'_>,
    rig: &Rig,
    lights: &Bank,
    bodies: &crate::bodies::Contacts,
    tools: &mut crate::tools::Tools,
    unarmed: bool,
    [actor, world, resume, reply]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(world)?;
    if resume == PAD
        && tools.tweaks.sheathing.enabled
        && scene.mode == STAGE
        && scene.game == 3
        && scene.redraw == 0
        && ram.read::<u32>(scene.mission)? & 1 == 0
    {
        tools.stow_input(ram, actor, scene.pal != 0, unarmed)?;
    }
    if resume == FALL
        && unarmed
        && tools.tweaks.sheathing.enabled
        && ram.read::<u32>(actor + 832)? & super::X != 0
        && !matches!(ram.read::<u32>(actor + 808)?, 57 | 58 | 60)
        && let Some(stance) = tools
            .stances
            .get_mut(usize::from(ram.read::<u8>(actor + 915)?))
    {
        stance.draw();
    }
    if resume == TIMERS && tools.tweaks.bleeding.enabled && scene.redraw == 0 && scene.game == 3 {
        let player = usize::from(ram.read::<u8>(actor + 915)?);
        if let Some(wound) = tools.wounds.get_mut(player) {
            if scene.mode == REVIVE {
                wound.heal(false);
            } else if scene.mode == STAGE && ram.read::<u32>(scene.mission)? & 1 == 0 {
                wound.advance(
                    ram,
                    actor,
                    scene.meters,
                    scene.pal != 0,
                    tools.tweaks.god_mode,
                )?;
            }
        }
    }
    Tick {
        ram,
        actor,
        rig,
        scene,
        lights,
        bodies,
    }
    .advance(resume, reply)
}

impl Tick<'_, '_> {
    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.actor + offset)
    }
    fn write<T: Pod>(&mut self, offset: u32, v: T) -> Result<()> {
        self.ram.write(self.actor + offset, bytes_of(&v))
    }
    fn has(&self, offset: u32, mask: u32) -> Result<bool> {
        Ok(self.read::<u32>(offset)? & mask != 0)
    }
    fn change(&mut self, offset: u32, clear: u32, set: u32) -> Result<()> {
        flags(self.ram, self.actor + offset, clear, set)
    }

    fn advance(&mut self, resume: u32, reply: u32) -> Result<u32> {
        match resume {
            0 if self.scene.redraw != 0 => self.draw(),
            0 if self.scene.mode == REVIVE => self.prepare(),
            0 => {
                if self.scene.mode == STAGE {
                    self.request_mode_action()?;
                }
                Ok(PAD)
            }
            PAD if self.scene.mode == STAGE => self.stage_start(),
            PAD | AMBIENT => self.prepare(),
            TIMERS => match self.scene.mode {
                CRAWL => Ok(ITEM),
                REVIVE => Ok(REVIVAL),
                _ => {
                    self.drain()?;
                    Ok(RESPONSE)
                }
            },
            ITEM if self.scene.mode == CRAWL => {
                self.drain()?;
                Ok(ACTIONS)
            }
            RESPONSE..=DIRECTION => self.react(resume, reply),
            EXIT => self.lock(),
            LOCK_ON | ACTIONS => {
                crate::actors::shape::update(self.ram, self.actor)?;
                if self.scene.mode == STAGE {
                    self.change(COMBAT, 0x100000, 0)?;
                }
                self.bodies
                    .resolve(self.ram, self.actor, true, self.scene.split != 0)?;
                if self.scene.mode == STAGE {
                    Ok(FALL)
                } else {
                    self.move_player()
                }
            }
            FALL => self.move_player(),
            TERRAIN | REVIVAL => self.draw(),
            LIGHTS => Ok(
                if self.scene.mode == STAGE && self.has(MODEL + 76, 0x20000)? {
                    HIGHLIGHT
                } else {
                    DRAW
                },
            ),
            DRAW | HIGHLIGHT => self.after_draw(),
            AREA => self.after_stage(),
            _ => Err("Invalid RFD player update".into()),
        }
    }

    fn request_mode_action(&mut self) -> Result<()> {
        if self.scene.game == 12 {
            self.write(760, self.read::<u16>(760)? | 65)?;
        }
        Ok(())
    }

    fn stage_start(&mut self) -> Result<u32> {
        match self.scene.stage {
            26 | 27 => self.write(MODEL + 380, [0u8; 2])?,
            10..=15 => {
                if !self.has(STATE, 0x8000)? {
                    return Ok(AMBIENT);
                }
            }
            22 => {
                let drain = if self.scene.pal != 0 {
                    0.00333f32
                } else {
                    0.00277
                };
                let health = self.read::<f32>(72)?;
                if health > drain + 1. {
                    self.write(84, health)?;
                    self.write(72, health - drain)?;
                    let offset = 4 * u32::from(self.read::<u8>(915)?);
                    self.ram
                        .write(self.scene.meters[1] + offset, bytes_of(&health))?;
                    self.ram
                        .write(self.scene.meters[2] + offset, bytes_of(&(health - drain)))?;
                }
            }
            _ => self.write(MODEL + 380, [1u8; 2])?,
        }
        self.prepare()
    }

    fn prepare(&mut self) -> Result<u32> {
        if self.scene.mode == STAGE {
            let pal = self.scene.pal != 0;
            controls::recharge(self.ram, self.actor, pal)?;
            controls::advance_b(self.ram, self.actor, pal)?;
            self.write(PREVIOUS, self.read::<[f32; 3]>(CENTER)?)?;
            self.write(MOVEMENT, [0f32; 4])?;
        } else {
            if self.scene.mode == CRAWL {
                self.write(MOVEMENT, [0f32; 4])?;
            }
            self.write(PREVIOUS, self.read::<[f32; 4]>(CENTER)?)?;
            self.request_mode_action()?;
        }
        Ok(TIMERS)
    }

    fn drain(&mut self) -> Result<()> {
        controls::drain(self.ram, self.actor, self.scene.pal != 0, self.scene.meters)
    }

    fn react(&mut self, resume: u32, reply: u32) -> Result<u32> {
        let change = if resume == DIRECTION { 0 } else { reply };
        if change == 0 {
            match resume {
                RESPONSE if !self.has(STATE, 64)? => return Ok(DAMAGE),
                DAMAGE => return Ok(EFFECT),
                EFFECT => return Ok(ITEM),
                ITEM => return Ok(CLASH),
                CLASH => return Ok(DIRECTION),
                _ => {}
            }
        } else if resume == DAMAGE {
            self.write(1244, 0u16)?;
        }
        let kind = self.read::<u32>(816)?;
        if matches!(self.ram.read::<u8>(kind)?, 104 | 105)
            && change & 8 == 0
            && (change != 0 || matches!(self.read::<i32>(808)?, 53 | 76 | 77 | 87))
        {
            return Ok(EXIT);
        }
        self.lock()
    }

    fn lock(&mut self) -> Result<u32> {
        self.change(FLAGS, 0x4000000, 0)?;
        Ok(LOCK_ON)
    }

    fn move_player(&mut self) -> Result<u32> {
        if self.scene.mode == STAGE && self.has(FLAGS, 0x800)? {
            let mut delta = self.read::<[f32; 4]>(MOVEMENT)?;
            if self.read::<u32>(808)? == 80 {
                delta[0] = 0.;
                delta[2] = 0.;
                self.write(MOVEMENT, delta)?;
            }
            self.change(STATE, 0, 1)?;
            for base in [POSITION, CENTER] {
                let [x, y, z] = self.read::<[f32; 3]>(base)?;
                self.write(base, [x + delta[0], y + delta[1], z + delta[2], delta[3]])?;
            }
            return self.draw();
        }
        self.change(STATE, 1, 0)?;
        Ok(TERRAIN)
    }

    fn draw(&mut self) -> Result<u32> {
        let visible = match self.scene.mode {
            REVIVE => !self.has(STATE, 0x800)?,
            CRAWL => false,
            _ => self.scene.redraw != 0 || !self.has(FLAGS, 0x80000000)?,
        };
        if !visible {
            return self.after_draw();
        }
        if self.scene.mode == REVIVE || self.scene.redraw == 0 {
            self.write(POSITION + 12, 1f32)?;
        }
        Ok(LIGHTS)
    }

    fn after_draw(&mut self) -> Result<u32> {
        if self.scene.redraw == 0 {
            if self.scene.mode == STAGE {
                controls::effect(self.ram, self.actor, self.scene.pal != 0)?;
            }
            self.body()?;
        }
        if self.read::<u8>(915)? == 0 {
            return Ok(AREA);
        }
        self.after_stage()
    }

    fn body(&mut self) -> Result<()> {
        let mut position = self.read::<[f32; 4]>(CENTER)?;
        let mut rotation = self.read::<[f32; 4]>(MODEL + 128)?;
        if self.scene.mode != REVIVE && !self.has(FLAGS, 0x100)? {
            self.write(VIEW, rotation[1])?;
        }
        if self.scene.mode == STAGE {
            rotation[1] = self.read(VIEW)?;
            if self.has(FLAGS, 64)? {
                let offset = self.read::<f32>(852)?;
                strikes::shift(&mut position, rotation[1], offset);
            }
        }
        self.write(32, position)?;
        self.write(48, rotation)?;
        if self.scene.mode == CRAWL && !self.has(FLAGS, 0x2000000)? {
            self.write(872, position[1])?;
        }
        Ok(())
    }

    fn begin_event(&mut self) -> Result<()> {
        self.write(0, self.scene.event)?;
        self.write(1904, 0i16)?;
        actions::set(self.ram, self.actor, 0)?;
        motion::play_action(self.ram, self.rig, self.scene.resources, self.actor, 0, 0)?;
        strikes::end(self.ram, self.actor)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        self.write(MODEL + 128, 0f32)?;
        if matches!(self.read::<i32>(CAMERA)?, 36..=42 | 49) {
            self.write(CAMERA, 0u32)?;
        }
        self.write(1180, 0u32)?;
        self.write(LOCK, 0u32)
    }

    fn after_stage(&mut self) -> Result<u32> {
        if self.scene.redraw != 0 {
            return Ok(0);
        }
        match self.scene.mode {
            STAGE if self.ram.read::<u32>(self.scene.mission)? & 1 != 0 => self.begin_event()?,
            CRAWL if !self.has(STATE, 0x20000000)? => {
                self.write(0, self.scene.normal)?;
                self.change(MODEL + 212, 0x80000200, 0)?;
                self.change(FLAGS, 0x2800, 0)?;
            }
            _ => {}
        }
        let lit = self.lights.inside(self.read(32)?);
        self.change(COMBAT, 0x200, if lit { 0x200 } else { 0 })?;
        Ok(if self.scene.mode == STAGE { SAVE } else { 0 })
    }
}

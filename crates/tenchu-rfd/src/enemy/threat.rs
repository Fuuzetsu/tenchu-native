//! Assessment starts counting down on the transition tick. A full
//! nearby list keeps the actor in phase one, retrying on each tick.
mod sweep;
pub(super) mod track;
use super::{
    attention, focus, noise,
    target::{Alert, VISIBLE},
};
use crate::{
    Pad,
    actors::{flags, target, visibility},
    host::{Host, Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{ReadAt, Result};

const PHASE: u32 = 1276;
const TIMER: u32 = 1280;
const COMBAT: u32 = 1228;
const MOVING: u32 = 0x20000;
const POINT: u32 = 0x100;
const PLAYER_CONTACT: u32 = 0x1000000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    stage: u32,
    mission: u32,
    spotted: u32,
    pal: u32,
    manager: u32,
    bank: [u32; 2],
    voice: u32,
}

impl Scene {
    fn say(self, ram: &mut Memory<'_>, id: i32) -> Result<()> {
        ram.write(self.voice, bytes_of(&id))
    }
}

fn can_jump(enemy: u32, combat: u32, delta: f32) -> bool {
    if enemy & 1 == 0 {
        (50.0..=110.).contains(&delta)
    } else {
        combat & 0x1000 == 0 && (50.0..=340.).contains(&delta)
    }
}

impl<S: ReadAt> Host<S> {
    pub(super) fn set_alert(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        level: i32,
        mission: u32,
        spotted: u32,
    ) -> Result<()> {
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let clips = ram.read::<u32>(actor + 1172)?;
        let reaction = if level == 8 && combat & (VISIBLE | 1) == VISIBLE && clips != 0 {
            ram.read(clips + 223 * 6)?
        } else {
            25
        };
        let mut state = Alert {
            level,
            category: ram.read::<i16>(actor + 132)?.into(),
            combat,
            reaction,
            count: ram.read(spotted)?,
        };
        if state.update(mission, self.tools.tweaks.stealth) {
            if level == 8
                && state.combat & VISIBLE != 0
                && self.tools.tweaks.damage_escalation.enabled()
            {
                self.tools.guards.alert(ram, actor)?;
            }
            ram.write(actor + 1224, bytes_of(&(state.level as u16)))?;
            ram.write(actor + COMBAT, bytes_of(&state.combat))?;
            ram.write(spotted, bytes_of(&state.count))?;
        }
        Ok(())
    }

    fn assess(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
        boss: bool,
    ) -> Result<u32> {
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let phase = ram.read::<u16>(actor + PHASE)?;
        let mut result = 0;
        if combat & 0x10000 == 0 && phase <= 1 {
            let time = if phase == 0 {
                let ticks = self.rng.below(10) + 10;
                ram.write(actor + PHASE, bytes_of(&1u16))?;
                if scene.pal != 0 {
                    ticks * 50 / 60
                } else {
                    ticks
                }
            } else {
                ram.read::<i32>(actor + TIMER)?
            };
            ram.write(actor + TIMER, bytes_of(&time.wrapping_sub(1)))?;
            if time <= 0 {
                let visible = combat & VISIBLE != 0;
                if visible
                    && !focus::rank(
                        ram,
                        actor,
                        scene.stage + 512,
                        self.tools.tweaks.independent_attacks,
                    )?
                {
                    if boss {
                        result = 0x1000 | u32::from(Pad::UP)
                    }
                } else {
                    if visible {
                        self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                        if !boss {
                            flags(ram, actor + COMBAT, POINT, 0)?;
                        }
                        scene.say(ram, 1)?;
                    } else if !boss {
                        ram.write(actor + 1224, bytes_of(&2u16))?;
                    }
                    ram.write(actor + PHASE, bytes_of(&0u16))?;
                    if !boss {
                        ram.write(actor + TIMER, bytes_of(&0i32))?;
                    }
                }
            }
        }
        if boss || combat & VISIBLE != 0 {
            target::turn_toward(ram, actor, scene.pal != 0)?;
        }
        Ok(result)
    }

    fn boss_patrol(&mut self, ram: &mut Memory<'_>, actor: u32, scene: Scene) -> Result<()> {
        if ram.read::<u16>(scene.stage + 0x2ca)? & 4 != 0 {
            return Ok(());
        }
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & MOVING == 0 {
            if combat & PLAYER_CONTACT != 0 {
                // Contact turns once here and once at the common exit.
                target::turn_toward(ram, actor, scene.pal != 0)?;
                ram.write(actor + 1260, bytes_of(&500f32))?;
                self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                flags(ram, actor + COMBAT, POINT, 0)?;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
            } else if ram.read::<u16>(scene.stage + 0x29a)? == 8
                && ram.read::<f32>(actor + 1264)? < 2000.
            {
                if combat & VISIBLE != 0 {
                    self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                } else {
                    ram.write(actor + 1224, bytes_of(&2u16))?;
                }
                ram.write(actor + TIMER, bytes_of(&0i32))?;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
            } else if combat & VISIBLE != 0 {
                ram.write(actor + 1224, bytes_of(&4u16))?;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
            }
        }
        target::turn_toward(ram, actor, scene.pal != 0)
    }

    pub(super) fn threat(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        actor: u32,
        context: u32,
    ) -> Result<u32> {
        let scene: Scene = ram.read(context)?;
        let pal = scene.pal != 0;
        match op {
            op::GuardSearchArea => return self.guard_search(ram, actor, scene),
            op::GuardWatchTarget => return self.guard_watch(ram, actor, scene),
            op::BossSearchArea => return self.boss_search(ram, actor, scene),
            op::GuardStartSearch => {
                if ram.read::<u32>(actor + COMBAT)? & MOVING != 0 {
                    return Ok(0);
                }
                if attention::facing(ram, actor, FRAC_PI_2)? {
                    target::turn_toward(ram, actor, pal)?;
                }
                ram.write(actor + 1224, bytes_of(&2u16))?;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                ram.write(actor + TIMER, bytes_of(&0i32))?;
                flags(ram, actor + COMBAT, POINT, 0)?;
                noise::record(ram, scene.stage, pal, actor + 32, 2250000.)?;
                return Ok(u32::from(Pad::LEFT_THUMB));
            }
            op::GuardAssessThreat | op::BossAssessThreat => {
                return self.assess(ram, actor, scene, op == op::BossAssessThreat);
            }
            op::PatrolBoss => self.boss_patrol(ram, actor, scene)?,
            op::BossStartSearch | op::BossWatchTarget => {
                let watch = op == op::BossWatchTarget;
                if watch || ram.read::<u32>(actor + COMBAT)? & MOVING == 0 {
                    self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                    flags(ram, actor + COMBAT, if watch { 0x80 } else { 0 }, 0x8000)?;
                    visibility(ram, actor + 160, true, false)?;
                    ram.write(actor + PHASE, bytes_of(&0u16))?;
                }
                target::turn_toward(ram, actor, pal)?;
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

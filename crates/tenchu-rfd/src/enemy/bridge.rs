//! Connect the remaining task, model and action callbacks to guard logic.
use super::{
    Clash,
    area::{self, Activity},
    sight::{Observation, SightResult},
    target::{self, Selection, Target},
};
use crate::collision::path::Query;
use crate::host::{Host, Memory, op};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};

impl<S: ReadAt> Host<S> {
    pub(crate) fn story_target(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        frame: u32,
    ) -> Result<bool> {
        if self
            .tools
            .arena
            .as_ref()
            .is_none_or(|a| a.config.mission.is_none())
            || ram.read::<u16>(actor + 376)? == 71
            || ram.read::<u8>(actor + 156)? != 0
        {
            return Ok(false);
        }
        let visible = ram.read::<u32>(actor + 1228)? & target::VISIBLE != 0;
        let (players, _) = self.bodies.roster();
        let mut alive = Vec::new();
        for player in players.into_iter().filter(|&p| p != 0) {
            if ram.read::<f32>(player + 72)? >= 1. {
                alive.push(player);
            }
        }
        if alive.is_empty() {
            return Ok(true);
        }
        if visible
            && ram.read::<u16>(actor + 1224)? != 8
            && alive.contains(&ram.read::<u32>(actor + 1268)?)
        {
            return Ok(true);
        }
        let chosen = if visible {
            let origin = Vec3::from(ram.read::<[f32; 3]>(actor + 32)?);
            let mut selected = ram.read::<u32>(actor + 1268)?;
            let mut best = if alive.contains(&selected) {
                origin.distance(Vec3::from(ram.read::<[f32; 3]>(selected + 32)?))
            } else {
                f32::INFINITY
            };
            for &player in &alive {
                let distance = origin.distance(Vec3::from(ram.read::<[f32; 3]>(player + 32)?));
                if distance < best {
                    selected = player;
                    best = distance;
                }
            }
            selected
        } else {
            let phase = frame.wrapping_add(u32::from(ram.read::<u16>(actor + 1220)?));
            alive[(phase as usize >> 5) % alive.len()]
        };
        ram.write(actor + 1268, bytes_of(&chosen))?;
        Ok(true)
    }

    pub(super) fn forward_path(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        distance: f32,
        out: u32,
    ) -> Result<u32> {
        let [x, y, z, w] = ram.read::<[f32; 4]>(actor + 32)?;
        let height = ram.read::<f32>(actor + 68)?;
        // The ray uses body rotation. Floor probes use the model's heading.
        let yaw = ram.read::<f32>(actor + 52)?;
        let eye = Vec3::new(x, height * 0.9 + y, z);
        let delta = Vec3::new(-yaw.sin() * distance, 0., -yaw.cos() * distance);
        if let Some(hit) = self
            .collision
            .obstruction(&self.terrain, eye, delta, Query::Forward(w))
        {
            if out != 0 {
                ram.write(out, bytes_of(&hit.point))?;
            }
            crate::actors::flags(ram, actor + 1228, 0, 0x20000000)?;
            return Ok(if hit.index.is_some() { 2 } else { 1 });
        }
        Ok(0)
    }

    pub(crate) fn enemy(&mut self, ram: &mut Memory<'_>, op: u32, args: [u32; 4]) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::EnemyLayer => {
                let point = ram.read(b)?;
                Ok(area::layer(a, point, c as i32, |map| self.terrain.area(point, map)) as u32)
            }
            op::EnemyContact..=op::EnemyRetreat => self.focus(ram, op, args),
            op::ResetDefeatSource..=op::DefeatResponse => self.defeat(ram, op, args),
            op::EnemyMaster | op::EnemyAlerts => self.master(ram, op, a, b),
            op::EnemyExit => self.exit_action(ram, a, b, c),
            op::EnemyTick => self.enemy_tick(ram, args),
            op::EnemyFacing => Ok(u32::from(super::attention::facing(
                ram,
                a,
                f32::from_bits(b),
            )?)),
            op::EnemyAmbient => Ok(super::attention::ambient(ram.read(a + 376)?, b)),
            op::EnemyArea => {
                let mut state: Activity = ram.read(a)?;
                let (registration, exit) = state.advance(b != 0 || self.tools.tweaks.keep_active);
                ram.write(a, bytes_of(&state))?;
                Ok(registration as u32 | if exit { 8 } else { 0 })
            }
            op::EnemyChoice => self.choose_input(ram, args),
            op::EnemyClash => {
                let mut clash: Clash = ram.read(a)?;
                clash.choose(&mut self.rng);
                ram.write(a, bytes_of(&clash))?;
                Ok(0)
            }
            op::EnemySight => {
                let mut test: Observation = ram.read(a)?;
                test.range = self.tools.sight_range(test.range, test.player);
                let mut sight = test.test();
                if sight.result == SightResult::Visible {
                    let eye = Vec3::from(sight.eye);
                    let delta = Vec3::from(sight.target) - eye;
                    if let Some(hit) =
                        self.collision
                            .obstruction(&self.terrain, eye, delta, Query::Actor)
                    {
                        sight.result = if let Some(index) = hit.index {
                            ram.write(d, bytes_of(&index))?;
                            SightResult::Object
                        } else {
                            SightResult::Terrain
                        };
                        sight.impact = Some(Vec3::from_slice(&hit.point).to_array());
                    }
                }
                let slot = ram.read::<u16>(b + 1220)?;
                if slot < 128 {
                    if self.tools.tweaks.damage_escalation.enabled() {
                        self.tools.guards.observe(
                            ram,
                            b,
                            slot,
                            &test,
                            sight.result == SightResult::Visible,
                        )?;
                    }
                    let index = usize::from(slot);
                    let log = &mut self.tools.sightings;
                    if log.len() <= index {
                        log.resize(index + 1, None);
                    }
                    log[index] = Some(sight);
                }
                ram.write(c, bytes_of(&sight.distance))?;
                Ok(u32::from(sight.result == SightResult::Visible)
                    | (u32::from(sight.ignore()) << 1))
            }
            op::EnemyObject => {
                let eye = Vec3::from(ram.read::<[f32; 3]>(a)?);
                let point = Vec3::from(ram.read::<[f32; 3]>(b)?);
                Ok(u32::from(self.visible(ram, eye, point, c != 0, d)?))
            }
            op::ClearNoticeable => {
                self.noticeable.count = 0;
                Ok(0)
            }
            op::AddNoticeable => Ok(u32::from(self.noticeable.register(a))),
            op::RemoveNoticeable => {
                self.noticeable.unregister(a);
                Ok(0)
            }
            op::FacingObject => super::notice::facing_object(ram, a, b, f32::from_bits(c)),
            op::NoticeItem => self.notice_item(ram, a, b, c),
            op::NoticeFallen => self.notice_fallen(ram, a, b, c),
            op::EnemyForward => self.forward_path(ram, a, f32::from_bits(b), c),
            op::GuardDialogue..=op::IdleStageGuard => self.guard_dialogue(ram, op, a, b, c != 0),
            op::CivilianStart..=op::CivilianFlee => self.civilian(ram, op, args),
            op::EnemyReaction => self.interruption(ram, a, b, c),
            op::BossFight => self.boss_fight(ram, args),
            op::GuardFight => self.guard_fight(ram, args),
            op::RollTactic..=op::EnemyPursuit => self.tactics(ram, op, args),
            op::EnemyInvestigate => self.investigate(ram, a, b, c),
            op::EnemyPatrol => self.free_patrol(ram, a, b, c != 0),
            op::EnemyWaypoint => Ok(u32::from(super::route::nearest(ram, a)?)),
            op::EnemyTurnInput => Ok(super::route::turn_input(
                f32::from_bits(b) - ram.read::<f32>(a + 292)?,
            )),
            op::EnemyScript => self.play_script(ram, a, b),
            op::EnemyStartCommand => {
                self.start_command(ram, a, b)?;
                Ok(0)
            }
            op::EnemyTarget => Ok(match ram.read::<Selection>(a)?.select() {
                Target::Player(side) => side as u32,
                Target::StageActor => 2,
                Target::Nearest => 3,
                Target::Keep => 4,
            }),
            op::EnemyNearest => {
                let candidates = ram.read::<[target::Candidate; 128]>(b)?;
                Ok(ram
                    .read::<Selection>(a)?
                    .nearest(&candidates)
                    .map_or(u32::MAX, |n| n as u32))
            }
            op::EnemyAcquired => Ok(u32::from(self.acquired(ram, a)?)),
            op::EnemyLight => Ok(u32::from(self.enemy_light(ram, a, b, c)?)),
            op::EnemySwitch..=op::EnemyEngage => self.engage_service(ram, op, args),
            op::EnemyAlert => {
                self.set_alert(ram, a, b as i32, c, d)?;
                Ok(0)
            }
            op::GuardStartSearch..=op::GuardSearchArea => self.threat(ram, op, a, b),
            op::ClearFallen => {
                self.tools.sightings.clear();
                self.tools.guards.clear();
                self.tools.arrivals.clear();
                self.fallen.count = 0;
                Ok(0)
            }
            op::AddFallen => Ok(if self.fallen.register(a) { 0 } else { u32::MAX }),
            op::RemoveFallen => {
                self.fallen.unregister(a);
                Ok(0)
            }
            op::FindFallen => self.fallen.nearby(ram, args),
            _ => unreachable!(),
        }
    }
}

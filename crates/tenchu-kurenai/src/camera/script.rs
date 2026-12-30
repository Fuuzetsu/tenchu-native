//! TechCam and EvCam replace one shared task at priority 11000.
mod movement;
mod technique;

use super::{Camera, HitEvent, Mission, Pair, Player, Presets, Result, Stage, Vec3, wrap};
use crate::enemy::Roster;
use movement::{Movement, lens};
use std::ops::Range;
use tenchu_assets::kurenai::camera::Shot;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Script {
    pub(super) visible: Pair,
    position: Pair,
    focal: f32,
    movement: Movement,
    remaining: i16,
    move_frames: i16,
    cuts: Range<usize>,
    actors: Option<[usize; 2]>,
    anchor: u8,
    origin: Vec3,
    collision_offset: f32,
    waiting: bool,
    auto_finish: bool,
    event_group: bool,
}

// Both cameras run their own script. Only the weighted draw for a shared
// boss shot belongs to the one TechCam task on this field.
pub(crate) struct SharedCut {
    actors: [usize; 2],
    index: usize,
    ticket: i32,
}

impl Mission {
    fn other_camera_owner(&self, player: usize) -> Option<usize> {
        // Drowning and pit falls remove the hit entry before requesting
        // or stopping the player's camera. The model is still active.
        if player == crate::coop::PARTNER {
            return Some(0);
        }
        self.combat.players[1]
            .as_ref()
            .or_else(|| self.combat.off_list.get(&crate::coop::PARTNER))
            .map(|other| other.id)
    }

    pub(crate) fn local_camera(&self, actor: &crate::character::Character) -> Option<usize> {
        (actor.control_type == 0 && self.other_camera_owner(actor.id).is_some()).then_some(actor.id)
    }

    pub(crate) fn renew_camera(&mut self, actor: &crate::character::Character, mode: u8) {
        let event = if let Some(player) = self.local_camera(actor) {
            HitEvent::RenewPlayerCamera { player, mode }
        } else {
            HitEvent::RenewCamera(mode)
        };
        self.hit_events.push(event);
    }

    pub(crate) fn stop_tech_script(&mut self, player: usize, mode: u32) {
        let event = if self.other_camera_owner(player).is_some() {
            HitEvent::KillPlayerTechCamera { player, mode }
        } else {
            HitEvent::KillTechCamera(mode)
        };
        self.hit_events.push(event);
    }

    pub(crate) fn kill_tech_camera(&mut self, player: usize, fade_in: bool) {
        self.finish_tech_camera(player, fade_in, false);
    }

    fn finish_tech_camera(&mut self, player: usize, fade_in: bool, shared: bool) {
        let mode = if fade_in { 0x20000000 } else { 0x20000001 };
        if self.camera_flags & 4 != 0 {
            let owner = (!shared && self.other_camera_owner(player).is_some()).then_some(player);
            self.game.fade.start_technique(mode, owner);
        }
        self.camera_flags &= !0x14;
        self.stop_tech_script(player, mode);
    }
}

impl Camera {
    pub fn focal(&self) -> f32 {
        self.script.as_ref().map_or(self.focal_length, |s| s.focal)
    }
    pub fn scripted(&self) -> bool {
        self.script.is_some()
    }

    pub(crate) fn reposition(&mut self, player: &Player, data: &Presets) {
        // Moving leaves a wall's event camera immediately. A technique
        // camera still owns its cut and releases the reservation on exit.
        *self = Self {
            script: self.script.take().filter(|s| s.actors.is_some()),
            technique_driver: self.technique_driver,
            ..Self::new(player, data)
        };
    }

    /// Only the attacking player's stealth actions trigger a cinematic handoff.
    pub fn stealth_shot(&self, player: usize) -> bool {
        self.script.as_ref().is_some_and(|s| s.actors.is_some())
            && matches!(self.technique_driver,
                Some((id, 0x4b | 0x4d | 0x4f | 0x51 | 0x53 | 0x55 | 0x57 | 0x59)) if id == player)
    }

    // EvCam sets cameraKind to 1. TechCam uses 0 and binds its two actors.
    pub(crate) fn event_camera(&self) -> bool {
        self.script.as_ref().is_some_and(|s| s.actors.is_none())
    }

    pub(crate) fn script_requests(
        &mut self,
        player: &Player,
        data: &Presets,
        m: &Mission,
    ) -> Result<bool> {
        let mut stop = false;
        for event in &m.hit_events {
            match *event {
                HitEvent::RenewPlayerCamera { player: id, .. } if id != player.actor.id => (),
                HitEvent::RenewCamera(mode) | HitEvent::RenewPlayerCamera { mode, .. } => {
                    self.reset |= if mode == 0 { 1 } else { 3 };
                }
                HitEvent::TechCamera {
                    actor,
                    target,
                    action,
                    mode,
                } => {
                    if m.other_camera_owner(player.actor.id)
                        .is_some_and(|other| actor == other || target == Some(other))
                    {
                        continue;
                    }
                    let cuts = data
                        .techniques
                        .scenes
                        .get(usize::from(mode))
                        .ok_or_else(|| format!("Invalid Kurenai technique camera {mode}"))?
                        .clone();
                    self.technique_driver = Some((actor, action));
                    self.script = Some(Script {
                        actors: Some([actor, target.unwrap_or(actor)]),
                        cuts,
                        event_group: self.script.as_ref().is_some_and(|s| s.event_group),
                        ..Default::default()
                    });
                    stop = false;
                }
                HitEvent::EventCamera {
                    owner,
                    scene,
                    event_group,
                    auto_finish,
                } => {
                    if owner.is_some_and(|id| id != player.actor.id) {
                        continue;
                    }
                    let cuts = data
                        .events
                        .scenes
                        .get(usize::from(scene))
                        .ok_or_else(|| format!("Invalid Kurenai event camera {scene}"))?
                        .clone();
                    self.script = Some(Script {
                        // Creation can precede the first EvCam tick by a pause.
                        visible: self.script.as_ref().map_or(self.visible, |s| s.visible),
                        focal: self.focal(),
                        cuts,
                        auto_finish,
                        event_group: event_group
                            || self.script.as_ref().is_some_and(|s| s.event_group),
                        ..Default::default()
                    });
                    stop = false;
                }
                HitEvent::KillPlayerTechCamera { player: owner, .. }
                    if owner != player.actor.id => {}
                HitEvent::KillTechCamera(mode) | HitEvent::KillPlayerTechCamera { mode, .. } => {
                    // A direct KillTechCamera only stops the script. The player controller
                    // can still request its fade when the source action changes.
                    if mode != 0 {
                        self.technique_driver = None;
                    }
                    stop |= self.script.as_ref().is_some_and(|s| s.actors.is_some());
                }
                HitEvent::KillEventCamera(id) if id == player.actor.id => {
                    stop |= self.script.as_ref().is_some_and(|s| s.actors.is_none())
                }
                _ => (),
            }
        }
        Ok(stop)
    }

    pub(super) fn update_script(
        &mut self,
        (player, roster): (&Player, &Roster),
        data: &Presets,
        stage: &Stage,
        m: &mut Mission,
        shared_cut: &mut Option<SharedCut>,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let mut stop = self.script_requests(player, data, m)?;
        let actor = |id| roster.actor(Some(id), player);
        if !m.game.event_active
            && m.game.player_pauses == 0
            && let Some((id, action)) = self.technique_driver
            && (m.game.cutscene_status & 1 != 0
                || actor(id).is_none_or(|p| p.actor.action != action))
        {
            // Enemy-only scripts such as BS04's response to losing his
            // gunner play on both views, including the return to play.
            let shared = self
                .script
                .as_ref()
                .and_then(|s| s.actors)
                .is_some_and(|actors| !actors.contains(&player.actor.id));
            m.finish_tech_camera(player.actor.id, true, shared);
            self.technique_driver = None;
            stop |= self.script.as_ref().is_some_and(|s| s.actors.is_some());
        }
        let Some(s) = &mut self.script else {
            return Ok(());
        };
        if s.event_group && !m.game.event_active {
            return Ok(());
        }
        if stop || (s.waiting && s.auto_finish) {
            self.script = None;
            self.reset |= 1;
            m.quake.roll = 0.;
            return Ok(());
        }
        if s.waiting {
            return Ok(());
        }
        let roll = &mut m.quake.roll;
        if s.remaining == 0 {
            let Some(index) = s.cuts.next() else {
                s.waiting = true;
                return Ok(());
            };
            *roll = 0.;
            if let Some(ids) = s.actors {
                let [source, target] = ids.map(actor);
                let models = [
                    &source.ok_or("Missing Kurenai technique source")?.model,
                    &target.ok_or("Missing Kurenai technique target")?.model,
                ];
                let cut = &data.techniques.cuts[index];
                let ticket = match shared_cut {
                    Some(shot) if shot.actors == ids && shot.index == index => shot.ticket,
                    _ => {
                        let ticket = m.random.integer(cut.weight, timer());
                        if !ids.contains(&player.actor.id) {
                            *shared_cut = Some(SharedCut {
                                actors: ids,
                                index,
                                ticket,
                            });
                        }
                        ticket
                    }
                };
                s.select(&data.techniques, stage, models, cut, ticket);
            } else {
                let (frames, shot) = data.events.cuts[index];
                s.start(shot, shot.start.into(), shot.end.into(), frames);
            }
            s.visible = s.position;
        } else {
            if s.move_frames != 0 {
                s.movement.step(&mut s.position, s.move_frames, roll);
            }
            if let Some([source, target]) = s.actors {
                let model = &actor(if s.anchor < 2 { source } else { target })
                    .ok_or("Missing Kurenai camera anchor")?
                    .model;
                let source = &actor(source).ok_or("Missing Kurenai camera source")?.model;
                s.follow(stage, model, source, &data.techniques.patterns[0]);
            } else {
                s.visible = s.position;
            }
        }
        s.remaining -= 1;
        if s.move_frames > 0 {
            s.move_frames -= 1;
        }
        Ok(())
    }
}

impl Script {
    fn start(&mut self, shot: Shot, start: Pair, end: Pair, frames: i16) {
        self.position = start;
        self.remaining = frames;
        self.move_frames = if shot.move_frames != 0 {
            shot.move_frames
        } else {
            frames
        };
        self.movement = Movement::new(shot, start, end, self.move_frames);
        self.focal = lens(shot.field_of_view);
    }
}

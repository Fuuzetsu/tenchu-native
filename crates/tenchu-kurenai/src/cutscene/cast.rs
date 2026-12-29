//! The player (priority 100) and the separate resident scene characters (101).
mod commands;
mod props;

pub use commands::Cue;
pub use props::{Lantern, Placement, Prop, Props};

use super::Director;
use crate::{
    Assets,
    combat::weapon::Weapons,
    mission::{GameMode, Mission},
    motion::Model,
    player::{Player, Resources, Warp},
};
use glam::Vec3;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        Start,
        cutscene::{Payload, Program},
        player::Hero,
    },
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cast {
    pub player: Track,
    pub members: Vec<Performer>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Performer {
    pub resource: u16,
    pub archive: u16,
    pub model: Model,
    pub weapons: Option<Weapons>,
    pub track: Track,
    weapon_flags: u16,
}

struct Body<'a> {
    id: usize,
    resource: u16,
    model: &'a mut Model,
    weapon: &'a mut u16,
}

impl Body<'_> {
    fn set_equipment(&mut self, weapon: bool) {
        if weapon {
            *self.weapon |= 1;
            self.model.parts &= !0x80;
        } else {
            *self.weapon &= !1;
            self.model.parts |= 0x80;
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Track {
    pub index: usize,
    pub visible: bool,
    pub cues: Vec<Cue>,
    pub props: Props,
    pub lights: [i16; 5],
    pub ambient: u32,
    pub active: bool,
    pub restoring: bool,
    pub warp: Option<Start>,
    special: bool,
    restore: u8,
    cut: usize,
    cursor: usize,
    motion: Option<(usize, usize, usize)>,
    initializing: bool,
    saved: Option<Start>,
}

impl Track {
    fn new(index: usize) -> Self {
        Self {
            index,
            ..Self::default()
        }
    }

    fn activate(&mut self) {
        *self = Self {
            active: true,
            initializing: true,
            ambient: self.ambient,
            ..Self::new(self.index)
        };
    }

    fn play(&mut self, body: &mut Body<'_>, d: &Director, m: &mut Mission) -> Result<()> {
        if d.flags & 2 != 0 {
            return Ok(());
        }
        if self.saved.is_none() {
            self.lights = [0, 0, 1, 0, 0];
            body.model.lod = 0x80;
            self.saved = Some(Start {
                position: body.model.translation.into(),
                yaw: body.model.angles.y,
            });
        }
        if !self.restoring {
            self.commands(body, d, m)?;
        }
        if self.restoring {
            self.visible = false;
            if m.game.cutscene_status & 1 == 0 || d.next_flags & 2 != 0 {
                self.active = false;
            }
        } else if let Some((scene, cut, index)) = self.motion {
            let Payload::Motion { clip, .. } =
                &d.program.scenes[scene].cuts[cut].tracks[self.index][index].payload
            else {
                return Err(format!(
                    "Kurenai scene {} lost motion on track {}",
                    d.scene, self.index
                ));
            };
            body.model.tick_scene(clip);
            if self.visible {
                body.model.finish_pose(true);
            }
        }
        Ok(())
    }
}

impl Cast {
    pub fn load(
        assets: &Assets<impl ReadAt>,
        program: &Program,
        costumes: [u8; 2],
    ) -> Result<Self> {
        let mut members = Vec::new();
        for &member in &program.cast {
            let archive = member.archive(costumes);
            let rig = assets
                .rigs(archive)?
                .into_iter()
                .flatten()
                .next()
                .ok_or_else(|| format!("Missing Kurenai scene rig {archive}"))?;
            members.push(Performer {
                resource: member.model,
                archive,
                model: Model::new(&rig),
                weapons: member.weapon.map(Weapons::new).transpose()?,
                track: Track::new(members.len() + 2),
                weapon_flags: 0,
            });
        }
        Ok(Self {
            player: Track::new(1),
            members,
        })
    }

    /// Called at the end of player_main when the director takes control.
    pub fn start_player(&mut self, player: &mut Player, data: &Resources) -> Result<()> {
        self.player.activate();
        player.actor.change_action(1);
        player.change_motion(data, 0, 0)?;
        if player.actor.rotation.x != 0. {
            player.actor.rotation.x = 0.;
            player.model.set_direction(player.actor.rotation);
        }
        player.camera_action = 0;
        player.actor.offset_partner = None;
        player.lock_target = None;
        Ok(())
    }

    pub fn tick_player(
        &mut self,
        player: &mut Player,
        data: &Resources,
        d: &Director,
        m: &mut Mission,
    ) -> Result<()> {
        let track = &mut self.player;
        track.cues.clear();
        if !track.active {
            return Ok(());
        }
        if track.initializing {
            track.initializing = false;
            player.weapons.flags &= !1;
            player.model.parts &= !0x80;
            track.special = player.actor.status & 0x20 != 0;
        }
        if track.special && player.actor.status & 0x20 == 0 {
            track.special = false;
            player.weapons.flags = player.weapons.flags & !1 | u16::from(track.restore & 1);
            if track.restore & 2 == 0 {
                player.model.parts = 0;
            }
        }
        let mut body = Body {
            id: player.actor.id,
            resource: player.actor.model_resource,
            model: &mut player.model,
            weapon: &mut player.weapons.flags,
        };
        let restoring = track.restoring;
        track.play(&mut body, d, m)?;
        if !restoring && track.restoring {
            all_missions(player, m);
        }
        if !track.active
            && let Some(warp) = track.warp
        {
            if player.actor.definition == 0 && player.actor.inventory.equipped != 0x2762 {
                player.weapons.flags |= 1;
            }
            player.warp(data, m, warp, Warp::Direct)?;
        }
        player.actor.position = player.model.translation;
        Ok(())
    }

    pub fn tick_members(
        &mut self,
        player: &mut Player,
        d: &Director,
        m: &mut Mission,
    ) -> Result<()> {
        for actor in self.members.iter_mut().rev() {
            let track = &mut actor.track;
            track.cues.clear();
            let mut body = Body {
                id: track.index,
                resource: actor.resource,
                model: &mut actor.model,
                weapon: &mut actor.weapon_flags,
            };
            if !track.active {
                *body.weapon &= !1;
                if m.game.cutscene_status & 1 != 0 {
                    track.activate();
                }
                continue;
            }
            let restoring = track.restoring;
            track.play(&mut body, d, m)?;
            if !restoring && track.restoring {
                all_missions(player, m);
            }
            if !track.active
                && let Some(warp) = track.warp
            {
                body.model.set_direction(Vec3::Y * warp.yaw);
                body.model.set_position(warp.position.into());
            }
        }
        Ok(())
    }

    pub fn tick_objects(&mut self, player: &Player, data: &Resources, m: &Mission) {
        for actor in self.members.iter_mut().rev() {
            if let Some(weapons) = &mut actor.weapons {
                weapons.flags = actor.weapon_flags;
                weapons.update(&actor.model, &data.weapons);
            }
            actor
                .track
                .props
                .update(&actor.model, m.game.cutscene_status);
        }
        self.player
            .props
            .update(&player.model, m.game.cutscene_status);
    }
}

fn all_missions(p: &mut Player, m: &Mission) {
    if m.mode == GameMode::AllMissions
        && let Some(expected) = Hero::for_episode(m.episode as u8)
        && p.actor.definition != expected as u16
    {
        Body {
            id: p.actor.id,
            resource: p.actor.model_resource,
            model: &mut p.model,
            weapon: &mut p.weapons.flags,
        }
        .set_equipment(expected == Hero::Ayame);
    }
}

//! Optional actor edits between game ticks, using the mission's warp and
//! enemy task entry points. No debug inputs are polled by the simulation.
use super::{Mission, Phase, Player, Resources, World};
use crate::{
    camera::Camera,
    character::Character,
    collision::{Query, Search},
    game::Screen,
    ground::Ground,
    player::Warp,
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::Start};

#[derive(Clone, Copy)]
pub enum ActorEdit {
    Move(Vec3),
    Defeat,
    Remove,
}

impl World {
    /// Probe from one metre above the requested position down to the
    /// height field. Object floors (including roofs) can intercept the ray.
    pub fn floor_below(&self, position: Vec3) -> Option<Vec3> {
        let ground = Ground::new(&self.stage);
        ground.quad(position)?;
        let start = position - Vec3::Y * 100.;
        let y = ground.height(position).y;
        if y < start.y {
            return None;
        }
        let query = Query {
            mask: 0x20000,
            exclude: 0,
            player: false,
        };
        let line = query.search(
            &self.stage.groups,
            start,
            Vec3::Y * (y - start.y),
            Search::Line,
        );
        Some(line.line.map_or(position.with_y(y), |hit| hit.position))
    }

    pub fn edit_actor(&mut self, id: usize, edit: ActorEdit) -> Result<()> {
        let m = &mut self.mission;
        if self.phase != Phase::Running
            || m.game.screen != Screen::Playing
            || m.game.continuing
            || m.game.event_active
            || m.in_cutscene
            || m.game.cutscene_status & 1 != 0
            || m.stealth.event.is_some()
            || self
                .partner
                .as_ref()
                .is_some_and(|p| p.stealth.event.is_some())
        {
            return Err("Wait for active play outside a cutscene or stealth kill.".into());
        }
        if let ActorEdit::Move(position) = edit
            && (!position.is_finite() || Ground::new(&self.stage).quad(position).is_none())
        {
            return Err("The destination is outside the current stage.".into());
        }
        if self.player.actor.id == id {
            let point = destination(&self.player.actor, edit)?;
            self.streaming.teleport(&self.stage, point.position)?;
            return move_player(&mut self.player, &self.data, &mut self.camera, m, point);
        }
        if let Some(p) = self
            .partner
            .as_deref_mut()
            .filter(|p| p.visible && p.player.actor.id == id)
        {
            return p.selected(m, |p, m| {
                let point = destination(&p.player.actor, edit)?;
                move_player(&mut p.player, &p.data, &mut p.camera, m, point)
            });
        }
        let slot = id.checked_sub(0x100).ok_or("Select a mission enemy.")?;
        let enemy = self
            .roster
            .get_mut(slot)
            .filter(|e| e.unit.actor.id == id && !e.state.sleep && e.state.retire_step.is_none())
            .ok_or("Select an active mission enemy.")?;
        let actor = &mut enemy.unit.actor;
        match edit {
            ActorEdit::Remove => {
                if actor.life >= 1. {
                    check_live(actor)?;
                }
                self.roster.kill_enemy(slot);
            }
            ActorEdit::Move(_) => {
                let point = destination(actor, edit)?;
                enemy.warp(&self.data, m, point)?;
                enemy.unit.store_pose(&self.data, m);
            }
            ActorEdit::Defeat => {
                check_live(actor)?;
                actor.previous_life = actor.life;
                actor.life = 0.;
                actor.change_action(0x20);
            }
        }
        Ok(())
    }
}

fn check_live(actor: &Character) -> Result<()> {
    if actor.life < 1.
        || actor.offset_partner.is_some()
        || matches!(actor.action, 0x42..=0x47 | 0x4a | 0x4d | 0x4e)
    {
        return Err("Choose a living actor outside a paired action.".into());
    }
    Ok(())
}

fn destination(actor: &Character, edit: ActorEdit) -> Result<Start> {
    let ActorEdit::Move(position) = edit else {
        return Err("Select a mission enemy.".into());
    };
    check_live(actor)?;
    Ok(Start {
        position: position.into(),
        yaw: actor.rotation.y,
    })
}

fn move_player(
    player: &mut Player,
    data: &Resources,
    camera: &mut Camera,
    m: &mut Mission,
    point: Start,
) -> Result<()> {
    player.warp(data, m, point, Warp::Neutral)?;
    player.store_pose(data, m);
    *camera = Camera::new(player, &data.camera);
    Ok(())
}

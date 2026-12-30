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

/// Probe from one metre above the requested position down to the
/// height field. Object floors (including roofs) can intercept the ray.
pub(crate) fn placement_floor(stage: &crate::Stage, position: Vec3) -> Option<Vec3> {
    let ground = Ground::new(stage);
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
    let line = query.search(&stage.groups, start, Vec3::Y * (y - start.y), Search::Line);
    Some(line.line.map_or(position.with_y(y), |hit| hit.position))
}

impl World {
    pub fn floor_below(&self, position: Vec3) -> Option<Vec3> {
        placement_floor(&self.stage, position)
    }

    fn check_edit(&self, edit: ActorEdit) -> Result<()> {
        let m = &self.mission;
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
        Ok(())
    }

    pub fn actor_templates(
        &self,
    ) -> impl Iterator<Item = (usize, &tenchu_assets::kurenai::character::Definition)> {
        self.roster
            .layout
            .placements
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                if !row.enabled(self.mission.difficulty as u8) {
                    return None;
                }
                self.data.characters.get(&row.selector).map(|d| (index, d))
            })
    }

    pub fn spawn_actor(
        &mut self,
        placement: usize,
        position: Vec3,
        degrees: i16,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<usize> {
        self.check_edit(ActorEdit::Move(position))?;
        if self.roster.kill_requested || !self.actor_templates().any(|(id, _)| id == placement) {
            return Err("Choose an actor from the current mission.".into());
        }
        let g = &self.mission.game;
        match self.mission.episode {
            // Elimination waits for exactly the original number of actors.
            2 if g.episode_step <= 1 => {
                return Err("Wait for the elimination counter to start.".into());
            }
            // Initializing another tail task changes both the distance
            // alarm and the mission-wide loss condition.
            3 if g.episode_step <= 6
                && self.roster.layout.placements[placement].guard_mode == 45 =>
            {
                return Err("The pursuit already has a target. Choose another actor.".into());
            }
            // Step 17 waits for every task to finish dying with combat
            // disabled. The bank handoff later expects an empty roster.
            33 if matches!(g.episode_step, 17 | 22 | 23) => {
                return Err("Wait for the next boss group to appear.".into());
            }
            // The intro records every actor in the slots after the player.
            33 if (5..=14).contains(&g.episode_step)
                && self.roster.active_count() >= g.slots.len() - 1 =>
            {
                return Err(
                    "All boss checkpoint slots are occupied. Try again after the intro.".into(),
                );
            }
            _ => (),
        }
        let point = Start {
            position: position.into(),
            yaw: crate::math::wrap(0.017453292 * f32::from(degrees.rem_euclid(360))),
        };
        let id = self.roster.place(
            (placement, point),
            &self.data,
            &self.stage,
            [Some(&self.player), self.partner.as_ref().map(|p| &p.player)],
            &mut self.mission,
            timer,
        )?;
        self.mission
            .clear_reused_lock(id, self.partner.as_deref_mut());
        Ok(id)
    }

    fn moved_hero(&mut self, partner: bool) {
        if self.objects.interrupt_wall(&mut self.streaming, partner)
            && !self.streaming.loading_route()
        {
            self.mission.map_control(false);
        }
    }

    pub fn edit_actor(&mut self, id: usize, edit: ActorEdit) -> Result<()> {
        self.check_edit(edit)?;
        let m = &mut self.mission;
        if self.player.actor.id == id {
            let point = destination(&self.player.actor, edit)?;
            self.streaming.teleport(&self.stage, point.position)?;
            move_player(
                &mut self.player,
                &self.data,
                &mut self.camera,
                m,
                point,
                &self.display,
            )?;
            self.moved_hero(false);
            return Ok(());
        }
        if let Some(p) = self
            .partner
            .as_deref_mut()
            .filter(|p| p.visible && p.player.actor.id == id)
        {
            p.selected(m, |p, m| {
                let point = destination(&p.player.actor, edit)?;
                move_player(
                    &mut p.player,
                    &p.data,
                    &mut p.camera,
                    m,
                    point,
                    &self.display,
                )
            })?;
            self.moved_hero(true);
            return Ok(());
        }
        let slot = id.checked_sub(0x100).ok_or("Select a mission enemy.")?;
        let required = matches!(edit, ActorEdit::Remove)
            && match &self.round {
                Some(round) => round.needs_practice_actor(&self.roster, slot),
                None => m.needs_story_actor(&self.roster, slot),
            };
        let enemy = self
            .roster
            .get_mut(slot)
            .filter(|e| e.unit.actor.id == id && !e.state.sleep && e.state.retire_step.is_none())
            .ok_or("Select an active mission enemy.")?;
        let actor = &mut enemy.unit.actor;
        // The guard has unlinked but the next player callback still reads
        // its escape. Remove retains that callback's view until enemy_reset.
        if actor.action == 0x48
            && !matches!(edit, ActorEdit::Remove)
            && std::iter::once(&self.player.actor)
                .chain(self.partner.as_ref().map(|p| &p.player.actor))
                .any(|hero| {
                    hero.action == 0x42
                        && matches!(hero.step, 2 | 3)
                        && hero.damage.target == Some(id)
                })
        {
            return Err("Wait for the guard to escape the throw.".into());
        }
        match edit {
            ActorEdit::Remove => {
                // A throw can reduce HP to zero well before both callbacks finish.
                if paired(actor) {
                    return Err(
                        "Wait for the paired action to finish before removing this actor.".into(),
                    );
                }
                if required {
                    return Err(if actor.life >= 1. {
                        "The mission needs this actor. Use Kill selected actor to defeat them."
                    } else {
                        "This actor is still needed for the mission."
                    }
                    .into());
                }
                // Both heroes select grabs, clashes and bodies before enemy_reset
                // runs. Unlink now, retaining the model through its normal teardown.
                if m.combat.corpses.ids().any(|body| body == id) {
                    m.combat.corpses.delete(id);
                }
                enemy.retire();
                enemy.unit.actor.leave_hit_list(&mut m.combat, false);
            }
            ActorEdit::Move(_) => {
                let point = destination(actor, edit)?;
                let falling = actor.pitfall;
                if m.episode == 3 && m.game.episode_step <= 6 && actor.guard.mode == 45 {
                    // This boss is still following a mission route. Entering
                    // combat state 17 would end the pursuit immediately.
                    enemy.unit.warp(&self.data, m, point, Warp::Pursuit)?;
                } else {
                    enemy.warp(&self.data, m, point)?;
                }
                moved_pose(&mut enemy.unit, &self.data, m, &self.display, falling);
            }
            ActorEdit::Defeat => {
                check_live(actor)?;
                actor.previous_life = actor.life;
                m.end_life(actor);
                actor.change_action(0x20);
                // Forced death precedes DamageHitCheck. Protect this field
                // like the first death callback so a queued counter cannot
                // replace it and leave the boss fighting at zero HP.
                actor.action_flags2 |= 0x800000;
                enemy
                    .unit
                    .weapons
                    .finish_action(actor, &mut enemy.unit.model);
                actor.update_contact(&mut m.combat, false);
                enemy.state.finish_defeat = true;
            }
        }
        Ok(())
    }
}

fn paired(actor: &Character) -> bool {
    actor.offset_partner.is_some()
        || actor.control_type == 0 && matches!(actor.action, 0x40 | 0x68)
        || actor.life < 1. && actor.action == 0x41 && actor.step < 6
        || actor.action == 0x69 && actor.step < 2
        || matches!(actor.action, 0x42..=0x47 | 0x4a | 0x4d | 0x4e)
}

fn check_live(actor: &Character) -> Result<()> {
    if actor.life < 1. || paired(actor) {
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

fn moved_pose(
    unit: &mut Player,
    data: &Resources,
    m: &mut Mission,
    display: &super::display::Display,
    falling: bool,
) {
    use tenchu_assets::kurenai::skin::Geometry;
    if falling {
        // AbyssCheck unlinks the body before the fatal drop. Warp only
        // relinks dead actors. An inactive guard must wait for its room.
        unit.camera_dummy_height = None;
        let c = &mut unit.actor;
        if c.control_type != 0 && c.flags & 0x4000 != 0 {
            c.flags |= 0x2000;
        } else {
            c.enter_hit_list(&mut m.combat, c.control_type == 0);
        }
    }
    unit.model.finish_pose(true);
    unit.model.cloth = Default::default();
    if let Some(skin) = display.skins.get(&unit.actor.model_resource)
        && let Geometry::Character(character) = &skin.geometry
    {
        crate::skin::Attachments::reposition(character, &mut unit.model);
    }
    unit.weapons.reposition(&unit.model, &data.weapons);
    unit.weapons.finish_action(&mut unit.actor, &mut unit.model);
    // Warp published the body before cancelling the old strike volumes.
    unit.actor
        .update_contact(&mut m.combat, unit.actor.control_type == 0);
    unit.store_pose(data, m);
}

fn move_player(
    player: &mut Player,
    data: &Resources,
    camera: &mut Camera,
    m: &mut Mission,
    point: Start,
    display: &super::display::Display,
) -> Result<()> {
    let falling = player.actor.pitfall;
    let hidden = m.enemy_control & 0x20 != 0 && player.model.skipped_request;
    player.warp(data, m, point, Warp::Neutral)?;
    player.check_bow(data)?;
    player.item.held = None;
    player.reticle = None;
    m.items.interrupt_use(player.actor.id);
    moved_pose(player, data, m, display, falling);
    player.model.skipped_request |= hidden;
    camera.reposition(player, &data.camera);
    Ok(())
}

//! Optional T1 adaptation: retain the corpse's authored pose and use the player's
//! existing crouch walk. Native T2's paired carry animation remains its own path.
use super::Game;
use crate::{
    Result,
    actor::{Actor, State as ActorState},
    ids::*,
    input::*,
    math::Position,
    terrain,
};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Dragging {
    pub enabled: bool,
    held: Option<Held>,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Held {
    actor: usize,
    root: usize,
    player: Position,
}

impl Dragging {
    pub fn configure(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.held = None;
        }
    }
    pub fn actor(&self) -> Option<usize> {
        self.held.map(|h| h.actor)
    }
}

fn settled(actor: &Actor) -> bool {
    !actor.scripted
        && actor.health == 0
        && actor.status == ActorState::Dead
        && actor.motion.loops < 0
        && actor.motion.action != MOT_DEAD_DROWN
        && actor.velocity[1] == 0
        && actor.map.height.abs() <= 160
        && actor.map.attribute & (2 | 12 | 0x100 | 0x200) == 0
        && actor.attribute & ATTR_SUSPEND == 0
        && actor.parts.len() == 15
        && actor.kind < 0x60
}

impl Game {
    fn drag_ready(&self) -> bool {
        let player = self.player();
        !self.cinematic.active
            && !player.scripted
            && self.intelligence.action_halt == crate::ai::Halt::Running
            && self.trial.is_none()
            && player.health > 0
            && player.free_stance()
            && player.map.height.abs() <= 160
            && player.velocity[1] == 0
            && player.map.attribute & (2 | 12 | 0x100 | 0x200) == 0
    }

    fn drag_passage(&self, from: Position, to: Position) -> Result<bool> {
        let delta = to.wrapping_sub(from);
        let count =
            (delta.x.unsigned_abs().max(delta.z.unsigned_abs()) / 40 + 1).clamp(1, 64) as i32;
        let step = delta.map(|n| (n / count) as i16).to_array();
        Ok(terrain::passage(
            &self.mission.terrain,
            &mut terrain::Cursor::new(&self.mission.terrain),
            from.wrapping_sub(Position::new(0, 150, 0)),
            step,
            (count + 1) as i16,
        )?
        .is_none())
    }

    pub(crate) fn drag_input(&mut self, input: u16) -> Result<u16> {
        if !self.combat.dragging.enabled
            || input & (R1 | CIRCLE) != (R1 | CIRCLE)
            || !self.drag_ready()
        {
            self.combat.dragging.held = None;
            return Ok(input);
        }
        if self.combat.dragging.held.is_some_and(|held| {
            self.roster
                .actors
                .get(held.actor)
                .and_then(Option::as_ref)
                .is_none_or(|a| a.root_model != held.root || !settled(a))
        }) {
            self.combat.dragging.held = None;
        }
        let player = self.player().position;
        if self.combat.dragging.held.is_none() {
            let mut candidates: Vec<_> = self
                .roster
                .actors
                .iter()
                .flatten()
                .filter(|a| {
                    a.id != self.player_id
                        && settled(a)
                        && (a.position.y - player.y).abs() <= 500
                        && !self.dragged_by_partner(a.id)
                })
                .filter_map(|a| {
                    let position = a
                        .motion
                        .pose
                        .matrices(&self.math, a.root(&self.math))
                        .first()?
                        .translation;
                    let dx = i64::from(position.x) - i64::from(player.x);
                    let dz = i64::from(position.z) - i64::from(player.z);
                    let distance = dx * dx + dz * dz;
                    (distance <= 1500 * 1500).then_some((
                        distance,
                        a.id,
                        a.root_model,
                        Position::new(position.x, a.position.y, position.z),
                    ))
                })
                .collect();
            candidates.sort_by_key(|c| (c.0, c.1));
            for (_, actor, root, position) in candidates {
                if self.drag_passage(player, position)? {
                    self.combat.dragging.held = Some(Held {
                        actor,
                        root,
                        player,
                    });
                    break;
                }
            }
        }
        if let Some(held) = &mut self.combat.dragging.held {
            held.player = player;
            let crouch = if self.player().circle_guards(&self.intelligence) {
                R1
            } else {
                CIRCLE
            };
            // No roll, attack, item or jump command while the body is held.
            return Ok((input & 0xf000) | crouch);
        }
        Ok(input)
    }

    pub(crate) fn drag_body(&mut self) -> Result<()> {
        let Some(held) = self.combat.dragging.held else {
            return Ok(());
        };
        if !self.drag_ready() {
            self.combat.dragging.held = None;
            return Ok(());
        }
        let delta = self.player().position.wrapping_sub(held.player);
        if delta == Position::ZERO {
            return Ok(());
        }
        if delta.to_array().iter().any(|n| n.unsigned_abs() > 500) {
            self.combat.dragging.held = None;
            return Ok(());
        }
        let Some(actor) = self
            .roster
            .actors
            .get(held.actor)
            .and_then(Option::as_ref)
            .filter(|a| a.root_model == held.root && settled(a))
        else {
            self.combat.dragging.held = None;
            return Ok(());
        };
        let old = actor.position;
        let next = old.wrapping_add(delta);
        let width = i32::from(self.mission.characters[actor.definition].width);
        let probe = terrain::vector(
            &self.mission.terrain,
            &mut terrain::Cursor::new(&self.mission.terrain),
            next,
            width,
            terrain::STEP_DOWN,
        )?;
        let center = actor
            .motion
            .pose
            .matrices(&self.math, actor.root(&self.math))
            .first()
            .map_or(old, |m| m.translation);
        let center = Position::new(center.x, old.y, center.z);
        let body_probe = terrain::vector(
            &self.mission.terrain,
            &mut terrain::Cursor::new(&self.mission.terrain),
            center.wrapping_add(delta),
            width,
            terrain::STEP_DOWN,
        )?;
        if [probe, body_probe].iter().any(|p| {
            p.level == terrain::NONE
                || p.vector != 0
                || p.height.abs() > 150
                || p.attribute & (2 | 12 | 0x100 | 0x200) != 0
        }) || !self.drag_passage(center, center.wrapping_add(delta))?
        {
            self.combat.dragging.held = None;
            return Ok(());
        }
        let actor = self.roster.get_mut(held.actor);
        actor.position = Position::new(next.x, probe.level, next.z);
        actor.velocity = [0; 3];
        actor.map = probe;
        actor.map.height = 0;
        self.scene.set_translation(actor.root_model, actor.position);
        actor.initialize_rendered(&self.scene, &self.math);
        Ok(())
    }
}

//! Shared-world co-op. Player-local source state is selected before running the
//! existing scalar controllers; the actor, collision, item and RNG state is shared.

use super::{Game, navigation::Navigation, walking};
use crate::{
    Result,
    actor::{Combat, Context, State},
    ai::Intelligence,
    camera::{Camera, Environment},
    hud::Hud,
    ids::{ATTR_CUSTOMAI, ATTR_SUSPEND},
    math::{Matrix, Position},
    roster::Actors,
};

mod rules;
#[cfg(test)]
mod tests;
pub use rules::Rules;

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Command {
    pub buttons: u16,
    pub navigation: Navigation,
    pub walking: bool,
    pub sheathe: bool,
    pub bandage: bool,
    pub disconnected: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Player {
    connected: bool,
    actor: usize,
    camera: Camera,
    hud: Hud,
    intelligence: Intelligence,
    combat: Combat,
    navigation: Navigation,
    walking: Option<walking::State>,
    input: u16,
    rendered_view: Matrix,
    disguise: crate::items::disguise::Disguise,
    dog_actor: Option<usize>,
    sprites: Vec<crate::hud::Sprite>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Coop {
    players: Vec<Player>,
    selected: usize,
    owners: Vec<Option<usize>>,
}

impl Game {
    pub(crate) fn voices(&self) -> impl Iterator<Item = &crate::audio::Voice> {
        self.intelligence
            .voices
            .iter()
            .chain(self.coop.iter().flat_map(|state| {
                state
                    .players
                    .iter()
                    .enumerate()
                    .filter(|(slot, _)| *slot != state.selected)
                    .flat_map(|(_, player)| player.intelligence.voices.iter())
            }))
    }

    pub fn player_count(&self) -> usize {
        self.coop.as_ref().map_or(1, |s| s.players.len())
    }

    pub fn player_actor(&self, slot: usize) -> Option<usize> {
        match &self.coop {
            Some(state) => state.players.get(slot).map(|p| p.actor),
            None => (slot == 0).then_some(self.player_id),
        }
    }

    pub fn selected_player(&self) -> usize {
        self.coop.as_ref().map_or(0, |s| s.selected)
    }

    /// Starts a shared mission with shared objectives and without campaign cinematics.
    /// Capacity is chosen by the session, not fixed at two in the simulation.
    pub fn enable_coop(&mut self, count: usize) -> Result<()> {
        if self.coop.is_some() || self.trial.is_some() || count == 0 {
            return Err("Co-op requires a new mission and at least one player".into());
        }
        let original = self.player().clone();
        let mut players = Vec::with_capacity(count);
        for slot in 0..count {
            let actor = if slot == 0 {
                self.player_id
            } else {
                let id = self.roster.spawn(
                    original.kind,
                    original.position,
                    original.rotation[1],
                    &mut Context {
                        mission: &mut self.mission,
                        math: &self.math,
                        body: &self.body,
                        cursor: &mut self.cursor,
                        random: &mut self.random,
                        effects: &mut self.effects,
                        scene: &mut self.scene,
                        collision: &mut self.collision,
                        camera: &mut self.camera,
                        drawing: &mut self.drawing,
                    },
                )?;
                let actor = self.roster.get_mut(id);
                actor.setup_think(0x1111)?;
                actor.inventory = original.inventory;
                actor.sheathing = original.sheathing.clone();
                actor.bleeding = original.bleeding.clone();
                actor.sheathing_motions = original.sheathing_motions.clone();
                actor.initialize_rendered(&self.scene, &self.math);
                id
            };
            let mut disguise = self.items.disguise.clone();
            disguise.player = actor;
            players.push(Player {
                connected: true,
                actor,
                camera: self.camera.clone(),
                hud: self.hud.clone(),
                intelligence: self.intelligence.clone(),
                combat: self.combat.clone(),
                navigation: Navigation::default(),
                walking: self.walking,
                input: 0,
                sprites: Vec::new(),
                rendered_view: self.rendered_view,
                disguise,
                dog_actor: if slot == 0 {
                    self.items.dog_actor
                } else {
                    None
                },
            });
        }
        self.roster.players = players.iter().map(|p| p.actor).collect();
        // All players update before NPCs, in the same order on every client.
        let ids = &self.roster.players;
        self.roster
            .order
            .sort_by_key(|id| ids.iter().position(|p| p == id).unwrap_or(ids.len()));
        self.events =
            super::events::Events::new(&self.mission.scripts.events, &self.roster, self.player_id);
        self.cinematic = super::cinematic::Cinematic::default();
        self.intelligence.cinematic = false;
        for spawn in &self.mission.story {
            if let Some(id) = self.roster.find(spawn.kind) {
                let actor = self.roster.get_mut(id);
                if actor.health < 0 {
                    actor.health = actor.max_health;
                    actor.attribute |= ATTR_CUSTOMAI;
                }
            }
        }
        self.items.multiplayer = true;
        while self.items.slots.len() < crate::items::CAPACITY * count {
            let model = self.scene.add(Some(0), Matrix::default());
            self.items.slots.push(crate::items::Item::new(model));
        }
        self.roster.coop_rules = Some(Rules::default());
        self.coop = Some(Coop {
            players,
            selected: 0,
            owners: Vec::new(),
        });
        self.activate_coop()?;
        Ok(())
    }

    /// Selects the player's camera, HUD and controls for presentation or a source
    /// controller. Switching away and back is an exact state round trip.
    pub fn select_coop_player(&mut self, slot: usize) -> Result<()> {
        let Some(state) = &mut self.coop else {
            return if slot == 0 {
                Ok(())
            } else {
                Err("No co-op session".into())
            };
        };
        if slot >= state.players.len() {
            return Err("Invalid co-op player".into());
        }
        if state.selected == slot {
            return Ok(());
        }
        for index in [state.selected, slot] {
            let player = &mut state.players[index];
            std::mem::swap(&mut self.items.disguise, &mut player.disguise);
            std::mem::swap(&mut self.items.dog_actor, &mut player.dog_actor);
            std::mem::swap(&mut self.items.sprites, &mut player.sprites);
            std::mem::swap(&mut self.camera, &mut player.camera);
            std::mem::swap(&mut self.hud, &mut player.hud);
            std::mem::swap(&mut self.intelligence, &mut player.intelligence);
            std::mem::swap(&mut self.combat, &mut player.combat);
            std::mem::swap(&mut self.navigation, &mut player.navigation);
            std::mem::swap(&mut self.walking, &mut player.walking);
            std::mem::swap(&mut self.input, &mut player.input);
            std::mem::swap(&mut self.rendered_view, &mut player.rendered_view);
        }
        state.selected = slot;
        self.player_id = state.players[slot].actor;
        Ok(())
    }

    /// Canonical tick entry point. Network packets contain only these commands;
    /// assets and platform input state never participate in the wire format.
    pub fn step_coop(&mut self, commands: &[Command]) -> Result<()> {
        if self.coop.is_none() || commands.len() != self.player_count() {
            return Err("Co-op command count does not match the session".into());
        }
        for (slot, command) in commands.iter().enumerate() {
            self.select_coop_player(slot)?;
            let player = &mut self.coop.as_mut().unwrap().players[slot];
            if player.connected && command.disconnected {
                self.items.cancel_pickup(self.player_id);
            }
            player.connected = !command.disconnected;
            if command.disconnected {
                // Suspend before collision runs, including weapons already mid-swing.
                self.roster.get_mut(self.player_id).attribute |= ATTR_SUSPEND;
                for contact in &mut self.collision.slots[..self.collision.len] {
                    if contact.actor() == Some(self.player_id)
                        && let Some(model) = contact.model
                    {
                        self.scene.models[model].attribute &=
                            !(crate::scene::COLLIDE | crate::scene::CONFLICT);
                        contact.results.fill(0);
                        contact.count = 0;
                    }
                }
                self.input = 0;
                self.navigation = Navigation::default();
                continue;
            }
            if self.hud.flag_selected()
                && command.buttons & crate::input::TRIANGLE != 0
                && self.player().pad.held & crate::input::TRIANGLE == 0
            {
                self.drop_carried_flag(slot);
            }
            let player = self.roster.get_mut(self.player_id);
            if let Some(state) = &mut player.sheathing {
                state.input(command.sheathe);
            }
            if let Some(state) = &mut player.bleeding {
                state.input(command.bandage);
            }
            self.input = command.buttons;
            self.navigation = command.navigation;
            if let Some(walk) = &mut self.walking {
                walk.held = command.walking;
            }
        }
        self.select_coop_player(0)?;
        self.step(self.input)
    }

    pub(super) fn prepare_coop_tick(&mut self) -> Result<()> {
        if self.coop.is_some() {
            for slot in 0..self.player_count() {
                self.select_coop_player(slot)?;
                self.intelligence.voices.clear();
                self.items.sprites.clear();
            }
            self.select_coop_player(0)?;
        }
        Ok(())
    }

    pub(super) fn advance_coop_cameras(&mut self) -> Result<()> {
        for slot in 1..self.player_count() {
            self.select_coop_player(slot)?;
            let navigation = std::mem::take(&mut self.navigation);
            self.camera.initial_pitch = navigation.aim_pitch.map(|p| p.clamp(-910, 910));
            if let Some(heading) = navigation.heading {
                self.steer_player(heading);
            }
            self.input = self.drag_input(self.input)?;
            let focus = self.imported_kill_focus().unwrap_or(self.player_id);
            self.camera.advance(
                self.roster.get(focus),
                self.input,
                &mut Environment {
                    terrain: &self.mission.terrain,
                    cursor: &mut self.cursor,
                    math: &self.math,
                    body: &self.body,
                },
                &mut self.scene,
            )?;
            if let Some(view) = navigation.camera
                && self.player_can_orbit()
            {
                self.camera
                    .set_view(view.position, view.target, &self.math)?;
            }
            if self.combat.executions.started()
                && self.player().health <= 0
                && !self
                    .combat
                    .executions
                    .playing(&self.roster, self.player().root_model)
            {
                self.intelligence.clear_death_alert();
            }
            self.rendered_view = self.camera.view;
        }
        self.select_coop_player(0)
    }

    pub(super) fn coop_owner(&mut self, id: usize) -> Result<usize> {
        let seen = self.coop_sight(id)?;
        let Some(state) = &mut self.coop else {
            return Ok(0);
        };
        if let Some(slot) = state.players.iter().position(|p| p.actor == id) {
            return Ok(slot);
        }
        if let Some(owner) = self
            .items
            .slots
            .iter()
            .find(|item| item.summoned_dog() == Some(id))
            .and_then(|item| item.owner())
            .and_then(|owner| state.players.iter().position(|p| p.actor == owner))
        {
            return Ok(owner);
        }
        state.owners.resize(self.roster.actors.len(), None);
        let actor = self.roster.get(id);
        let distance = |slot: usize| {
            let player = self.roster.get(state.players[slot].actor);
            if player.health <= 0 || !state.players[slot].connected {
                return i32::MAX;
            }
            self.math.length_wide(Position::from_fn(|i| {
                actor.position[i].wrapping_sub(player.position[i])
            }))
        };
        // A paired action must finish with its original partner, even after death.
        let paired = (matches!(actor.status, State::Action | State::Dead)
            && actor.motion.loops >= 0)
            .then(|| {
                state.players.iter().position(|p| {
                    let player = self.roster.get(p.actor);
                    actor.target == Some(player.root_model)
                        && player.target == Some(actor.root_model)
                })
            })
            .flatten();
        let previous = state.owners[id];
        let old = previous.unwrap_or(0);
        let attacker = actor
            .hit
            .and_then(|hit| self.collision.slots[hit].actor())
            .and_then(|id| state.players.iter().position(|p| p.actor == id))
            .filter(|&slot| distance(slot) < 17000);
        let owner = paired.or(attacker).unwrap_or_else(|| {
            if seen.get(old) == Some(&true) {
                old
            } else if let Some(slot) = (0..seen.len())
                .filter(|&i| seen[i])
                .min_by_key(|&i| distance(i))
            {
                slot
            } else if previous.is_some() && distance(old) < 17000 {
                old
            } else {
                (0..state.players.len())
                    .min_by_key(|&slot| distance(slot))
                    .unwrap_or(0)
            }
        });
        let previous_root = self.roster.get(state.players[old].actor).root_model;
        let root = self.roster.get(state.players[owner].actor).root_model;
        let actor = self.roster.get_mut(id);
        if actor.target == Some(previous_root) || actor.target.is_none() {
            actor.target = Some(root);
        }
        state.owners[id] = Some(owner);
        Ok(owner)
    }

    fn coop_sight(&mut self, id: usize) -> Result<Vec<bool>> {
        use crate::actor::sight::{Detection, Search, Sight};
        let Some(state) = &self.coop else {
            return Ok(Vec::new());
        };
        let actor = self.roster.get(id);
        let collision_slot = self.scene.models[actor.parts[0]]
            .conflict
            .map_or(-1, |s| s as i32);
        if self.roster.players.contains(&id)
            || actor.health <= 0
            || actor.attribute & (ATTR_SUSPEND | ATTR_CUSTOMAI) != ATTR_CUSTOMAI
            || self.clock.wrapping_add(collision_slot) & 31 != 0
        {
            return Ok(Vec::new());
        }
        let mut seen = Vec::with_capacity(state.players.len());
        let mut context = Context {
            mission: &mut self.mission,
            math: &self.math,
            body: &self.body,
            cursor: &mut self.cursor,
            random: &mut self.random,
            effects: &mut self.effects,
            scene: &mut self.scene,
            collision: &mut self.collision,
            camera: &mut self.camera,
            drawing: &mut self.drawing,
        };
        for (slot, player) in state.players.iter().enumerate() {
            let target = self.roster.get(player.actor);
            let intelligence = if slot == state.selected {
                &self.intelligence
            } else {
                &player.intelligence
            };
            let visible = player.connected
                && target.health > 0
                && !intelligence.ignore_player
                && !matches!(target.active_item, 11 | 18)
                && Sight::default().search(
                    Search {
                        owner: actor,
                        target: Some(context.scene.models[target.root_model].local.translation),
                        player: crate::ai::Player::new(target, &context),
                        clock: self.clock,
                        alert: intelligence.alert,
                        range_percent: target.sight_percent(intelligence.sight_percent),
                        all_active: true,
                    },
                    &mut context,
                )? == Detection::Seen;
            seen.push(visible);
        }
        Ok(seen)
    }

    pub(super) fn dragged_by_partner(&self, actor: usize) -> bool {
        self.coop.as_ref().is_some_and(|state| {
            state.players.iter().enumerate().any(|(slot, player)| {
                slot != state.selected
                    && player.connected
                    && player.combat.dragging.actor() == Some(actor)
            })
        })
    }

    pub(super) fn living_coop_actors(&self) -> impl Iterator<Item = usize> + '_ {
        self.roster
            .players
            .iter()
            .enumerate()
            .filter_map(|(slot, &id)| {
                (self.coop_connected(slot) && self.roster.get(id).health > 0).then_some(id)
            })
    }

    pub(super) fn coop_positions(&self) -> Vec<Position> {
        self.living_coop_actors()
            .map(|id| self.roster.get(id).position)
            .collect()
    }

    pub(super) fn activate_coop(&mut self) -> Result<()> {
        let positions = self.coop_positions();
        for &id in &self.roster.order {
            if self.roster.players.contains(&id)
                || self
                    .roster
                    .arena
                    .as_ref()
                    .is_some_and(|s| s.escort_actor == Some(id))
            {
                continue;
            }
            let actor = self.roster.actors[id].as_mut().unwrap();
            let near = positions.iter().any(|p| {
                self.math
                    .length_wide(Position::from_fn(|i| actor.position[i].wrapping_sub(p[i])))
                    < 17000
            });
            // Script placeholders (including the un-summoned dog) stay asleep.
            if actor.health < 0 || (actor.kind == 0xa9 && actor.script_kind.is_none()) {
                continue;
            }
            if self.roster.keep_all_active
                || near
                || actor.status == State::Action
                || actor.health == 0
            {
                actor.attribute &= !ATTR_SUSPEND;
                if self.scene.models[actor.parts[0]].conflict.is_some() {
                    self.scene.models[actor.parts[0]].attribute |= crate::scene::COLLIDE;
                }
            } else {
                actor.attribute |= ATTR_SUSPEND;
                self.scene.models[actor.parts[0]].attribute &= !crate::scene::COLLIDE;
            }
        }
        Ok(())
    }

    pub(super) fn step_coop_items(&mut self, positions: &[Position]) -> Result<()> {
        for id in 0..self.items.slots.len() {
            let owner = self.items.slots[id]
                .owner()
                .filter(|&owner| self.roster.actors.get(owner).is_some_and(Option::is_some))
                .map(|owner| self.coop_owner(owner))
                .transpose()?;
            let slot = owner.unwrap_or(0);
            self.select_coop_player(slot)?;
            let mut context = Context {
                mission: &mut self.mission,
                math: &self.math,
                body: &self.body,
                cursor: &mut self.cursor,
                random: &mut self.random,
                effects: &mut self.effects,
                scene: &mut self.scene,
                collision: &mut self.collision,
                camera: &mut self.camera,
                drawing: &mut self.drawing,
            };
            if id == 0 && self.clock % 10 == 0 {
                self.items.update_contacts(&mut context, positions)?;
            }
            self.items.process(
                id,
                &mut Actors::new(&mut self.roster),
                &mut self.intelligence,
                self.player_id,
                self.clock,
                &mut context,
            )?;
        }
        self.select_coop_player(0)
    }
}

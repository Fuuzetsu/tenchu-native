pub mod arena;
mod checkpoint;
pub mod coop;
use crate::actor::State as ActorState;
use crate::math::Position;
pub mod activation;
pub mod bleeding;
pub mod cinematic;
mod debug;
pub mod dismemberment;
pub mod dragging;
pub mod events;
pub mod executions;
pub mod moveset;
pub mod navigation;
#[cfg(test)]
mod retail_tests;
pub mod score;
mod setup;
pub mod sheathing;
pub mod trial;
pub mod walking;
pub use setup::Statistics;

use crate::{
    Result,
    actor::{Actor, Context},
    ai::{Controller, Intelligence, Player},
    camera::{Camera, Environment},
    collision::Collision,
    construction::Construction,
    drawing::Drawing,
    effects::Effects,
    math::Math,
    random::Random,
    roster::Roster,
    scene::Scene,
    terrain::Cursor,
};
use tenchu_assets::{
    executable::{BodyTables, Command, Executable},
    stage::MissionAssets,
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub trial: Option<trial::State>,
    pub mission: MissionAssets,
    pub math: Math,
    pub roster: Roster,
    pub player_id: usize,
    pub statistics: setup::Statistics,
    pub random: Random,
    pub effects: Effects,
    pub items: crate::items::Items,
    #[serde(skip)]
    pub fixed_items: Option<[Option<u8>; 19]>,
    pub misc: crate::misc::Misc,
    pub hud: crate::hud::Hud,
    pub tick: u64,
    pub clock: i32,
    pub input: u16,
    pub rendered_view: crate::math::Matrix,
    pub cinematic: cinematic::Cinematic,
    pub events: events::Events,
    pub music: Vec<Option<i16>>,
    pub scene: Scene,
    pub collision: Collision,
    pub camera: Camera,
    pub intelligence: Intelligence,
    pub combat: crate::actor::Combat,
    pub visible: Vec<usize>,
    pub activation: activation::Activation,
    pub drawing: Drawing,
    pub construction: Construction,
    pub moveset: moveset::State,
    pub navigation: navigation::Navigation,
    pub walking: Option<walking::State>,
    pub(crate) body: BodyTables,
    pub(crate) commands: Vec<Command>,
    pub(crate) cursor: Cursor,
    pub(crate) sound_appearance: Vec<i16>,
    pub coop: Option<coop::Coop>,
}

impl Game {
    pub fn new(
        mission: MissionAssets,
        executable: &Executable,
        character: i16,
        seed: u32,
    ) -> Result<Self> {
        Self::with_random(mission, executable, character, Random::new(seed))
    }

    pub fn equipped(
        mission: MissionAssets,
        executable: &Executable,
        character: i16,
        seed: u32,
        difficulty: crate::ai::Difficulty,
        mut inventory: [u8; 20],
    ) -> Result<Self> {
        let mut game = Self::new(mission, executable, character, seed)?;
        game.intelligence.difficulty = difficulty;
        game.combat.armor = inventory[19] != 0;
        inventory[19] = 0;
        game.roster.get_mut(game.player_id).inventory[..20].copy_from_slice(&inventory);
        Ok(game)
    }

    pub fn with_random(
        mut mission: MissionAssets,
        executable: &Executable,
        character: i16,
        mut random: Random,
    ) -> Result<Self> {
        let math = Math {
            tables: executable.math_tables()?,
        };
        let sound_appearance = if let Some(trial) = &mission.trial {
            trial.appearance.clone()
        } else {
            executable.appearance(mission.stage.id)?
        };
        let body = executable.body_tables()?;
        let commands = executable.commands()?;
        let mut cursor = Cursor::new(&mission.terrain);
        let mut effects = Effects::default();
        let mut scene = Scene::default();
        let mut drawing = Drawing::default();
        let mut items = crate::items::Items::new(&mut scene);
        let construction = Construction::new(&mission, &mut scene, &math)?;
        let mut misc = crate::misc::Misc::new(&mission, &mut scene);
        let mut collision = Collision::default();
        let mut camera = Camera::new(
            tenchu_assets::camera::CameraTables::load(executable)?,
            mission.stage.start.into(),
            &math,
        )?;
        let mut context = Context {
            mission: &mut mission,
            math: &math,
            body: &body,
            cursor: &mut cursor,
            random: &mut random,
            effects: &mut effects,
            scene: &mut scene,
            collision: &mut collision,
            camera: &mut camera,
            drawing: &mut drawing,
        };
        let mut roster = Roster::default();
        let (player_id, statistics) =
            setup::construct(&mut roster, &mut items, &mut misc, character, &mut context)?;
        roster.get_mut(player_id).initialize_rendered(&scene, &math);
        let events = events::Events::new(&mission.scripts.events, &roster, player_id);
        let rendered_view = camera.view;
        let trial = mission.trial.as_ref().map(|_| trial::State::default());
        let mut game = Self {
            trial,
            mission,
            math,
            body,
            commands,
            cursor,
            random,
            effects,
            items,
            fixed_items: None,
            misc,
            hud: crate::hud::Hud::new(executable)?,
            roster,
            player_id,
            statistics,
            tick: 0,
            clock: 0,
            input: 0,
            rendered_view,
            cinematic: cinematic::Cinematic::default(),
            events,
            music: Vec::new(),
            scene,
            collision,
            camera,
            intelligence: Intelligence::default(),
            combat: crate::actor::Combat::default(),
            visible: vec![player_id],
            activation: activation::Activation::default(),
            drawing,
            construction,
            sound_appearance,
            moveset: moveset::State::default(),
            navigation: navigation::Navigation::default(),
            walking: None,
            coop: None,
        };
        if game.trial.is_some() {
            game.activate_trial(true)?;
        }
        Ok(game)
    }

    pub fn player(&self) -> &Actor {
        self.roster.get(self.player_id)
    }

    pub fn step(&mut self, input: u16) -> Result<()> {
        self.step_recorded(input, crate::drawing::Cadence::default())
    }

    /// Replays observed console cadence without tying simulation to host rendering.
    pub fn step_recorded(&mut self, input: u16, cadence: crate::drawing::Cadence) -> Result<()> {
        if self.begin_recorded_update(input, cadence.step)? {
            self.finish_recorded_update(cadence.display_swap)?;
        }
        Ok(())
    }

    /// Stops before EndDrawing so a reference replay can inspect the update.
    pub fn begin_recorded_update(
        &mut self,
        input: u16,
        step: crate::drawing::Step,
    ) -> Result<bool> {
        self.begin_update(input, step, false)
    }

    /// Advance authored events and scenes, without running ordinary gameplay.
    /// Hosts supply their actor observations before calling this at 30 Hz.
    pub fn step_cinematic(&mut self, input: u16) -> Result<bool> {
        let active = self.cinematic.active;
        let updated = self.begin_update(input, crate::drawing::Step::Normal, true)?;
        if updated {
            self.finish_recorded_update(true)?;
        }
        Ok(active || updated)
    }

    fn begin_update(
        &mut self,
        input: u16,
        step: crate::drawing::Step,
        cinematic_only: bool,
    ) -> Result<bool> {
        self.prepare_coop_tick()?;
        let navigation = std::mem::take(&mut self.navigation);
        self.camera.initial_pitch = navigation.aim_pitch.map(|pitch| pitch.clamp(-910, 910));
        self.drawing.step = step;
        self.tick += 1;
        self.cinematic.changed_actors.clear();
        self.music.clear();
        for movement in self.effects.texture_moves.drain(..).rev() {
            self.mission
                .vram
                .copy_rect(movement.source, movement.destination)?;
        }
        if self.cinematic.tail > 0 {
            self.cinematic.tail -= 1;
            self.intelligence.voices.clear();
            self.effects.sounds.clear();
            self.effects.rumble.clear();
            if self.cinematic.tail == 0 {
                self.cinematic.active = false;
                self.music.push(None);
            }
            return Ok(false);
        }
        if !self.cinematic.active {
            self.input = input;
        }
        self.roster.begin_tick();
        self.intelligence.voices.clear();
        self.effects.begin_tick();
        self.items.begin_tick();
        self.drawing.bytes = 0;
        if self.trial.is_some() {
            if self.clock % 30 == 0 {
                self.activate_trial(false)?;
            }
        } else {
            self.stage_sequence()?;
        }
        if self.events.outcome != events::Outcome::Running
            || (cinematic_only && !self.cinematic.active)
        {
            return Ok(false);
        }
        self.visible.clear();
        self.cinematic.frame = self.cinematic.active;
        if let Some(heading) = navigation.heading {
            self.steer_player(heading);
        }
        let input = if self.cinematic.active {
            self.cinematic.input
        } else {
            input
        };
        let input = self.drag_input(input)?;
        if self.coop.is_some() {
            self.input = input;
        }
        self.collision.compute(&mut self.scene)?;
        self.filter_coop_contacts();
        if self.trial.is_none() {
            self.clock = self.clock.wrapping_add(1);
        }
        if self.cinematic.active {
            self.cinematic_camera(input)?;
        } else {
            let focus = self.imported_kill_focus();
            self.camera.advance(
                self.roster.get(
                    self.trial
                        .as_ref()
                        .and_then(|s| s.focus)
                        .or(focus)
                        .unwrap_or(self.player_id),
                ),
                input,
                &mut Environment {
                    terrain: &self.mission.terrain,
                    cursor: &mut self.cursor,
                    math: &self.math,
                    body: &self.body,
                },
                &mut self.scene,
            )?;
        }
        if !self.cinematic.active
            && let Some(camera) = navigation.camera
            && self.player_can_orbit()
        {
            self.camera
                .set_view(camera.position, camera.target, &self.math)?;
        }
        if self.combat.executions.started()
            && self.player().health <= 0
            && !self
                .combat
                .executions
                .playing(&self.roster, self.player().root_model)
        {
            // The paired victim has no collision body, so its AI no longer resets KI.
            self.intelligence.clear_death_alert();
        }
        self.advance_coop_cameras()?;
        self.update_actors(input)?;
        if self.combat.executions.started()
            && self.player().health <= 0
            && !self
                .combat
                .executions
                .playing(&self.roster, self.player().root_model)
        {
            self.intelligence.clear_death_alert();
        }
        for slot in 0..self.player_count() {
            self.select_coop_player(slot)?;
            self.drag_body()?;
            self.statistics.enemies = self
                .statistics
                .enemies
                .wrapping_add(self.intelligence.population_delta[0]);
            self.statistics.citizens = self
                .statistics
                .citizens
                .wrapping_add(self.intelligence.population_delta[1]);
            self.intelligence.population_delta = [0; 2];
        }
        self.select_coop_player(0)?;
        if !self.cinematic.active && self.trial.is_none() {
            self.activate()?;
        }
        if self.drawing.step != crate::drawing::Step::Skipped {
            self.drawing.fog = true;
            self.drawing.bytes += self.construction.packets(
                &self.mission,
                &mut self.scene,
                &self.camera,
                &self.drawing.subdivision,
            )?;
        }
        self.effects.step(
            &mut self.random,
            crate::effects::View {
                position: self.camera.position,
                matrix: self.camera.view,
            },
            &mut self.scene,
            &mut crate::effects::Environment {
                terrain: &self.mission.terrain,
                cursor: &mut self.cursor,
                clock: self.clock,
                owner_position: self.roster.get(self.player_id).position,
                reference: self.camera.reference,
            },
        )?;
        self.drawing
            .effects(&self.effects, &self.mission, &self.math, self.camera.view)?;
        let positions =
            (self.coop.is_some() && self.clock % 10 == 0).then(|| self.coop_positions());
        if self.coop.is_some() {
            self.step_coop_items(positions.as_deref().unwrap_or_default())?;
        } else {
            self.items.step(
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
                &mut self.roster,
                &mut self.intelligence,
                self.player_id,
                self.clock,
            )?;
            // Restore fixed quantities before the HUD reads counts and selects the next item.
            if let Some(counts) = self.fixed_items {
                self.set_inventory_counts(&counts);
            }
        }
        for slot in 0..self.player_count() {
            self.select_coop_player(slot)?;
            self.rendered_view = self.camera.view;
            self.hud.carried_flag = self
                .roster
                .arena
                .as_ref()
                .and_then(|s| {
                    s.summary
                        .flags
                        .iter()
                        .position(|flag| flag.carrier == Some(slot))
                })
                .map(|i| i as u8);
            for (actor, health, maximum) in self.combat.life_bars.drain(..) {
                let hidden = self
                    .roster
                    .arena
                    .as_ref()
                    .is_some_and(|s| !s.summary.settings.enemy_health)
                    && self.roster.players.contains(&actor)
                    && !self.roster.teammates(self.player_id, actor);
                if !hidden {
                    self.hud.request_life(actor, health, maximum);
                }
            }
            if self.cinematic.active
                || self
                    .trial
                    .as_ref()
                    .is_some_and(|s| s.phase != trial::Phase::Playing)
            {
                self.hud.sprites.clear();
                self.hud.map.clear();
            } else {
                self.cinematic.sprites.clear();
                let mut hud_context = crate::hud::Context {
                    mission: &self.mission,
                    math: &self.math,
                    effects: &mut self.effects,
                    drawing: &mut self.drawing,
                };
                self.hud.step(
                    self.roster.get(self.player_id),
                    self.intelligence.strain,
                    self.clock,
                    &mut hud_context,
                );
                self.hud.map.step(
                    self.trial.is_none() && self.input & crate::input::SELECT != 0,
                    self.roster.get(self.player_id),
                    &self.items,
                    &self.scene,
                    &mut self.hud.sprites,
                    &mut hud_context,
                );
            }
        }
        self.select_coop_player(0)?;
        if self.trial.is_some() {
            self.draw_trial_hud();
        }
        self.misc.step_for_players(
            self.clock,
            positions.as_deref(),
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
        if self.cinematic.active {
            self.cinematic_text();
        }
        for (i, &id) in self.visible.iter().enumerate() {
            self.roster.get_mut(id).prepare_draw(
                &mut self.scene,
                self.camera.view,
                i == 0 && self.coop.is_none(),
                &mut self.drawing,
                &self.mission,
            )?;
        }
        if self.trial.is_some() {
            self.trial_traps()?;
        }
        self.drawing.finish(self.clock);
        self.rendered_view = self.camera.view;
        Ok(true)
    }

    fn update_actors(&mut self, input: u16) -> Result<()> {
        let mut index = 0;
        while index < self.roster.order.len() {
            let id = self.roster.order[index];
            if self
                .roster
                .arena
                .as_ref()
                .is_some_and(|state| state.escort_actor == Some(id))
            {
                self.visible.push(id);
                index += 1;
                continue;
            }
            if self.coop.is_some() {
                let owner = self.coop_owner(id)?;
                self.select_coop_player(owner)?;
            }
            let input = if self.coop.is_some() {
                self.input
            } else {
                input
            };
            if self.roster.get(id).attribute & crate::ids::ATTR_SUSPEND == 0 {
                let replay_death = id == self.player_id
                    && self.combat.dismemberment.player
                    && self.player().status == ActorState::Dead
                    && self.player().motion.count == 5
                    && self.replays_player_death();
                let execution_active = self
                    .combat
                    .executions
                    .playing(&self.roster, self.player().root_model);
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
                let mut actor = self.roster.take(id);
                let balma = actor.kind == 0x85 && context.mission.balma_terrain.is_some();
                if balma {
                    context.swap_balma_terrain()?;
                }
                let result = (|| -> Result<()> {
                    let center = if context.scene.models[actor.parts[0]].conflict.is_some() {
                        let center = actor.collision_center(&context);
                        let other_player =
                            (id != self.player_id).then(|| self.roster.get(self.player_id));
                        if let Some(voice) =
                            actor.terrain_contact(&mut context, center, other_player)?
                        {
                            self.intelligence.voices.push(voice);
                        }
                        actor.body_contact(&mut context, center)?;
                        context
                            .scene
                            .set_translation(actor.root_model, actor.position);
                        let player = Player::new(
                            if id == self.player_id {
                                &actor
                            } else {
                                self.roster.get(self.player_id)
                            },
                            &context,
                        );
                        let player_executed = self.combat.executions.started()
                            && if id == self.player_id {
                                actor.health <= 0
                            } else {
                                self.roster.get(self.player_id).health <= 0
                            };
                        Controller::new(
                            &mut actor,
                            &mut self.roster,
                            &mut self.items,
                            &mut self.intelligence,
                            crate::ai::Input {
                                player_executed,
                                execution_active,
                                player,
                                clock: self.clock,
                                buttons: input,
                                commands: &self.commands,
                            },
                            &mut context,
                        )
                        .update()?;
                        actor.shadow(
                            &mut context,
                            &mut self.items,
                            &mut self.roster,
                            self.clock,
                        )?;
                        center
                    } else {
                        if actor.status == ActorState::Dead && id != self.player_id {
                            actor.corpse(
                                &mut context,
                                &mut crate::actor::ActionContext {
                                    replay_death,
                                    items: &mut self.items,
                                    roster: &mut self.roster,
                                    intelligence: &mut self.intelligence,
                                    statistics: &mut self.statistics,
                                    combat: &mut self.combat,
                                    player: self.player_id,
                                    walking: self.walking,
                                    selected_item: self.hud.selected,
                                    selected_bandage: self.hud.bandage_selected(),
                                    clock: self.clock,
                                },
                            )?;
                        }
                        Position::ZERO
                    };
                    if actor.control(
                        &mut context,
                        &self.commands,
                        center,
                        &mut crate::actor::ActionContext {
                            replay_death,
                            items: &mut self.items,
                            roster: &mut self.roster,
                            intelligence: &mut self.intelligence,
                            statistics: &mut self.statistics,
                            combat: &mut self.combat,
                            player: self.player_id,
                            walking: self.walking,
                            selected_item: self.hud.selected,
                            selected_bandage: self.hud.bandage_selected(),
                            clock: self.clock,
                        },
                    )? {
                        self.visible.push(id);
                        if self.intelligence.action_halt == crate::ai::Halt::Running {
                            if id == self.player_id {
                                actor.look_at_camera(&mut context)?;
                            } else {
                                actor.look_at_target(
                                    self.roster.get(self.player_id).root_model,
                                    &mut context,
                                )?;
                            }
                        }
                    }
                    Ok(())
                })();
                if balma {
                    context.swap_balma_terrain()?;
                }
                self.roster.restore(actor);
                result?;
            }
            index += 1;
        }
        for (model, _) in self.combat.finishing_hits.drain(..) {
            self.collision.remove(&mut self.scene, model);
        }
        self.select_coop_player(0)?;
        Ok(())
    }

    pub fn finish_recorded_update(&mut self, display_swap: bool) -> Result<()> {
        if display_swap {
            self.scene.finish_tick();
        }
        if self.trial.is_some() {
            self.clock = self.clock.wrapping_add(1);
            self.step_trial()?;
        } else {
            self.advance_cinematic()?;
        }
        Ok(())
    }
}

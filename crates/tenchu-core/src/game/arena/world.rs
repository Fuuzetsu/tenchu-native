use super::*;
use crate::game::Game;
use crate::{
    Result,
    actor::{Actor, Context},
    camera::Camera,
    hud::Hud,
    roster::Actors,
    scene::{Model, ModelId},
    terrain,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Original {
    actor: Actor,
    models: Vec<(ModelId, Model)>,
    body_size: [i16; 3],
    body_offset: [i16; 3],
    camera: Camera,
    hud: Hud,
    intelligence: crate::ai::Intelligence,
    combat: crate::actor::Combat,
    disguise: crate::items::disguise::Disguise,
}

impl Game {
    pub fn configure_arena(&mut self, settings: Settings) -> Result<()> {
        settings.validate()?;
        if settings.mode == Mode::Coop {
            return Ok(());
        }
        if self.coop.is_none()
            || self.tick != 0
            || self.roster.arena.is_some()
            || self.player_count() > 64
        {
            return Err("Match rules require a fresh multiplayer mission".into());
        }
        let mut spawns = vec![self.player().position];
        let width = self.mission.characters[self.player().definition].width;
        for &id in &self.roster.order {
            let actor = self.roster.get(id);
            if actor.health <= 0 || actor.kind & 0xf0 == 0xa0 {
                continue;
            }
            let mut position = actor.position;
            let mut cursor = terrain::Cursor::new(&self.mission.terrain);
            let floor = terrain::level(
                &self.mission.terrain,
                &mut cursor,
                Position::new(position.x, position.y.wrapping_sub(1000), position.z),
                0,
            )?;
            if floor == terrain::NONE {
                continue;
            }
            position.y = floor;
            let probe = terrain::vector(
                &self.mission.terrain,
                &mut cursor,
                position,
                i32::from(width),
                terrain::STEP_DOWN,
            )?;
            if probe.attribute & 0x204 == 0
                && !spawns.iter().any(|&p| distance(p, position) < 4_000_000)
            {
                spawns.push(position);
            }
        }
        let layout = if matches!(settings.mode, Mode::CaptureTheFlag | Mode::Escort) {
            Some(routes::Layout::build(&self.mission.terrain, &spawns)?)
        } else {
            None
        };
        let mut route = layout
            .as_ref()
            .map(|l| l.routes[usize::from(settings.escort_route)].clone());
        if settings.escort_reverse
            && let Some(route) = &mut route
        {
            route.reverse();
        }

        let mut bases = [spawns[0]; 2];
        if settings.mode == Mode::CaptureTheFlag {
            bases = layout.as_ref().unwrap().bases;
        } else if let Some(route) = &route {
            bases = [route[0], *route.last().unwrap()];
        } else {
            for &a in &spawns {
                for &b in &spawns {
                    if distance(a, b) > distance(bases[0], bases[1]) {
                        bases = [a, b];
                    }
                }
            }
        }
        if settings.mode == Mode::CaptureTheFlag && settings.swap_bases
            || settings.mode == Mode::Escort && settings.escort_attackers == 1
        {
            bases.swap(0, 1);
        }
        let team_spawns = layout.as_ref().map(|layout| layout.team_spawns(bases));
        if let Some(layout) = layout {
            spawns = layout.spawns;
        }
        let hill = *spawns
            .iter()
            .min_by_key(|&&p| distance(p, bases[0]).max(distance(p, bases[1])))
            .unwrap();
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
        for id in self.roster.order.clone() {
            if !self.roster.players.contains(&id) {
                self.roster.remove(id, &mut context);
            }
        }
        // Removal swaps order entries; keep the original stable player update order.
        self.roster.order.clone_from(&self.roster.players);
        let mut originals = Vec::new();
        for slot in 0..self.player_count() {
            self.select_coop_player(slot)?;
            let actor = self.player().clone();
            let body = &self.collision.slots[self.scene.models[actor.parts[0]]
                .conflict
                .ok_or("Player has no collision body")?];
            let models = std::iter::once(actor.root_model)
                .chain(actor.parts.iter().copied())
                .chain(actor.weapons.iter().flatten().map(|w| w.model))
                .map(|id| (id, self.scene.models[id].clone()))
                .collect();
            originals.push(Original {
                actor,
                models,
                body_size: body.size,
                body_offset: body.offset,
                camera: self.camera.clone(),
                hud: self.hud.clone(),
                intelligence: self.intelligence.clone(),
                combat: self.combat.clone(),
                disguise: self.items.disguise.clone(),
            });
        }
        let mut state = State {
            summary: Summary::new(settings, self.player_count(), bases, hill),
            spawns,
            team_spawns,
            originals,
            escort_actor: None,
        };
        if settings.mode == Mode::Escort {
            let escort = Escort::new(route.unwrap());
            state.escort_actor = Some(self.create_escort(escort.position)?);
            state.summary.escort = Some(escort);
        }
        let mut placed = Vec::new();
        for slot in 0..self.player_count() {
            let position = state.spawn(slot, &placed);
            self.respawn_arena_player(slot, &state.originals[slot], position)?;
            if settings.mode == Mode::Tag {
                self.roster.get_mut(self.player_id).invulnerable = true;
            }
            placed.push(position);
        }
        state.summary.it = Some(self.random.next15() as usize % self.player_count());
        self.roster.arena = Some(state);
        self.select_coop_player(0)?;
        Ok(())
    }

    pub(in crate::game) fn step_arena(&mut self) -> Result<()> {
        let Some(mut state) = self.roster.arena.take() else {
            return Ok(());
        };
        let result = (|| -> Result<()> {
            let positions: Vec<_> = self
                .roster
                .players
                .iter()
                .map(|&id| self.roster.get(id).position)
                .collect();
            let alive: Vec<_> = self
                .roster
                .players
                .iter()
                .map(|&id| self.roster.get(id).health > 0)
                .collect();
            let connected: Vec<_> = (0..self.player_count())
                .map(|slot| self.coop_connected(slot))
                .collect();
            for flag in &mut state.summary.flags {
                if let Some(slot) = flag.carrier
                    && self.roster.get(self.roster.players[slot]).map.attribute & 4 != 0
                {
                    flag.drop_requested = true;
                }
            }
            let respawns = state.summary.update(&positions, &alive, &connected);
            if state.summary.settings.mode == Mode::CaptureTheFlag {
                self.step_flags(&mut state.summary, &state.spawns)?;
            }
            if let (Some(id), Some(escort)) = (state.escort_actor, &state.summary.escort) {
                self.pose_escort(id, escort)?;
            }
            if state.summary.winner.is_some() {
                self.events.outcome = crate::game::events::Outcome::Complete;
                return Ok(());
            }
            let mut occupied: Vec<_> = positions
                .iter()
                .enumerate()
                .filter(|(slot, _)| alive[*slot] && connected[*slot])
                .map(|(_, p)| *p)
                .collect();
            for slot in respawns {
                let position = state.spawn(slot, &occupied);
                self.respawn_arena_player(slot, &state.originals[slot], position)?;
                let player = &mut state.summary.players[slot];
                player.alive = true;
                player.protected = state.summary.settings.protection_seconds * 30;
                occupied.push(position);
            }
            for (slot, id) in self.roster.players.clone().into_iter().enumerate() {
                self.roster.get_mut(id).invulnerable = state.summary.settings.mode == Mode::Tag
                    || state.summary.players[slot].protected > 0;
                if !connected[slot] {
                    let actor = self.roster.get_mut(id);
                    actor.attribute |= crate::ids::ATTR_SUSPEND;
                    self.scene.models[actor.parts[0]].attribute &= !crate::scene::COLLIDE;
                }
            }
            self.select_coop_player(0)
        })();
        self.roster.arena = Some(state);
        result
    }

    fn respawn_arena_player(
        &mut self,
        slot: usize,
        original: &Original,
        position: Position,
    ) -> Result<()> {
        self.select_coop_player(slot)?;
        let id = self.player_id;
        {
            let mut ctx = Context {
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
            for item in 0..self.items.slots.len() {
                if self.items.slots[item].owner() == Some(id) {
                    self.items
                        .dispose(item, &mut Actors::new(&mut self.roster), &mut ctx)?;
                }
            }
            self.roster.get_mut(id).clear_attack(&mut ctx, 3)?;
            for &(model, _) in &original.models {
                ctx.collision.remove(ctx.scene, model);
            }
            for (id, model) in &original.models {
                let mut model = model.clone();
                model.conflict = None;
                model.flags = 0;
                ctx.scene.models[*id] = model;
            }
            let body = ctx.collision.insert(ctx.scene, original.actor.parts[0])?;
            ctx.collision.slots[body].owner = Some(crate::collision::Owner::Actor(id));
            ctx.collision.slots[body].size = original.body_size;
            ctx.collision.slots[body].offset = original.body_offset;
        }
        self.roster.actors[id] = Some(original.actor.clone());
        self.camera = original.camera.clone();
        self.hud = original.hud.clone();
        self.intelligence = original.intelligence.clone();
        self.combat = original.combat.clone();
        self.items.disguise = original.disguise.clone();
        self.items.sprites.clear();
        self.input = 0;
        self.navigation = Default::default();
        self.teleport_player(position, false)
    }
}

impl State {
    fn spawn(&self, slot: usize, occupied: &[Position]) -> Position {
        let team = usize::from(self.summary.players[slot].team);
        let mut candidates: Vec<_> = self
            .team_spawns
            .as_ref()
            .map_or_else(|| self.spawns.to_vec(), |spawns| spawns[team].clone());
        if self.summary.settings.mode.teams() {
            candidates.retain(|&p| {
                distance(p, self.summary.flags[team].base) <= 6000 * 6000
                    && distance(p, self.summary.flags[team].base)
                        <= distance(p, self.summary.flags[1 - team].base)
            });
        }
        candidates
            .into_iter()
            .max_by_key(|&p| {
                occupied
                    .iter()
                    .map(|&other| distance(p, other))
                    .min()
                    .unwrap_or_else(|| {
                        if self.summary.settings.mode.teams() {
                            -distance(p, self.summary.flags[team].base)
                        } else {
                            distance(p, self.spawns[0])
                        }
                    })
            })
            .unwrap_or(self.spawns[0])
    }
}

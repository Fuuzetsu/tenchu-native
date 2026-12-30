pub(crate) mod kurenai;
#[cfg(test)]
mod tests;
mod ui;

use crate::visuals::appearance::library::{Library, import_actor};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tenchu_assets::Result;
use tenchu_core::game::Game;

pub use ui::Editor;

pub type Lineup = BTreeMap<usize, Replacement>;
pub type Saved = BTreeMap<String, Lineup>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replacement {
    pub original: i16,
    pub model: String,
}

pub enum Event {
    Apply { key: String, lineup: Lineup },
    Focus(usize),
    ReturnCamera,
}

pub fn key(game: &Game) -> String {
    format!(
        "t1:{}:{}:{}",
        game.mission.stage.id,
        game.player().script_kind.unwrap_or(game.player().kind),
        game.mission.layout_index
    )
}

pub fn apply(game: &mut Game, lineup: &Lineup, library: &Library) -> Result<()> {
    if lineup.is_empty() {
        return Ok(());
    }
    if game.tick != 0 || game.trial.is_some() || game.mission.world_vram.is_some() {
        return Err("Enemy replacements require a fresh T1 campaign mission".into());
    }
    for (&id, choice) in lineup {
        let actor = game
            .roster
            .actors
            .get(id)
            .and_then(Option::as_ref)
            .ok_or_else(|| format!("Enemy #{id} is missing from this layout"))?;
        if id == game.player_id || actor.script_kind.unwrap_or(actor.kind) != choice.original {
            return Err(format!("Enemy #{id} no longer matches the saved layout"));
        }
        library
            .get(&choice.model)
            .ok_or_else(|| format!("Replacement model unavailable: {}", choice.model))?;
    }
    let random = game.random;
    let mut imported = BTreeMap::new();
    for (&id, choice) in lineup {
        let source = import_actor(&mut game.mission, library, &choice.model, &mut imported)?;
        game.replace_actor(id, source.actor, source.think)?;
        game.roster.get_mut(id).voice_program = source.voice;
    }
    game.random = random;
    Ok(())
}

fn model(game: &Game, id: usize, library: &Library) -> String {
    let actor = game.roster.get(id);
    let definition = &game.mission.characters[actor.definition];
    library
        .bodies
        .iter()
        .find(|b| {
            b.character
                .as_ref()
                .is_some_and(|c| c.kind == actor.kind && c.model == definition.model)
        })
        .map_or_else(|| format!("disc:{}", actor.kind), |b| b.id.clone())
}

pub fn location(game: &Game, id: usize) -> Option<tenchu_core::math::Position> {
    use tenchu_assets::script::{ActorCommand, Command};
    use tenchu_core::{math::Position, terrain};
    let actor = game.roster.actors.get(id)?.as_ref()?;
    let valid = |p: Position| p.iter().all(|v| (-320_000..=320_000).contains(v));
    if actor.health >= 0 && valid(actor.position) {
        return Some(actor.position);
    }
    let kind = actor.script_kind.unwrap_or(actor.kind);
    let position = game
        .mission
        .scripts
        .cutscenes
        .commands
        .iter()
        .find_map(|command| match command {
            Command::Actor {
                id,
                action: ActorCommand::Activate { placement: Some(p) },
            } if *id == kind => Some(Position::from(p.position.map(|v| i32::from(v) * 1000))),
            _ => None,
        })
        .or_else(|| {
            game.mission
                .story
                .iter()
                .find(|a| a.kind == kind)
                .map(|a| a.position.into())
        })?;
    if !valid(position) {
        return None;
    }
    let mut cursor = terrain::Cursor::new(&game.mission.terrain);
    let floor = terrain::level(
        &game.mission.terrain,
        &mut cursor,
        Position::new(position.x, position.y - 1000, position.z),
        0,
    )
    .ok()?;
    Some(Position::new(
        position.x,
        if floor == terrain::NONE {
            position.y
        } else {
            floor.min(position.y)
        },
        position.z,
    ))
}

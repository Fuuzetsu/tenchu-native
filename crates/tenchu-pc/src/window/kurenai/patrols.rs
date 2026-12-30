//! Local F1 patrol choices. Resolve against the original layout before the
//! first enemy task, including on a fresh load from a recording.
use super::{
    Campaign, GameMode, Process, Request, Result, Run, World, challenge::profile, loading,
};
use crate::enemy_replacements::{Lineup, Saved, kurenai::Editor};
use std::collections::BTreeMap;

fn key(r: Request) -> String {
    format!("kurenai:{}:{}:{}", r.episode, r.layout, r.difficulty)
}

pub(super) fn apply(world: &mut World, guards: &Lineup) -> Result<()> {
    if guards.is_empty() {
        return Ok(());
    }
    let mut changes = BTreeMap::new();
    for (&slot, pick) in guards {
        let from = u8::try_from(pick.original).map_err(|_| "Invalid original Kurenai guard.")?;
        let to = pick
            .model
            .strip_prefix("kurenai:guard:")
            .and_then(|id| id.parse::<u8>().ok())
            .filter(|&id| profile(id) == pick.model)
            .ok_or("Invalid Kurenai guard profile.")?;
        changes.insert(slot, (from, to));
    }
    world.replace_patrols(&changes)
}

fn saved(world: &mut World, rules: &Saved, request: Request) -> Lineup {
    let Some(guards) = rules.get(&key(request)) else {
        return Lineup::new();
    };
    if let Err(e) = apply(world, guards) {
        eprintln!("Ignoring saved Kurenai guard replacements. {e}");
        return Lineup::new();
    }
    guards.clone()
}

impl Campaign {
    pub(in crate::window::kurenai) fn install_patrols(&mut self, rules: &Saved) {
        if self.challenge.is_some() {
            return;
        }
        self.patrols = rules
            .iter()
            .filter(|(k, _)| k.starts_with("kurenai:"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        // The command-line shortcut may have loaded its world before the
        // settings store was opened. A running mission keeps its own layout.
        if let Process::Game(run) = &mut self.process
            && run.world.phase() == tenchu_kurenai::world::Phase::Player
            && run.guards.is_empty()
        {
            run.guards = saved(&mut run.world, &self.patrols, run.request);
        }
    }

    pub(super) fn saved_patrols(&self, world: &mut World, request: Request) -> Lineup {
        saved(world, &self.patrols, request)
    }

    fn editable_patrols(&self) -> Option<&Run> {
        let Process::Game(run) = &self.process else {
            return None;
        };
        (self.challenge.is_none()
            && run.request.episode < 18
            && matches!(run.request.mode, GameMode::Story | GameMode::AllMissions)
            && run.world.gameplay()
            && run.loading.is_none())
        .then_some(run)
    }

    pub(in crate::window::kurenai) fn patrol_editor(&self, editor: &mut Editor) {
        let Some(run) = self.editable_patrols() else {
            *editor = Editor::default();
            return;
        };
        let w = &run.world;
        let r = run.request;
        let id = key(r);
        let saved = self.patrols.get(&id);
        if editor.current(&id, &run.guards, saved) {
            return;
        }
        let mut profiles = BTreeMap::new();
        let mut slots = Vec::new();
        for (slot, guard) in w.ordinary_patrols() {
            let original = run.guards.get(&slot).map_or(guard, |v| v.original as u8);
            let Some(d) = w.patrol_definition(original) else {
                continue;
            };
            profiles.entry(original).or_insert_with(|| {
                (
                    profile(original),
                    format!(
                        "Guard {original} · model {} · weapon {} · {} HP",
                        d.model, d.weapon, d.life
                    ),
                )
            });
            slots.push((slot, original));
        }
        let label = format!(
            "Episode {:02} · Layout {} · {}",
            r.episode,
            r.layout + 1,
            ["Easy", "Normal", "Hard"]
                .get(r.difficulty as usize)
                .unwrap_or(&"Custom")
        );
        *editor = Editor::new(id, label, profiles, slots, &run.guards, saved);
    }

    pub(in crate::window::kurenai) fn guard_position(&self, slot: usize) -> Result<glam::Vec3> {
        let run = self
            .editable_patrols()
            .ok_or("Start a local Kurenai mission first.")?;
        let w = &run.world;
        if !w.ordinary_patrols().any(|(i, _)| i == slot) {
            return Err("That patrol is unavailable.".into());
        }
        let p = w.roster.layout.placements[slot].position;
        Ok(glam::Vec3::from_slice(&p))
    }

    pub(in crate::window::kurenai) fn restart_with_patrols(
        &mut self,
        id: &str,
        guards: Lineup,
    ) -> Result<()> {
        let run = self
            .editable_patrols()
            .filter(|run| key(run.request) == id)
            .ok_or("Open guard replacements in the current local mission.")?;
        let r = run.request;
        let bag = run.loadout.clone();
        let mut save = self.save.clone();
        save.game.collect(&run.world.mission);
        let random = run.world.mission.random;
        let mut w = loading::world(&self.assets, random, r, &bag, &save, self.coop)?;
        apply(&mut w, &guards)?;
        self.activate(r, bag, w, None, guards.clone())?;
        self.random = random;
        self.save = save;
        if guards.is_empty() {
            self.patrols.remove(id);
        } else {
            self.patrols.insert(id.into(), guards);
        }
        Ok(())
    }
}

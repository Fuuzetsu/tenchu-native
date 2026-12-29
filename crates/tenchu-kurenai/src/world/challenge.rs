//! Opt-in changes made before the first task tick. The host supplies seeded
//! choices, leaving the game RNG to the original mission tasks.
use super::{GameMode, Phase, World};
use std::sync::Arc;
use tenchu_assets::{Result, kurenai::patrol::Placement};

pub const GUARDS: [u8; 20] = [
    15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 35, 36, 37,
];

pub fn ground_item(id: usize) -> bool {
    matches!(id, 1..=6 | 8..=10 | 12 | 15..=20 | 31 | 38 | 39 | 50 | 52..=54 | 57 | 59)
}

pub struct Patrol {
    pub selector: Option<u8>,
    pub health_percent: u16,
    pub facing: Option<i16>,
}

fn ordinary(episode: u8, difficulty: u8, row: &Placement) -> bool {
    // The episode 13 search for the three bosses uses model IDs 31..33.
    // Those same resources can appear on regular guards 29..31.
    row.enabled(difficulty)
        && GUARDS.contains(&row.selector)
        && !(episode == 12 && matches!(row.selector, 29..=31))
        && row.guard_mode == row.selector + 2
        && row.group == 0
        && row.noise_group == 0
        && row.items == [0; 4]
        && row.routes.len() == 1
        && row.routes[0]
            .commands
            .iter()
            .all(|cmd| matches!(cmd.code, 1..=12 | 22 | 25 | 38 | 39))
}

impl World {
    pub fn configure_challenge(
        &mut self,
        health: Option<u16>,
        guards: &[u8],
        patrol: impl Fn(usize, &[u8]) -> Patrol,
        pickup: impl Fn(usize) -> Option<u8>,
    ) -> Result<()> {
        if self.phase != Phase::Player || self.mission.mode != GameMode::AllMissions {
            return Err("Kurenai challenge rules require a new All Missions game.".into());
        }
        if let Some(hp) = health {
            let hp = f32::from(hp.clamp(1, 999));
            let apply = |actor: &mut crate::character::Character, hud: &mut crate::hud::Hud| {
                actor.maximum_life = hp;
                actor.life = hp;
                actor.previous_life = hp;
                hud.reset_life(hp);
            };
            apply(&mut self.player.actor, &mut self.display.hud);
            if let Some(p) = self.partner.as_deref_mut() {
                apply(&mut p.player.actor, &mut p.hud);
            }
        }
        let layout = &mut self.roster.layout;
        let eligible =
            |row: &Placement| ordinary(self.stage.episode, self.mission.difficulty as u8, row);
        let rows = &mut layout.placements[..layout.initial];
        // Use only the selectors and corresponding guard weights already
        // loaded for this mission. Retain authored patrols for an empty pool.
        let allowed: Vec<_> = guards
            .iter()
            .copied()
            .filter(|&id| rows.iter().any(|row| row.selector == id && eligible(row)))
            .collect();
        self.roster.challenge_life.resize(rows.len(), None);
        for (slot, row) in rows.iter_mut().enumerate() {
            if !eligible(row) {
                continue;
            }
            let decision = patrol(slot, &allowed);
            if let Some(id) = decision.selector {
                if !allowed.contains(&id) {
                    return Err("Invalid Kurenai patrol profile for this layout.".into());
                }
                row.selector = id;
                row.guard_mode = id + 2;
            }
            if let Some(facing) = decision.facing {
                row.yaw_degrees = facing.rem_euclid(360);
            }
            let hp = self.data.characters[&row.selector].life;
            self.roster.challenge_life[slot] = Some(
                (hp * f32::from(decision.health_percent) / 100.)
                    .round()
                    .max(1.),
            );
        }
        let map =
            Arc::get_mut(&mut self.item_map).ok_or("Kurenai item placement already started.")?;
        for (index, row) in map.records.iter_mut().enumerate() {
            // Loose ordinary supplies only. In particular, never change
            // boxes (10100), keys, scrolls, objectives or unique equipment.
            if matches!(row.code, 10001 | 10005 | 10016 | 10019)
                && row.stored == 0
                && let Some(id) = pickup(index)
            {
                let item = 10000 + i16::from(id);
                if !ground_item(usize::from(id)) {
                    return Err("Invalid Kurenai pickup replacement.".into());
                }
                row.code = item;
            }
        }
        Ok(())
    }
}

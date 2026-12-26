//! Source objectives evaluated against the native replacement actors.
use super::Prepared;
use serde::{Deserialize, Serialize};
use tenchu_assets::{
    Result,
    tenchu2::campaign::{Campaign, Kind, Objective, Region},
};
pub use tenchu_core::tenchu2::mission::Outcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Target {
    None,
    Player,
    Actor(usize),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Mission {
    pub sequence: usize,
    pub objective: Objective,
    pub next: Option<usize>,
    pub failure: Option<usize>,
    targets: [Target; 3],
    combatants: Vec<usize>,
}

impl Mission {
    pub fn tenchu2(campaign: &Campaign, sequence: usize, map: &Prepared) -> Result<Self> {
        let row = campaign
            .sequences
            .get(sequence)
            .ok_or("Invalid extra-stage T2 sequence")?;
        let Kind::Gameplay(objective) = row.kind else {
            return Err("Extra-stage objective requires a T2 gameplay sequence".into());
        };
        let hero = (0..3)
            .find(|&hero| campaign.mission(hero, sequence).is_some())
            .ok_or("Extra-stage T2 sequence has no mission")? as i16;
        let mut targets = [Target::Player, Target::None, Target::None];
        let mut combatants = Vec::new();
        for (index, actor) in map.actors.iter().enumerate() {
            let kind = actor.source_kind;
            if let Objective::Weaken { targets: kinds } | Objective::Defeat { targets: kinds } =
                objective
            {
                // The retail loop retains the last eligible match, including
                // its player fallback when the first kind has no match.
                for (target, wanted) in targets.iter_mut().zip(kinds) {
                    if wanted != 0 && wanted == kind {
                        *target = Target::Actor(index);
                    }
                }
            }
            if kind != hero && !matches!(kind & 0xf0, 0x10 | 0x60 | 0x70 | 0x80 | 0x90) {
                combatants.push(index);
            }
        }
        Ok(Self {
            sequence,
            objective,
            next: row.next,
            failure: row.failure,
            targets,
            combatants,
        })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Vitals {
    pub health: f32,
    pub maximum: f32,
}

pub(crate) struct Player {
    pub position: [f32; 3],
    pub vitals: Vitals,
    pub busy: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Progress {
    pub mission: Mission,
    pub actors: Vec<Option<Vitals>>,
    last_frame: Option<u32>,
    ticks: u32,
    detected: bool,
    pending: Option<Outcome>,
    pub outcome: Option<Outcome>,
}

impl Progress {
    pub fn new(mission: Mission, actors: usize) -> Self {
        Self {
            mission,
            actors: vec![None; actors],
            last_frame: None,
            ticks: 0,
            detected: false,
            pending: None,
            outcome: None,
        }
    }

    pub fn update(&mut self, frame: u32, players: &[Player], detected: bool) -> Option<Outcome> {
        if self.last_frame == Some(frame) || self.outcome.is_some() || players.is_empty() {
            return None;
        }
        self.last_frame = Some(frame);
        self.detected |= detected;
        self.ticks = self.ticks.wrapping_add(1);
        // RFD runs at 60 Hz; source objective polling runs at 30 Hz. Neither
        // clock depends on drawing, viewport count or presentation cadence.
        if self.ticks & 1 != 0 {
            return None;
        }
        let primary = players[0].vitals;
        let target = |id| match id {
            Target::None => None,
            Target::Player => Some(primary),
            Target::Actor(index) => self.actors[index],
        };
        let killed = self
            .mission
            .combatants
            .iter()
            .filter(|&&i| self.actors[i].is_some_and(|v| v.health <= 0.))
            .count();
        let result = if players.iter().all(|p| p.vitals.health <= 0.) || self.ticks / 2 > 178_200 {
            Some(Outcome::Dead)
        } else {
            match self.mission.objective {
                Objective::Reach { region, unseen } => {
                    if players
                        .iter()
                        .any(|p| p.vitals.health > 0. && arrived(region, p.position))
                    {
                        Some(Outcome::Arrived)
                    } else if unseen && self.detected {
                        Some(Outcome::Detected)
                    } else {
                        None
                    }
                }
                Objective::Weaken { .. } => target(self.mission.targets[0])
                    .filter(|v| v.health < v.maximum * 0.5)
                    .map(|_| Outcome::BossWeakened),
                Objective::Defeat { .. } => self
                    .mission
                    .targets
                    .iter()
                    .all(|&id| id == Target::None || target(id).is_some_and(|v| v.health <= 0.))
                    .then_some(Outcome::TargetsDefeated),
                Objective::EliminateUnseen { count } => {
                    if self.detected {
                        Some(Outcome::Detected)
                    } else {
                        (killed as i32 >= i32::from(count)).then_some(Outcome::QuotaReached)
                    }
                }
                Objective::EliminateAll => {
                    (killed >= self.mission.combatants.len()).then_some(Outcome::AreaCleared)
                }
                Objective::Scripted => None,
            }
        };
        if let Some(result) = result {
            self.pending = Some(result);
        }
        if players.iter().all(|p| !p.busy) {
            self.outcome = self.pending;
        }
        self.outcome
    }
}

fn arrived(region: Region, position: [f32; 3]) -> bool {
    // Source divides signed world coordinates by 1000 and narrows to a short.
    // Native geometry uses one tenth of those world coordinates.
    let [x, y, z] = position.map(|v| i32::from(((v / 100.) as i32) as i16));
    let [cx, cy, cz] = region.center.map(i32::from);
    (y - cy).abs() < 3
        && (x - cx).abs() <= i32::from(region.radius)
        && (z - cz).abs() <= i32::from(region.radius)
}

#[cfg(test)]
mod tests;

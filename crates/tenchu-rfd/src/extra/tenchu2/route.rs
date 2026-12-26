use super::super::{catalog, mission::Outcome};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::Arc};
use tenchu_assets::{
    Result,
    checkpoint::Capture,
    tenchu2::campaign::{Campaign, Kind, Sequence},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Destination {
    Sequence(usize, Sequence),
    Complete,
    Failed,
}

#[derive(Serialize, Deserialize)]
struct Definition {
    campaign: Campaign,
    allowed: BTreeSet<usize>,
    hero: usize,
    mission: usize,
    start: usize,
}

#[derive(Serialize, Deserialize)]
pub struct Route {
    definition: Arc<Definition>,
    destination: Destination,
    phase: Phase,
    pub(crate) carry: super::carry::Carry,
    pub(crate) restore_pending: bool,
    pub(crate) scene_seed: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    Awaiting,
    Playing,
    Leaving,
}

impl Route {
    /// A layout selection starts at that authored gameplay row. A mission
    /// selection starts with its introduction and retains every later branch.
    pub fn new(
        catalog: &catalog::Tenchu2,
        hero: usize,
        mission: usize,
        layout: Option<usize>,
    ) -> Result<Self> {
        let entry = catalog
            .missions
            .iter()
            .find(|entry| entry.hero == hero && entry.slot == mission)
            .ok_or("Unknown extra-stage T2 mission")?;
        let start = layout.unwrap_or(entry.start);
        if !entry.sequences.contains(&start)
            || layout.is_some()
                && !matches!(catalog.campaign.sequences[start].kind, Kind::Gameplay(_))
        {
            return Err("Selected T2 layout does not belong to this mission".into());
        }
        Ok(Self {
            definition: Arc::new(Definition {
                campaign: catalog.campaign.clone(),
                allowed: entry.sequences.iter().copied().collect(),
                hero,
                mission,
                start,
            }),
            destination: Destination::Sequence(start, catalog.campaign.sequences[start]),
            phase: Phase::Awaiting,
            carry: Default::default(),
            restore_pending: false,
            scene_seed: 0x1234,
        })
    }

    pub fn destination(&self) -> Destination {
        self.destination
    }

    pub fn request(&self) -> Option<Destination> {
        (self.phase == Phase::Awaiting).then_some(self.destination)
    }

    pub(crate) fn validate_entry(&self, sequence: usize) -> Result<()> {
        if !matches!(self.request(), Some(Destination::Sequence(id, _)) if id == sequence) {
            return Err("T2 content does not match the pending mission sequence".into());
        }
        Ok(())
    }

    pub(crate) fn enter(&mut self) {
        self.phase = Phase::Playing;
        self.restore_pending = matches!(
            self.destination,
            Destination::Sequence(
                _,
                Sequence {
                    kind: Kind::Gameplay(_),
                    ..
                }
            )
        );
    }

    pub(crate) fn cleanup(&mut self) -> bool {
        if self.phase != Phase::Leaving {
            return false;
        }
        self.phase = Phase::Awaiting;
        true
    }

    pub fn hero(&self) -> usize {
        self.definition.hero
    }

    pub fn mission(&self) -> usize {
        self.definition.mission
    }

    pub fn next(&self) -> Option<Sequence> {
        let Destination::Sequence(_, row) = self.destination else {
            return None;
        };
        row.next
            .filter(|id| self.definition.allowed.contains(id))
            .map(|id| self.definition.campaign.sequences[id])
    }

    pub fn retry(&mut self) {
        let start = self.definition.start;
        self.destination = Destination::Sequence(start, self.definition.campaign.sequences[start]);
        self.phase = Phase::Awaiting;
        self.carry = Default::default();
        self.restore_pending = false;
        self.scene_seed = 0x1234;
    }

    pub fn finish_area(&mut self, outcome: Outcome) -> Result<Destination> {
        let Destination::Sequence(_, row) = self.destination else {
            return Err("T2 mission has already ended".into());
        };
        if !matches!(row.kind, Kind::Gameplay(_)) {
            return Err("T2 mission is not in a gameplay area".into());
        }
        let success = outcome.success();
        self.go(
            if success { row.next } else { row.failure },
            if success {
                Destination::Complete
            } else {
                Destination::Failed
            },
        )
    }

    pub fn advance(&mut self, skip_scenes: bool) -> Result<Destination> {
        let Destination::Sequence(_, row) = self.destination else {
            return Err("T2 mission has already ended".into());
        };
        if matches!(row.kind, Kind::Gameplay(_)) {
            return Err("T2 gameplay requires a native objective outcome".into());
        }
        let terminal = if row.kind == Kind::Event {
            Destination::Failed
        } else {
            Destination::Complete
        };
        let mut next = row.next;
        if skip_scenes {
            let mut visited = BTreeSet::new();
            while let Some(id) = next.filter(|id| self.definition.allowed.contains(id)) {
                let row = self.definition.campaign.sequences[id];
                if !matches!(row.kind, Kind::Event | Kind::Movie) {
                    break;
                }
                if !visited.insert(id) {
                    return Err("Cycle in T2 cutscene links".into());
                }
                next = row.next;
            }
        }
        self.go(next, terminal)
    }

    fn go(&mut self, next: Option<usize>, terminal: Destination) -> Result<Destination> {
        self.destination = if let Some(id) = next {
            let row = *self
                .definition
                .campaign
                .sequences
                .get(id)
                .ok_or("T2 sequence link is out of range")?;
            if self.definition.allowed.contains(&id) {
                Destination::Sequence(id, row)
            } else if self
                .definition
                .campaign
                .starts
                .iter()
                .flatten()
                .any(|&start| start == Some(id))
            {
                Destination::Complete
            } else {
                return Err("T2 sequence left its selected mission".into());
            }
        } else {
            terminal
        };
        self.phase = Phase::Leaving;
        Ok(self.destination)
    }

    pub(crate) fn capture<C: Capture>(&self, out: &mut C) -> std::result::Result<(), C::Error> {
        out.shared_arc(&self.definition, true)?;
        out.value(&self.destination)?;
        out.value(&self.phase)?;
        out.value(&self.carry)?;
        out.value(&self.restore_pending)?;
        out.value(&self.scene_seed)
    }
}

pub(crate) fn capture<C: Capture>(
    route: &Option<Route>,
    out: &mut C,
) -> std::result::Result<(), C::Error> {
    out.value(&route.is_some())?;
    if let Some(route) = route {
        route.capture(out)?;
    }
    Ok(())
}

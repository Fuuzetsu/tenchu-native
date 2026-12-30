//! Keep the stage actor mask local to each gameplay camera. The enemy
//! still runs once and owns its ordinary shared active and hit-list flags.
use super::{Enemy, Mission, Partner, Player, Roster, Stage, World};
use crate::world::SkinActor;

// Slot zero belongs to Semimaru. Each byte counts visible fields including
// the current one. Equal counters need no record, since the enemy task
// already preserves their shared value in active_hold.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct RoomHolds(Vec<[u8; 2]>);

const HOLD: u8 = 11;

impl RoomHolds {
    pub(crate) fn valid(&self, slots: usize) -> bool {
        self.0.len() <= slots + 1 && self.0.iter().flatten().all(|&n| n <= HOLD)
    }

    pub(crate) fn shared(&self) -> bool {
        self.0.is_empty()
    }

    /// A guard in only one room still has a shared hit-list entry.
    /// Player searches see their own room at the previous enemy task.
    pub(crate) fn can_target(&self, player: usize, target: usize) -> bool {
        player > super::PARTNER
            || target.checked_sub(0x100).is_none_or(|slot| {
                self.cameras(SkinActor::Enemy(slot))[usize::from(player == super::PARTNER)]
            })
    }

    pub(crate) fn cameras(&self, actor: SkinActor) -> [bool; 2] {
        let index = match actor {
            SkinActor::Semimaru => 0,
            SkinActor::Enemy(slot) => slot + 1,
            _ => return [true; 2],
        };
        match self.0.get(index) {
            Some(&pair) if pair != [0; 2] => pair.map(|n| n != 0),
            _ => [true; 2],
        }
    }
}

impl Partner {
    /// Sample at the same boundary as enemyIsActive. A guard can leave
    /// a room during its action, so the query needs its pre-move position.
    pub(crate) fn guard_rooms(
        &mut self,
        stage: &Stage,
        roster: &Roster,
        lead: &Player,
        m: &mut Mission,
    ) {
        if !self.separate_view(m) || m.practice.keep_active {
            m.combat.rooms.0.clear();
            return;
        }
        let heroes = [&lead.actor, &self.player.actor];
        let update = |e: &Enemy, saved: [u8; 2]| {
            let c = &e.unit.actor;
            if e.state.sleep || e.state.retire_step.is_some() || c.flags & 0x10000000 != 0 {
                return [0; 2];
            }
            let shared = e.state.active_hold.clamp(0, 10) as u8;
            let pair = std::array::from_fn(|i| {
                if stage.object_visible(heroes[i].position.into(), c.stage_position.into())
                    || c.paired_with(heroes[i])
                {
                    HOLD
                } else if saved != [0; 2] {
                    saved[i].saturating_sub(1)
                } else {
                    shared
                }
            });
            if pair[0] == pair[1] { [0; 2] } else { pair }
        };
        let slots = std::iter::once(roster.semimaru.as_deref())
            .chain((0..roster.slot_count()).map(|slot| roster.get(slot)));
        let rows = &mut m.combat.rooms.0;
        rows.resize(roster.slot_count() + 1, [0; 2]);
        for (index, (row, slot)) in rows.iter_mut().zip(slots).enumerate() {
            if m.game.event_active && m.game.event_slot.map(|i| i + 1) != Some(index) {
                continue;
            }
            *row = slot.map_or([0; 2], |e| update(e, *row));
        }
        while rows.last() == Some(&[0; 2]) {
            rows.pop();
        }
    }
}

impl World {
    /// The actor task's shared gates still take precedence. Each room's
    /// hold only narrows the cameras eligible for a submitted model.
    pub fn skin_in_room(&self, actor: SkinActor, viewer: usize) -> bool {
        self.partner.as_deref().is_none_or(|p| {
            !p.separate_view(&self.mission) || self.mission.combat.rooms.cameras(actor)[viewer]
        })
    }
}

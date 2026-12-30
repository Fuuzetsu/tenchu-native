use super::{GameMode, Mission, Objects, Roster, Stage, Vec3, wrap};
use crate::combat::{Hit, Opponent, Strike};
use tenchu_assets::kurenai::{scenery::Light, stage_number};

const ID: usize = 0x2200000;

/// One attack cylinder visits a different active flame on each tick.
/// Even a zero count uses the previous first entry.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Torches {
    capacity: usize,
    #[serde(skip)]
    pub(super) extra: Vec<[f32; 3]>,
    index: usize,
    count: usize,
    positions: [Vec3; 32],
    radius: f32,
    height: f32,
}

impl Torches {
    pub(super) fn new(episode: u8, capacity: usize, extra: Vec<[f32; 3]>) -> Self {
        let (radius, height) = match stage_number(episode) {
            Some(0 | 2 | 5 | 21) => (2.5, -60.),
            Some(3 | 6 | 22 | 24) => (1., -60.),
            _ => (1., -100.),
        };
        Self {
            capacity,
            extra,
            index: 0,
            count: 0,
            positions: [Vec3::ZERO; 32],
            radius,
            height,
        }
    }

    fn update(&mut self, lights: &[Light], mask: u32, m: &mut Mission) {
        if m.game.cutscene_status & 1 == 0 {
            self.count = 0;
            for light in lights
                .iter()
                .filter(|l| l.flags & 0x6000 == 0 && l.flags & 0x8400 != 0)
                .take(self.capacity)
            {
                self.positions[self.count] = light.position.into();
                self.count += 1;
            }
            if mask & 0x20 != 0 {
                for &p in &self.extra {
                    if self.count >= self.positions.len() {
                        break;
                    }
                    self.positions[self.count] = p.into();
                    self.count += 1;
                }
            }
        }
        self.index += 1;
        if self.index >= self.count {
            self.index = 0;
        }
        let position = self.positions[self.index];
        let body = Hit::Cylinder {
            center: position,
            offset: Vec3::ZERO,
            radius: self.radius,
            height: self.height,
        };
        if let Some(o) = m.combat.object_mut(Some(ID)) {
            o.position = position;
            o.strike.hits[0] = body;
        } else {
            m.combat.targets.push(Opponent {
                id: ID,
                category: 0x2788,
                position,
                radius: self.radius,
                strike: Strike {
                    hits: [body, Hit::None],
                    flags: 0x2604a,
                    damage: 5.,
                    id: 55000,
                    ..Strike::default()
                },
                ..Opponent::default()
            });
        }
    }
}

impl Objects {
    /// After map lighting and the priority 7000 props, before the next
    /// collision pass. Drowned enemies drift independently of the player.
    pub fn background(
        &mut self,
        stage: &Stage,
        roster: &mut Roster,
        viewer: Vec3,
        lights: &[Light],
        m: &mut Mission,
    ) {
        self.background_players(stage, roster, (viewer, None), lights, m);
    }

    pub(crate) fn background_players(
        &mut self,
        stage: &Stage,
        roster: &mut Roster,
        (lead, partner): (Vec3, Option<Vec3>),
        lights: &[Light],
        m: &mut Mission,
    ) {
        if m.game.paused || m.game.player_pauses != 0 {
            return;
        }
        if let Some(torches) = &mut self.torches {
            torches.update(lights, self.areas[0] | self.areas[1], m);
        }
        if !matches!(stage.episode, 7 | 8 | 25) || m.mode == GameMode::Preview {
            return;
        }
        for i in 0..roster.slot_count() {
            if let Some(e) = roster.get_mut(i)
                && e.state.removal_flags == 0
                && e.unit.actor.action_flags & 0x20000020 == 0x20000020
            {
                e.state.removal_flags = 1;
                self.drifting.push(i);
            }
        }
        self.drifting.retain(|&i| {
            let Some(e) = roster.get_mut(i) else {
                return false;
            };
            let mut position = e.unit.actor.position;
            let visible = |viewer: Vec3| stage.object_visible(viewer.into(), position.into());
            if !visible(lead) && !partner.is_some_and(visible) {
                e.state.sleep = true;
                return false;
            }
            if stage.episode == 25
                || !stage
                    .events
                    .first()
                    .is_some_and(|grid| matches!(grid.lookup(position.into()), 5 | 6))
            {
                return true;
            }
            if !(-7353. ..=-7034.).contains(&position.z) {
                return false;
            }
            position.x += 1.;
            let c = &mut e.unit.actor;
            let model = &mut e.unit.model;
            c.rotation = Vec3::Y * wrap(model.angles.y);
            model.set_direction(c.rotation);
            model.set_position(position);
            c.position = position;
            c.stage_position = position;
            c.previous_stage_position = position;
            if position.x > 4500. {
                e.state.sleep = true;
                return false;
            }
            true
        });
    }
}

//! Ambient characters run at priority 9350, after the enemy tasks. GameObjectInit
//! gives them no attacks and they never enter the enemy hit list.
mod chicken;
mod sequence;

use crate::{
    Assets, Stage,
    character::Character,
    collision::{Query, Search},
    game::Screen,
    ground::Ground,
    math::{sin_cos, wrap},
    mission::{HitEvent, Mission},
    motion::Model,
};
use glam::Vec3;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    f32::consts::{PI, TAU},
};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        animal::{Kind, Placement},
        motion::{Bank, Rig},
    },
};

const FIRST_ID: usize = 0x2300000;

pub(crate) fn height(stage: &Stage, position: Vec3, offset: f32) -> f32 {
    let mut start = position;
    start.y += offset;
    let query = Query {
        mask: 0x20000,
        exclude: 0,
        player: false,
    };
    let hits = query.search(
        &stage.groups,
        start,
        Vec3::Y * (10. - position.y),
        Search::Nearest { radius: 30. },
    );
    if hits.count() == 0 {
        Ground::new(stage).height(start).y.min(0.)
    } else {
        // A near-only contact suppresses the ground lookup but leaves height zero.
        hits.line.map_or(0., |h| h.position.y)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Animals {
    #[serde(skip)]
    placements: Vec<Placement>,
    #[serde(skip)]
    resources: BTreeMap<u16, (Rig, Bank)>,
    tasks: Vec<Task>,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Task {
    Spawn,
    Init,
    Active(Box<Animal>),
    Reset,
    Dead,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Animal {
    model: Model,
    visible: bool,
    step: i16,
    timer: i16,
    sound_timer: i16,
    turn_step: f32,
    position: Vec3,
    velocity: Vec3,
    target: Vec3,
    motion: usize,
    last_motion: usize,
    clip: usize,
    finished: bool,
    command: usize,
    sequence_step: i16,
    jump_step: i16,
    wait_frames: i16,
}

struct Frame<'a> {
    stage: &'a Stage,
    placement: &'a Placement,
    player: &'a Character,
    id: usize,
    object_position: Vec3,
    mission: &'a mut Mission,
    timer: &'a mut dyn FnMut() -> u16,
}

impl Frame<'_> {
    fn random(&mut self, limit: i32) -> i16 {
        self.mission.random.integer(limit, (self.timer)()) as i16
    }

    fn sound(&mut self, id: u16) {
        self.mission
            .hit_events
            .push(HitEvent::Sound(self.id, id, self.object_position));
    }
}

impl Animals {
    pub(crate) fn load(assets: &Assets<impl ReadAt>, episode: u8, pattern: u8) -> Result<Self> {
        let placements = assets.animals(episode, pattern)?;
        let mut resources = BTreeMap::new();
        for p in &placements {
            if let Entry::Vacant(entry) = resources.entry(p.model) {
                let rig = assets
                    .rigs(p.model)?
                    .into_iter()
                    .flatten()
                    .next()
                    .ok_or("Missing Kurenai animal rig")?;
                let bank = assets
                    .motions(p.model)?
                    .ok_or("Missing Kurenai animal motions")?;
                if p.motions
                    .iter()
                    .any(|&id| id < 2 || id as usize - 2 >= bank.clips.len())
                {
                    return Err(format!("Invalid Kurenai animal motion bank {}", p.model));
                }
                entry.insert((rig, bank));
            }
        }
        Ok(Self {
            tasks: placements.iter().map(|_| Task::Spawn).collect(),
            placements,
            resources,
        })
    }

    pub(crate) fn compatible(&self, live: &Self) -> bool {
        self.tasks.len() == live.placements.len()
            && self
                .tasks
                .iter()
                .zip(&live.placements)
                .all(|(task, p)| match task {
                    Task::Active(animal) => {
                        animal.clip < p.motions.len()
                            && animal.motion < p.motions.len()
                            && (animal.command == 0 || animal.command < p.sequence.len())
                    }
                    _ => true,
                })
    }

    pub(crate) fn restore(&mut self, snapshot: Self) {
        self.tasks = snapshot.tasks;
    }

    pub(crate) fn slots(&self) -> impl Iterator<Item = u16> + '_ {
        self.resources.keys().copied()
    }

    pub(crate) fn position(&self, id: usize) -> Option<Vec3> {
        match self.tasks.get(id.checked_sub(FIRST_ID)?)? {
            Task::Active(a) => Some(a.model.position),
            _ => None,
        }
    }

    pub fn models(&self) -> impl Iterator<Item = (u16, &Model)> {
        self.requests().map(|(_, model)| model)
    }

    pub(crate) fn requests(&self) -> impl Iterator<Item = (usize, (u16, &Model))> {
        (0..self.tasks.len())
            .rev()
            .filter_map(|i| Some((i, self.model(i)?)))
    }

    pub fn model(&self, slot: usize) -> Option<(u16, &Model)> {
        match self.tasks.get(slot)? {
            Task::Active(a) if a.visible => Some((self.placements[slot].model, &a.model)),
            _ => None,
        }
    }

    pub(crate) fn model_mut(&mut self, slot: usize) -> Option<(u16, &mut Model)> {
        match self.tasks.get_mut(slot)? {
            Task::Active(a) if a.visible => Some((self.placements[slot].model, &mut a.model)),
            _ => None,
        }
    }
    pub(crate) fn tick(
        &mut self,
        stage: &Stage,
        player: &Character,
        partner: Option<&crate::coop::Partner>,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let partner = partner
            .filter(|p| p.separate_view(mission))
            .map(|p| &p.player.actor);
        let visible = |hero: &Character, position: Vec3| {
            stage.object_visible(hero.position.into(), position.into())
        };
        let first = mission.hit_events.len();
        let paused = mission.game.paused || mission.game.player_pauses != 0;
        // Equal-priority insertions place the last animal at the head of the list.
        for (index, (task, placement)) in self
            .tasks
            .iter_mut()
            .zip(&self.placements)
            .enumerate()
            .rev()
        {
            if mission.game.event_active {
                if let Task::Active(a) = task {
                    a.visible = false;
                }
                continue;
            }
            match task {
                Task::Spawn if !paused => *task = Task::Init,
                Task::Init if !paused => {
                    let (rig, bank) = &self.resources[&placement.model];
                    *task = if placement.kind == Kind::Reset {
                        Task::Reset
                    } else {
                        Task::Active(Box::new(Animal::new(placement, rig, bank)))
                    };
                }
                Task::Active(_) if matches!(mission.game.screen, Screen::Leaving(_)) => {
                    *task = Task::Reset
                }
                Task::Active(a) => {
                    let primary = visible(player, a.model.position);
                    let other = partner.filter(|p| visible(p, a.model.position));
                    a.visible =
                        mission.game.cutscene_status & 1 == 0 && (primary || other.is_some());
                    if a.visible && !paused {
                        let target = match other {
                            Some(p) if !primary => p,
                            Some(p) => a.target_player(placement.kind, player, p),
                            None => player,
                        };
                        let mut frame = Frame {
                            stage,
                            placement,
                            player: target,
                            id: FIRST_ID + index,
                            object_position: a.model.position,
                            mission,
                            timer,
                        };
                        a.update(&mut frame, &self.resources[&placement.model].1);
                        if placement.kind == Kind::Mouse {
                            a.visible = visible(player, a.model.position)
                                || partner.is_some_and(|p| visible(p, a.model.position));
                        }
                    }
                    if a.visible {
                        a.model.finish_pose(!mission.game.fade.opaque());
                    }
                }
                Task::Reset => *task = Task::Dead,
                _ => {}
            }
        }
        mission.enemy_signals(first);
    }
}

impl Animal {
    fn new(p: &Placement, rig: &Rig, bank: &Bank) -> Self {
        let mut model = Model::new(rig);
        // animalInit keeps the fixed near level selected by modelDataInitializeSkin.
        model.lod = 0;
        model.render_flags = 6;
        let position = Vec3::from(p.position);
        let angles = Vec3::new(0., p.heading, 0.);
        let clip = usize::from(p.kind != Kind::Chicken);
        model.position = position;
        model.select(
            &bank.clips[p.motions[clip] as usize - 2],
            position,
            angles,
            0,
        );
        model.set_direction(angles);
        model.set_position(position);
        Self {
            model,
            visible: false,
            position,
            clip,
            step: 0,
            timer: 0,
            sound_timer: 0,
            turn_step: 0.,
            velocity: Vec3::ZERO,
            target: Vec3::ZERO,
            motion: 0,
            last_motion: 0,
            finished: false,
            command: 0,
            sequence_step: 0,
            jump_step: 0,
            wait_frames: 0,
        }
    }

    fn target_player<'a>(
        &self,
        kind: Kind,
        first: &'a Character,
        second: &'a Character,
    ) -> &'a Character {
        let a = self.model.position.distance_squared(first.position);
        let b = self.model.position.distance_squared(second.position);
        // A nearer crouching hero must not screen a standing hero from an idle cat.
        if kind == Kind::Cat && matches!(self.step, 0 | 10 | 11) {
            let sees_first = sequence::alerts_cat(a, first.action_flags);
            if sees_first != sequence::alerts_cat(b, second.action_flags) {
                return if sees_first { first } else { second };
            }
        }
        if b < a { second } else { first }
    }

    fn update(&mut self, f: &mut Frame<'_>, bank: &Bank) {
        let p = f.placement;
        self.position = self.model.position;
        let mut angles = self.model.rotation;
        match p.kind {
            Kind::Chicken => self.chicken(f, &mut angles),
            Kind::Cat => self.cat(f),
            Kind::Mouse => self.mouse(f),
            Kind::Reset => return,
        }
        if self.motion != self.last_motion {
            self.last_motion = self.motion;
            self.clip = self.motion;
            let blend = if p.kind == Kind::Chicken { 4 } else { 8 };
            self.model.select(
                &bank.clips[p.motions[self.clip] as usize - 2],
                f.object_position,
                self.model.rotation,
                blend,
            );
        }
        if p.kind != Kind::Mouse {
            self.follow_floor(f.stage, -60., 60.);
        } else if f.mission.total_count.wrapping_add(p.group as u32) & 31 == 0 {
            self.follow_floor(f.stage, 50., 70.);
        }
        self.model.set_position(self.position);
        self.model.set_direction(angles);
        self.finished = self
            .model
            .tick(&bank.clips[p.motions[self.clip] as usize - 2], false);
    }

    fn height(&self, stage: &Stage, offset: f32) -> f32 {
        height(stage, self.position, offset)
    }

    fn follow_floor(&mut self, stage: &Stage, offset: f32, limit: f32) {
        let height = self.height(stage, offset);
        if (self.position.y - height).abs() < limit {
            self.position.y = height;
        }
    }

    fn set_motion(&mut self, motion: usize, once: bool) {
        self.motion = motion;
        self.model.hold(once);
    }

    fn forward(&mut self, speed: f32) {
        let (sin, cos) = sin_cos(self.model.angles.y);
        self.velocity = Vec3::new(speed * -sin, 0., speed * -cos);
        self.position += self.velocity;
    }

    fn look(&mut self, target: Vec3, rate: f32, tolerance: f32) -> bool {
        let v = self.position - target;
        let mut delta = wrap(crate::math::atan2(v.x, v.z)) - self.model.angles.y;
        if delta > PI {
            delta -= TAU;
        } else if delta < -PI {
            delta += TAU;
        }
        self.model.angles.y += delta * rate;
        delta.abs() < tolerance
    }

    fn near(&self, radius: f32) -> bool {
        let v = self.target - self.position;
        v.x * v.x + v.z * v.z < radius * radius
    }
}

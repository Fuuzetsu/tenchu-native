//! The master indexes characters by slot. The scheduler visits 9100 tasks
//! newest first, including late additions that reuse a lower slot.
use crate::{
    Stage,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::patrol::Layout};

mod activity;
mod alert;
mod chase;
mod civilian;
mod commands;
mod engagement;
mod escape;
mod evidence;
mod friend;
mod initialize;
mod investigate;
mod master;
mod navigation;
mod normal;
mod patrol;
mod perception;
mod pursuit;
mod semimaru;
mod sight;
mod signals;
mod tactics;
mod tail;
mod talk;
pub use talk::Talk;
mod walking;
use initialize::Pending;
pub use master::{Master, Noise};
pub use patrol::Patrol;

pub struct Enemy {
    pub unit: Actor,
    pub state: State,
}

#[derive(Default)]
pub struct State {
    pub placement: usize,
    pub sleep: bool,
    pub active_hold: i16,
    pub buttons: u32,
    /// Original stack byte when a hazard probe cannot resolve the terrain.
    pub danger_attribute_fallback: u8,
    pub selected_item: i16,
    pub group: u16,
    pub noise_group: u16,
    pub placement_flags: u32,
    pub patrol_range_squared: f32,
    pub anchor: Vec3,
    pub patrol: Patrol,
    pub mission_index: u16,
    pub mission_command: u16,
    /// Shared with the wall heading during a chase.
    pub alert_range: f32,
    pub chase_wait: i32,
    pub corpse_memory: u32,
    pub investigation_frames: i16,
    pub think_step: i16,
    pub think_time: i16,
    pub goal: Vec3,
    pub behavior_time: i16,
    pub behavior_history: u16,
    pub movement_buttons: u32,
    pub escape_heading: f32,
    pub player_distance: f32,
    pub target_memory: i16,
    pub communication_move: i16,
    pub escape_state: i8,
    pub escape_frames: u16,
    pub escape_step: i8,
    pub hang_retreat: i8,
    pub retreat_delay: i8,
    pub special_attack_ready: i8,
    pub ignore_rice: bool,
    pub reserved_1780: u16,
}

enum Task {
    Created { placement: usize, delay: i16 },
    Loading(Box<Pending>),
    Ready(Box<Pending>),
    Running(Box<Enemy>),
}

pub struct Roster {
    pub layout: Layout,
    slots: Vec<Option<Task>>,
    order: Vec<usize>,
    pub kill_requested: bool,
    semimaru_ready: bool,
    pub semimaru: Option<Box<Enemy>>,
}

impl Roster {
    pub fn make(
        layout: Layout,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Self> {
        if layout.initial > layout.placements.len() || layout.initial > 128 {
            return Err(format!(
                "Kurenai episode {} requests {} enemies with {} placements",
                mission.episode,
                layout.initial,
                layout.placements.len()
            ));
        }
        mission.enemies = Default::default();
        mission.master = Master::new();
        mission.voice_cooldown.fill(0);
        mission.enemy_control = 0;
        mission.pending_precaution = 1;
        mission.semimaru_frames = 0;
        let mut roster = Self {
            layout,
            slots: Vec::new(),
            order: Vec::new(),
            kill_requested: false,
            semimaru_ready: false,
            semimaru: None,
        };
        for placement in 0..roster.layout.initial {
            roster.spawn(placement, placement, mission, timer);
        }
        Ok(roster)
    }

    fn spawn(
        &mut self,
        slot: usize,
        placement: usize,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let delay = (m.random.integer(40, timer()) + 10) as i16;
        let task = Some(Task::Created { placement, delay });
        if slot == self.slots.len() {
            self.slots.push(task);
        } else {
            self.slots[slot] = task;
        }
        self.order.push(slot);
        m.enemies.alive = m.enemies.alive.wrapping_add(1);
    }

    pub fn add(
        &mut self,
        placement: usize,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Option<usize>> {
        let slot = self
            .slots
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.slots.len());
        if slot == self.slots.len() && slot + 1 >= 128 {
            return Ok(None);
        }
        if placement >= self.layout.placements.len() {
            return Err(format!("Missing Kurenai enemy placement {placement}"));
        }
        self.spawn(slot, placement, m, timer);
        Ok(Some(slot))
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub fn get(&self, slot: usize) -> Option<&Enemy> {
        match self.slots.get(slot)?.as_ref()? {
            Task::Running(enemy) => Some(enemy),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, slot: usize) -> Option<&mut Enemy> {
        match self.slots.get_mut(slot)?.as_mut()? {
            Task::Running(enemy) => Some(enemy),
            _ => None,
        }
    }

    pub fn tick_enemy(
        &mut self,
        slot: usize,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let Some(entry) = self.slots.get_mut(slot) else {
            return Err(format!("Invalid Kurenai enemy slot {slot}"));
        };
        if !matches!(entry, Some(Task::Running(_))) {
            return Ok(());
        }
        let Some(Task::Running(mut enemy)) = entry.take() else {
            unreachable!()
        };
        let result = enemy.tick(self, data, stage, player, m, timer);
        self.slots[slot] = Some(Task::Running(enemy));
        result
    }

    pub fn initialize(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        mut ready: impl FnMut(u16) -> bool,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.init_semimaru(data, m, &mut ready)?;
        for &slot in self.order.iter().rev() {
            let task = &mut self.slots[slot];
            if let Some(Task::Created { placement, delay }) = *task {
                let row = &self.layout.placements[placement];
                let Some(pending) = Pending::prepare(slot, placement, delay, row, data, m)? else {
                    *task = None;
                    m.enemies.alive -= 1;
                    continue;
                };
                *task = Some(Task::Loading(Box::new(pending)));
            }
            *task = match task.take() {
                Some(Task::Loading(_)) if self.kill_requested => {
                    m.enemies.alive -= 1;
                    None
                }
                Some(Task::Loading(pending)) if ready(pending.actor.model_resource) => {
                    Some(Task::Ready(pending))
                }
                Some(Task::Ready(pending)) => Some(Task::Running(Box::new(
                    pending.activate(data, stage, m, timer)?,
                ))),
                other => other,
            };
        }
        self.order.retain(|&slot| self.slots[slot].is_some());
        Ok(())
    }
}

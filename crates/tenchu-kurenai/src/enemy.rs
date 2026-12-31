//! The master indexes characters by slot. The scheduler visits 9100 tasks
//! newest first, including late additions that reuse a lower slot.
use crate::{
    Stage,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::patrol::Layout};

/// Dynamic additions stop one slot before the fixed 128-entry table.
pub const REINFORCEMENT_LIMIT: u16 = 127;
type Players<'a> = [Option<&'a Actor>; 2];

/// The selected player's camera is in Mission. The other gameplay view
/// supplies shot direction for BS00, and BS04's play stop binds both.
pub(crate) struct OtherHero<'a> {
    pub player: &'a mut Actor,
    pub camera_flags: &'a mut u32,
    pub eye: Vec3,
    pub camera_target: Vec3,
}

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
mod profiles;
mod pursuit;
mod reinforcements;
mod semimaru;
mod sight;
pub use sight::{Sight, SightStance};
mod signals;
mod tactics;
mod tail;
mod talk;
pub use talk::Talk;
mod walking;
use initialize::Pending;
pub use master::{Master, Noise};
pub use patrol::Patrol;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Enemy {
    pub unit: Actor,
    pub state: State,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub(crate) profile: Option<profiles::Profile>,
    pub placement: usize,
    pub sleep: bool,
    pub removal_flags: u16,
    pub retire_step: Option<u8>,
    pub active_hold: i16,
    pub(crate) finish_defeat: bool,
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
    pub escape_state: i8,
    pub escape_frames: u16,
    pub escape_step: i8,
    pub hang_retreat: i8,
    pub retreat_delay: i8,
    pub special_attack_ready: i8,
    pub ignore_rice: bool,
    pub reserved_1780: u16,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Task {
    Created {
        placement: usize,
        delay: i16,
        initial: bool,
    },
    Loading(Box<Pending>),
    Ready(Box<Pending>),
    Running(Box<Enemy>),
    // Appended to retain the original checkpoint tags. This slot is
    // vacant even while an in-flight item can still report its owner.
    RetiredShooter {
        placement: u16,
        maximum_life: f32,
        poisoned: bool,
    },
}

impl Task {
    fn vacant(slot: &Option<Self>) -> bool {
        matches!(slot, None | Some(Self::RetiredShooter { .. }))
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Roster {
    #[serde(skip)]
    pub layout: Layout,
    #[serde(skip)]
    pub(crate) challenge_life: Vec<Option<f32>>,
    slots: Vec<Option<Task>>,
    order: Vec<usize>,
    pub kill_requested: bool,
    tracking_calls: bool,
    semimaru_ready: bool,
    pub semimaru: Option<Box<Enemy>>,
}

impl Enemy {
    pub(crate) fn retire(&mut self) {
        self.unit.actor.action_flags2 |= 0x1000000;
        self.state.retire_step = Some(0);
    }
}

impl Roster {
    pub(crate) fn compatible(&self, old: &Self) -> bool {
        if self.slots.len() > 128 || self.order.len() != self.active_count() {
            return false;
        }
        let mut visited = [false; 128];
        for &index in &self.order {
            let Some(Some(task)) = self.slots.get(index) else {
                return false;
            };
            let placement = match task {
                Task::Created { placement, .. } => *placement,
                Task::Loading(p) | Task::Ready(p) => p.state.placement,
                Task::Running(enemy) => enemy.state.placement,
                Task::RetiredShooter { .. } => return false,
            };
            if visited[index] || placement >= old.layout.placements.len() {
                return false;
            }
            visited[index] = true;
        }
        true
    }

    pub fn make(
        layout: Layout,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Self> {
        let mut roster = Self::pending(layout)?;
        roster.start(mission, timer);
        Ok(roster)
    }

    pub(crate) fn pending(layout: Layout) -> Result<Self> {
        if layout.initial > layout.placements.len() || layout.initial > 128 {
            return Err(format!(
                "Kurenai layout requests {} enemies with {} placements",
                layout.initial,
                layout.placements.len()
            ));
        }
        Ok(Self {
            layout,
            challenge_life: Vec::new(),
            slots: Vec::new(),
            order: Vec::new(),
            kill_requested: false,
            tracking_calls: false,
            semimaru_ready: false,
            semimaru: None,
        })
    }

    pub(crate) fn start(&mut self, mission: &mut Mission, timer: &mut impl FnMut() -> u16) {
        mission.enemies = Default::default();
        mission.master = Master::new();
        mission.voice_cooldown.fill(0);
        mission.enemy_control = 0;
        mission.pending_precaution = 1;
        mission.semimaru_frames = 0;
        for placement in 0..self.layout.initial {
            self.spawn(placement, placement, true, mission, timer);
        }
    }

    fn spawn(
        &mut self,
        slot: usize,
        placement: usize,
        initial: bool,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let delay = (m.random.integer(40, timer()) + 10) as i16;
        self.install(
            slot,
            Task::Created {
                placement,
                delay,
                initial,
            },
            m,
        );
    }

    fn install(&mut self, slot: usize, task: Task, m: &mut Mission) {
        m.guards.remove(&(0x100 + slot));
        let task = Some(task);
        if slot == self.slots.len() {
            self.slots.push(task);
        } else {
            self.slots[slot] = task;
        }
        self.order.push(slot);
        m.enemies.alive = m.enemies.alive.wrapping_add(1);
    }

    fn vacancies(&self) -> impl Iterator<Item = usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, task)| Task::vacant(task).then_some(i))
            .chain(self.slots.len()..usize::from(REINFORCEMENT_LIMIT))
    }

    // F1 and practice can insert an actor immediately after enemy_reset.
    // Its ID would replace the retained shooter in the combat list. A
    // victim can still apply Koma damage after item cleanup erased the top.
    fn placement_slots(&self, players: Players, m: &Mission) -> impl Iterator<Item = usize> {
        self.vacancies().filter(move |&slot| {
            if slot >= self.slots.len() {
                return true;
            }
            let id = 0x100 + slot;
            !m.items.pending_shot(id)
                && !players.into_iter().flatten().any(|p| {
                    let c = &p.actor;
                    c.action == 0x6a && c.step <= 1 && c.damage.owner == Some(id)
                })
        })
    }

    pub fn add(
        &mut self,
        placement: usize,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Option<usize>> {
        let Some(slot) = self.vacancies().next() else {
            return Ok(None);
        };
        if placement >= self.layout.placements.len() {
            return Err(format!("Missing Kurenai enemy placement {placement}"));
        }
        self.spawn(slot, placement, false, m, timer);
        Ok(Some(slot))
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn display_slots(&self) -> impl Iterator<Item = usize> {
        self.order.iter().rev().copied()
    }

    /// GetSurvivalActiveEnemy counts occupied slots even while a task is loading.
    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|slot| !Task::vacant(slot)).count()
    }

    /// Schedule enemy_reset. Its three steps run at the same priority as the enemy.
    pub fn kill_enemy(&mut self, slot: usize) -> bool {
        let Some(enemy) = self.get_mut(slot) else {
            return false;
        };
        enemy.retire();
        true
    }

    pub fn get(&self, slot: usize) -> Option<&Enemy> {
        match self.slots.get(slot)?.as_ref()? {
            Task::Running(enemy) => Some(enemy),
            _ => None,
        }
    }

    pub(crate) fn gauge_source(&self, slot: usize, poison: bool) -> Option<(u16, f32, bool)> {
        match self.slots.get(slot)?.as_ref()? {
            Task::Running(e) => Some((e.state.placement as u16, e.unit.actor.maximum_life, poison)),
            Task::RetiredShooter {
                placement,
                maximum_life,
                poisoned,
            } => Some((*placement, *maximum_life, *poisoned)),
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
        self.run_enemy(slot, data, stage, (player, None), m, timer)?;
        if Task::vacant(&self.slots[slot]) {
            self.order.retain(|&id| id != slot);
        }
        if let Some(e) = self.get_mut(slot) {
            e.unit.check_bow(data)?;
            e.unit
                .weapons
                .update_owner(&e.unit.actor, &e.unit.model, &data.weapons, m.total_count);
            e.unit.update_cord(false);
        }
        Ok(())
    }

    fn run_enemy(
        &mut self,
        slot: usize,
        data: &Resources,
        stage: &Stage,
        (player, other): (&mut Actor, Option<OtherHero<'_>>),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let entry = &mut self.slots[slot];
        let Some(Task::Running(mut enemy)) = entry.take() else {
            unreachable!()
        };
        if let Some(step) = enemy.state.retire_step {
            let c = &mut enemy.unit.actor;
            let heroes = [Some(player), other.map(|hero| hero.player)]
                .into_iter()
                .flatten();
            if step == 0 {
                c.action_flags2 |= 0x1000000;
                c.leave_hit_list(&mut m.combat, false);
                for target in &mut m.master.combat_slots {
                    if *target == Some(slot) {
                        *target = None;
                    }
                }
                for hero in heroes {
                    if hero.lock_target.is_some_and(|target| target.id == c.id) {
                        hero.lock_target = None;
                    }
                }
                c.action = -1;
                c.motion = -1;
                // An inactive or carried host may already be outside the hit list.
                c.update_contact(&mut m.combat, false);
            } else if step == 2 {
                for hero in heroes {
                    if hero.actor.damage.last_source == Some(c.id) {
                        hero.actor.damage.last_source = None;
                    }
                }
                if c.flags & 0x800 == 0 {
                    m.enemies.alive = m.enemies.alive.wrapping_sub(1);
                }
                if let Some(dog) = self.semimaru.as_mut()
                    && dog.unit.actor.target == Some(c.id)
                {
                    // Release the old identity before this slot can be reused.
                    dog.unit.actor.target = None;
                }
                if matches!(c.definition, 7 | 27) {
                    m.items.retire_shooter(c, enemy.unit.model.rotation.y);
                }
                // End both corpse and paired reads when enemy_reset releases the skin.
                m.combat.poses.remove(&c.id);
                if m.items.pending_shot(c.id) {
                    *entry = Some(Task::RetiredShooter {
                        placement: enemy.state.placement as u16,
                        maximum_life: c.maximum_life,
                        poisoned: c.poison_flags & 3 != 0,
                    });
                }
                return Ok(());
            }
            enemy.state.retire_step = Some(step + 1);
            self.slots[slot] = Some(Task::Running(enemy));
            return Ok(());
        }
        let result = enemy.tick(self, data, stage, (player, other), m, timer);
        self.slots[slot] = Some(Task::Running(enemy));
        result
    }

    pub(crate) fn tick_all(
        &mut self,
        data: &Resources,
        stage: &Stage,
        (player, mut partner): (&mut Actor, Option<&mut crate::coop::Partner>),
        m: &mut Mission,
        paused: bool,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        for i in (0..self.order.len()).rev() {
            let slot = self.order[i];
            if m.game.event_active != (m.game.event_slot == Some(slot)) {
                continue;
            }
            // System pause is sampled at field entry. A hit can start a
            // character pause between two priority 9100 tasks.
            if paused || m.game.player_pauses != 0 {
                if let Some(enemy) = self.get_mut(slot) {
                    let other = partner
                        .as_deref()
                        .filter(|p| p.separate_view(m) && !m.game.event_active)
                        .map(|p| &p.player.actor);
                    enemy.pause(data, stage, m, &player.actor, other);
                }
                continue;
            }
            if let Some(enemy) = self.get_mut(slot) {
                // A strike by the other hero can interrupt an existing pair.
                // Keep that pair's callbacks and deliver the striker's writes
                // before advancing to the next enemy.
                let first = m.hit_events.len();
                if let Some(p) = partner.as_deref_mut()
                    && enemy.follows_partner(stage, player, p, m)
                {
                    p.selected(m, |p, m| {
                        let other = Some(OtherHero {
                            player,
                            camera_flags: &mut p.camera_flags,
                            eye: p.eye,
                            camera_target: p.camera_target,
                        });
                        self.run_enemy(slot, &p.data, stage, (&mut p.player, other), m, timer)
                    })?;
                    m.respond_to(player, first);
                } else {
                    let other = partner.as_deref_mut().map(|p| OtherHero {
                        player: &mut p.player,
                        camera_flags: &mut p.camera_flags,
                        eye: p.eye,
                        camera_target: p.camera_target,
                    });
                    self.run_enemy(slot, data, stage, (player, other), m, timer)?;
                    if let Some(p) = partner.as_deref_mut() {
                        p.respond_to_hits(m, first);
                    }
                }
            } else {
                self.init_slot(slot, data, stage, m, &mut |_| true, timer)?;
            }
        }
        if paused {
            return Ok(());
        }
        self.order.retain(|&slot| !Task::vacant(&self.slots[slot]));
        let first = self.order.len();
        self.update_calls(
            data,
            stage,
            [
                Some(player),
                partner.as_deref().filter(|p| p.visible).map(|p| &p.player),
            ],
            m,
            timer,
        )?;
        for &slot in &self.order[first..] {
            m.clear_reused_lock(0x100 + slot, partner.as_deref_mut());
        }
        Ok(())
    }

    pub(crate) fn actors_mut(&mut self) -> impl Iterator<Item = &mut Actor> {
        self.slots
            .iter_mut()
            .filter_map(|slot| match slot {
                Some(Task::Running(e)) => Some(&mut e.unit),
                _ => None,
            })
            .chain(self.semimaru.as_mut().map(|e| &mut e.unit))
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
        for i in (0..self.order.len()).rev() {
            let slot = self.order[i];
            if self.get(slot).is_none() {
                self.init_slot(slot, data, stage, m, &mut ready, timer)?;
                if let Some(e) = self.get_mut(slot) {
                    e.unit.weapons.update_owner(
                        &e.unit.actor,
                        &e.unit.model,
                        &data.weapons,
                        m.total_count,
                    );
                }
            }
        }
        self.order.retain(|&slot| !Task::vacant(&self.slots[slot]));
        Ok(())
    }

    fn prepare(
        &self,
        slot: usize,
        placement: usize,
        delay: i16,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<Option<Pending>> {
        let row = &self.layout.placements[placement];
        let Some(mut pending) = Pending::prepare(slot, placement, delay, row, data, m)? else {
            return Ok(None);
        };
        if let Some(&Some(life)) = self.challenge_life.get(placement) {
            pending.actor.life = life;
            pending.actor.previous_life = life;
            pending.actor.maximum_life = life;
        }
        Ok(Some(pending))
    }

    // F1 can place a fresh task while paused. All resources for the
    // current placement table are already resident.
    pub(crate) fn place(
        &mut self,
        (placement, point): (usize, tenchu_assets::kurenai::Start),
        data: &Resources,
        stage: &Stage,
        players: Players,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<usize> {
        let slot = self
            .placement_slots(players, m)
            .next()
            .ok_or("The mission actor list is full.")?;
        let delay = (m.random.integer(40, timer()) + 10) as i16;
        let mut p = self
            .prepare(slot, placement, delay, data, m)?
            .ok_or("The actor is unavailable at this difficulty.")?;
        let c = &mut p.actor;
        c.position = point.position.into();
        c.stage_position = c.position;
        c.previous_stage_position = c.position;
        c.rotation.y = point.yaw;
        let mut enemy = p.activate(data, stage, m, timer)?;
        // The editor can show the new actor before resuming the task.
        enemy.unit.model.finish_pose(true);
        let id = enemy.unit.actor.id;
        self.install(slot, Task::Running(Box::new(enemy)), m);
        Ok(id)
    }

    fn init_slot(
        &mut self,
        slot: usize,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        ready: &mut impl FnMut(u16) -> bool,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if let Some(Task::Created {
            placement,
            delay,
            initial,
        }) = self.slots[slot]
        {
            let Some(mut pending) = self.prepare(slot, placement, delay, data, m)? else {
                self.slots[slot] = None;
                m.enemies.alive -= 1;
                return Ok(());
            };
            if initial {
                pending.state.profile =
                    profiles::Profile::new(&self.layout.placements[placement], &pending.actor, m);
            }
            self.slots[slot] = Some(Task::Loading(Box::new(pending)));
        }
        let task = &mut self.slots[slot];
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
        Ok(())
    }
}

//! Read the public state and F1 inspection data in one pass after a tick or edit.
//! Only the addresses of fixed globals and callbacks are bound at boot.
use super::*;
use crate::{EventState, Host, Player, State, items};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Layout {
    timers: u32,
    pub(super) mode: u32,
    previous: u32,
    pub(crate) stage: u32,
    pub(crate) flags: u32,
    pub(crate) mission_flags: u32,
    pub(super) mission: u32,
    pub(crate) actors: u32,
    pub(crate) ports: u32,
    movie: u32,
    movie_frame: u32,
    hero: u32,
    held: u32,
    shared: u32,
    pressed: u32,
    auto_load: u32,
    save: u32,
    pub(crate) difficulty: u32,
    pub(crate) players: u32,
    render: u32,
    pub(crate) layout: u32,
    event: u32,
    event_flags: u32,
    requests: u32,
    delay: u32,
    pub(crate) frame: u32,
    index: u32,
    count: u32,
    area: u32,
    layer: u32,
    pub(crate) enemy: u32,
    pub(super) titles: [u32; 4],
    pub(super) enemy_layout: u32,
    pub(crate) actor_types: u32,
    pub(crate) update_enemy: u32,
    pub(crate) draw_enemy: u32,
    pub(crate) debug_text: u32,
    pub(crate) active_skills: u32,
    pub(crate) damage: crate::actors::damage::Scene,
    pub(super) queue: crate::actors::health::Queue,
}
impl Default for Layout {
    fn default() -> Self {
        Self::zeroed()
    }
}

impl Player {
    fn read(ram: &Memory<'_>, a: u32) -> Result<Self> {
        let mut player = Self {
            position: ram.read(a + 272)?,
            heading: ram.read(a + 292)?,
            health: ram.read(a + 72)?,
            maximum: ram.read(a + 80)?,
            action: ram.read(a + 808)?,
            animation: ram.read(a + 792)?,
            phase: i32::from(ram.read::<i16>(a + 762)?),
            frame: i32::from(ram.read::<i16>(a + 764)?),
            stick_speed: i32::from(ram.read::<i16>(a + 844)?),
            buttons: ram.read(a + 824)?,
            radius: ram.read(a + 64)?,
            height: ram.read(a + 68)?,
            armor: i32::from(ram.read::<u8>(a + 914)? & 1),
            model: i32::from(ram.read::<u16>(a + 376)?),
            state: ram.read(a + 800)?,
            combat: ram.read(a + 1228)?,
            ..Self::default()
        };
        items::inspect_bag(ram, a, &mut player)?;
        Ok(player)
    }
}

impl Actor {
    fn read(ram: &Memory<'_>, a: u32, slot: i32, kind: u32) -> Result<Self> {
        let [sight, vertical_fov, horizontal_fov] = ram.read::<[f32; 3]>(kind + 80)?;
        Ok(Self {
            slot,
            id: i32::from(ram.read::<u16>(a + 1222)?),
            category: i32::from(ram.read::<i16>(a + 132)?),
            model: i32::from(ram.read::<u16>(a + 376)?),
            position: ram.read(a + 32)?,
            heading: ram.read(a + 292)?,
            radius: ram.read(a + 64)?,
            height: ram.read(a + 68)?,
            health: ram.read(a + 72)?,
            maximum: ram.read(a + 80)?,
            flags: ram.read(a + 796)?,
            state: ram.read(a + 800)?,
            combat: ram.read(a + 1228)?,
            action: ram.read(a + 808)?,
            animation: ram.read(a + 792)?,
            phase: i32::from(ram.read::<i16>(a + 762)?),
            frame: i32::from(ram.read::<i16>(a + 764)?),
            behavior: i32::from(ram.read::<u8>(a + 1367)?),
            alert: i32::from(ram.read::<u16>(a + 1224)?),
            sight,
            vertical_fov,
            horizontal_fov,
            home: ram.read(a + 712)?,
            target: ram.read(a + 696)?,
        })
    }
}

impl Layout {
    fn scene(&self, ram: &Memory<'_>, stage: i32) -> Result<EventState> {
        self.scene_for(ram, stage, ram.read(self.players)?)
    }

    pub(crate) fn scene_for(
        &self,
        ram: &Memory<'_>,
        stage: i32,
        player: u32,
    ) -> Result<EventState> {
        Ok(EventState {
            layout: ram.read(self.layout)?,
            state: ram.read(self.event)?,
            flags: ram.read(self.event_flags)?,
            requests: ram.read(self.requests)?,
            delay: ram.read(self.delay)?,
            frame: ram.read(self.frame)?,
            index: ram.read(self.index)?,
            count: ram.read(self.count)?,
            area: ram.read(self.area)?,
            layer: match stage {
                5 => ram.read::<u16>(self.layer)? as i8,
                2 | 7 if player != 0 => ram.read::<i32>(player + 1348)? as i8,
                _ => 0,
            },
        })
    }
}

impl Tools {
    fn actors(&mut self, ram: &Memory<'_>, layout: Layout, count: i32) -> Result<()> {
        self.actors.clear();
        self.feet.clear();
        self.separations.clear();
        self.samples.clear();
        self.heroes = Default::default();
        self.weapons.clear();
        let mut present = 0u128;
        for slot in 0..count.min(i32::from(crate::ACTOR_SLOTS)) {
            let a = ram.read::<u32>(layout.actors + slot as u32 * 4)?;
            if a == 0 || ram.read::<u32>(a)? != layout.enemy {
                continue;
            }
            let kind = ram.read::<u32>(a + 816)?;
            if kind == 0 {
                continue;
            }
            let mut actor = Actor::read(ram, a, slot, kind)?;
            actor.sight = self.tweaks.sight_range(actor.sight);
            present |= 1u128 << slot;
            self.actors.push(actor);
        }
        self.guards.retain(present);
        for (slot, observation) in self.sightings.iter_mut().enumerate() {
            if present & (1u128 << slot) == 0 {
                *observation = None;
            }
        }
        Ok(())
    }

    fn sample(
        &mut self,
        ram: &Memory<'_>,
        players: u32,
        enemies: u32,
        render: u32,
        axes: crate::math::Matrix,
    ) -> Result<()> {
        let mut sample = |actor: u32| -> Result<()> {
            self.samples.push(if actor == 0 {
                None
            } else {
                Some(Sample {
                    serial: ram.read(actor + 948)?,
                    model: ram.read::<u32>(actor + 160 + 384)? as usize,
                    clock: AnimationClock::read(ram, actor)?,
                })
            });
            crate::Separation::collect(&mut self.separations, ram, actor, axes)
        };
        for (i, (hero, actor)) in self
            .heroes
            .iter_mut()
            .zip(ram.read::<[u32; 2]>(players)?)
            .enumerate()
        {
            if actor != 0 {
                *hero = crate::campaign::Hero::ALL[crate::actors::hero(ram, actor)?];
            }
            sample(actor)?;
            Foot::collect(&mut self.feet, ram, actor, render)?;
            Weapon::collect(&mut self.weapons, ram, actor, Some(i))?;
        }
        for actor in &self.actors {
            let ptr = ram.read::<u32>(enemies + 4 * actor.slot as u32)?;
            sample(ptr)?;
            Weapon::collect(&mut self.weapons, ram, ptr, None)?;
            if actor.health > 0. {
                Foot::collect(&mut self.feet, ram, ptr, render)?;
            }
        }

        if let Some(arena) = &self.arena {
            for slot in 2..arena.config.fighters.len() {
                let id = crate::arena::id(slot);
                let actor = ram.read::<u32>(players + id as u32 * 4)?;
                if actor != 0 {
                    self.heroes[id] = crate::campaign::Hero::ALL[crate::actors::hero(ram, actor)?];
                }
                sample(actor)?;
                Foot::collect(&mut self.feet, ram, actor, render)?;
                Weapon::collect(&mut self.weapons, ram, actor, Some(slot))?;
            }
        }
        Ok(())
    }
}

impl<S> Host<S> {
    pub(crate) fn inspect(&mut self, ram: &Memory<'_>) -> Result<State> {
        let l = self.layout;
        let [total, _, mission_time, unpaused] = ram.read::<[u32; 4]>(l.timers)?;
        let mission = ram.read::<u32>(l.mission)?;
        let save = ram.read::<u32>(l.save)?;
        let mut state = State {
            total,
            mission_time,
            unpaused,
            mode: u32::from(ram.read::<u16>(l.mode)?),
            previous_mode: u32::from(ram.read::<u16>(l.previous)?),
            stage: i32::from(ram.read::<i16>(l.stage)?),
            flags: ram.read(l.flags)?,
            mission_flags: ram.read(l.mission_flags)?,
            phase: ram.read(mission + 40)?,
            substep: ram.read(mission + 36)?,
            choice: ram.read(mission + 48)?,
            rng: self.rng.0,
            tasks: self.tasks.ids().len() as u32,
            actors: i32::from(ram.read::<i16>(l.actors + 704)?),
            player_ports: ram.read(l.ports)?,
            movie: i32::from(ram.read::<i8>(l.movie)?),
            movie_frame: ram.read(l.movie_frame)?,
            hero: i32::from(ram.read::<u16>(l.hero)?),
            held: ram.read(l.held)?,
            shared: ram.read(l.shared)?,
            pressed: ram.read(l.pressed)?,
            title_phase: -1,
            title_cursor: -1,
            auto_load: ram.read(l.auto_load)?,
            save_phase: if save == 0 {
                -1
            } else {
                i32::from(ram.read::<i8>(save + 32)?)
            },
            option_page: -1,
            option_phase: -1,
            option_cursor: -1,
            option_row: -1,
            difficulty: i32::from(ram.read::<i8>(l.difficulty)?),
            tutorial_phase: -1,
            tutorial_category: -1,
            tutorial_lesson: -1,
            alert: i32::from(ram.read::<u16>(l.actors + 666)?),
            ..State::default()
        };
        let loaded = (3..=7).contains(&state.phase)
            && ram.read::<u32>(mission)? == crate::tasks::callback(op::RunMission);
        self.tools
            .actors(ram, l, if loaded { state.actors } else { 0 })?;
        if loaded {
            self.tools.event = l.scene(ram, state.stage)?;
            self.tools.sample(
                ram,
                l.players,
                l.actors,
                ram.read(l.render)?,
                self.files.rig.tables.axes,
            )?;
            let players = if self.tools.arena.is_some() {
                l.players
            } else {
                mission + 60
            };
            for (i, actor) in ram.read::<[u32; 2]>(players)?.into_iter().enumerate() {
                if actor != 0
                    && (i == 0 || state.flags & 0x4000000 != 0 || self.tools.arena.is_some())
                {
                    state.players[i] = Player::read(ram, actor)?;
                }
            }
        } else {
            self.tools.event = EventState::default();
        }
        if let Some(arena) = &mut self.tools.arena {
            let mut ready = loaded && state.mode == 3;
            for (slot, player) in arena.players.iter_mut().enumerate() {
                let actor = ram.read::<u32>(l.players + crate::arena::id(slot) as u32 * 4)?;
                if actor != 0 {
                    *player = Player::read(ram, actor)?;
                    arena.cameras[slot] =
                        crate::application::arena_camera(ram, actor, state.flags & 0x4000000 != 0)?;
                    ready &= ram.read::<u32>(actor + 796)? & 2 != 0 && player.maximum > 0.;
                } else {
                    ready = false;
                }
            }
            arena.ready = ready;
        }
        for id in self.tasks.ids() {
            if l.titles.contains(&ram.read::<u32>(id)?) {
                state.title_phase = ram.read(id + 56)?;
                state.title_cursor = i32::from(ram.read::<i16>(id + 70)?);
            }
        }
        Ok(state)
    }
}

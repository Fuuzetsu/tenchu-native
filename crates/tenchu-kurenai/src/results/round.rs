//! Timed rounds for Boss Practice, Survival and Boss Survival.
use super::{Event, Fade, GameMode, Port, Save, World};
use crate::{
    enemy::Roster,
    input::{CIRCLE, START},
    items::Inventory,
    menu::Request,
    mission::{HitEvent, Mission},
    player::Player,
    score::Score,
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{menu::Screen, save::RoundTables},
};

mod banner;
mod draw;

const MAX: i32 = 999999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundStatus {
    Waiting,
    Fighting,
    Finishing,
    LoadingBoss,
    Clear,
    Defeated,
    Timeout,
}

#[derive(Debug)]
pub struct Round {
    pub request: Request,
    pub score: i32,
    pub combo: i16,
    pub kills: u16,
    pub wave: usize,
    pub boss_index: usize,
    pub status: RoundStatus,
    pub tables: RoundTables,
    banner: banner::Banner,
    targets: [Option<usize>; 3],
    spawn_index: usize,
}

impl Round {
    /// Start on a fresh world, or after restoring the retry checkpoint.
    /// The host holds active ticks during the opening title and camera.
    pub fn new(world: &mut World, tables: RoundTables) -> Result<Self> {
        let m = &mut world.mission;
        let request = Request {
            mode: m.mode,
            episode: u8::try_from(m.episode).map_err(|_| "Invalid Kurenai round")?,
            difficulty: m.difficulty,
            hero: world.data.definition.hero,
            layout: 0,
        };
        if !(0..=2).contains(&request.difficulty) {
            return Err("Invalid Kurenai round difficulty".into());
        }
        let c = &mut world.player.actor;
        match (request.mode, request.episode) {
            (GameMode::BossPractice, 21..=31) => {
                m.game.mode_timer.start(0);
                c.inventory.preset(&world.data.items.boss_practice);
            }
            (GameMode::Survival, 33..=39) => {
                m.score = Score::default();
                m.game
                    .mode_timer
                    .start(if request.episode == 33 { 1800 } else { 1200 });
                c.inventory
                    .preset(&world.data.items.survival[(request.episode - 33) as usize]);
            }
            _ => return Err("Invalid Kurenai timed round".into()),
        }
        m.particles.kill_practice_blood();
        m.game.cutscene_status = 4;
        Ok(Self {
            request,
            tables,
            score: 0,
            combo: 0,
            kills: 0,
            wave: 0,
            boss_index: 0,
            banner: Default::default(),
            targets: [None; 3],
            spawn_index: 0,
            status: if request.episode == 33 {
                RoundStatus::LoadingBoss
            } else {
                RoundStatus::Waiting
            },
        })
    }

    pub fn music(&self) -> u8 {
        let ordinary = 22 + self.request.hero as u8;
        match self.request.mode {
            GameMode::BossPractice => {
                u8::try_from(self.tables.practice[(self.request.episode - 21) as usize][0])
                    .unwrap_or(ordinary)
            }
            GameMode::Survival if self.request.episode == 33 => match self.boss_index {
                9 => 24,
                10 => 25,
                _ => ordinary,
            },
            _ => ordinary,
        }
    }

    /// GetScorePlayerDamage and GetScorePlayerEneHitDamage consume the flags.
    pub fn hits(&mut self, score: &mut Score) {
        if !score.take_no_damage() {
            self.combo = 0;
        }
        let mut n = 0;
        for _ in 0..score.take_enemy_hits() {
            if self.combo == 0 {
                n += 10;
            }
            self.combo = self.combo.wrapping_add(1).min(100);
            n += (i32::from(self.combo) + 10) * 100 / 10;
        }
        self.score = (self.score + n).min(MAX);
    }

    fn award(&mut self, id: u16) {
        let points = self
            .tables
            .enemy_score
            .iter()
            .find(|(key, _)| *key == id)
            .map_or(0, |&(_, n)| i32::from(n));
        let combo = if self.combo == 0 { 1 } else { self.combo };
        self.score = (self.score + (i32::from(combo) + 10) * points / 10).min(MAX);
        if self.request.episode != 33 {
            self.kills = self.kills.wrapping_add(1);
        }
    }

    fn defeats(&mut self, roster: &mut Roster, m: &mut Mission) {
        let boss = self.request.episode == 33;
        for i in 0..roster.slot_count() {
            let Some(e) = roster.get_mut(i) else {
                continue;
            };
            let c = &e.unit.actor;
            if c.action_flags2 & 1 == 0 {
                continue;
            }
            let flags = &mut e.state.removal_flags;
            if *flags & 1 == 0 {
                if c.life <= 0. || boss && c.action_flags & 0x2000000000 != 0 {
                    if c.action_flags2 & 0x8000 == 0 {
                        self.award(c.definition);
                    }
                    *flags |= 1;
                }
            } else if !boss && *flags & 2 == 0 && c.action_flags & 0x20 != 0 {
                m.hit_events.push(HitEvent::Effect {
                    actor: c.id,
                    kind: 0x2d,
                    position: c.position,
                    angles: Vec3::ZERO,
                });
                m.hit_events.push(HitEvent::Sound(c.id, 0x3e));
                *flags |= 2;
                roster.kill_enemy(i);
            }
        }
    }

    fn spawn(
        &mut self,
        roster: &mut Roster,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if roster.active_count() >= usize::from(self.tables.max_enemies[self.wave]) {
            return Ok(());
        }
        let stage = (self.request.episode - 34) as usize;
        let order = &self.tables.spawn_order[stage];
        if order.get(self.spawn_index) == Some(&-1) {
            self.spawn_index = 0;
        }
        let target = *order
            .get(self.spawn_index)
            .ok_or("Invalid Kurenai survival spawn order")? as u8;
        let [first, stride, count] = self.tables.spawn_groups[stage].map(i32::from);
        let base = (m.random.integer(count, timer()) * stride + first) as usize;
        let index = roster
            .layout
            .placements
            .iter()
            .enumerate()
            .skip(base)
            .find_map(|(i, p)| (p.selector == target).then_some(i))
            .ok_or("Missing Kurenai survival placement")?;
        roster.add(index, m, timer)?;
        self.spawn_index += 1;
        Ok(())
    }

    fn ready(&mut self, roster: &Roster) -> bool {
        if self.request.mode == GameMode::BossPractice {
            let row = self.tables.practice[(self.request.episode - 21) as usize];
            for (target, &resource) in self.targets.iter_mut().zip(&row[1..]) {
                if resource == -1 {
                    continue;
                }
                let Some(slot) = roster.find_model(resource as u16) else {
                    return false;
                };
                if roster.get(slot).unwrap().unit.actor.action_flags2 & 1 == 0 {
                    return false;
                }
                *target = Some(slot);
            }
        } else if self.request.episode == 33 {
            let mut count = 0;
            for e in (0..roster.slot_count()).filter_map(|i| roster.get(i)) {
                if e.unit.actor.action_flags2 & 1 == 0 {
                    return false;
                }
                count += 1;
            }
            return count >= usize::from(self.tables.groups[self.boss_index][1]);
        }
        true
    }

    fn practice(&mut self, m: &mut Mission, player: &Player, roster: &Roster) {
        let timer = &mut m.game.mode_timer;
        if self.status == RoundStatus::Waiting {
            if !self.ready(roster) {
                return;
            }
            self.status = RoundStatus::Fighting;
        }
        if self.status == RoundStatus::Fighting {
            if timer.tenths < 359994 {
                timer.tick(1);
            }
            if player.actor.life <= 0. {
                self.status = RoundStatus::Defeated;
                return;
            }
            for (index, slot) in self.targets.iter().flatten().copied().enumerate() {
                let Some(e) = roster.get(slot) else {
                    return;
                };
                let c = &e.unit.actor;
                if c.life > 0.1 && (index != 0 || c.action_flags & 0x2000000000 == 0) {
                    return;
                }
            }
            self.status = RoundStatus::Finishing;
        }
        if self.status == RoundStatus::Finishing
            && self.targets.iter().flatten().all(|&i| {
                roster
                    .get(i)
                    .is_none_or(|e| e.unit.actor.action_flags & 0x20 != 0)
            })
        {
            self.status = RoundStatus::Clear;
        }
    }

    fn boss_setup(
        &mut self,
        roster: &mut Roster,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if roster.active_count() != 0 {
            for i in 0..roster.slot_count() {
                if let Some(e) = roster.get_mut(i)
                    && e.state.removal_flags & 2 == 0
                {
                    e.state.removal_flags |= 2;
                    roster.kill_enemy(i);
                }
            }
            return Ok(());
        }
        let [first, count] = self.tables.groups[self.boss_index].map(usize::from);
        for placement in first..first + count {
            roster.add(placement, m, timer)?;
        }
        self.status = RoundStatus::Waiting;
        Ok(())
    }

    fn prepare_bosses(&self, roster: &mut Roster, m: &mut Mission) {
        if self.request.episode == 33 {
            if self.boss_index == 0
                && let Some(e) = roster.get_mut(0)
            {
                e.unit.model.parts |= 1;
            }
            for slot in 0..3 {
                // SetBossOptions reads the third restore bit but writes weapon two.
                if roster
                    .get(slot)
                    .is_some_and(|e| e.unit.weapons.restore & 1 != 0)
                    && let Some(e) = roster.get_mut(slot.min(1))
                {
                    e.unit.weapons.flags &= !1;
                }
            }
        }
        let slots = if self.request.episode == 33 {
            let mut ids = (0..roster.slot_count()).filter(|&i| roster.get(i).is_some());
            std::array::from_fn(|_| ids.next())
        } else {
            self.targets
        };
        for (i, slot) in slots.iter().enumerate() {
            if let Some(e) = slot.and_then(|s| roster.get(s)) {
                let c = &e.unit.actor;
                m.game.save(
                    i + 1,
                    c.id,
                    tenchu_assets::kurenai::Start {
                        position: c.position.into(),
                        yaw: e.unit.model.angles.y,
                    },
                );
            }
        }
    }

    pub(crate) fn tick_game(
        &mut self,
        m: &mut Mission,
        player: &mut Player,
        roster: &mut Roster,
        data: &crate::player::Resources,
        stage: &crate::Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        use crate::game::Request as GameRequest;
        if m.game.paused || m.in_cutscene {
            return Ok(());
        }
        let before = self.status;
        if matches!(before, RoundStatus::Waiting | RoundStatus::LoadingBoss) {
            m.map_control(true);
        }
        if before == RoundStatus::LoadingBoss && self.boss_index > 0 && roster.active_count() == 0 {
            player.warp(data, m, stage.start, crate::player::Warp::Direct)?;
        }
        self.tick_parts(m, player, roster, timer)?;
        if self.status == before {
            return Ok(());
        }
        match self.status {
            RoundStatus::Fighting => {
                self.prepare_bosses(roster, m);
                m.map_control(false);
                m.game.timer_stopped = false;
                if self.boss_index == 0 || self.boss_index >= 9 {
                    m.game.requests.push(GameRequest::LoopMusic(self.music()));
                }
            }
            RoundStatus::Finishing => {
                m.end_poison(&mut player.actor);
                m.map_control(true);
                m.game.timer_stopped = true;
            }
            RoundStatus::Clear => {
                m.end_poison(&mut player.actor);
                m.map_control(true);
                m.game.requests.push(GameRequest::FadeMusic);
            }
            RoundStatus::Defeated | RoundStatus::Timeout => {
                if self.request.mode == GameMode::BossPractice {
                    m.game.timer_stopped = true;
                }
                m.game.requests.push(GameRequest::FadeMusic);
            }
            RoundStatus::Waiting if self.boss_index >= 9 => {
                m.game.requests.push(GameRequest::FadeMusic)
            }
            RoundStatus::Waiting | RoundStatus::LoadingBoss => (),
        }
        Ok(())
    }

    /// Advance one active logic tick. Waiting and LoadingBoss allow roster
    /// tasks to finish on the normal world scheduler. On Clear construct a
    /// RoundResult. Defeated and Timeout go to the loss prompt instead.
    pub fn tick(
        &mut self,
        world: &mut World,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<RoundStatus> {
        self.tick_parts(&mut world.mission, &world.player, &mut world.roster, timer)
    }

    pub fn tick_parts(
        &mut self,
        m: &mut Mission,
        player: &Player,
        roster: &mut Roster,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<RoundStatus> {
        if m.game.paused || m.in_cutscene {
            return Ok(self.status);
        }
        if self.request.mode == GameMode::BossPractice {
            self.practice(m, player, roster);
            return Ok(self.status);
        }

        let boss = self.request.episode == 33;
        if self.status == RoundStatus::LoadingBoss {
            self.boss_setup(roster, m, timer)?;
            return Ok(self.status);
        }
        if self.status == RoundStatus::Waiting {
            if !self.ready(roster) {
                return Ok(self.status);
            }
            self.status = RoundStatus::Fighting;
        }
        if self.status == RoundStatus::Fighting {
            if !boss {
                m.game.mode_timer.tick(-1);
            }
            self.hits(&mut m.score);
            if player.actor.life <= 0. {
                self.status = RoundStatus::Defeated;
                return Ok(self.status);
            }
            self.defeats(roster, m);
            if boss {
                if (0..roster.slot_count()).all(|i| {
                    roster.get(i).is_none_or(|e| {
                        let c = &e.unit.actor;
                        c.life <= 0. || c.action_flags & 0x2000000020 != 0
                    })
                }) {
                    self.status = RoundStatus::Finishing;
                } else {
                    m.game.mode_timer.tick(-1);
                    if m.game.mode_timer.tenths == 0 {
                        self.status = RoundStatus::Timeout;
                    }
                }
            } else {
                if self.wave != 6 && self.kills >= self.tables.wave_kills[self.wave] {
                    self.wave += 1;
                }
                if m.game.mode_timer.tenths == 0 {
                    self.status = RoundStatus::Clear;
                } else {
                    self.spawn(roster, m, timer)?;
                }
            }
        } else if self.status == RoundStatus::Finishing
            && (0..roster.slot_count()).all(|i| {
                roster
                    .get(i)
                    .is_none_or(|e| e.unit.actor.action_flags & 0x20 != 0)
            })
        {
            self.boss_index += 1;
            if self.tables.groups[self.boss_index][0] == 255
                || self.boss_index == 11 && m.game.mode_timer.elapsed >= 6000
            {
                self.status = RoundStatus::Clear;
            } else {
                m.game.mode_timer.tenths += 1800;
                self.status = RoundStatus::LoadingBoss;
            }
        }
        Ok(self.status)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RoundChoice {
    Selector,
    Retry,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct RoundResult {
    pub request: Request,
    pub rank: Option<usize>,
    pub score: i32,
    pub items: i32,
    pub unused: bool,
    pub total: i32,
    pub tenths: u32,
    pub fade: Fade,
    pub events: Vec<Event>,
    delays: [i16; 7],
    offset: i16,
    input: bool,
    choice: Option<RoundChoice>,
}

fn item_points(inventory: &Inventory, t: &RoundTables) -> Result<i32> {
    let mut points = 0;
    for stack in inventory.active().iter().skip(1) {
        let &(_, value) = t
            .item_score
            .iter()
            .find(|(item, _)| *item == i32::from(stack.item))
            .ok_or("Unlisted Kurenai survival item")?;
        points += i32::from(stack.count) * value;
    }
    Ok(points)
}

impl RoundResult {
    /// Commit the ranking on the opening result tick. A populated rank
    /// requests a save on return to the corresponding selector.
    pub fn new(round: &Round, world: &World, save: &mut Save) -> Result<Self> {
        let request = round.request;
        if round.status != RoundStatus::Clear
            || world.mission.episode != i16::from(request.episode)
            || world.data.definition.hero != request.hero
            || world.mission.mode != request.mode
        {
            return Err("Kurenai round has no completed record".into());
        }
        let practice = request.mode == GameMode::BossPractice;
        let tenths = world.mission.game.mode_timer.tenths;
        let score = round.score;
        let items = if practice {
            0
        } else {
            item_points(&world.player.actor.inventory, &round.tables)?
        };
        let unused = !practice && world.mission.score.no_items;
        let mut total = score + items;
        if unused {
            total = total * 15 / 10;
        }
        total = total.min(MAX);
        let record = &mut save.game;
        let rank = if practice {
            record.record_practice(request.episode, request.hero, request.difficulty, tenths)?
        } else {
            if request.episode != 33 {
                record.survival[(request.episode - 33) as usize].status = 1;
            } else if round.boss_index == 12 {
                for slot in &mut record.characters[1].costumes[2..4] {
                    if *slot == -1 {
                        *slot = 0;
                    }
                }
            }
            record.record_survival(request.episode, request.hero, total)?
        };
        Ok(Self {
            request,
            rank,
            score,
            items,
            unused,
            total,
            tenths,
            fade: Fade::default(),
            events: Vec::new(),
            delays: [15, 30, 45, -2, 60, 60, 75],
            offset: if practice && rank != Some(0) { 0 } else { 224 },
            input: false,
            choice: None,
        })
    }

    fn flash(&mut self) {
        self.events.push(Event::Sound(20, 2));
        self.fade.start(30, 0x20000001, 0);
    }

    fn reveal(&mut self) {
        let n = if self.request.mode == GameMode::BossPractice {
            1
        } else {
            6
        };
        for delay in &mut self.delays[..n] {
            if *delay == 0 {
                self.events.push(Event::Sound(22, 2));
            }
            if *delay >= 0 {
                *delay -= 1;
            }
        }
        if self.rank == Some(0) {
            if self.delays[n] > 0 {
                self.delays[n] -= 1;
            } else if self.offset > 0 {
                self.offset -= 16;
            } else if self.delays[n] == 0 {
                self.delays[n] = -1;
                self.flash();
            }
        } else {
            self.offset = 0;
        }
    }

    pub fn tick(&mut self, port: &Port) -> Option<RoundChoice> {
        self.events.clear();
        let pressed = port.digital.pressed;
        let mut result = None;
        if !self.input {
            if pressed & CIRCLE != 0 {
                for d in &mut self.delays {
                    if *d != -2 {
                        *d = -1;
                    }
                }
                self.offset = 0;
                if self.rank == Some(0) {
                    self.flash();
                }
            }
            self.reveal();
            self.input = self.offset == 0;
        } else if self.choice.is_none() {
            self.reveal();
            self.choice = if pressed & CIRCLE != 0 {
                Some(RoundChoice::Selector)
            } else if pressed & START != 0 {
                Some(RoundChoice::Retry)
            } else {
                None
            };
            if self.choice.is_some() {
                self.events.push(Event::Sound(22, 2));
                self.fade.start(120, 0x40000000, 0);
                if self.request.mode == GameMode::Survival {
                    self.reveal();
                }
            }
        } else {
            self.reveal();
            if self.fade.finished() {
                result = self.choice;
            }
        }
        self.fade.tick(false);
        result
    }
}

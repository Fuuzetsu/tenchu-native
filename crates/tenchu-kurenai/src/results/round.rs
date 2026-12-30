//! Timed rounds for Boss Practice, Survival and Boss Survival.
use super::{Event, Fade, GameMode, Port, Save, World};
use crate::{
    enemy::Roster,
    input::{CIRCLE, START},
    items::Inventory,
    menu::Request,
    mission::{HitEvent, Mission},
    score::Score,
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{menu::Screen, save::RoundTables},
};

mod banner;
mod control;
mod draw;

const MAX: i32 = 999999;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RoundStatus {
    Waiting,
    Fighting,
    Finishing,
    LoadingBoss,
    Clear,
    Defeated,
    Timeout,
    ReadingBank(crate::audio::BankRead),
    // Step 600 keeps APP_BOSS_PRACTICE until the new fight, unlike
    // the same callbacks entered through a completed round.
    PracticeRetry,
}

#[derive(Debug, serde::Serialize)]
pub struct Round {
    pub request: Request,
    pub score: i32,
    pub combo: i16,
    pub kills: u16,
    pub wave: usize,
    pub boss_index: usize,
    pub status: RoundStatus,
    #[serde(skip)]
    pub tables: RoundTables,
    banner: banner::Banner,
    bank: u8,
    targets: [Option<usize>; 3],
    spawn_index: usize,
}

#[derive(serde::Deserialize)]
pub(crate) struct RoundSnapshot {
    request: Request,
    score: i32,
    combo: i16,
    kills: u16,
    wave: usize,
    boss_index: usize,
    status: RoundStatus,
    banner: banner::Banner,
    bank: u8,
    targets: [Option<usize>; 3],
    spawn_index: usize,
}

impl Round {
    pub(crate) fn restore(&mut self, state: RoundSnapshot) {
        self.request = state.request;
        self.score = state.score;
        self.combo = state.combo;
        self.kills = state.kills;
        self.wave = state.wave;
        self.boss_index = state.boss_index;
        self.status = state.status;
        self.banner = state.banner;
        self.bank = state.bank;
        self.targets = state.targets;
        self.spawn_index = state.spawn_index;
    }
}

impl Round {
    /// The live scheduler owns openings and retries after this first setup.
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
            bank: 0,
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
                m.hit_events.push(HitEvent::PositionSound(0x3e, c.position));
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

    pub(crate) fn needs_practice_actor(&self, roster: &Roster, slot: usize) -> bool {
        if self.request.mode != GameMode::BossPractice
            // Step 51 still waits for the original targets' death flags.
            || !matches!(
                self.status,
                RoundStatus::Waiting | RoundStatus::PracticeRetry | RoundStatus::Fighting | RoundStatus::Finishing
            )
        {
            return false;
        }
        let row = self.tables.practice[(self.request.episode - 21) as usize];
        self.targets
            .iter()
            .zip(&row[1..])
            .any(|(target, &resource)| {
                resource != -1
                    && target.or_else(|| roster.find_model(resource as u16)) == Some(slot)
            })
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

    fn practice(&mut self, m: &mut Mission, defeated: bool, roster: &Roster) {
        let timer = &mut m.game.mode_timer;
        if matches!(
            self.status,
            RoundStatus::Waiting | RoundStatus::PracticeRetry
        ) {
            if !self.ready(roster) {
                return;
            }
            self.status = RoundStatus::Fighting;
        }
        if self.status == RoundStatus::Fighting {
            if !m.game.paused && timer.tenths < 359994 {
                timer.tick(1);
            }
            if defeated {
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
        if control::retiring(roster) {
            return Ok(());
        }
        let [first, count] = self.tables.groups[self.boss_index].map(usize::from);
        for placement in first..first + count {
            roster.add(placement, m, timer)?;
        }
        self.status = RoundStatus::Waiting;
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
        let defeated = world.player.actor.life <= 0.
            || world
                .partner
                .as_ref()
                .is_some_and(|p| p.player.actor.life <= 0.);
        self.advance(&mut world.mission, defeated, &mut world.roster, timer)
    }

    // Only Survival switches to a separate pause handler. Practice
    // still checks for a finishing blow while its clock is stopped.
    fn control_active(&self, m: &Mission) -> bool {
        !m.in_cutscene && (!m.game.paused || self.request.mode == GameMode::BossPractice)
    }

    fn advance(
        &mut self,
        m: &mut Mission,
        defeated: bool,
        roster: &mut Roster,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<RoundStatus> {
        if !self.control_active(m) {
            return Ok(self.status);
        }
        if self.request.mode == GameMode::BossPractice {
            self.practice(m, defeated, roster);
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
            if defeated {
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
    for (id, count) in inventory.remaining_items() {
        let &(_, value) = t
            .item_score
            .iter()
            .find(|(item, _)| *item == i32::from(id))
            .ok_or("Unlisted Kurenai survival item")?;
        points += i32::from(count) * value;
    }
    Ok(points)
}

impl RoundResult {
    /// Only solo runs compete for the per-character records. A team can
    /// still clear a survival stage or unlock the boss reward.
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
        let partner = world.partner.as_deref();
        let items = if practice {
            0
        } else {
            let lead = item_points(&world.player.actor.inventory, &round.tables)?;
            if let Some(p) = partner {
                lead + item_points(&p.player.actor.inventory, &round.tables)?
            } else {
                lead
            }
        };
        let unused = !practice && world.mission.score.no_items;
        let mut total = score + items;
        if unused {
            total = total * 15 / 10;
        }
        total = total.min(MAX);
        let record = &mut save.game;
        if !practice {
            if request.episode != 33 {
                record.survival[(request.episode - 33) as usize].status = 1;
            } else if round.boss_index == 12 {
                for slot in &mut record.characters[1].costumes[2..4] {
                    if *slot == -1 {
                        *slot = 0;
                    }
                }
            }
        }
        let rank = if partner.is_some() {
            None
        } else if practice {
            record.record_practice(request.episode, request.hero, request.difficulty, tenths)?
        } else {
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

    pub(crate) fn guide(&self, online: bool) -> Option<crate::menu::Guide> {
        use crate::menu::Guide;
        if self.choice.is_some() {
            return None;
        }
        if self.input {
            return Some(Guide::round("Results", online));
        }
        Some(Guide::new("Results", &["Circle  Show scores"]))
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

//! The priority-150 callbacks in boss_practice/control and survival/*_control.
//! Stage archives are resident. Enemy creation and retirement still use the
//! roster's ordered tasks, including the wait for active actors.
use super::{GameMode, Mission, Result, Roster, Round, RoundStatus, Score, World, banner::Step};
use crate::{
    Stage, audio,
    coop::Partner,
    game::{Exit, GameControl, Request, Screen},
    player::{Player, Resources, Warp},
};
use tenchu_assets::kurenai::Start;

impl GameControl {
    fn finish_product(&mut self) {
        self.fade.mode = 0x40000000;
        self.fade.alpha = 128.;
        self.fade.remaining = -1;
    }
}

impl World {
    /// The product task (7000) reports the choice after game control
    /// (150) has already run. Boss survival must also retire its actors.
    pub fn leave_round(&mut self) -> Result<()> {
        let round = self
            .round
            .as_mut()
            .ok_or("Kurenai world has no timed round")?;
        round.banner.set(Step::Inactive);
        self.mission.game.finish_product();
        self.mission.game.end = Some(if round.request.mode == GameMode::BossPractice {
            Exit::BossFinished
        } else {
            Exit::SurvivalSelect
        });
        Ok(())
    }

    /// Queue a restart on the live stage. A result or loss choice has already
    /// faded out. The pause menu instead enters the active round's step 600.
    pub fn restart_round(&mut self, from_pause: bool) -> Result<()> {
        let round = self
            .round
            .as_mut()
            .ok_or("Kurenai world has no timed round")?;
        let m = &mut self.mission;
        round.banner.set(Step::Inactive);
        round.status = if from_pause && round.request.mode == GameMode::BossPractice {
            RoundStatus::PracticeRetry
        } else {
            RoundStatus::Waiting
        };
        m.stances = Default::default();
        if from_pause {
            m.game.end = None;
            m.game.episode_step = 600;
        } else {
            m.game.finish_product();
            // The product runs after this field's episode callback, as
            // it does for the selector choice in leave_round.
            m.game.end = Some(Exit::Restart);
            m.game.episode_step = 700;
        }
        Ok(())
    }
}

struct Team<'a> {
    lead: &'a mut Player,
    data: &'a Resources,
    partner: Option<&'a mut Partner>,
}

impl Team<'_> {
    fn each(
        &mut self,
        m: &mut Mission,
        mut run: impl FnMut(&mut Mission, &mut Player, &Resources),
    ) {
        run(m, self.lead, self.data);
        if let Some(other) = &mut self.partner {
            other.selected(m, |p, m| run(m, &mut p.player, &p.data));
        }
    }

    fn all(&self, check: impl Fn(&Player) -> bool) -> bool {
        check(self.lead) && self.partner.as_ref().is_none_or(|p| check(&p.player))
    }

    fn defeated(&self) -> bool {
        !self.all(|p| p.actor.life > 0.)
    }

    fn defeat_finished(&self) -> bool {
        self.all(|p| p.actor.life > 0. || p.actor.action_flags & 0x20 != 0)
    }

    fn release_lock(&mut self, m: &mut Mission) {
        self.each(m, |m, p, _| {
            m.lock_gauge.disabled = true;
            p.release_lock_button();
        });
        m.map_control(true);
    }

    fn end_poison(&mut self, m: &mut Mission) {
        self.each(m, |m, p, _| m.end_poison(&mut p.actor));
    }

    // The lead can already be standing on the start when a retry is selected.
    fn warp(&mut self, m: &mut Mission, stage: &Stage) -> Result<()> {
        self.lead.warp(self.data, m, stage.start, Warp::Direct)?;
        if let Some(p) = &mut self.partner {
            p.sync(m, stage, self.lead, false, Some(Warp::Direct))?;
        }
        Ok(())
    }
}

fn recover(m: &mut Mission, p: &mut Player) {
    let c = &mut p.actor;
    c.previous_life = c.life;
    c.life = (c.life + c.maximum_life).min(c.maximum_life);
    c.wound.heal(false);
    m.player_life.previous = c.previous_life;
    m.player_life.current = c.life;
    m.hit_events.push(c.sound_event(0x3b));
}

// KillSurvivalAllEnemy returns the number of slots still occupied, including
// those whose retirement callback will run later on this same frame.
pub(super) fn retiring(roster: &mut Roster) -> bool {
    for slot in 0..roster.slot_count() {
        if let Some(e) = roster.get_mut(slot)
            && e.unit.actor.action_flags2 & 1 != 0
            && e.state.removal_flags & 2 == 0
        {
            e.state.removal_flags |= 2;
            roster.kill_enemy(slot);
        }
    }
    roster.active_count() != 0
}

fn save_target(m: &mut Mission, roster: &Roster, index: usize, slot: usize) {
    let enemy = &roster.get(slot).unwrap().unit;
    m.game.save(
        index + 1,
        enemy.actor.id,
        Start {
            position: enemy.actor.position.into(),
            yaw: enemy.model.angles.y,
        },
    );
}

impl Round {
    fn start_survival(&mut self, m: &mut Mission, team: &mut Team<'_>) {
        m.game.cutscene_status = 4;
        m.map_control(true);
        self.kills = 0;
        self.wave = 0;
        self.combo = 0;
        self.score = 0;
        self.boss_index = 0;
        m.game.requests.push(Request::ClearBattleEffects);
        m.items.delete_timer = 10;
        m.particles.kill_practice_blood();
        m.score = Score::default();
        team.each(m, |m, p, data| {
            p.actor.can_carry = false;
            m.lock_gauge.disabled = false;
            recover(m, p);
            m.player_life.status = 0;
            m.end_poison(&mut p.actor);
            p.actor
                .inventory
                .preset(&data.items.survival[(self.request.episode - 33) as usize]);
        });
    }

    fn begin(&mut self, m: &mut Mission) {
        self.banner.set(Step::Inactive);
        self.status = RoundStatus::Fighting;
        m.map_control(false);
        m.game.timer_stopped = false;
    }

    fn results(&mut self, m: &mut Mission) {
        self.banner.set(Step::Results);
        m.game.episode_step = 700;
    }

    fn defeat(&mut self, m: &mut Mission) {
        self.banner.set(Step::Lose);
        m.game.episode_step = 700;
    }

    fn practice_control(
        &mut self,
        m: &mut Mission,
        team: &mut Team<'_>,
        roster: &mut Roster,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.episode_step == 0 {
            m.particles.kill_practice_blood();
            m.items.delete_timer = 10;
            team.each(m, |m, p, _| {
                m.lock_gauge.disabled = false;
                recover(m, p);
                m.player_life.status = 0;
            });
            m.game.cutscene_status = 4;
            m.map_control(true);
            self.targets.fill(None);
            m.game.episode_step = 1;
        }
        while (1..=3).contains(&m.game.episode_step) {
            let i = m.game.episode_step as usize - 1;
            let resource = self.tables.practice[(self.request.episode - 21) as usize][i + 1];
            if resource != -1 {
                let Some(slot) = roster.find_model(resource as u16) else {
                    return Ok(());
                };
                let actor = &mut roster.get_mut(slot).unwrap().unit.actor;
                if actor.action_flags2 & 1 == 0 {
                    return Ok(());
                }
                self.targets[i] = Some(slot);
                actor.attach_body_effect(&mut m.hit_events);
                save_target(m, roster, i, slot);
            }
            m.game.episode_step += 1;
            if i == 2 {
                m.game.fade.start(30, 0x20000001, 0);
            }
        }
        if m.game.episode_step == 11 && self.banner.complete {
            m.game.requests.push(Request::LoopMusic(self.music()));
            m.game.episode_step = 50;
            self.begin(m);
        }
        match m.game.episode_step {
            4 if m.game.fade.finished() => {
                m.game.mode_timer.start(0);
                m.game.episode_step = 10;
            }
            10 => {
                self.banner.set(Step::Begin);
                m.game.episode_step = 11;
            }
            50 | 51 => {
                let fighting = self.status == RoundStatus::Fighting;
                self.practice(m, team.defeated(), roster);
                if self.status == RoundStatus::Defeated {
                    m.game.timer_stopped = true;
                    m.game.episode_step = 100;
                } else if matches!(self.status, RoundStatus::Finishing | RoundStatus::Clear) {
                    if fighting {
                        team.end_poison(m);
                        m.map_control(true);
                        m.game.timer_stopped = true;
                    }
                    m.game.episode_step = if self.status == RoundStatus::Clear {
                        200
                    } else {
                        51
                    };
                }
            }
            100 if team.defeat_finished() => m.game.episode_step = 300,
            200 => {
                team.release_lock(m);
                m.game.requests.push(Request::FadeMusic);
                self.banner.set(Step::TimeUp);
                m.game.episode_step = 201;
            }
            201 if self.banner.complete => {
                self.banner.set(Step::Inactive);
                m.game.episode_step = 500;
            }
            300 => {
                team.release_lock(m);
                m.game.requests.push(Request::FadeMusic);
                self.defeat(m);
            }
            500 => self.results(m),
            502 => {
                m.game.fade.start(30, 0x40000001, 0);
                m.game.episode_step = 503;
            }
            503 if m.game.fade.finished() && !retiring(roster) => {
                for (i, target) in self.targets.iter().enumerate() {
                    if i == 0 || target.is_some() {
                        roster.add(i, m, timer)?;
                    }
                }
                team.warp(m, stage)?;
                m.game.requests.push(Request::ClearBattleEffects);
                team.each(m, |m, p, data| {
                    p.actor.inventory.preset(&data.items.boss_start);
                    m.lock_gauge.disabled = false;
                    recover(m, p);
                    m.end_poison(&mut p.actor);
                });
                m.particles.kill_practice_blood();
                m.items.delete_timer = 10;
                m.game.episode_step = 1;
            }
            600 => {
                team.release_lock(m);
                m.game.episode_step = 502;
            }
            _ => (),
        }
        Ok(())
    }

    fn stage_control(
        &mut self,
        m: &mut Mission,
        team: &mut Team<'_>,
        roster: &mut Roster,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.episode_step == 13 && self.banner.complete {
            m.game.requests.push(Request::LoopMusic(self.music()));
            self.begin(m);
            m.game.episode_step = 14;
        }
        if m.game.episode_step == 14 {
            self.advance(m, team.defeated(), roster, timer)?;
            match self.status {
                RoundStatus::Defeated => {
                    m.game.episode_step = 200;
                    return Ok(());
                }
                RoundStatus::Clear => {
                    team.end_poison(m);
                    m.game.episode_step = 100;
                }
                _ => return Ok(()),
            }
        }
        if m.game.episode_step == 501 && m.game.fade.finished() {
            team.warp(m, stage)?;
            m.game.episode_step = 502;
        }
        match m.game.episode_step {
            0 => {
                m.game.fade.start(60, 0x20000001, 0);
                self.start_survival(m, team);
                if !team.defeated() {
                    m.game.episode_step = 10;
                }
            }
            10 => {
                self.spawn_index = 0;
                m.game.mode_timer.start(1200);
                let scene = self.tables.stage_camera[usize::from(self.request.episode - 34)];
                self.banner.set(Step::StartCamera(
                    u8::try_from(scene).map_err(|_| "Invalid Kurenai Survival camera")?,
                ));
                m.map_control(true);
                m.game.episode_step = 11;
            }
            11 if self.banner.complete => {
                self.banner.set(Step::Begin);
                m.map_control(true);
                m.game.episode_step = 13;
            }
            11 | 13 => m.map_control(true),
            100 => {
                team.release_lock(m);
                // A grab can kill either hero after time expires. The JP
                // solo callback waits for shift 1 even then. A team must
                // take the shared loss before admitting a clear.
                if team.partner.is_some() && team.defeated() {
                    self.status = RoundStatus::Defeated;
                    m.game.episode_step = 200;
                } else if team.all(|p| m.game.cutscene_shift(&p.actor) == 1) {
                    self.banner.set(Step::TimeUp);
                    m.game.episode_step = 101;
                }
            }
            101 if self.banner.complete => {
                self.banner.set(Step::Inactive);
                m.game.episode_step = 400;
            }
            200 => {
                team.release_lock(m);
                m.game.requests.push(Request::FadeMusic);
                self.defeat(m);
            }
            400 => {
                m.game.requests.push(Request::FadeMusic);
                self.results(m);
            }
            500 => {
                m.game.fade.start(15, 0x40000000, 0);
                m.game.episode_step = 501;
            }
            502 if !retiring(roster) => {
                for placement in 0..roster.layout.initial {
                    roster.add(placement, m, timer)?;
                }
                m.game.episode_step = if m.game.music_busy { 504 } else { 0 };
            }
            504 if !m.game.music_busy => m.game.episode_step = 0,
            600 => {
                team.release_lock(m);
                m.game.requests.push(Request::StopMusic);
                m.game.episode_step = 500;
            }
            _ => (),
        }
        Ok(())
    }

    fn change_bank(&mut self, m: &mut Mission, step: i32) -> bool {
        let offset = [0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2, 0][self.boss_index];
        if offset == self.bank {
            m.game.episode_step = step + 1;
            return false;
        }
        self.bank = offset;
        self.status = RoundStatus::ReadingBank(Default::default());
        m.game.episode_step = step;
        true
    }

    fn read_bank(&mut self, m: &mut Mission) -> bool {
        let RoundStatus::ReadingBank(read) = &mut self.status else {
            return false;
        };
        if !read.stage(|| {
            m.game.sound(audio::Event::Stage {
                episode: 33,
                offset: self.bank,
            })
        }) {
            return false;
        }
        self.status = if m.game.episode_step == 5 {
            RoundStatus::Waiting
        } else {
            RoundStatus::LoadingBoss
        };
        m.game.episode_step += 1;
        true
    }

    fn configure_bosses(&mut self, m: &mut Mission, roster: &mut Roster) {
        if self.boss_index == 0
            && let Some(e) = roster.get_mut(0)
        {
            e.unit.model.parts |= 1;
        }
        for slot in 0..3 {
            // The third boss checks its own restore bit but clears weapon two.
            if roster
                .get(slot)
                .is_some_and(|e| e.unit.weapons.restore & 1 != 0)
                && let Some(e) = roster.get_mut(slot.min(1))
            {
                e.unit.weapons.flags &= !1;
            }
            if let Some(e) = roster.get_mut(slot) {
                e.unit.actor.attach_body_effect(&mut m.hit_events);
            }
        }
        if self.boss_index == 0 || self.boss_index >= 9 {
            let music = match roster.get(0).map(|e| e.unit.actor.model_resource) {
                Some(10) => 25,
                Some(12) => 24,
                _ => 22 + self.request.hero as u8,
            };
            m.game.requests.push(Request::LoopMusic(music));
        }
    }

    fn boss_control(
        &mut self,
        m: &mut Mission,
        team: &mut Team<'_>,
        roster: &mut Roster,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.episode_step == 2 {
            self.boss_setup(roster, m, timer)?;
            if self.status != RoundStatus::Waiting {
                return Ok(());
            }
            m.game.mode_timer.start(1800);
            if !self.change_bank(m, 5) {
                return Ok(());
            }
        }
        if m.game.episode_step == 5 && !self.read_bank(m) {
            return Ok(());
        }
        if m.game.episode_step == 6 {
            m.game.hidden = false;
            m.game.fade.start(15, 0x20000001, 0);
            m.game.episode_step = 10;
        }
        if m.game.episode_step == 10 {
            team.each(m, |m, _, _| m.lock_gauge.disabled = false);
            m.game.episode_step = 11;
        }
        if m.game.episode_step == 13 && self.banner.complete {
            m.game.episode_step = 14;
        }
        if m.game.episode_step == 15 && self.banner.complete {
            self.begin(m);
            m.game.episode_step = 16;
        }
        if m.game.episode_step == 20 && !retiring(roster) {
            team.warp(m, stage)?;
            m.particles.kill_practice_blood();
            if !self.change_bank(m, 22) {
                return Ok(());
            }
        }
        if m.game.episode_step == 22 && !self.read_bank(m) {
            return Ok(());
        }
        match m.game.episode_step {
            0 => {
                m.game.hidden = true;
                self.start_survival(m, team);
                self.status = RoundStatus::LoadingBoss;
                m.game.episode_step = 1;
            }
            1 => m.game.episode_step = 2,
            11 if self.ready(roster) => {
                self.configure_bosses(m, roster);
                if self.boss_index == 0 {
                    self.banner.set(Step::StartCamera(15));
                    m.game.episode_step = 13;
                } else {
                    m.game.episode_step = 14;
                }
            }
            14 => {
                self.banner.set(Step::Begin);
                m.game.slots.fill(Default::default());
                let slots = (0..roster.slot_count()).filter(|&i| roster.get(i).is_some());
                for (index, slot) in slots.enumerate() {
                    save_target(m, roster, index, slot);
                }
                m.game.episode_step = 15;
            }
            16 => {
                self.advance(m, team.defeated(), roster, timer)?;
                match self.status {
                    RoundStatus::Defeated => m.game.episode_step = 200,
                    RoundStatus::Timeout => m.game.episode_step = 100,
                    RoundStatus::Finishing => {
                        team.end_poison(m);
                        m.map_control(true);
                        m.game.timer_stopped = true;
                        m.game.episode_step = 17;
                    }
                    _ => (),
                }
            }
            17 => {
                team.end_poison(m);
                self.advance(m, team.defeated(), roster, timer)?;
                if self.status != RoundStatus::Finishing {
                    team.each(m, |m, _, _| m.lock_gauge.disabled = true);
                    if self.status == RoundStatus::Clear {
                        m.game.episode_step = 300;
                    } else {
                        m.game.fade.start(15, 0x40000001, 0);
                        m.game.episode_step = 18;
                    }
                }
            }
            18 => {
                m.map_control(true);
                m.game.episode_step = 20;
            }
            23 => {
                m.game.fade.start(15, 0x20000001, 0);
                self.boss_setup(roster, m, timer)?;
                if self.boss_index >= 9 {
                    m.game.requests.push(Request::FadeMusic);
                }
                m.game.episode_step = 10;
            }
            100 => {
                team.release_lock(m);
                self.defeat(m);
            }
            200 => {
                team.release_lock(m);
                if team.defeat_finished() {
                    m.game.requests.push(Request::FadeMusic);
                    self.defeat(m);
                }
            }
            300 => {
                team.release_lock(m);
                m.game.requests.push(Request::FadeMusic);
                self.results(m);
            }
            500 if m.game.fade.finished() && !retiring(roster) && !m.game.music_busy => {
                m.game.episode_step = 504
            }
            504 if m.game.end == Some(Exit::SurvivalSelect) => {
                team.each(m, |_, p, _| p.actor.can_carry = true);
                m.game.screen = Screen::Leaving(Exit::SurvivalSelect);
                m.game.episode_step = 505;
            }
            504 => {
                team.warp(m, stage)?;
                m.game.episode_step = 0;
            }
            600 => {
                team.release_lock(m);
                m.game.requests.push(Request::StopMusic);
                m.game.fade.start(15, 0x40000001, 0);
                m.game.episode_step = 500;
            }
            _ => (),
        }
        Ok(())
    }

    pub(crate) fn tick_game(
        &mut self,
        m: &mut Mission,
        players: (&mut Player, Option<&mut Partner>),
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.shutdown() {
            return Ok(());
        }
        if self.control_active(m) {
            if m.game.episode_step == 700
                && let Some(exit) = m.game.end
            {
                if exit == Exit::Restart {
                    m.game.end = None;
                    m.game.episode_step = match self.request.mode {
                        GameMode::BossPractice => 503,
                        _ if self.request.episode == 33 => 500,
                        _ => 501,
                    };
                } else if self.request.episode == 33 {
                    m.game.episode_step = 500;
                } else {
                    m.game.screen = Screen::Leaving(exit);
                    m.game.episode_step = 701;
                }
                return Ok(());
            }
            let mut team = Team {
                lead: players.0,
                data,
                partner: players.1,
            };
            match self.request.mode {
                GameMode::BossPractice => {
                    self.practice_control(m, &mut team, roster, stage, timer)?
                }
                _ if self.request.episode == 33 => {
                    self.boss_control(m, &mut team, roster, stage, timer)?
                }
                _ => self.stage_control(m, &mut team, roster, stage, timer)?,
            }
        }
        let step = m.game.episode_step;
        self.banner.hud = if self.request.mode == GameMode::BossPractice {
            (50..500).contains(&step)
        } else {
            let minimum = if !m.game.paused {
                0
            } else if self.request.episode == 33 {
                14
            } else {
                12
            };
            (minimum..100).contains(&step)
        };
        Ok(())
    }
}

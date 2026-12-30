use super::{Character, Mission, Player, Players, Request, Result, Roster, Start};
use crate::player::{Resources, Warp};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Elimination {
    pub count: usize,
    pub alive: usize,
    pub flames: usize,
    pub frame: u8,
    pub fading: Option<usize>,
    pub alpha: f32,
    pub delay: u16,
    message_step: u8,
    timer: u8,
}

impl Elimination {
    fn fires(&mut self, paused: bool, hud: bool) {
        if self.fading.is_none() && self.alive < self.flames {
            self.flames -= 1;
            self.fading = Some(self.flames);
            self.alpha = 128.;
        }
        if self.fading.is_some() {
            self.alpha -= 128. / 15.;
            if self.alpha <= 0. {
                self.fading = None;
            }
        }
        if !paused && hud && (self.fading.is_some() || self.flames != 0) {
            if self.timer == 0 {
                self.frame = (self.frame + 1) % 4;
                self.timer = 10;
            } else {
                self.timer -= 1;
            }
        }
    }

    fn message(&mut self, paused: bool) {
        match self.message_step {
            0 => {
                if !paused {
                    self.alpha += 64. / 15.;
                }
                if self.alpha >= 128. {
                    self.alpha = 128.;
                    self.timer = 10;
                    self.message_step = 1;
                }
            }
            1 if self.timer == 0 => self.message_step = 2,
            1 => self.timer -= 1,
            _ => {
                if !paused {
                    self.alpha -= 64. / 15.;
                }
                if self.alpha <= 38. {
                    self.alpha = 38.;
                    self.message_step = 0;
                }
            }
        }
    }
}

impl Roster {
    // A gate or Continue can move both heroes away on the last hit.
    // EP2 locks the return before waiting for the death flag 0x20.
    pub(crate) fn finish_remote_defeats(&mut self) {
        for slot in 0..self.slot_count() {
            if let Some(guard) = self.get_mut(slot)
                && guard.unit.actor.life <= 0.
                && guard.unit.actor.action_flags & 0x20 == 0
            {
                guard.state.finish_defeat = true;
            }
        }
    }

    fn sleep_after_bosses(&mut self, sleep: bool) {
        for slot in 3..self.slot_count() {
            if let Some(e) = self.get_mut(slot) {
                e.state.sleep = sleep;
            }
        }
    }
}

impl Mission {
    pub(super) fn eliminate(
        &mut self,
        players: Players<'_>,
        roster: &mut Roster,
        hud: bool,
    ) -> Result<()> {
        let actors =
            || (0..roster.slot_count()).filter_map(|i| roster.get(i).map(|e| &e.unit.actor));
        loop {
            let g = &mut self.game;
            let e = &mut g.elimination;
            match g.episode_step {
                0 => {
                    let count = roster.layout.placements[..roster.layout.initial]
                        .iter()
                        .filter(|p| p.enabled(self.difficulty as u8))
                        .count();
                    *e = Elimination {
                        count,
                        alive: count,
                        flames: count,
                        ..Default::default()
                    };
                    g.episode_step = 1;
                    self.hide_for_event();
                    break;
                }
                1 if actors().filter(|c| c.action_flags2 & 1 != 0).count() == e.count => {
                    g.episode_step += 1
                }
                2 => {
                    e.alive = actors().filter(|c| c.life > 0. || c.life.is_nan()).count();
                    if e.alive != 0 {
                        break;
                    }
                    g.judgment = 2;
                    g.episode_step = 3;
                }
                3 if actors().all(|c| c.action_flags & 0x20 != 0) => {
                    e.delay = 180;
                    e.timer = 30;
                    e.alpha = 0.;
                    e.message_step = 0;
                    g.episode_step += 1;
                }
                4 if !g.paused => {
                    if e.delay > 0 {
                        e.delay -= 1;
                        break;
                    }
                    g.episode_step += 1;
                }
                5 if !g.paused
                    && !self.in_cutscene
                    && !players.crawling()
                    && players.can_shift(g) =>
                {
                    self.map_control(true);
                    if self.game.stage_read_status != 4 {
                        self.game.stage_events |= 1;
                        self.game.episode_step += 1;
                    }
                    break;
                }
                _ => break,
            }
        }
        let g = &mut self.game;
        // Poison can kill during enemyIsActive's ten fields after both
        // heroes leave. Judgment 2 closes the return through gates 90/91.
        if g.episode_step == 3 && players.partner.is_some() {
            roster.finish_remote_defeats();
        }
        if g.cutscene_status & 0x31 == 0 {
            if g.episode_step < 4 {
                g.elimination.fires(g.paused, hud);
            } else {
                g.elimination.message(g.paused);
            }
        }
        Ok(())
    }

    pub(super) fn three_bosses(
        &mut self,
        p: &mut Player,
        partner: Option<&Character>,
        roster: &mut Roster,
        data: &Resources,
        start: Start,
    ) -> Result<bool> {
        let g = &mut self.game;
        if g.episode_step == 0 {
            g.requests.push(Request::LoopMusic(23));
            g.cutscene_status |= 4;
            g.search_step = 0;
            g.episode_step = 1;
        }
        if g.episode_step == 1 && g.find_bosses(roster, self.episode) {
            roster.sleep_after_bosses(true);
            g.save(
                0,
                p.actor.id,
                Start {
                    position: p.actor.stage_position.into(),
                    yaw: p.model.angles.y,
                },
            );
            g.episode_step = 2;
        }
        if g.episode_step == 2 && self.start_battle(roster, 6, 7) {
            self.game.episode_step = 3;
        }
        let g = &mut self.game;
        let players = Players {
            lead: &p.actor,
            partner,
        };
        if g.episode_step == 3 {
            if g.target(roster, 1)?.action_flags & 0x20 != 0
                && g.target(roster, 2)?.action_flags & 0x20 != 0
                && players.can_shift(g)
            {
                g.episode_step = if g.target(roster, 0)?.life < 0.1 {
                    10
                } else {
                    4
                };
                self.map_control(true);
            }
            return Ok(false);
        }
        if g.episode_step == 4 {
            g.fade.start(15, 0x40000000, 0);
            g.episode_step = 5;
        }
        if g.episode_step == 5 && g.fade.finished() {
            g.target_mut(roster, 0)?.state.sleep = true;
            g.end_battle(roster, 7);
            g.stage_events |= 1;
            g.episode_step = 6;
        }
        // Case 6 sets step 100 but falls through to the case 10 test once.
        let released = g.episode_step == 6 && g.cutscene_status & 4 == 0;
        if released {
            roster.sleep_after_bosses(false);
            for slot in &mut g.slots[1..4] {
                slot.active = false;
            }
            g.episode_step = 100;
        }
        let warp = (released || g.episode_step == 10)
            && players.cutscene_ready(g)
            && g.target(roster, 0)?.action_flags & 0x20 != 0;
        if warp {
            g.fade.start(15, 0x20000000, 0);
            roster.clear_precaution(self);
            p.warp(data, self, start, Warp::Direct)?;
            let g = &mut self.game;
            g.judgment = 1;
            g.cutscene_status &= !4;
            g.requests.push(Request::LoopMusic(18));
            g.cutscene_mode = 1;
            roster.sleep_after_bosses(false);
            for slot in &mut g.slots[1..4] {
                slot.active = false;
            }
            g.episode_step += 1;
        }
        if self.game.episode_step == 11 && self.game.fade.finished() {
            self.map_control(false);
            self.game.episode_step = 100;
        }
        Ok(warp)
    }
}

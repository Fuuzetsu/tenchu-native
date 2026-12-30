//! Priority 150 story callbacks. Setup and completed checks often fall through
//! to further steps before the next character update.
use super::{Exit, GameControl, Request, Screen};
use crate::{
    character::Character,
    enemy::Roster,
    mission::{HitEvent, Mission},
    player::Player,
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::Start};

fn boss_models(episode: i16) -> &'static [u16] {
    match episode {
        0 | 18..=20 => &[16],
        3 | 4 => &[17],
        6 => &[20],
        7 | 8 => &[19, 18],
        9 | 10 => &[11],
        12 => &[31, 32, 33],
        13 | 14 => &[14, 15],
        15 => &[13],
        16 | 17 => &[12, 10],
        _ => &[],
    }
}

struct Players<'a> {
    lead: &'a Character,
    partner: Option<&'a Character>,
}

impl Players<'_> {
    // Player_CutSceneShiftCheck only.
    fn cutscene_ready(&self, g: &GameControl) -> bool {
        g.cutscene_shift(self.lead) == 1 && self.partner.is_none_or(|p| g.cutscene_shift(p) == 1)
    }

    // CheckCutSceneShift adds the shortcut warp restrictions.
    fn can_shift(&self, g: &GameControl) -> bool {
        g.can_shift(self.lead) && self.partner.is_none_or(|p| g.can_shift(p))
    }

    fn crawling(&self) -> bool {
        self.lead.action_flags & 0x40000 != 0
            || self.partner.is_some_and(|p| p.action_flags & 0x40000 != 0)
    }
}

impl GameControl {
    pub fn cutscene_shift(&self, c: &Character) -> u8 {
        if self.shift_locks != 0 {
            return 7;
        }
        if c.action_flags & 0x6200 != 0 {
            return 5;
        }
        match c.action {
            0x65 => return 4,
            0x42 | 0x4b..=0x54 => return 5,
            _ => (),
        }
        if self.player_pauses != 0 {
            return 8;
        }
        if c.life < 1. {
            if c.flags & 0x10000000 == 0 && c.inventory.count(10036) != 0 {
                4
            } else {
                2
            }
        } else {
            1
        }
    }

    pub fn can_shift(&self, c: &Character) -> bool {
        self.cutscene_shift(c) == 1 && !c.warp_blocked()
    }

    fn target<'a>(&self, roster: &'a Roster, index: usize) -> Result<&'a Character> {
        self.targets[index]
            .and_then(|i| roster.get(i))
            .map(|e| &e.unit.actor)
            .ok_or_else(|| format!("Missing Kurenai story target {index}"))
    }

    fn find_bosses(&mut self, roster: &mut Roster, episode: i16) -> bool {
        let models = boss_models(episode);
        loop {
            let i = self.search_step;
            self.targets[i] = roster.find_model(models[i]);
            let Some(slot) = self.targets[i] else {
                return false;
            };
            let enemy = roster.get_mut(slot).unwrap();
            let c = &mut enemy.unit.actor;
            if c.action_flags2 & 1 == 0 {
                return false;
            }
            self.save(
                i + 1,
                c.id,
                Start {
                    position: c.position.into(),
                    yaw: enemy.unit.model.angles.y,
                },
            );
            enemy.state.sleep = true;
            c.action_flags2 |= 0x800000000;
            if i + 1 == models.len() {
                return true;
            }
            self.search_step += 1;
        }
    }

    fn end_battle(&self, roster: &mut Roster, mask: u8) {
        for i in 0..3 {
            if mask & (1 << i) != 0
                && let Some(e) = self.targets[i].and_then(|s| roster.get_mut(s))
            {
                e.unit.actor.action_flags2 |= 0x800000000;
            }
        }
    }
}

impl Character {
    pub fn warp_blocked(&self) -> bool {
        self.action_flags & 0x21008003e664 != 0 || self.offset_partner.is_some()
    }

    pub(crate) fn attach_body_effect(&mut self, events: &mut Vec<HitEvent>) {
        self.action_flags2 &= !0x800000000;
        let kind = match self.definition {
            6 => 0xa5,
            5 => 0xa1,
            _ => return,
        };
        events.push(HitEvent::Effect {
            actor: self.id,
            kind,
            position: Vec3::ZERO,
            angles: Vec3::ZERO,
        });
    }
}

impl Mission {
    fn start_battle(&mut self, roster: &mut Roster, battle: usize, mask: u8) -> bool {
        let g = &mut self.game;
        if g.flags & 1 != 0 {
            return false;
        }
        for i in 0..3 {
            let bit = 1 << i;
            let enemy = g.targets[i].and_then(|s| roster.get_mut(s));
            g.slots[i + 1].active = enemy.is_some() && mask & bit != 0;
            if mask & bit == 0 {
                continue;
            }
            let Some(e) = enemy else { continue };
            e.state.sleep = false;
            if g.boss_effects & bit == 0 {
                e.unit.actor.attach_body_effect(&mut self.hit_events);
            }
        }
        g.boss_effects |= mask;
        if self.boss_status[battle] == -1 {
            self.boss_status[battle] = 0;
        }
        g.slots[0].active = true;
        g.battle_step = g.episode_step as i16;
        true
    }

    fn hide_for_event(&mut self) {
        self.game.hidden = true;
        self.map_control(true);
    }

    fn result_fade(&mut self) {
        self.map_control(true);
        self.game.fade.start(15, 0x40000000, 0);
        self.game.episode_step += 1;
    }

    fn finish_results(&mut self) {
        if self.game.fade.finished() {
            self.game.end = Some(Exit::Results);
            self.game.episode_step += 1;
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct ModeTimer {
    pub tenths: u32,
    pub elapsed: u32,
    pub frames: u8,
}

impl ModeTimer {
    pub fn start(&mut self, tenths: u32) {
        *self = Self {
            tenths,
            ..Default::default()
        };
    }
    pub fn tick(&mut self, delta: i32) {
        self.frames += 1;
        if self.frames >= 6 {
            self.tenths = self.tenths.wrapping_add_signed(delta);
            self.elapsed = self.elapsed.wrapping_add(1);
            self.frames = 0;
        }
    }
}

mod battles;
mod pursuit;
mod special;
pub use special::Elimination;

impl Mission {
    pub(crate) fn needs_story_actor(&self, roster: &Roster, slot: usize) -> bool {
        let g = &self.game;
        if g.slots[1..]
            .iter()
            .any(|s| s.active && s.actor == slot + 0x100)
        {
            return true;
        }
        // F1 can run one field before the first search and between
        // restoring the checkpoints and restarting a boss battle.
        if g.episode_step <= 1
            && boss_models(self.episode)
                .iter()
                .any(|&model| roster.find_model(model) == Some(slot))
        {
            return true;
        }
        if g.cutscene_status & 4 != 0
            && g.episode_step == i32::from(g.battle_step)
            && g.targets.contains(&Some(slot))
        {
            return true;
        }
        match self.episode {
            // The pursuit saves no continue point for the moving target.
            3 if g.episode_step <= 6 => {
                g.targets[1].or_else(|| roster.find_model(10)) == Some(slot)
            }
            // Results need the defeated flag even after battle checkpoints expire.
            12 => slot == 0,
            15 => roster.find_model(13) == Some(slot),
            _ => false,
        }
    }

    /// Report a scripted warp even when the lead occupies its destination.
    pub(crate) fn tick_episode(
        &mut self,
        (player, partner): (&mut Player, Option<&Character>),
        roster: &mut Roster,
        data: &crate::player::Resources,
        stage: &crate::Stage,
        show_hud: bool,
        scripted: bool,
    ) -> Result<bool> {
        // directgame waits for the pursuit group at step 200. A pause
        // choice leaves GameCtrlTask in charge of the release. A failed
        // pursuit goes through GameCtrlContinueTask and then WaitGameCtrlTask.
        let waiting = matches!(self.game.screen, Screen::Leaving(_))
            && (self.game.event_slot.is_none() || self.game.special_end);
        if self.game.continuing || waiting || player.actor.alive_check() > 1 {
            return Ok(false);
        }
        let players = Players {
            lead: &player.actor,
            partner,
        };
        match self.episode {
            2 => {
                self.eliminate(players, roster, show_hud)?;
                return Ok(false);
            }
            3 => {
                self.pursuit(players, roster, data, scripted)?;
                return Ok(false);
            }
            12 => return self.three_bosses(player, partner, roster, data, stage.start),
            _ => (),
        }
        if self.game.episode_step == 0 {
            self.game.search_step = 0;
            self.game.episode_step = 1;
            let music = match self.episode {
                0 | 18..=20 => {
                    self.map_control(false);
                    10
                }
                1 | 5..=10 | 14 | 16 | 17 => {
                    self.hide_for_event();
                    0
                }
                4 => 12,
                11 => 17,
                13 => 19,
                15 => 20,
                _ => 0,
            };
            if music != 0 {
                self.game.requests.push(Request::LoopMusic(music));
            }
            if self.episode == 4 {
                return Ok(false);
            }
        }
        match self.episode {
            0 | 4 | 9 | 10 | 13..=15 | 18..=20 => self.boss_fight(players, roster)?,
            6 => self.episode_seven(players, roster)?,
            7 | 8 => self.episode_eight(players, roster)?,
            16 | 17 => self.final_battles(players, roster)?,
            _ => (),
        }
        Ok(false)
    }

    fn boss_fight(&mut self, players: Players<'_>, roster: &mut Roster) -> Result<()> {
        let (battle, mask) = match self.episode {
            0 | 18..=20 => (0, 1),
            4 => (1, 1),
            9 | 10 => (5, 1),
            13 | 14 => (7, 3),
            15 => (8, 1),
            _ => unreachable!(),
        };
        if self.game.episode_step == 1 && self.game.find_bosses(roster, self.episode) {
            self.game.episode_step = 2;
        }
        if self.game.episode_step == 2
            && self.game.cutscene_status & 4 != 0
            && self.start_battle(roster, battle, mask)
        {
            if battle == 0 {
                for i in 0..roster.slot_count() {
                    if let Some(e) = roster.get_mut(i)
                        && e.unit.actor.definition != 8
                    {
                        e.state.sleep = true;
                    }
                }
            }
            self.game.episode_step = 3;
        }
        if battle == 8 {
            return self.timed_battle(players, roster);
        }
        if self.game.episode_step == 3 {
            let g = &mut self.game;
            let boss = g.target(roster, 0)?;
            match battle {
                0 if boss.life < 30. && players.can_shift(g) => g.stage_events |= 1,
                1 if boss.action_flags & 0x20 != 0 && players.can_shift(g) => {
                    g.stage_events |= if boss.life > 0. { 2 } else { 1 };
                    g.episode_step += 1;
                    return Ok(());
                }
                5 if boss.action_flags & 0x20 != 0 && players.cutscene_ready(g) => {
                    self.result_fade();
                    return Ok(());
                }
                7 if boss.action_flags & 0x20 != 0
                    && g.target(roster, 1)?.action_flags & 0x20 != 0
                    && players.can_shift(g) =>
                {
                    g.stage_events |= 1
                }
                _ => return Ok(()),
            }
            g.episode_step += 1;
        }
        if self.game.episode_step == 4 {
            if battle == 5 {
                self.finish_results();
            } else if self.game.cutscene_status & 4 == 0 {
                if battle == 0 {
                    self.game.target_mut(roster, 0)?.state.sleep = true;
                }
                self.game.end_battle(roster, mask);
                self.game.episode_step += 1;
            }
        }
        Ok(())
    }

    fn timed_battle(&mut self, players: Players<'_>, roster: &mut Roster) -> Result<()> {
        let g = &mut self.game;
        if g.episode_step == 3 {
            g.mode_timer.start(600);
            g.episode_step = 4;
        }
        match g.episode_step {
            4 => {
                if !g.paused {
                    g.mode_timer.tick(-1);
                }
                if g.target(roster, 0)?.life < 0.1 {
                    g.episode_step = 5;
                } else if g.mode_timer.tenths == 0 {
                    g.episode_step = 50;
                }
            }
            5 if g.target(roster, 0)?.action_flags & 0x20 != 0 && players.can_shift(g) => {
                g.stage_events |= 2;
                g.episode_step = 100;
            }
            50 if players.can_shift(g) => {
                g.stage_events |= 1;
                g.episode_step = 100;
                self.map_control(true);
            }
            100 if g.cutscene_status & 4 == 0 => {
                g.end_battle(roster, 1);
                g.episode_step += 1;
            }
            _ => (),
        }
        Ok(())
    }
}

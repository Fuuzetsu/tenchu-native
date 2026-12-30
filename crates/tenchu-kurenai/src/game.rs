//! Story game control task, after the player and before the item manager.
use crate::{
    Stage,
    input::{CIRCLE, CROSS, Port, START},
    mission::Mission,
    player::{Player, Resources, Warp},
};
use tenchu_assets::{Result, kurenai::Start};

mod clash;
pub use clash::ClashFlash;
mod episode;
mod exit;
mod fade;
mod progression;
pub use episode::{Elimination, ModeTimer};
pub use fade::Fade;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Exit {
    ItemSelect,
    GameOver,
    Results,
    Restart,
    TutorialSelect,
    BossSelect,
    BossFinished,
    SurvivalSelect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Screen {
    #[default]
    Playing,
    Continue,
    GameOver,
    Leaving(Exit),
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Request {
    Audio(crate::audio::Event),
    LoopMusic(u8),
    StopMusic,
    FadeMusic,
    GameOverMusic,
    ResumeMusic,
    Confirm,
    ClearBattleEffects,
    GameOverEffect,
    KillGameOver,
    WarpBoss {
        actor: usize,
        point: Start,
        battle: bool,
    },
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Checkpoint {
    pub actor: usize,
    pub active: bool,
    pub point: Start,
}

impl Default for Checkpoint {
    fn default() -> Self {
        Self {
            actor: 0,
            active: false,
            point: Start {
                position: [0.0; 3],
                yaw: 0.0,
            },
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct GameControl {
    pub screen: Screen,
    pub flags: u32,
    pub paused: bool,
    pub cutscene_status: u32,
    pub player_pauses: i16,
    pub hidden: bool,
    pub event_active: bool,
    pub event_slot: Option<usize>,
    pub prompt_flags: u8,
    prompt_step: u8,
    prompt_dimming: bool,
    pub stage_events: u32,
    pub stage_read_status: u32,
    /// Sample Audio::music_busy before each field. The command queue
    /// itself is part of the audio checkpoint.
    #[serde(skip)]
    pub music_busy: bool,
    pub targets: [Option<usize>; 6],
    pub mode_timer: ModeTimer,
    pub elimination: Elimination,
    pub cutscene_mode: i16,
    search_step: usize,
    boss_effects: u8,
    pub shift_locks: u32,
    pub timer_stopped: bool,
    pub skip_exit_fade: bool,
    pub episode_step: i32,
    pub judgment: i16,
    pub battle_step: i16,
    pub step: i16,
    pub timer: i16,
    pub prompt_alpha: f32,
    pub message_alpha: f32,
    pub color: u32,
    pub fade: Fade,
    pub clash_flash: ClashFlash,
    pub requests: Vec<Request>,
    pub slots: [Checkpoint; 6],
    pub stage_checkpoint: Option<Start>,
    pub continue_block: i8,
    pub special_end: bool,
    pub end: Option<Exit>,
    pub next_episode: Option<u8>,
    exit_choice: Exit,
    pub(crate) continuing: bool,
}

impl Default for GameControl {
    fn default() -> Self {
        Self {
            screen: Screen::Playing,
            flags: 0,
            paused: false,
            cutscene_status: 0,
            player_pauses: 0,
            hidden: false,
            event_active: false,
            event_slot: None,
            prompt_flags: 0,
            prompt_step: 0,
            prompt_dimming: false,
            stage_events: 0,
            stage_read_status: 0,
            music_busy: false,
            targets: [None; 6],
            mode_timer: ModeTimer::default(),
            elimination: Elimination::default(),
            cutscene_mode: 0,
            search_step: 0,
            boss_effects: 0,
            shift_locks: 0,
            timer_stopped: false,
            skip_exit_fade: false,
            episode_step: 0,
            judgment: 0,
            battle_step: 0,
            step: 0,
            timer: 0,
            prompt_alpha: 0.0,
            message_alpha: 0.0,
            color: 0x808080,
            fade: Fade::default(),
            clash_flash: ClashFlash::default(),
            requests: Vec::new(),
            slots: [Checkpoint::default(); 6],
            stage_checkpoint: None,
            continue_block: 0,
            special_end: false,
            end: None,
            next_episode: None,
            exit_choice: Exit::ItemSelect,
            continuing: false,
        }
    }
}

impl GameControl {
    /// The next controller field starts the game-over fade. Easy reaches
    /// step 101 only after the player declines the continue prompt.
    pub fn death_waiting(&self) -> bool {
        self.continuing && !self.special_end && matches!(self.step, 100 | 101)
    }

    pub fn save(&mut self, slot: usize, actor: usize, point: Start) {
        self.slots[slot] = Checkpoint {
            actor,
            point,
            active: true,
        };
    }

    /// Part of MapManDispTask and required on skipped presentation frames.
    pub fn record_position(&mut self, stage: &Stage, player: &Player) {
        let c = &player.actor;
        if let Some(grid) = stage.events.get(2) {
            let block = grid.lookup(c.position.into()) as i8;
            if block != 0 {
                self.continue_block = block;
                self.stage_checkpoint = Some(Start {
                    position: c.position.with_y(c.ground_high(stage, c.position)).into(),
                    yaw: player.model.angles.y,
                });
            }
        }
    }

    fn death_position(&mut self, stage: &Stage, player: &Player) {
        let c = &player.actor;
        let slot = &mut self.slots[0];
        slot.actor = c.id;
        slot.active = true;
        if c.death_cause == 0 {
            slot.point = Start {
                position: c.position.into(),
                yaw: player.model.angles.y,
            };
        } else if let Some(point) = &mut self.stage_checkpoint {
            if c.death_cause == 1
                && let Some(p) = stage.pitfall(c.position.into())
                && point.position[1] >= p.rebirth_limit
            {
                *point = p.rebirth;
            }
            slot.point = *point;
        }
    }

    fn countdown(&mut self) -> bool {
        let old = self.timer;
        self.timer = old.wrapping_sub(1);
        old > 0
    }
}

impl Mission {
    pub(crate) fn map_control(&mut self, disabled: bool) {
        if disabled {
            self.game.flags |= 9;
            self.enemy_control |= 1;
        } else {
            self.game.flags &= !9;
            self.enemy_control &= !1;
        }
    }

    pub(crate) fn prepare_continue(&mut self, player: &mut Player) -> Warp {
        self.end_poison(&mut player.actor);
        if self.game.cutscene_status & 4 == 0 {
            player.actor.action_flags &= !0x40000;
        }
        if player.actor.death_cause == 1 {
            Warp::Continue
        } else {
            Warp::Direct
        }
    }

    fn restore_checkpoints(&mut self, data: &Resources, player: &mut Player) -> Result<()> {
        self.score.continues = self.score.continues.wrapping_add(1);
        self.game.requests.push(Request::ClearBattleEffects);
        self.particles.kill_practice_blood();
        let battle = self.game.cutscene_status & 4 != 0;
        for i in 0..self.game.slots.len() {
            let slot = self.game.slots[i];
            if !slot.active {
                continue;
            }
            if i == 0 {
                let kind = self.prepare_continue(player);
                player.warp(data, self, slot.point, kind)?;
            } else {
                if !battle {
                    self.end_poison(&mut player.actor);
                }
                self.game.requests.push(Request::WarpBoss {
                    actor: slot.actor,
                    point: slot.point,
                    battle,
                });
            }
            self.game.slots[i].active = false;
        }
        Ok(())
    }

    pub fn tick_story_control(
        &mut self,
        stage: &Stage,
        data: &Resources,
        player: &mut Player,
        port: &Port,
    ) -> Result<()> {
        self.tick_team_control(stage, data, player, port, false)
    }

    pub(crate) fn tick_team_control(
        &mut self,
        stage: &Stage,
        data: &Resources,
        player: &mut Player,
        port: &Port,
        partner_dead: bool,
    ) -> Result<()> {
        if self.game.continuing {
            return self.continue_task(stage, data, player, port.digital.pressed, partner_dead);
        }
        if matches!(self.game.screen, Screen::Leaving(_)) {
            return Ok(());
        }
        let lead_dead = player.actor.alive_check() > 1;
        let dead = partner_dead || lead_dead;
        if dead {
            if self.in_cutscene || self.game.paused {
                return Ok(());
            }
            if self.game.cutscene_status & 4 == 0 {
                // The partner can start Continue while the lead is still
                // above the pit. Wait for the landing or the end of the
                // fall before choosing the team's return position.
                if !lead_dead
                    && (player.actor.pitfall
                        || stage.pitfall(player.actor.position.into()).is_some())
                {
                    self.game.slots[0].active = false;
                } else {
                    self.game.death_position(stage, player);
                }
            }
        } else {
            if self.game.paused {
                return Ok(());
            }
            if !self.game.special_end {
                if let Some(exit) = self.game.end {
                    self.game.screen = Screen::Leaving(exit);
                }
                return Ok(());
            }
        }
        self.game.timer_stopped = true;
        self.game.continuing = true;
        self.game.step = if !dead || matches!(self.difficulty, 1 | 2) {
            100
        } else {
            0
        };
        self.map_control(true);
        Ok(())
    }

    fn continue_task(
        &mut self,
        stage: &Stage,
        data: &Resources,
        player: &mut Player,
        pressed: u16,
        partner_dead: bool,
    ) -> Result<()> {
        use Request::*;
        use Screen::*;
        // Only arms with no explicit return fall through to the following step.
        loop {
            let g = &mut self.game;
            match g.step {
                0 => {
                    g.requests.push(FadeMusic);
                    g.timer = 60;
                    g.step = 1;
                    self.map_control(true);
                }
                1 => {
                    if g.countdown() {
                        break;
                    }
                    g.prompt_alpha = 0.0;
                    g.step = 2;
                }
                2 => {
                    g.prompt_alpha = (g.prompt_alpha + 128.0 / 60.0).min(128.0);
                    g.screen = Continue;
                    if g.prompt_alpha >= 128.0 {
                        if pressed & CIRCLE != 0 {
                            g.fade.start(60, 0x40000000, 0);
                            g.step = 50;
                            g.requests.push(Confirm);
                        } else if pressed & CROSS != 0 {
                            g.step = 101;
                            g.requests.push(Confirm);
                        }
                    }
                    break;
                }
                50 => {
                    g.screen = Continue;
                    if !g.fade.finished() {
                        break;
                    }
                    if partner_dead && !g.slots[0].active && g.cutscene_status & 4 == 0 {
                        g.death_position(stage, player);
                        // The lead may still be hanging above a dropped panel.
                        // Continue releases the grip, so test the floor below
                        // before using that position for the team.
                        let c = &player.actor;
                        if c.life >= 1.
                            && let Some(pit) = stage.pitfall(c.position.into())
                            && c.ground_high(stage, c.position) > pit.limit
                        {
                            g.slots[0].point = g
                                .stage_checkpoint
                                .filter(|p| p.position[1] < pit.rebirth_limit)
                                .unwrap_or(pit.rebirth);
                        }
                    }
                    self.restore_checkpoints(data, player)?;
                    self.game.fade.start(60, 0x20000000, 0);
                    self.game.timer = 30;
                    self.game.step = 51;
                    break;
                }
                51 => {
                    g.screen = Playing;
                    g.timer -= 1;
                    if g.timer != 0 {
                        break;
                    }
                    g.timer_stopped = false;
                    g.requests.push(ResumeMusic);
                    if g.cutscene_status & 4 != 0 {
                        g.episode_step = i32::from(g.battle_step);
                    }
                    g.continuing = false;
                    self.map_control(false);
                    break;
                }
                100 | 101 => {
                    g.requests.push(GameOverMusic);
                    g.screen = Playing;
                    g.fade.start(30, 0x20000000, g.color);
                    g.step = 102;
                }
                102 => {
                    if !g.fade.finished() {
                        break;
                    }
                    g.prompt_alpha = 0.0;
                    g.message_alpha = 0.0;
                    g.requests.push(GameOverEffect);
                    g.step = 103;
                }
                103 => {
                    g.screen = GameOver;
                    g.prompt_alpha += 128.0 / 90.0;
                    if g.prompt_alpha <= 128.0 {
                        break;
                    }
                    g.prompt_alpha = 128.0;
                    g.timer = 30;
                    g.step = 104;
                }
                104 => {
                    if g.countdown() {
                        break;
                    }
                    g.step = 105;
                }
                105 => {
                    g.message_alpha += 128.0 / 90.0;
                    if g.message_alpha <= 128.0 {
                        break;
                    }
                    g.message_alpha = 128.0;
                    g.step = 106;
                }
                106 => {
                    g.exit_choice = if pressed & START != 0 {
                        Exit::ItemSelect
                    } else if pressed & CROSS != 0 {
                        Exit::GameOver
                    } else {
                        break;
                    };
                    g.requests.push(Confirm);
                    g.fade.start(120, 0x40000000, 0);
                    g.step = 107;
                    break;
                }
                107 => {
                    if !g.fade.finished() {
                        break;
                    }
                    g.skip_exit_fade = true;
                    g.requests.push(KillGameOver);
                    g.screen = Leaving(g.exit_choice);
                    g.continuing = false;
                    break;
                }
                _ => return Err(format!("Unknown Kurenai continue step {}", g.step)),
            }
        }
        Ok(())
    }
}

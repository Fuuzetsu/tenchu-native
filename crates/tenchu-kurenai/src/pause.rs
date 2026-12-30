//! Frame input gate and the priority-zero pause task. Menu actions request
//! resumption, consumed by the following frame before ordinary tasks run.
use crate::{
    game::Screen,
    input::{CIRCLE, CROSS, DOWN, Port, START, UP},
    math::{sin_cos, wrap},
    mission::GameMode,
    results::RoundStatus,
    world::{Phase, World},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Restart,
    RestartRound,
    Title,
    ItemSelect,
    BossSelect,
    SurvivalSelect,
    TutorialSelect,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Pause {
    pub line: usize,
    pub confirming: bool,
    pub sound: Option<u16>,
    pub(crate) visible: bool,
    pub(crate) blink: bool,
    pub(crate) tone: u8,
    pub(crate) loading: Option<u8>,
    display_tick: u32,
    next_tone: u8,
    reset_ticks: u8,
    resume: bool,
    action: Option<Action>,
    reading: bool,
    angle: f32,
    alpha: f32,
}

pub(crate) fn entries(mode: GameMode) -> &'static [(usize, Option<Action>)] {
    use Action::*;
    match mode {
        GameMode::Story | GameMode::AllMissions | GameMode::Direct => &[
            (0, None),
            (1, Some(Restart)),
            (2, Some(ItemSelect)),
            (5, Some(Title)),
        ],
        GameMode::BossPractice => &[
            (0, None),
            (3, Some(RestartRound)),
            (4, Some(BossSelect)),
            (5, Some(Title)),
        ],
        GameMode::Survival => &[
            (0, None),
            (3, Some(RestartRound)),
            (4, Some(SurvivalSelect)),
            (5, Some(Title)),
        ],
        // PauseProc passes last=1 despite the third entry in the table.
        GameMode::Tutorial => &[(0, None), (4, Some(TutorialSelect))],
        GameMode::Preview => &[],
    }
}

impl Pause {
    /// Call once after pad sampling, before World::tick, including paused ticks.
    /// A disconnected primary controller also enters the menu.
    pub fn tick(&mut self, world: &mut World, port: &Port, connected: bool) -> Option<Action> {
        self.sound = None;
        self.visible = false;
        self.tone = 0;
        let running = world.phase() == Phase::Running;
        let m = &mut world.mission;
        let g = &mut m.game;
        let loading = world.streaming.load_pause;
        self.tick_loading(loading || g.stage_read_status & 4 != 0);
        // main2 and in_game exclude both round transition states. Keep
        // an open menu usable if Practice sees a finishing hit in pause.
        let game = running
            && (g.paused
                || world
                    .round
                    .as_ref()
                    .is_none_or(|r| r.status == RoundStatus::Fighting))
            && !m.in_cutscene
            && !g.continuing
            && g.screen == Screen::Playing
            && g.cutscene_status & 1 == 0
            && !matches!(m.mode, GameMode::Preview | GameMode::Tutorial);
        let blocked = loading || g.stage_read_status & 4 != 0 || g.cutscene_status & 0x130 != 0;
        if game
            && !blocked
            && !g.paused
            && port.digital.held == 0x90f
            && !world.story.as_ref().is_some_and(|s| s.reading())
        {
            self.reset_ticks = self.reset_ticks.saturating_add(1);
            // The first sample records the starting tick. The test is strictly >30.
            return (self.reset_ticks > 31).then_some(Action::Title);
        }
        self.reset_ticks = 0;
        if loading {
            return None;
        }
        // main2 rejects Start during death or substitution. Apply the
        // same check to each active controller before pausing the team.
        let blocks_pause =
            |actor: &crate::character::Character| matches!(g.cutscene_shift(actor), 2 | 4..=8);
        let may_pause = game
            && !blocked
            && !g.event_active
            && g.flags & 1 == 0
            && !blocks_pause(&world.player.actor)
            && !world
                .partner
                .as_deref()
                .is_some_and(|p| p.visible && blocks_pause(&p.player.actor));
        let start = port.digital.pressed & START != 0;
        if (self.resume && g.paused) || (may_pause && (start || (!g.paused && !connected))) {
            g.paused = !g.paused;
        }
        if !g.paused {
            self.next_tone = 0;
            self.line = 0;
            self.confirming = false;
            self.resume = false;
            return self.action.take();
        }

        self.visible = true;
        self.blink = self.display_tick & 16 != 0;
        self.display_tick = self.display_tick.wrapping_add(1);
        // scEffectFade uses the previous _PauseDisp tone.
        self.tone = self.next_tone;
        self.next_tone = (128. * 0.3 * if connected { 1. } else { 1.8 }) as u8;
        if game {
            self.select(port, m.mode);
        }
        None
    }

    fn select(&mut self, port: &Port, mode: GameMode) {
        let rows = entries(mode);
        if self.confirming {
            if port.digital.pressed & CIRCLE != 0 {
                self.resume = true;
                self.action = rows[self.line].1;
                self.sound = Some(22);
            } else if port.digital.pressed & CROSS != 0 {
                self.confirming = false;
                self.sound = Some(21);
            }
            return;
        }
        let up = port.menu_repeat & UP != 0;
        let down = port.menu_repeat & DOWN != 0;
        if up || down {
            self.line = (self.line + rows.len() + usize::from(down) - usize::from(up)) % rows.len();
            self.sound = Some(6);
        }
        if port.digital.pressed & CIRCLE != 0 {
            self.sound = Some(22);
            if self.line == 0 {
                self.resume = true;
            } else {
                self.confirming = true;
            }
        }
    }

    fn tick_loading(&mut self, loading: bool) {
        self.loading = None;
        if loading {
            if self.reading {
                self.alpha = (128. * sin_cos(self.angle).0).abs();
                self.angle = wrap(0.034906585 + self.angle);
                self.loading = Some(self.alpha as u8);
            } else {
                self.angle = 0.;
            }
        } else if self.alpha > 1. {
            self.alpha *= 0.8;
            self.loading = Some(self.alpha as u8);
        } else {
            self.angle = 0.;
        }
        self.reading = loading;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_precedes_cancel_and_tutorial_cursor_skips_unused_title() {
        let mut menu = Pause::default();
        let mut port = Port::default();
        port.menu_repeat = UP;
        menu.select(&port, GameMode::Tutorial);
        assert_eq!(menu.line, 1);
        port.digital.pressed = CIRCLE;
        port.menu_repeat = 0;
        menu.select(&port, GameMode::Tutorial);
        assert!(menu.confirming && !menu.resume);
        port.digital.pressed |= CROSS;
        menu.select(&port, GameMode::Tutorial);
        assert!(menu.resume);
        assert_eq!(menu.action, Some(Action::TutorialSelect));
    }
}

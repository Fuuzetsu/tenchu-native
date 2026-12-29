//! Opening camera, round titles and defeat prompt from SurvProductTaskDisp.
use super::{
    CIRCLE, GameMode, HitEvent, Mission, Player, Port, Roster, Round, RoundChoice, RoundStatus,
    START,
};
use tenchu_assets::kurenai::{menu::Art, ui::Quad};

#[derive(Default, Debug, PartialEq)]
enum Step {
    #[default]
    Waiting,
    Fade,
    Camera,
    Begin,
    Hold,
    Dismiss,
    Fighting,
    TimeUp,
    TimeHold,
    Lose,
    LoseHold,
    Prompt,
    Select,
    Exit(RoundChoice),
    Results,
}

#[derive(Default, Debug)]
pub(super) struct Banner {
    step: Step,
    alpha: f32,
    hold: u8,
    choice: f32,
}

impl Round {
    pub fn record_ready(&self) -> bool {
        self.banner.step == Step::Results
    }
    pub fn loss_choice(&self, mission: &Mission) -> Option<RoundChoice> {
        if let Step::Exit(choice) = self.banner.step
            && mission.game.fade.finished()
        {
            Some(choice)
        } else {
            None
        }
    }

    pub fn overlay(&self, art: &Art, tenths: u32, show_hud: bool) -> Vec<Quad> {
        let b = &self.banner;
        let mut out = if show_hud
            && (self.request.mode == GameMode::BossPractice
                && matches!(b.step, Step::Fighting | Step::TimeUp | Step::TimeHold)
                || self.request.mode == GameMode::Survival
                    && matches!(
                        b.step,
                        Step::Waiting
                            | Step::Camera
                            | Step::Begin
                            | Step::Hold
                            | Step::Dismiss
                            | Step::Fighting
                    )) {
            self.hud(art, tenths)
        } else {
            Vec::new()
        };
        let Some(g) = &art.round else { return out };
        let mut add = |i: usize, alpha: f32| {
            let mut q = g.title[i];
            q.page = art.extra(usize::from(i < 3));
            for color in &mut q.color {
                color[3] = alpha as u8;
            }
            out.push(q);
        };
        match b.step {
            Step::Begin | Step::Hold | Step::Dismiss => add(0, b.alpha),
            Step::TimeUp | Step::TimeHold => add(1, b.alpha),
            Step::Lose | Step::LoseHold | Step::Prompt | Step::Select | Step::Exit(_) => {
                add(2, b.alpha);
                add(3, b.choice);
                add(4, b.choice);
            }
            _ => (),
        }
        out
    }

    /// The camera and title tasks run while map control is disabled.
    /// Return true on the first frame which may charge the round timer.
    pub(crate) fn active(
        &mut self,
        m: &mut Mission,
        player: &Player,
        roster: &Roster,
        port: &Port,
        scripted: bool,
    ) -> bool {
        if m.game.paused || m.in_cutscene {
            return false;
        }
        match self.status {
            RoundStatus::LoadingBoss | RoundStatus::Finishing => return true,
            RoundStatus::Fighting => return true,
            RoundStatus::Waiting => {
                m.map_control(true);
                if !self.ready(roster) {
                    return false;
                }
                if self.banner.step == Step::Waiting || self.banner.step == Step::Fighting {
                    self.banner = Banner::default();
                    if self.request.mode == GameMode::BossPractice {
                        m.game.fade.start(30, 0x20000001, 0);
                        self.banner.step = Step::Fade;
                    } else if self.boss_index == 0 {
                        let scene = if self.request.episode == 33 {
                            15
                        } else {
                            9 + self.request.episode - 34
                        };
                        m.hit_events.push(HitEvent::EventCamera {
                            scene,
                            event_group: false,
                            auto_finish: true,
                        });
                        m.game.fade.start(60, 0x20000001, 0);
                        self.banner.step = Step::Camera;
                    } else {
                        self.banner.step = Step::Begin;
                    }
                    return false;
                }
            }
            RoundStatus::Clear => {
                if self.banner.step == Step::Fighting {
                    self.banner.step = if self.request.episode == 33 {
                        Step::Results
                    } else {
                        Step::TimeUp
                    };
                }
            }
            RoundStatus::Defeated | RoundStatus::Timeout => {
                m.map_control(true);
                if self.status == RoundStatus::Defeated && player.actor.action_flags & 0x20 == 0 {
                    return false;
                }
                if self.banner.step == Step::Fighting {
                    self.banner.step = Step::Lose;
                }
            }
        }

        let b = &mut self.banner;
        match b.step {
            Step::Fade if m.game.fade.finished() => b.step = Step::Begin,
            Step::Camera if !scripted => b.step = Step::Begin,
            Step::Begin | Step::TimeUp | Step::Lose => {
                b.alpha += 128. / if b.step == Step::Lose { 90. } else { 30. };
                if b.alpha >= 128. {
                    b.alpha = 128.;
                    (b.step, b.hold) = match b.step {
                        Step::Begin => (Step::Hold, 60),
                        Step::TimeUp => (Step::TimeHold, 120),
                        _ => (Step::LoseHold, 30),
                    };
                }
            }
            Step::Hold | Step::TimeHold | Step::LoseHold => {
                b.hold -= 1;
                if b.hold == 0 {
                    b.step = match b.step {
                        Step::Hold => Step::Dismiss,
                        Step::TimeHold => Step::Results,
                        _ => Step::Prompt,
                    }
                }
            }
            Step::Dismiss => {
                b.alpha -= 128. / 90.;
                if b.alpha <= 0. {
                    b.alpha = 0.;
                    b.step = Step::Fighting;
                    return true;
                }
            }
            Step::Prompt => {
                b.choice += 128. / 90.;
                if b.choice >= 128. {
                    b.choice = 128.;
                    b.step = Step::Select;
                }
            }
            Step::Select => {
                let choice = if port.digital.pressed & CIRCLE != 0 {
                    RoundChoice::Selector
                } else if port.digital.pressed & START != 0 {
                    RoundChoice::Retry
                } else {
                    return false;
                };
                m.game.requests.push(crate::game::Request::Confirm);
                m.game.fade.start(120, 0x40000000, 0);
                b.step = Step::Exit(choice);
            }
            _ => (),
        }
        false
    }
}

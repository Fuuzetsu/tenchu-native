//! Opening camera, round titles and defeat prompt from SurvProductTaskDisp.
use super::{CIRCLE, HitEvent, Mission, Port, Round, RoundChoice, START};
use tenchu_assets::kurenai::{menu::Art, ui::Quad};

#[derive(Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Step {
    #[default]
    Inactive,
    StartCamera(u8),
    Camera,
    Begin,
    Hold,
    Dismiss,
    TimeUp,
    TimeHold,
    TimeEnd,
    Lose,
    LoseHold,
    Prompt,
    Select,
    Exit(RoundChoice),
    Results,
}

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Banner {
    step: Step,
    alpha: f32,
    hold: u8,
    choice: f32,
    pub(super) hud: bool,
    pub(super) complete: bool,
}

impl Banner {
    pub(super) fn set(&mut self, step: Step) {
        *self = Self {
            step,
            ..Default::default()
        };
    }
}

impl Round {
    pub(crate) fn awaiting_retry(&self) -> bool {
        self.banner.step == Step::Select
    }

    pub fn record_ready(&self) -> bool {
        self.banner.step == Step::Results
    }
    pub fn loss_choice(&self, mission: &Mission) -> Option<RoundChoice> {
        if let Step::Exit(choice) = self.banner.step
            && self.banner.complete
            && mission.game.fade.finished()
        {
            Some(choice)
        } else {
            None
        }
    }

    pub fn overlay(&self, art: &Art, tenths: u32, show_hud: bool) -> Vec<Quad> {
        let b = &self.banner;
        let mut out = if show_hud && b.hud {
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
            Step::TimeUp | Step::TimeHold | Step::TimeEnd => add(1, b.alpha),
            Step::Lose | Step::LoseHold | Step::Prompt | Step::Select | Step::Exit(_) => {
                add(2, b.alpha);
                add(3, b.choice);
                add(4, b.choice);
            }
            _ => (),
        }
        out
    }

    /// Product task at priority 7000. Completion reaches the control callback
    /// at 150 on the following tick, before the camera at 11000.
    pub(crate) fn tick_product(&mut self, m: &mut Mission, port: &Port, scripted: bool) {
        let b = &mut self.banner;
        if m.game.paused || m.game.shutdown() || b.complete {
            return;
        }
        match b.step {
            Step::StartCamera(scene) => {
                m.hit_events.push(HitEvent::EventCamera {
                    owner: None,
                    scene,
                    event_group: false,
                    auto_finish: true,
                });
                b.step = Step::Camera;
            }
            Step::Camera if !scripted => b.complete = true,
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
                        Step::TimeHold => Step::TimeEnd,
                        _ => Step::Prompt,
                    }
                }
            }
            Step::TimeEnd => b.complete = true,
            Step::Dismiss => {
                b.alpha -= 128. / 90.;
                if b.alpha <= 0. {
                    b.alpha = 0.;
                    b.complete = true;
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
                    return;
                };
                m.game.requests.push(crate::game::Request::Confirm);
                m.game.fade.start(120, 0x40000000, 0);
                b.step = Step::Exit(choice);
            }
            Step::Exit(_) if m.game.fade.finished() => b.complete = true,
            _ => (),
        }
    }
}

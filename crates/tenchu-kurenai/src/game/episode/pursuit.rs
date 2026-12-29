use super::{Character, GameControl, HitEvent, Mission, Request, Result, Roster, Start};
use crate::player::Resources;

impl GameControl {
    fn pursuit_prompt(&mut self, warning: bool) {
        if self.paused {
            return;
        }
        if self.prompt_step == 0 {
            self.prompt_dimming = false;
            self.prompt_flags = 0;
            if !warning {
                return;
            }
            self.prompt_flags = 3;
            self.prompt_alpha = 0.;
            self.message_alpha = 0.;
            self.prompt_step = 2;
        }
        if self.prompt_step == 2 {
            self.message_alpha += 128. / 5.;
            self.prompt_alpha = self.message_alpha * 0.3;
            if self.message_alpha < 128. {
                return;
            }
            self.message_alpha = 128.;
            self.prompt_alpha = 38.4;
            self.prompt_step = 10;
        }
        if self.prompt_step == 10 {
            if warning {
                if self.prompt_dimming {
                    self.prompt_alpha -= 89.6 / 30.;
                    if self.prompt_alpha < 38.4 {
                        self.prompt_alpha = 38.4;
                        self.prompt_dimming = false;
                    }
                } else {
                    self.prompt_alpha += 38.4 / 15.;
                    if self.prompt_alpha >= 128. {
                        self.prompt_alpha = 128.;
                        self.prompt_dimming = true;
                    }
                }
                return;
            }
            self.prompt_step = 11;
            self.message_alpha = 128.;
            self.prompt_alpha = 38.4;
        }
        self.message_alpha = (self.message_alpha - 128. / 15.).max(0.);
        self.prompt_alpha = (self.prompt_alpha - 38.4 / 15.).max(0.);
        if self.prompt_alpha == 0. && self.message_alpha == 0. {
            self.prompt_step = 0;
        }
    }
}

impl Mission {
    pub(super) fn pursuit(
        &mut self,
        c: &Character,
        partner: Option<&Character>,
        roster: &mut Roster,
        data: &Resources,
        scripted: bool,
    ) -> Result<()> {
        let g = &mut self.game;
        if g.episode_step == 0 {
            g.requests.push(Request::LoopMusic(12));
            g.search_step = 0;
            g.episode_step = 1;
            return Ok(());
        }
        if g.episode_step == 1 && g.find_bosses(roster, &[17]) {
            g.episode_step = 2;
        }
        if g.episode_step == 2 {
            g.targets[1] = roster.find_model(10);
            if g.targets[1].is_none() {
                return Ok(());
            }
            g.episode_step = 3;
        }
        if g.episode_step == 3 && g.judgment == 1 {
            g.episode_step = 4;
        }
        match g.episode_step {
            4 => {
                let target = g.target(roster, 1)?;
                g.pursuit_prompt(target.status_time != 0);
                // The event runs the pursued actor but pauses both heroes.
                if g.cutscene_shift(c) != 1 || partner.is_some_and(|p| g.cutscene_shift(p) != 1) {
                    return Ok(());
                }
                if self.in_cutscene {
                    g.special_end = false;
                    return Ok(());
                }
                let p = target.stage_position;
                if (4145.0..=4555.0).contains(&p.x) && (-6480.0..=-6340.0).contains(&p.z) {
                    g.special_end = false;
                    g.episode_step = 5;
                    self.map_control(true);
                }
            }
            5 => {
                g.special_end = false;
                g.event_active = true;
                g.event_slot = g.targets[1];
                self.hit_events.push(HitEvent::EventCamera {
                    owner: None,
                    scene: 0,
                    event_group: true,
                    auto_finish: true,
                });
                g.fade.start(15, 0x20000000, 0);
                g.episode_step = 6;
            }
            6 if !scripted => {
                g.judgment = 2;
                g.event_active = false;
                g.target_mut(roster, 1)?.state.sleep = true;
                g.end_battle(roster, 2);
                let actor = g.target_mut(roster, 1)?;
                actor.warp(
                    data,
                    self,
                    Start {
                        position: [4351., -1010., -5945.3],
                        yaw: 0.,
                    },
                )?;
                self.game.fade.start(15, 0x20000000, 0);
                self.map_control(false);
                self.game.episode_step = 7;
            }
            7 => {
                g.event_slot = None;
                g.episode_step = 8;
            }
            8 | 9 => {
                if g.episode_step == 8 {
                    if g.cutscene_status & 4 == 0 || !self.start_battle(roster, 1, 1) {
                        return Ok(());
                    }
                    self.game.episode_step = 9;
                }
                let g = &mut self.game;
                let boss = g.target(roster, 0)?;
                if boss.action_flags & 0x20 != 0 && g.can_shift(c) {
                    g.stage_events |= if boss.life > 0. { 2 } else { 1 };
                    g.episode_step += 1;
                }
            }
            19 if g.cutscene_status & 4 == 0 => {
                g.end_battle(roster, 1);
                g.episode_step += 1;
            }
            _ => (),
        }
        Ok(())
    }
}

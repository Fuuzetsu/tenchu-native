//! The directgame task (-32756) sees the previous field's requests. The
//! process (-32766) likewise sees the session result one field later.
use super::{Exit, GameControl, Request, Screen};
use crate::{
    camera::Camera,
    coop::Partner,
    items::Rack,
    mission::{GameMode, Mission},
    player::Player,
};
use tenchu_assets::Result;

impl GameControl {
    pub fn completed_exit(&self) -> Option<Exit> {
        match self.screen {
            Screen::Leaving(exit) if self.step == 204 => Some(exit),
            _ => None,
        }
    }

    pub(crate) fn shutdown(&self) -> bool {
        matches!(self.screen, Screen::Leaving(_)) && self.step >= 201
    }

    pub(crate) fn players_removed(&self) -> bool {
        matches!(self.screen, Screen::Leaving(_)) && self.step >= 202
    }
}

impl Mission {
    pub(crate) fn tick_exit(
        &mut self,
        player: &mut Player,
        partner: Option<&mut Partner>,
        camera: &Camera,
        rack: Option<&mut Rack>,
    ) -> Result<()> {
        let Screen::Leaving(exit) = self.game.screen else {
            return Ok(());
        };
        // The continue task has released its step counter by this point.
        if self.game.step < 200 {
            self.game.timer_stopped = true;
            self.score.exit(self.stage_ticks as i32);
            self.map_control(true);
            self.end_poison(&mut player.actor);
            if let Some(p) = partner {
                p.selected(self, |p, m| m.end_poison(&mut p.player.actor));
            }
            if !std::mem::take(&mut self.game.skip_exit_fade) {
                self.game.fade.start(60, 0x40000000, 0);
            }
            self.game.step = 200;
            return Ok(());
        }
        self.game.player_pauses = 0;
        match self.game.step {
            200 => {
                if self.game.stage_read_status & 2 != 0
                    || !self.game.fade.finished()
                    || camera.event_camera()
                    || partner
                        .as_ref()
                        .is_some_and(|p| p.visible && p.camera.event_camera())
                {
                    return Ok(());
                }
                if self.game.event_active {
                    // The last pursuit turn can time out while P2 is still
                    // following. Game Over replaced the episode task. Release
                    // the stranded group for the pair without warping the guard.
                    if partner.is_none() || !self.game.special_end {
                        return Ok(());
                    }
                    self.game.event_active = false;
                    self.game.event_slot = None;
                }
                self.map_control(false);
                self.game.step = 201;
            }
            201 => {
                if exit == Exit::Results
                    && matches!(self.mode, GameMode::Story | GameMode::AllMissions)
                    && let Some(rack) = rack
                {
                    rack.store_remaining(
                        &mut player.actor.inventory,
                        &mut self.selection.acquired,
                    )?;
                }
                // The shutdown flag switched the priority-150 controller
                // to DestroyGameCtrlTask on the previous field.
                self.game.requests.push(Request::StopMusic);
                self.game.hidden = true;
                self.game.step = 202;
            }
            // Wait one field for actor deletion before purging the stage.
            202 | 203 => self.game.step += 1,
            _ => (),
        }
        Ok(())
    }
}

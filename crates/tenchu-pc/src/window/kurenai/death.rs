//! Offline viewing between the last uncontrolled play field and Game Over.
use super::{Result, Session};
use crate::{campaign::Action, controls, rewind::Snapshot};
use tenchu_kurenai::game::Screen;

#[derive(Default)]
pub(super) struct Wait {
    confirmed: bool,
    before: Option<(u64, Snapshot)>,
}

impl Session {
    pub(super) fn holding_death(&self) -> bool {
        self.settings.wait_after_death
            && !self.multiplayer.active()
            && !self.death.confirmed
            && self
                .campaign
                .world()
                .is_some_and(|w| w.mission.game.death_waiting())
    }

    pub(super) fn death_tick(&mut self) {
        self.death.confirmed = false;
        if self.holding_death()
            && let Some(w) = self.campaign.world_mut()
        {
            // Easy leaves the continue question up until the fade task runs.
            w.mission.game.screen = Screen::Playing;
        }
    }

    pub(super) fn confirm_death(&mut self) {
        self.death.confirmed = true;
        self.reset_input();
    }

    pub(super) fn death_pad(&mut self, pressed: u16) {
        if let Some(controls::Command::Menu(Action::Start | Action::Confirm)) =
            controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
        {
            self.confirm_death();
        }
    }

    pub(super) fn observe_death(&mut self, audible: bool) -> Result<()> {
        if self.death.before.is_none() {
            let state =
                self.campaign
                    .checkpoint(&self.pads, &self.settings, &mut Default::default())?;
            self.death.before = Some((self.campaign.generation, state));
        }
        let samples = self.campaign.observe_death(&mut super::host_timer())?;
        if audible && let Some(pcm) = &self.audio {
            pcm.write(&samples.map(|frame| frame.map(|s| f32::from(s) / 32768.)));
        }
        Ok(())
    }

    // Extra world fields must not consume retry RNG, change equipment
    // or carry an advanced mixer cursor into the original fade.
    pub(super) fn restore_death(&mut self) -> Result<()> {
        if let Some((generation, snapshot)) = self.death.before.take()
            && self.campaign.generation == generation
            && self
                .campaign
                .world()
                .is_some_and(|w| w.mission.game.death_waiting())
        {
            let state = self.campaign.decode_checkpoint(&snapshot.bytes()?)?;
            self.campaign.restore(state, false, true)?;
            self.sync_practice(true);
        }
        Ok(())
    }
}

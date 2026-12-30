use super::*;
use crate::{rewind::recording::Input, settings::overlay::Edit, window::rewind::native};
use tenchu_assets::darkness::EXECUTABLE;

pub(super) type Rewind = native::Rewind<Session>;

impl native::Target for Session {
    const EXECUTABLE: &'static str = EXECUTABLE;
    const NAME: &'static str = "RFD";

    type View = (crate::settings::Graphics, bool);
    fn local_view(&self) -> Self::View {
        (self.settings.graphics.clone(), self.settings.retro)
    }
    fn apply_view(&mut self, (graphics, retro): Self::View) {
        self.settings.graphics = graphics;
        self.settings.retro = retro;
    }
    fn settings(&mut self) -> &mut Settings {
        &mut self.settings
    }
    fn debug(&mut self) -> &mut Debug {
        &mut self.debug
    }
    fn restore_frame(
        &mut self,
        snapshot: &crate::rewind::Snapshot,
        recorded: bool,
        imported: bool,
    ) -> Result<()> {
        self.restore_state(snapshot.decode()?, Some(recorded))?;
        if imported {
            self.quick.practicing = true;
        }
        Ok(())
    }
    fn report(&self) -> Result<Vec<u8>> {
        self.diagnostic_report(None)
    }
    fn resume(&mut self) {
        self.paused = false;
        if self.panel.open {
            self.toggle();
        }
    }
    fn notice(&mut self, text: String) {
        self.notice(text)
    }
    fn reset_input(&mut self) {
        self.reset_input()
    }
}

impl Session {
    #[cfg(target_os = "android")]
    pub(super) fn poll_recording(&mut self) {
        if let Some(file) = crate::android::poll_file() {
            let mut rewind = std::mem::take(&mut self.rewind);
            if let Err(message) = file.and_then(|response| {
                if let Some(error) = response.error {
                    return Err(error);
                }
                if let Some(path) = response.path {
                    let editor = &mut self.panel.combat_sounds;
                    match response.kind.as_str() {
                        "recording" => rewind.load(self, &crate::savestate::read(&path)?)?,
                        "rfd-music" => {
                            if let Some(music) = &mut editor.mission {
                                music.import(&path, response.name)?;
                            }
                        }
                        "sound-library" | "sound-pack" => {
                            editor.library.import_path(
                                response.kind == "sound-pack",
                                &path,
                                response.name,
                            )?;
                        }
                        _ => {}
                    }
                }
                Ok(())
            }) {
                self.notice(message);
            }
            rewind.sync(&mut self.debug);
            self.rewind = rewind;
        }
    }
    pub(super) fn clear_history(&mut self) {
        self.game.clear_capture_cache();
        self.rewind = Rewind::default();
        self.rewind.sync(&mut self.debug);
    }
    pub(super) fn record_state(&mut self) {
        if self.rewind.preview {
            return;
        }
        if self.settings.rewind_seconds == 0 {
            if !self.rewind.history.entries.is_empty() {
                self.clear_history();
            }
            return;
        }
        if !self.game.can_capture() {
            return;
        }
        let mut out = std::mem::take(&mut self.rewind.history.recorder);
        let capture = self.checkpoint(&mut out);
        let r = &mut self.rewind;
        r.history.recorder = out;
        r.tick += 1;
        let input = Input::view(&self.debug);
        let pushed = capture.and_then(|state| {
            r.history
                .push(r.tick, self.settings.rewind_seconds, state, Some(input))
        });
        if let Err(e) = pushed {
            self.clear_history();
            self.settings.rewind_seconds = 0;
            self.notice(format!("Rewind disabled. {e}"));
        } else {
            r.sync(&mut self.debug);
        }
    }
    pub(super) fn rewind_action(&mut self, edit: Edit) {
        let mut rewind = std::mem::take(&mut self.rewind);
        if let Err(e) = rewind.action(self, edit) {
            rewind.stop();
            self.notice(e);
        }
        rewind.sync(&mut self.debug);
        self.rewind = rewind;
        self.reset_input();
    }
    pub(super) fn resume_preview(&mut self) -> bool {
        if self.rewind.preview {
            if let Err(e) = self.rewind.branch() {
                self.notice(e);
                return false;
            }
            self.rewind.sync(&mut self.debug);
        }
        true
    }
    pub(super) fn update_preview(&mut self, elapsed: Duration) -> bool {
        if !self.rewind.preview {
            return false;
        }
        if self.rewind.playing
            && !self.randomizer.open()
            && !self.launcher
            && !self.panel.combat_sounds.open
            && (self.focused || !self.settings.pause_on_defocus)
        {
            let mut rewind = std::mem::take(&mut self.rewind);
            if let Err(e) = rewind.advance(self, elapsed) {
                rewind.stop();
                self.notice(e);
            }
            rewind.sync(&mut self.debug);
            self.rewind = rewind;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_rfd::{
        Pad,
        campaign::{Hero, Mission},
        fixtures,
    };

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn seek_import_and_resume_a_branch() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut s = Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        s.settings = Settings::default();
        s.settings.rewind_seconds = 5;
        s.reset_game(false);
        let mission = Mission {
            hero: Hero::Rikimaru,
            stage: 5,
            layout: 0,
            difficulty: 1,
        };
        s.game.start_mission(mission)?;
        fixtures::wait_for_mission(&mut s.game, mission)?;
        let mut saved = Vec::new();
        let count = 6;
        for i in 0..count {
            let pad = Pad {
                left: [0, 26000],
                buttons: if i % 20 == 1 { Pad::X } else { 0 },
                ..Default::default()
            };
            s.game.tick([Some(pad), None, None, None])?;
            s.tick_environment();
            s.record_state();
            saved.push(*s.game.state());
        }
        let range = s.debug.rewind.ok_or("Missing RFD timeline")?.selection;
        let interval = [range[1] - 3, range[1]];
        assert!(range[0] <= interval[0]);
        s.edit(Edit::SelectRewind(interval));
        assert_eq!(s.debug.rewind.unwrap().selection, interval);
        let bytes = s.rewind.history.export_for(
            interval,
            String::from_utf8(s.diagnostic_report(None)?).unwrap(),
            EXECUTABLE,
        )?;
        s.edit(Edit::SeekRewind(interval[0]));
        assert_eq!(s.game.state(), &saved[count - 4]);
        assert!(s.paused && s.rewind.preview);
        s.edit(Edit::PlayRewindForward);
        assert!(s.update_preview(Duration::from_millis(100)));
        assert_eq!(s.game.state(), &saved[count - 1]);
        assert!(!s.rewind.playing);
        s.control = true;
        s.keyboard(KeyCode::F12, true, false);
        assert!(s.rewind.playing && !s.rewind.forward);
        let last = s.last;
        assert!(s.update_preview(Duration::from_millis(10)));
        assert_eq!(s.last, last);
        assert_eq!(s.game.state(), &saved[count - 2]);
        s.clear_history();
        s.settings.retro = !s.settings.retro;
        let local = s.settings.retro;
        let mut imported = Rewind::default();
        imported.load(&mut s, &bytes)?;
        s.rewind = imported;
        assert!(s.quick.practicing);
        assert_ne!(s.settings.retro, local);
        s.edit(Edit::RecordedVisuals(false));
        assert_eq!(s.settings.retro, local);
        assert_eq!(s.game.state(), &saved[count - 4]);
        s.edit(Edit::SeekRewind(interval[0] + 1));
        assert_eq!(s.game.state(), &saved[count - 3]);
        s.keyboard(KeyCode::F3, true, false);
        assert!(!s.paused && !s.rewind.preview);
        assert_eq!(s.debug.rewind.unwrap().end, interval[0] + 1);
        Ok(())
    }
}

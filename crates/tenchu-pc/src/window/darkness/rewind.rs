//! History uses the game's 60 Hz counter, including both simultaneous
//! players. Previewing a frame does not run logic or discard its future.
use super::*;
use crate::{
    rewind::{History, Timeline, recording::Input},
    settings::{menu::Item, overlay::Edit},
};
use tenchu_assets::darkness::EXECUTABLE;

pub(super) struct Rewind {
    history: History,
    tick: u64,
    preview: bool,
    playing: bool,
    forward: bool,
    fraction: f64,
    selection: Option<[u64; 2]>,
    recorded: Option<bool>,
    report: Option<String>,
    local_view: Option<(settings::Graphics, bool, Input)>,
}
impl Default for Rewind {
    fn default() -> Self {
        Self {
            history: History::for_disc(EXECUTABLE),
            tick: 0,
            preview: false,
            playing: false,
            forward: false,
            fraction: 0.,
            selection: None,
            recorded: None,
            report: None,
            local_view: None,
        }
    }
}

impl Input {
    fn view(debug: &Debug) -> Self {
        Self {
            camera: debug.camera,
            camera_actor: debug.camera_actor,
            light: debug.light,
            light_follow: debug.light_follow,
            ..Default::default()
        }
    }
}

impl Rewind {
    fn timeline(&self) -> Option<Timeline> {
        let start = self.history.entries.front()?.tick;
        let end = self.history.entries.back()?.tick;
        Some(Timeline {
            rate: tenchu_rfd::TICKS_PER_SECOND,
            start,
            end,
            tick: self.tick,
            preview: self.preview,
            playing: self.playing,
            forward: self.forward,
            recorded_visuals: self.recorded,
            selection: self
                .selection
                .unwrap_or([start, end])
                .map(|x| x.clamp(start, end)),
        })
    }
    fn sync(&self, debug: &mut Debug) {
        debug.rewind = self.timeline();
        debug.rewind_bytes = self.history.bytes;
    }
    fn stop(&mut self) {
        self.playing = false;
        self.fraction = 0.;
    }
    fn branch(&mut self) -> Result<()> {
        if self.preview {
            let index = self
                .history
                .entries
                .iter()
                .position(|e| e.tick == self.tick)
                .ok_or("The selected RFD rewind state is gone")?;
            self.history.branch(index)?;
            self.preview = false;
            self.recorded = None;
            self.report = None;
            self.local_view = None;
            self.selection = None;
        }
        self.stop();
        Ok(())
    }

    fn seek(&mut self, session: &mut Session, tick: u64) -> Result<()> {
        let index = self
            .history
            .entries
            .iter()
            .rposition(|e| e.tick <= tick)
            .unwrap_or(0);
        let entry = self
            .history
            .entries
            .get(index)
            .ok_or("No RFD rewind history")?;
        let tick = entry.tick;
        let camera = if self.recorded == Some(true) {
            entry
                .input
                .as_ref()
                .map(|input| {
                    (
                        input.camera,
                        input.camera_actor,
                        input.light,
                        input.light_follow,
                    )
                })
                .unwrap_or_default()
        } else {
            let d = &session.debug;
            (d.camera, d.camera_actor, d.light, d.light_follow)
        };
        let saved = self.history.snapshot(index)?.decode()?;
        session.restore_state(saved, Some(self.recorded == Some(true)))?;
        // Imported game progress belongs to the recording's owner.
        if self.report.is_some() {
            session.quick.practicing = true;
        }
        let d = &mut session.debug;
        (d.camera, d.camera_actor, d.light, d.light_follow) = camera;
        self.tick = tick;
        self.preview = true;
        Ok(())
    }
    fn advance(&mut self, session: &mut Session, elapsed: Duration) -> Result<()> {
        self.fraction += elapsed.as_secs_f64().min(0.1)
            * f64::from(tenchu_rfd::TICKS_PER_SECOND)
            * f64::from(session.settings.rewind_speed)
            / 100.;
        let steps = self.fraction as u64;
        if steps == 0 {
            return Ok(());
        }
        self.fraction -= steps as f64;
        let tick = if self.forward {
            self.tick.saturating_add(steps)
        } else {
            self.tick.saturating_sub(steps)
        };
        self.seek(session, tick)?;
        if self
            .timeline()
            .is_some_and(|t| self.tick == if self.forward { t.end } else { t.start })
        {
            self.stop();
        }
        Ok(())
    }
    fn play(&mut self, session: &mut Session, forward: bool) -> Result<()> {
        if self.playing && !forward {
            self.stop();
            return Ok(());
        }
        if !self.timeline().is_some_and(|t| {
            if forward {
                self.tick < t.end
            } else {
                self.tick > t.start
            }
        }) {
            return Err(
                "No frames in that direction. Enable rewind history under F1 → Simulation.".into(),
            );
        }
        self.seek(session, self.tick)?;
        self.forward = forward;
        self.playing = true;
        self.fraction = 0.;
        Ok(())
    }
    fn action(&mut self, session: &mut Session, edit: Edit) -> Result<()> {
        match edit {
            Edit::Change(Item::Rewind, _) => self.play(session, false)?,
            Edit::PlayRewindForward => self.play(session, true)?,
            Edit::SeekRewind(tick) => {
                self.stop();
                self.seek(session, tick)?;
            }
            Edit::ResumeRewind => {
                self.branch()?;
                session.paused = false;
                if session.panel.open {
                    session.toggle();
                }
            }
            Edit::SelectRewind(range) => self.selection = Some(range),
            Edit::RecordedVisuals(use_recorded) => {
                if self.recorded == Some(!use_recorded) {
                    self.recorded = Some(use_recorded);
                    if let Err(error) = self.seek(session, self.tick) {
                        self.recorded = Some(!use_recorded);
                        return Err(error);
                    }
                    if !use_recorded && let Some((graphics, retro, input)) = &self.local_view {
                        session.settings.graphics = graphics.clone();
                        session.settings.retro = *retro;
                        let d = &mut session.debug;
                        d.camera = input.camera;
                        d.camera_actor = input.camera_actor;
                        d.light = input.light;
                        d.light_follow = input.light_follow;
                    }
                }
            }
            Edit::ExportRewind => self.export(session)?,
            Edit::ImportRewind => self.import(session)?,
            _ => unreachable!(),
        }
        Ok(())
    }

    fn export(&mut self, session: &mut Session) -> Result<()> {
        let range = self.timeline().ok_or("No RFD rewind history")?.selection;
        let name = format!(
            "rfd-rewind-{}-{}-{}.treplay",
            env!("CARGO_PKG_VERSION"),
            range[0],
            range[1]
        );
        #[cfg(not(target_os = "android"))]
        let Some(path) = rfd::FileDialog::new()
            .set_title("Export RFD rewind recording (contains game data, share privately)")
            .add_filter("Tenchu rewind recording", &["treplay"])
            .set_file_name(&name)
            .save_file()
        else {
            return Ok(());
        };
        let report = match &self.report {
            Some(report) => report.clone(),
            None => {
                String::from_utf8(session.diagnostic_report(None)?).map_err(|e| e.to_string())?
            }
        };
        let bytes = self.history.export_for(range, report, EXECUTABLE)?;
        #[cfg(not(target_os = "android"))]
        storage::atomic_write(&path, &bytes)?;
        #[cfg(target_os = "android")]
        crate::android::export(&name, &bytes)?;
        session.notice(format!(
            "Exported ticks {}–{}. The recording contains game data.",
            range[0], range[1]
        ));
        Ok(())
    }
    fn import(&mut self, session: &mut Session) -> Result<()> {
        #[cfg(target_os = "android")]
        {
            let _ = session;
            crate::android::import("recording")
        }
        #[cfg(not(target_os = "android"))]
        {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Open RFD rewind recording")
                .add_filter("Tenchu rewind recording", &["treplay"])
                .pick_file()
            else {
                return Ok(());
            };
            self.load(session, &crate::savestate::read(&path)?)
        }
    }
    fn load(&mut self, session: &mut Session, bytes: &[u8]) -> Result<()> {
        let (history, report) = History::import_for(bytes, EXECUTABLE)?;
        let mut new = Self {
            history,
            report: Some(report),
            recorded: Some(true),
            local_view: Some((
                session.settings.graphics.clone(),
                session.settings.retro,
                Input::view(&session.debug),
            )),
            ..Default::default()
        };
        new.seek(session, 0)?;
        *self = new;
        session.reset_input();
        session.notice("Opened RFD recording. Press F3 to resume in practice mode.".into());
        Ok(())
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

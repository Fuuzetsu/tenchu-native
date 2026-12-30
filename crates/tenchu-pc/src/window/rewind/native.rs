//! Frame-by-frame desktop previews. The game supplies the state and its restore rules.
use crate::{
    debug::Debug,
    rewind::{History, Timeline, recording::Input},
    settings,
    settings::{menu::Item, overlay::Edit},
};
use std::time::Duration;
use tenchu_assets::Result;

pub(in crate::window) trait Target {
    const EXECUTABLE: &'static str;
    const NAME: &'static str;
    type View: Clone;
    fn local_view(&self) -> Self::View;
    fn apply_view(&mut self, view: Self::View);
    fn settings(&mut self) -> &mut settings::Settings;
    fn debug(&mut self) -> &mut Debug;
    fn restore_frame(
        &mut self,
        snapshot: &crate::rewind::Snapshot,
        recorded: bool,
        imported: bool,
    ) -> Result<()>;
    fn report(&self) -> Result<Vec<u8>>;
    fn resume(&mut self);
    fn notice(&mut self, text: String);
    fn reset_input(&mut self);
}

pub(in crate::window) struct Rewind<S: Target> {
    pub(in crate::window) history: History,
    pub(in crate::window) tick: u64,
    pub(in crate::window) preview: bool,
    pub(in crate::window) playing: bool,
    pub(in crate::window) forward: bool,
    fraction: f64,
    selection: Option<[u64; 2]>,
    recorded: Option<bool>,
    report: Option<String>,
    local_view: Option<(S::View, Input)>,
}
impl<S: Target> Default for Rewind<S> {
    fn default() -> Self {
        Self {
            history: History::for_disc(S::EXECUTABLE),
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
    pub(in crate::window) fn view(debug: &Debug) -> Self {
        Self {
            camera: debug.camera,
            camera_actor: debug.camera_actor,
            light: debug.light,
            light_follow: debug.light_follow,
            ..Default::default()
        }
    }
}

impl<S: Target> Rewind<S> {
    pub(in crate::window) fn viewer_settings(&self) -> Option<&S::View> {
        self.local_view.as_ref().map(|(view, _)| view)
    }

    pub(in crate::window) fn source_report(&self) -> serde_json::Value {
        self.report
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default()
    }

    fn timeline(&self) -> Option<Timeline> {
        let start = self.history.entries.front()?.tick;
        let end = self.history.entries.back()?.tick;
        Some(Timeline {
            rate: self.history.rate(),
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
    pub(in crate::window) fn sync(&self, debug: &mut Debug) {
        debug.rewind = self.timeline();
        debug.rewind_bytes = self.history.bytes;
    }
    pub(in crate::window) fn stop(&mut self) {
        self.playing = false;
        self.fraction = 0.;
    }
    pub(in crate::window) fn branch(&mut self) -> Result<()> {
        if self.preview {
            let index = self
                .history
                .entries
                .iter()
                .position(|e| e.tick == self.tick)
                .ok_or("The selected rewind state is gone")?;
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

    fn seek(&mut self, session: &mut S, tick: u64) -> Result<()> {
        let index = self
            .history
            .entries
            .iter()
            .rposition(|e| e.tick <= tick)
            .unwrap_or(0);
        let entry = self.history.entries.get(index).ok_or("No rewind history")?;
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
            let d = session.debug();
            (d.camera, d.camera_actor, d.light, d.light_follow)
        };
        session.restore_frame(
            self.history.snapshot(index)?,
            self.recorded == Some(true),
            self.report.is_some(),
        )?;
        let d = session.debug();
        (d.camera, d.camera_actor, d.light, d.light_follow) = camera;
        self.tick = tick;
        self.preview = true;
        Ok(())
    }
    pub(in crate::window) fn advance(&mut self, session: &mut S, elapsed: Duration) -> Result<()> {
        self.fraction += elapsed.as_secs_f64().min(0.1)
            * f64::from(self.history.rate())
            * f64::from(session.settings().rewind_speed)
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
    fn play(&mut self, session: &mut S, forward: bool) -> Result<()> {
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
    pub(in crate::window) fn action(&mut self, session: &mut S, edit: Edit) -> Result<()> {
        match edit {
            Edit::Change(Item::Rewind, _) => self.play(session, false)?,
            Edit::PlayRewindForward => self.play(session, true)?,
            Edit::SeekRewind(tick) => {
                self.stop();
                self.seek(session, tick)?;
            }
            Edit::ResumeRewind => {
                self.branch()?;
                session.resume();
            }
            Edit::SelectRewind(range) => self.selection = Some(range),
            Edit::RecordedVisuals(use_recorded) => {
                if self.recorded == Some(!use_recorded) {
                    let local =
                        use_recorded.then(|| (session.local_view(), Input::view(session.debug())));
                    self.recorded = Some(use_recorded);
                    if let Err(error) = self.seek(session, self.tick) {
                        self.recorded = Some(!use_recorded);
                        return Err(error);
                    }
                    if use_recorded {
                        self.local_view = local;
                    } else if let Some((view, input)) = self.local_view.take() {
                        session.apply_view(view);
                        let d = session.debug();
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

    fn export(&mut self, session: &mut S) -> Result<()> {
        let range = self.timeline().ok_or("No rewind history")?.selection;
        let name = format!(
            "{}-rewind-{}-{}-{}.treplay",
            S::NAME.to_ascii_lowercase(),
            env!("CARGO_PKG_VERSION"),
            range[0],
            range[1]
        );
        #[cfg(not(target_os = "android"))]
        let Some(path) = rfd::FileDialog::new()
            .set_title(format!(
                "Export {} rewind recording (contains game data, share privately)",
                S::NAME
            ))
            .add_filter("Tenchu rewind recording", &["treplay"])
            .set_file_name(&name)
            .save_file()
        else {
            return Ok(());
        };
        let report = match &self.report {
            Some(report) => report.clone(),
            None => String::from_utf8(session.report()?).map_err(|e| e.to_string())?,
        };
        let bytes = self.history.export_for(range, report, S::EXECUTABLE)?;
        #[cfg(not(target_os = "android"))]
        crate::storage::atomic_write(&path, &bytes)?;
        #[cfg(target_os = "android")]
        crate::android::export(&name, &bytes)?;
        session.notice(format!(
            "Exported ticks {}–{}. The recording contains game data.",
            range[0], range[1]
        ));
        Ok(())
    }
    fn import(&mut self, session: &mut S) -> Result<()> {
        #[cfg(target_os = "android")]
        {
            let _ = session;
            crate::android::import("recording")
        }
        #[cfg(not(target_os = "android"))]
        {
            let Some(path) = rfd::FileDialog::new()
                .set_title(format!("Open {} rewind recording", S::NAME))
                .add_filter("Tenchu rewind recording", &["treplay"])
                .pick_file()
            else {
                return Ok(());
            };
            self.load(session, &crate::savestate::read(&path)?)
        }
    }
    pub(in crate::window) fn load(&mut self, session: &mut S, bytes: &[u8]) -> Result<()> {
        let (history, report) = History::import_for(bytes, S::EXECUTABLE)?;
        let mut new = Self {
            history,
            report: Some(report),
            recorded: Some(true),
            local_view: self
                .local_view
                .clone()
                .or_else(|| Some((session.local_view(), Input::view(session.debug())))),
            ..Default::default()
        };
        new.seek(session, 0)?;
        *self = new;
        session.reset_input();
        session.notice(format!(
            "Opened {} recording. Press F3 to resume in practice mode.",
            S::NAME
        ));
        Ok(())
    }
}

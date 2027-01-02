use super::*;
use crate::{
    debug::Debug,
    diagnostics,
    rewind::{Snapshot, recording::Input},
    settings::{library::Visual, menu::Item, overlay::Edit},
    window::rewind::native,
};
use serde_json::json;
use tenchu_assets::checkpoint::Capture;

const PAGE: usize = 32768;
#[derive(serde::Serialize, serde::Deserialize)]
struct Appearance(#[serde(with = "crate::savestate::json")] Visual);

impl native::Target for Session {
    const EXECUTABLE: &'static str = tenchu_taizen::EXECUTABLE;
    const NAME: &'static str = "Taizen";
    type View = Visual;
    fn local_view(&self) -> Visual {
        Visual::capture(&self.settings)
    }
    fn apply_view(&mut self, view: Visual) {
        view.apply(&mut self.settings);
    }
    fn settings(&mut self) -> &mut Settings {
        &mut self.settings
    }
    fn debug(&mut self) -> &mut Debug {
        &mut self.debug
    }
    fn report(&self) -> Result<Vec<u8>> {
        self.report()
    }
    fn resume(&mut self) {
        self.close_tools();
        self.paused = false;
    }
    fn notice(&mut self, text: String) {
        self.notify(text);
    }
    fn reset_input(&mut self) {
        self.controls.clear();
    }
    fn restore_frame(&mut self, snapshot: &Snapshot, recorded: bool, imported: bool) -> Result<()> {
        let bytes = snapshot.bytes()?;
        let (mut header, bytes) = postcard::take_from_bytes::<tenchu_taizen::Checkpoint>(&bytes)
            .map_err(|e| e.to_string())?;
        let ((mission, rules, visual, tags, world), mut bytes) = postcard::take_from_bytes::<(
            Option<u8>,
            tenchu_taizen::practice::Practice,
            Appearance,
            tenchu_taizen::render::Tags,
            super::effects::World,
        )>(bytes)
        .map_err(|e| e.to_string())?;
        let mut pages = Vec::new();
        while !bytes.is_empty() {
            let (page, rest) =
                postcard::take_from_bytes::<&[u8]>(bytes).map_err(|e| e.to_string())?;
            if page.len() != PAGE || pages.len() >= 1024 {
                return Err("Invalid PSP recording page".into());
            }
            pages.push(page);
            bytes = rest;
        }
        header.load_pages(pages.into_iter())?;
        if self.game.language() == header.language() {
            self.game.restore_frame(header)?;
        } else {
            let mut new =
                Game::restore(self.game.assets().clone(), header, self.campaign_saves()?)?;
            new.set_wardrobe(self.settings.taizen.wardrobe)?;
            self.game = new;
            self.settings.taizen.language = self.game.language();
        }
        self.game.set_tags(tags);
        if recorded {
            let Appearance(mut visual) = visual;
            visual.graphics.validate();
            visual.apply(&mut self.settings);
        }
        if imported {
            self.practice_mission = Some(mission.unwrap_or(0));
        } else {
            self.practice_mission = mission;
        }
        self.world = world;
        self.world.rebind(&self.game);
        self.debug.god_mode = rules.invulnerable;
        self.debug.stealth = rules.hidden;
        self.debug.sight_percent = rules.sight;
        self.settings.keep_enemies_active = rules.active;
        self.media.reset();
        self.paused = true;
        self.update = true;
        self.apply_character()
    }
}
impl Session {
    pub(super) fn report(&self) -> Result<Vec<u8>> {
        let mut report = diagnostics::report(&self.settings, &self.debug, &self.controls);
        report["disc"] =
            json!({"edition":"PSP ULJS-00018","executable_sha256":tenchu_taizen::EXECUTABLE});
        report["game"] = json!({"language":self.game.language(),"frame":self.game.frame(),"practice_mission":self.practice_mission,"playing":self.game.playing(),"actors":self.game.actors().collect::<Vec<_>>()});
        report["runtime"] = json!({"paused":self.paused,"menu_open":self.panel.open,"linked":self.peer.is_some(),"performance":self.performance.diagnostic_snapshot()});
        report["recent_inputs"] = json!(self.recent);
        report["recording_source"] = self.rewind.source_report();
        report["input_encoding"] =
            json!("PSP buttons, analog stick X and Y centred at 128 before each tick.");
        report["notes"][2] =
            json!("Coordinates use PSP floating point world units. Timings are milliseconds.");
        diagnostics::finish(report, &self.settings, self.store.path.parent())
    }
    pub(super) fn save_common(&self) -> Result<()> {
        if let Some(view) = self.rewind.viewer_settings() {
            let mut settings = self.settings.clone();
            view.apply(&mut settings);
            self.store.write(&settings)
        } else {
            self.store.write(&self.settings)
        }
    }
    pub(super) fn clear_history(&mut self) {
        if let Some(view) = self.rewind.viewer_settings() {
            view.apply(&mut self.settings);
        }
        self.rewind = Default::default();
        self.rewind.sync(&mut self.debug);
    }
    pub(super) fn branch_rewind(&mut self) -> Result<()> {
        let local = self.rewind.viewer_settings().cloned();
        self.rewind.branch()?;
        if let Some(view) = local {
            view.apply(&mut self.settings);
        }
        self.rewind.sync(&mut self.debug);
        Ok(())
    }
    pub(super) fn rewind_action(&mut self, edit: Edit) -> Result<()> {
        if self.peer.is_some() {
            return Err("Rewind is available in solo missions.".into());
        }
        if matches!(edit, Edit::ResumeRewind) {
            self.pause(false);
            return Ok(());
        }
        let mut r = std::mem::take(&mut self.rewind);
        let close = matches!(
            edit,
            Edit::Change(Item::Rewind, _) | Edit::PlayRewindForward | Edit::ImportRewind
        );
        let result = r.action(self, edit);
        if result.is_err() {
            r.stop();
        } else if close && r.preview {
            self.close_tools();
        }
        r.sync(&mut self.debug);
        self.rewind = r;
        result
    }
    pub(super) fn preview(&mut self, elapsed: Duration) {
        if self.rewind.playing && !self.tools_open() {
            let mut r = std::mem::take(&mut self.rewind);
            if let Err(error) = r.advance(self, elapsed) {
                r.stop();
                self.notify(error);
            }
            r.sync(&mut self.debug);
            self.rewind = r;
        }
    }
    pub(super) fn record(&mut self) {
        let seconds = self.settings.rewind_seconds;
        if seconds == 0 || self.peer.is_some() || !self.game.playing() {
            if !self.rewind.history.entries.is_empty() {
                self.clear_history();
            }
            return;
        }
        if !self.game.mission_active()
            || self.media.frame().is_some()
            || self.game.save_request().is_some()
        {
            return;
        }
        let now = Instant::now();
        let rules = self.rules();
        let r = &mut self.rewind;
        let record = || -> Result<()> {
            let capture = &mut r.history.recorder;
            capture.begin();
            capture.value(&self.game.header()?)?;
            capture.value(&(
                self.practice_mission,
                rules,
                Appearance(Visual::capture(&self.settings)),
                self.game.tags(),
                &self.world,
            ))?;
            for page in self.game.mission_memory().chunks(PAGE) {
                capture.page_bytes(page)?;
            }
            let point = capture.finish()?;
            r.tick += 1;
            r.history
                .push(r.tick, seconds, point, Some(Input::view(&self.debug)))
        };
        if let Err(e) = record() {
            self.clear_history();
            self.settings.rewind_seconds = 0;
            self.notify(format!("Rewind disabled. {e}"));
        } else {
            self.rewind.sync(&mut self.debug);
        }
        self.cpu.rewind += now.elapsed().as_secs_f32() * 1000.;
    }
}

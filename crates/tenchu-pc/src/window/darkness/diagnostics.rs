use super::*;
use crate::diagnostics::{self, Recent, Save};
use serde_json::json;
use tenchu_rfd::{Pad, State};

#[derive(Clone, serde::Serialize)]
struct Input {
    tick_before: u32,
    rng: u32,
    mode: u32,
    phase: u32,
    pads: [Option<Pad>; 4],
    players: [([f32; 3], f32, i32); 2],
}

#[derive(Default)]
pub(super) struct Reports {
    recent: Recent<Input>,
    pub(super) requested: bool,
    pub(super) dialog: Save,
}

impl Reports {
    pub(super) fn record(&mut self, state: &State, pads: [Option<Pad>; 4]) {
        self.recent.push(
            state.stage as u64,
            u64::from(state.total),
            Input {
                tick_before: state.total,
                rng: state.rng,
                mode: state.mode,
                phase: state.phase,
                pads,
                players: std::array::from_fn(|i| {
                    let p = &state.players[i];
                    (p.position, p.health, p.action)
                }),
            },
        );
    }
    pub(super) fn reset(&mut self) {
        self.recent = Recent::default();
    }
}

impl Session {
    pub(super) fn crash_frame(&self, renderer: impl FnOnce() -> serde_json::Value) {
        let state = self.game.state();
        diagnostics::crash::frame(
            (
                "tenchu-rfd",
                state.stage,
                state.mode,
                self.paused,
                self.panel.open,
                self.launcher,
            ),
            u64::from(state.total),
            &self.settings,
            &self.store.path,
            || {
                (
                    json!({"engine":"tenchu-rfd","renderer":renderer(),
                    "game":{"state":state},
                    "runtime":{"menu_open":self.panel.open,"paused":self.paused,"focused":self.focused,"fps":self.fps,
                        "launcher":self.launcher,"practice":self.quick.practicing,"online":self.multiplayer.active()}}),
                    self.reports.recent.clone(),
                )
            },
        );
    }
    pub(super) fn diagnostic_report(&self, renderer: Option<serde_json::Value>) -> Result<Vec<u8>> {
        let mut report = diagnostics::report(&self.settings, &self.debug, &self.controls);
        report["engine"] = json!("tenchu-rfd");
        report["disc"] = json!({"edition": "Xbox", "executable_sha256": self.game.executable_sha256(),
                   "game_data_sha256": tenchu_assets::darkness::GAME_DATA_SHA256});
        report["notes"][2] = json!(
            "Positions use the original floating point world coordinates. Timings are in milliseconds."
        );
        report["input_encoding"] = json!(
            "Four Xbox ports in order. Disconnected ports are null. Buttons from bit 0 to bit 15 are Up, Down, Left, Right, Start, Back, Left stick, Right stick, A, B, X, Y, Black, White, LT and RT. Stick axes are signed 16-bit with positive right and up. Each player entry gives position, health and action before the tick."
        );
        report["game"] = json!({
            "state": self.game.state(), "actors": self.game.actors(),
            "detections": self.game.actors().iter().filter_map(|a|
                self.game.detections(a.slot).map(|counts| (a.slot, counts))
            ).collect::<Vec<_>>(),
        });
        report["runtime"] = json!({
            "menu_open": self.panel.open, "launcher": self.launcher, "practice": self.quick.practicing,
            "randomizer_open": self.randomizer.open(), "paused": self.paused,
            "focused": self.focused, "death_hold": self.holding_death(),
            "audio_active": self.audio.is_some(), "fps": self.fps,
            "performance": self.performance.diagnostic_snapshot(),
        });
        report["randomizer"] = json!(self.randomizer.run());
        report["effective_graphics"] = json!(self.settings.rendering().graphics);
        report["recent_inputs"] = json!(self.reports.recent);
        if let Some(renderer) = renderer {
            report["renderer"] = renderer;
        }
        diagnostics::finish(report, &self.settings, self.store.path.parent())
    }
    pub(super) fn save_diagnostics(&mut self, renderer: serde_json::Value) {
        match self.diagnostic_report(Some(renderer)) {
            Ok(bytes) => {
                let state = self.game.state();
                let name = format!(
                    "tenchu-report-{}-rfd-s{}-tick{}.json",
                    env!("CARGO_PKG_VERSION"),
                    state.stage,
                    state.total
                );
                self.reports.dialog.start(name, bytes);
                self.reset_input();
            }
            Err(error) => self.notice(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::overlay::Edit;
    use tenchu_rfd::{campaign::Mission, fixtures::wait_for_mission};

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn report_tracks_both_ports_and_redacts_user_paths() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = Settings::default();
        session.settings.model_directory = "/private/rfd-test/models".into();
        let mission = Mission::default();
        session.game.start_mission(mission)?;
        wait_for_mission(&mut session.game, mission)?;
        let second = Pad {
            buttons: Pad::LEFT_TRIGGER,
            right: [-1400, 123],
            ..Pad::default()
        };
        let pads = [Some(Pad::default()), None, Some(second), None];
        let before = session.game.state().total;
        session.reports.record(session.game.state(), pads);
        session.game.tick(pads)?;
        session.edit(Edit::Diagnostics);
        assert!(session.reports.requested);
        let bytes = session.diagnostic_report(None)?;
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(!text.contains("rfd-test") && !text.contains(&*path.to_string_lossy()));
        let report = diagnostics::decode(&bytes)?;
        assert_eq!(
            report["disc"]["executable_sha256"],
            session.game.executable_sha256()
        );
        assert_eq!(
            report["disc"]["game_data_sha256"],
            tenchu_assets::darkness::GAME_DATA_SHA256
        );
        let input = &report["recent_inputs"]["inputs"][0];
        assert_eq!(input["tick_before"], before);
        assert_eq!(input["pads"], json!(pads));
        assert_eq!(report["game"]["state"]["total"], before + 1);
        assert_eq!(
            report["game"]["actors"].as_array().unwrap().len(),
            session.game.actors().len()
        );
        assert!(session.game.state().playing());
        session.settings.rewind_seconds = 5;
        let mut live = CpuFrame::default();
        session.update(session.last + Duration::from_millis(50), &mut live)?;
        assert!(live.gameplay && live.rewind > 0.);
        session.settings.pause_in_menu = true;
        session.toggle();
        let mut menu = CpuFrame::default();
        session.update(session.last + Duration::from_millis(50), &mut menu)?;
        assert!(!menu.gameplay);
        assert_eq!(menu.rewind, 0.);
        Ok(())
    }
}

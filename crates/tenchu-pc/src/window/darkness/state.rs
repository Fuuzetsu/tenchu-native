//! RFD slots follow the active campaign. Loading replaces the live session
//! without committing an Xbox save or changing presentation preferences.
use super::*;
use crate::{
    campaign_saves,
    randomizer::Run,
    rewind::{Recorder, Snapshot},
    savestate,
};
use tenchu_assets::checkpoint::Capture;

#[derive(serde::Deserialize)]
pub(super) struct State {
    game: tenchu_rfd::checkpoint::Snapshot,
    #[serde(with = "crate::savestate::json")]
    preferences: Settings,
    session: Playback,
    environment: weather::Environment,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Playback {
    practice: practice::Practice,
    practicing: bool,
    run: Option<Run>,
    orbit: crate::navigation::Orbit,
    god_mode: bool,
    stealth: bool,
    armor: bool,
    sight: u16,
    actors_edited: bool,
}

fn path(slot: u8) -> Result<PathBuf> {
    if slot >= 5 {
        return Err("Invalid RFD state slot".into());
    }
    Ok(
        campaign_saves::state_directory(campaign_saves::Game::Darkness)?
            .join(format!("rfd-slot-{}.tstate", slot + 1)),
    )
}

fn restore_settings(current: &mut Settings, saved: Settings) {
    // Keep the active machine's bindings, device choices and graphics.
    current.wait_after_death = saved.wait_after_death;
    current.live_death_scene = saved.live_death_scene;
    current.navigation = saved.navigation;
    current.cutscene_speed = saved.cutscene_speed;
    current.experiment = saved.experiment;
    current.keep_enemies_active = saved.keep_enemies_active;
    current.sight_percent = saved.sight_percent;
    current.rfd_strict_corpse_sight = saved.rfd_strict_corpse_sight;
    current.rfd_attack_assist = saved.rfd_attack_assist;
    current.rfd_multi_target_attacks = saved.rfd_multi_target_attacks;
    current.rfd_independent_attacks = saved.rfd_independent_attacks;
    current.rfd_quick_shuriken_dodge = saved.rfd_quick_shuriken_dodge;
    current.rfd_behavior = saved.rfd_behavior;
    current.rfd_reinforcement_limit = saved.rfd_reinforcement_limit;
    current.rfd_reinforcement_call = saved.rfd_reinforcement_call;
    current.rfd_damage_escalation = saved.rfd_damage_escalation;
    current.rfd_walking = saved.rfd_walking;
    current.rfd_back_special = saved.rfd_back_special;
    current.rfd_camera_relative = saved.rfd_camera_relative;
    current.rfd_align_aim = saved.rfd_align_aim;
    current.rfd_circle_action = saved.rfd_circle_action;
    current.rfd_guard_controls = saved.rfd_guard_controls;
    current.rfd_guard_draw = saved.rfd_guard_draw;
    current.rfd_unarmed_guard = saved.rfd_unarmed_guard;
    current.rfd_executions = saved.rfd_executions;
    current.rfd_execution_animations = saved.rfd_execution_animations;
    current.rfd_dismemberment = saved.rfd_dismemberment;
    current.rfd_bleeding = saved.rfd_bleeding;
    current.rfd_sheathing = saved.rfd_sheathing;
    current.rfd_death_chance = saved.rfd_death_chance;
    current.rfd_stealth_heads = saved.rfd_stealth_heads;
    current.rfd_bodies = saved.rfd_bodies;
    current.rfd_movesets = saved.rfd_movesets;
    current.rfd_styles = saved.rfd_styles;
    current.rfd_weapons = saved.rfd_weapons;
    current.rfd_voices = saved.rfd_voices;
    current.rfd_subtitles = saved.rfd_subtitles;
}

impl Session {
    pub(super) fn checkpoint(&mut self, out: &mut Recorder) -> Result<Snapshot> {
        out.begin();
        self.game.capture(out)?;
        out.shared(&serde_json::to_string(&self.settings).map_err(|e| e.to_string())?)?;
        out.value(&Playback {
            practice: self.practice.clone(),
            practicing: self.quick.practicing,
            run: self.randomizer.run().cloned(),
            orbit: self.inspection.play_orbit.clone(),
            god_mode: self.debug.god_mode,
            stealth: self.debug.stealth,
            armor: self.debug.armor,
            sight: self.debug.sight_percent,
            actors_edited: self.debug.actors_edited,
        })?;
        self.environment.capture(out)?;
        out.finish()
    }
    pub(super) fn restore_state(&mut self, state: State, recorded: Option<bool>) -> Result<()> {
        state.game.validate()?;
        let playback = state.session;
        if playback.run.as_ref() != self.randomizer.run() {
            if let Some(run) = playback.run {
                self.start_roll(run)?;
            } else {
                self.end_randomizer();
            }
        }
        self.stop_preview();
        self.game.restore(state.game)?;
        self.game.set_extra_voices(self.settings.rfd_extra_voices);
        self.reports.reset();
        if recorded == Some(true) {
            self.settings.graphics = state.preferences.graphics.clone();
            self.settings.retro = state.preferences.retro;
        }
        restore_settings(&mut self.settings, state.preferences);
        self.practice = playback.practice;
        self.quick.practicing = playback.practicing;
        self.debug.return_camera();
        self.debug.god_mode = playback.god_mode;
        self.debug.stealth = playback.stealth;
        self.debug.armor = playback.armor;
        self.debug.sight_percent = playback.sight;
        self.debug.actors_edited = playback.actors_edited;
        self.debug.pending_items.fill(None);
        self.practice.refresh(&self.game, &mut self.debug);
        self.environment = state.environment;
        self.inspection = Default::default();
        self.inspection.play_orbit = playback.orbit;
        self.reset_drawing = true;
        self.launcher = false;
        self.paused = true;
        self.step = false;
        if recorded.is_none() {
            self.clear_history();
            if self.panel.open {
                self.toggle();
            } else {
                self.reset_input();
            }
        }
        Ok(())
    }
    fn save_state(&mut self, path: &Path) -> Result<()> {
        let bytes = self.checkpoint(&mut Recorder::default())?.bytes()?;
        storage::atomic_write(path, &savestate::encode_payload(&bytes)?)
    }
    fn load_state(&mut self, path: &Path) -> Result<()> {
        let state = savestate::decode(&savestate::read(path)?)?;
        self.restore_state(state, None)
    }
    pub(super) fn state_action(&mut self, save: bool) {
        let slot = self.debug.state_slot;
        let result = path(slot).and_then(|p| {
            if save {
                self.save_state(&p)
            } else {
                self.load_state(&p)
            }
        });
        self.reset_input();
        self.notice(match result {
            Ok(()) if save => format!("Saved RFD state in slot {}.", slot + 1),
            Ok(()) => format!("Loaded RFD slot {}. Press F3 to resume.", slot + 1),
            Err(e) => e,
        });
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
    fn resume_mid_mission_without_committing_the_campaign() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = Settings::default();
        session.settings.rfd_guard_controls = true;
        session.reset_game(true);
        assert!(!session.game.can_capture());
        let mission = Mission {
            hero: Hero::Ayame,
            stage: 1,
            layout: 0,
            difficulty: 1,
        };
        session.game.start_mission(mission)?;
        fixtures::wait_for_mission(&mut session.game, mission)?;
        session
            .practice
            .sync(&mut session.game, &session.settings, &mut session.debug)?;
        session.tick_environment();
        let at = *session.game.state();
        let save_before = load(&session.save_path)?;
        let file =
            std::env::temp_dir().join(format!("tenchu-rfd-{}-restore.tstate", std::process::id()));
        session.save_state(&file)?;
        let run = |game: &mut Game| -> Result<Vec<_>> {
            let mut ticks = Vec::new();
            for i in 0..60 {
                let pad = Pad {
                    buttons: if i == 15 { Pad::X } else { 0 },
                    left: [0, 26000],
                    ..Default::default()
                };
                game.tick([Some(pad), None, None, None])?;
                ticks.push((
                    *game.state(),
                    game.frame().commands.len(),
                    game.samples().to_vec(),
                ));
            }
            Ok(ticks)
        };
        let expected = run(&mut session.game)?;
        session.settings.rfd_guard_controls = false;
        session.settings.retro = true;
        session.restart(None)?;
        let result = session.load_state(&file);
        std::fs::remove_file(file).map_err(|e| e.to_string())?;
        result?;
        assert!(session.paused && session.quick.practicing);
        assert!(session.settings.retro && session.settings.rfd_guard_controls);
        assert_eq!(*session.game.state(), at);
        assert_eq!(load(&session.save_path)?, save_before);
        assert!(!session.game.take_save_change());
        for (tick, (a, b)) in expected.iter().zip(run(&mut session.game)?).enumerate() {
            assert_eq!(a.0, b.0, "state at tick {tick}");
            assert_eq!(a.1, b.1, "draw commands at tick {tick}");
            assert_eq!(a.2, b.2, "audio at tick {tick}");
        }
        Ok(())
    }
}

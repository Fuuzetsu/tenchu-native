//! A seeded attempt owns a fresh Xbox game. Keep the interrupted game
//! and its presentation state while the user retries or advances.
use super::{
    Debug, Game, Result, Session, Settings, UserFile, inspection::Inspection, practice::Practice,
    weather::Environment,
};
use crate::{
    randomizer::{Catalog, Editor, Event, Plan, Run, Source},
    settings::Experiment,
};

struct Suspended {
    rewind: super::rewind::Rewind,
    game: Game,
    practice: Practice,
    inspection: Inspection,
    environment: Environment,
    debug: Debug,
    paused: bool,
    practicing: bool,
    sight: u16,
    active: bool,
    experiment: Experiment,
}

impl Suspended {
    fn restore_preferences(&self, settings: &mut Settings) {
        settings.sight_percent = self.sight;
        settings.keep_enemies_active = self.active;
        settings.experiment = self.experiment;
    }
}

pub(super) struct Randomizer {
    pub editor: Editor,
    catalog: Catalog,
    active: Option<(Run, Plan)>,
    previous: Option<Box<Suspended>>,
    finished: bool,
}

impl Randomizer {
    pub fn new() -> Result<Self> {
        Ok(Self {
            editor: Editor::for_source(UserFile::DarknessRandomizer.path()?, Source::Darkness),
            catalog: Catalog::darkness(),
            active: None,
            previous: None,
            finished: false,
        })
    }

    pub(super) fn run(&self) -> Option<&Run> {
        self.active.as_ref().map(|(run, _)| run)
    }

    pub fn open(&self) -> bool {
        self.editor.open
    }

    pub(super) fn restore_defaults(&mut self, settings: &mut Settings) {
        if let Some(previous) = &mut self.previous {
            previous.sight = settings.sight_percent;
            previous.active = settings.keep_enemies_active;
            previous.experiment = settings.experiment;
            previous.inspection = Inspection::default();
            previous.environment.poses = Default::default();
            previous
                .practice
                .restore_defaults(&mut previous.game, settings, &mut previous.debug);
        }
        if let Some((run, plan)) = &self.active {
            settings.sight_percent = plan.sight;
            settings.keep_enemies_active = run.document.rules.keep_active;
        }
    }

    pub fn persistent<'a>(&self, settings: &'a Settings) -> std::borrow::Cow<'a, Settings> {
        if let Some(previous) = &self.previous {
            let mut saved = settings.clone();
            previous.restore_preferences(&mut saved);
            std::borrow::Cow::Owned(saved)
        } else {
            std::borrow::Cow::Borrowed(settings)
        }
    }
}

impl Session {
    pub(super) fn toggle_randomizer(&mut self) {
        if self.randomizer.open() {
            self.randomizer.editor.open = false;
            if self.randomizer.finished {
                self.end_randomizer();
            }
        } else {
            self.cast.load(&mut self.panel, true);
            self.randomizer.catalog = self.cast.randomizer_catalog();
            self.randomizer.editor.open = true;
            self.panel.open = false;
            self.panel.campaigns.open = false;
            self.presets.open = false;
            self.controls.close_editor();
            self.launcher = false;
            self.step = false;
        }
        self.reset_input();
    }

    pub(super) fn end_randomizer(&mut self) {
        self.randomizer.editor.open = false;
        self.randomizer.active = None;
        self.randomizer.finished = false;
        if let Some(previous) = self.randomizer.previous.take() {
            self.stop_preview();
            previous.restore_preferences(&mut self.settings);
            self.game = previous.game;
            self.reports.reset();
            self.apply_players();
            self.inspection = previous.inspection;
            self.environment = previous.environment;
            self.debug = previous.debug;
            self.rewind = previous.rewind;
            self.practice = previous.practice;
            self.paused = previous.paused;
            self.quick.practicing = previous.practicing;
            self.reset_drawing = true;
            self.step = false;
            self.reset_input();
        }
    }

    pub(super) fn start_roll(&mut self, run: Run) -> Result<()> {
        self.cast.load(&mut self.panel, true);
        self.randomizer.catalog = self.cast.randomizer_catalog();
        let (plan, mission, rules) = run.darkness(&self.randomizer.catalog)?;
        let mut game = self.title_game(None)?;
        game.start_challenge(mission, rules)?;
        self.cast
            .dress_patrols(&mut game, &run.darkness_bodies(&self.randomizer.catalog))?;
        self.stop_preview();
        let old = std::mem::replace(&mut self.game, game);
        if self.randomizer.previous.is_none() {
            self.randomizer.previous = Some(Box::new(Suspended {
                game: old,
                rewind: std::mem::take(&mut self.rewind),
                debug: std::mem::take(&mut self.debug),
                practice: std::mem::take(&mut self.practice),
                inspection: std::mem::take(&mut self.inspection),
                environment: std::mem::take(&mut self.environment),
                paused: self.paused,
                practicing: self.quick.practicing,
                sight: self.settings.sight_percent,
                active: self.settings.keep_enemies_active,
                experiment: self.settings.experiment,
            }));
        }
        self.settings.sight_percent = plan.sight;
        self.settings.keep_enemies_active = run.document.rules.keep_active;
        self.settings.experiment = Experiment::default();
        self.reset_game(true);
        self.randomizer.editor.started(&run);
        self.randomizer.active = Some((run, plan));
        self.randomizer.finished = false;
        self.panel.open = false;
        Ok(())
    }

    pub(super) fn offer_next_roll(&mut self) -> bool {
        let state = self.game.state();
        if self.randomizer.active.is_some()
            && (matches!(state.mode, 8 | 9) || state.mode == 1 && state.title_phase == 1)
        {
            self.randomizer.finished = true;
            self.randomizer.editor.open = true;
            self.reset_input();
            return true;
        }
        false
    }

    pub(super) fn show_randomizer(&mut self, ctx: &egui::Context) {
        let state = &mut self.randomizer;
        let active = state.active.as_ref().map(|(run, plan)| (run, plan));
        match state.editor.show(ctx, Some(&state.catalog), active, true) {
            Some(Event::Start(run)) => {
                if let Err(error) = self.start_roll(*run) {
                    self.randomizer.editor.notice = error;
                    self.randomizer.editor.open = true;
                }
            }
            Some(Event::End) => self.end_randomizer(),
            None if !state.open() => {
                if state.finished {
                    self.end_randomizer();
                }
                self.reset_input();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::randomizer::{Document, Enemies, Player, Range};
    use tenchu_rfd::{campaign::Mission, fixtures::wait_for_mission};

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn seeded_retry_and_resume_restore_the_interrupted_session() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut s = Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        let root = std::env::temp_dir().join(format!("rfd-seed-{}", std::process::id()));
        let prefs = root.join("run.json");
        s.randomizer.editor = Editor::for_source(prefs.clone(), Source::Darkness);
        let original_mission = Mission::default();
        s.game.start_mission(original_mission)?;
        wait_for_mission(&mut s.game, original_mission)?;
        let original = *s.game.state();
        let original_actors = s.game.actors().to_vec();
        let normal_save = s.game.save().map(<[u8]>::to_vec);
        s.paused = true;
        s.settings.sight_percent = 75;
        s.settings.keep_enemies_active = false;
        s.settings.experiment.remember = true;
        s.settings.experiment.god_mode = true;
        s.keyboard(winit::keyboard::KeyCode::F7, true, false);
        assert!(s.randomizer.open());

        let mut run = Run::new(Document::for_source(Source::Darkness));
        let r = &mut run.document.rules;
        r.player = Player::Chosen;
        r.layout = 1;
        r.health = Some(Range::new(142, 142));
        r.enemies = Enemies::Uniform;
        r.keep_active = true;
        r.sight = Range::new(50, 50);
        r.enemy_health = Range::new(175, 175);
        r.item_types = Range::new(6, 6);
        r.item_count = Range::new(13, 13);
        r.enemy_pool.blocked = s
            .randomizer
            .catalog
            .actors
            .iter()
            .filter(|a| a.enemy && a.id != "rfd:guard:47")
            .map(|a| a.id.clone())
            .collect();
        s.start_roll(run.clone())?;
        assert!(!s.randomizer.open() && s.quick.practicing && !s.paused);
        assert!(!s.debug.god_mode);
        let saved = s.randomizer.persistent(&s.settings);
        assert!(
            saved.experiment.god_mode && !saved.keep_enemies_active && saved.sight_percent == 75
        );
        assert_eq!(s.debug.sight_percent, 50);
        wait_for_mission(&mut s.game, original_mission)?;
        let state = *s.game.state();
        let guards = s.game.actors().to_vec();
        assert_eq!(state.players[0].maximum, 142.);
        assert_eq!(
            state.players[0].items.iter().filter(|&&n| n == 13).count(),
            6
        );
        assert!(guards.iter().filter(|a| a.id == 24).count() > 10);
        assert!(guards.iter().any(|a| a.id == 58));
        assert_eq!(
            Editor::for_source(prefs, Source::Darkness).current.as_ref(),
            Some(&run)
        );
        s.start_roll(run.clone())?;
        wait_for_mission(&mut s.game, original_mission)?;
        assert_eq!(s.game.state(), &state);
        assert_eq!(s.game.actors(), guards);
        s.start_roll(run.next()?)?;
        assert_ne!(
            s.game.challenge().unwrap().seed,
            run.plan(&s.randomizer.catalog)?.seed
        );
        s.end_randomizer();
        assert_eq!(s.game.state(), &original);
        assert_eq!(s.game.actors(), original_actors);
        assert_eq!(s.game.save(), normal_save.as_deref());
        assert!(s.paused && !s.quick.practicing);
        assert!(s.settings.experiment.god_mode && !s.settings.keep_enemies_active);
        assert_eq!(s.settings.sight_percent, 75);
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}

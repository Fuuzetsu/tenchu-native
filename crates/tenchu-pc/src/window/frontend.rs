use super::*;
use crate::frontend::{Event, Page};
use tenchu_assets::frontend::Movie;

impl Application {
    pub(super) fn select_campaign(&mut self, id: u64) -> Result<()> {
        self.enter_campaign_title(Some(id))
    }

    pub(super) fn go_to_title(&mut self, target: crate::settings::runtime::Runtime) -> Result<()> {
        if self.multiplayer.client.is_some() {
            return Err("Leave the network room before changing games.".into());
        }
        if target == crate::settings::runtime::Runtime::Gaisen {
            return self.enter_campaign_title(None);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.switch_title = Some(target.destination());
            Ok(())
        }
        #[cfg(target_arch = "wasm32")]
        Err("Only Shinobi Gaisen is available in the browser.".into())
    }

    fn enter_campaign_title(&mut self, id: Option<u64>) -> Result<()> {
        if self.studio_previous.is_some() {
            return Err("Return from Level Studio before switching campaigns".into());
        }
        if self.demo.is_some() || self.benchmarks.run.is_some() {
            return Err("Finish the demo or benchmark before switching campaigns".into());
        }
        #[cfg(target_arch = "wasm32")]
        if crate::web::savestate::busy() {
            return Err("Wait for the savestate operation to finish".into());
        }
        self.save();
        let storage = if let Some(id) = id {
            Storage::at(self.menu.campaigns.path(id)?)
        } else {
            Storage::new()?
        };
        let saved = storage.load()?;
        let mut campaign = Campaign::new(&self.assets, self.campaign.options, saved)?;
        if let Some(save) = &campaign.saved {
            campaign.progress = save.progress.clone();
            campaign.seed = save.seed;
        }
        let mut frontend = crate::frontend::Frontend::new(
            &self.assets,
            &self.disc,
            &campaign,
            self.settings.frontend.clone(),
        )?;
        frontend.enter_title(&self.assets)?;
        let debug = crate::debug::Debug::new(&campaign.game)?;
        if let Some(id) = id {
            self.menu.campaigns.activate(id)?;
        }
        self.finish_recording();
        self.clear_rewind();
        campaign.frontend = true;
        campaign.quick_launcher = false;
        campaign.screen = Screen::Frontend;
        self.campaign = campaign;
        self.storage = storage;
        self.debug = debug;
        self.frontend = Some(frontend);
        self.trial.open = false;
        self.trial.preview = false;
        self.trial_previous = None;
        self.randomizer.open = false;
        self.tenchu2.open = false;
        self.presets.open = false;
        self.controls.close_editor();
        self.menu.open = false;
        self.controls.clear();
        self.paused = false;
        self.faulted = false;
        self.fault = None;
        self.sync_pause();
        self.update_view();
        Ok(())
    }
    #[cfg(target_arch = "wasm32")]
    pub(super) fn browser_ready(&mut self) -> bool {
        match crate::web::mission_ready(self.campaign.options.language.unwrap_or_default()) {
            Ok(true) => return true,
            Ok(false) => crate::web::status(
                "Preparing the campaign in the background — please stay in the menu a moment",
            ),
            Err(error) => self.pause_error(error),
        }
        false
    }
    pub(super) fn frontend_visible(&self) -> bool {
        !self.trial.open
            && self.frontend.is_some()
            && matches!(
                self.campaign.screen,
                Screen::Frontend
                    | Screen::Ending(_)
                    | Screen::Inventory(_)
                    | Screen::Results(_)
                    | Screen::GameOver
            )
    }

    pub(super) fn open_title(&mut self) {
        self.clear_rewind();
        if self.frontend.is_none() {
            match crate::frontend::Frontend::new(
                &self.assets,
                &self.disc,
                &self.campaign,
                self.settings.frontend.clone(),
            ) {
                Ok(frontend) => self.frontend = Some(frontend),
                Err(error) => {
                    self.pause_error(error);
                    return;
                }
            }
        }
        let frontend = self.frontend.as_mut().unwrap();
        self.campaign.frontend = true;
        self.campaign.screen = Screen::Frontend;
        self.campaign.patrols = None;
        self.campaign.quick_launcher = false;
        if let Err(error) = frontend
            .language(
                &self.assets,
                self.campaign.options.language.unwrap_or_default(),
            )
            .and_then(|_| frontend.enter_title(&self.assets))
        {
            self.pause_error(error);
            return;
        }
        self.paused = false;
        self.faulted = false;
        self.fault = None;
        self.sync_pause();
        self.update_view();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn switch_from_gaisen(&mut self, game: crate::startup::Destination) {
        if game == crate::startup::Destination::Tenchu2 {
            self.tenchu2_action(crate::tenchu2::menu::Event::Title);
        } else {
            self.switch_title = Some(game);
        }
    }

    pub(super) fn frontend_action(&mut self, action: Action) {
        if self.multiplayer.client.is_some() {
            self.multiplayer.open = true;
            self.update_view();
            return;
        }
        if self.demo.is_some() || self.tenchu2.open {
            return;
        }
        if matches!(self.campaign.screen, Screen::Results(_) | Screen::GameOver) {
            if self.frontend.as_ref().is_some_and(|f| f.ready()) {
                self.action(action);
            }
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(action, Action::Left | Action::Right)
            && self
                .frontend
                .as_ref()
                .is_some_and(|f| f.page == Page::Title)
        {
            self.switch_from_gaisen(
                crate::startup::Destination::Gaisen.adjacent(matches!(action, Action::Right)),
            );
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if matches!(action, Action::Confirm | Action::Start)
            && self
                .frontend
                .as_ref()
                .is_some_and(|f| matches!(f.page, Page::Character | Page::Missions))
            && !self.browser_ready()
        {
            return;
        }
        if let Some(frontend) = &mut self.frontend
            && let Err(error) = frontend.action(action, &mut self.campaign, &self.assets)
        {
            self.pause_error(error);
        }
    }

    pub(super) fn start_ending(&mut self, events: &ActiveEventLoop) {
        if matches!(self.campaign.screen, Screen::Results(_))
            && let Some(frontend) = &mut self.frontend
            && frontend.page != Page::Results
        {
            if let Err(error) = frontend.enter_results(&self.assets, &self.campaign) {
                self.pause_error(error);
            }
            self.frontend_events(events);
        }
        if matches!(self.campaign.screen, Screen::Ending(_))
            && self.frontend.as_ref().is_some_and(|f| {
                !matches!(
                    f.page,
                    Page::Movie(Movie::Rikimaru | Movie::Ayame | Movie::Credits)
                )
            })
        {
            let frontend = self.frontend.as_mut().unwrap();
            let movie = if self.campaign.options.character == 0 {
                Movie::Rikimaru
            } else {
                Movie::Ayame
            };
            if let Err(error) = frontend
                .language(
                    &self.assets,
                    self.campaign.options.language.unwrap_or_default(),
                )
                .and_then(|_| frontend.play_movie(movie, &self.assets))
            {
                self.pause_error(error);
            }
            self.frontend_events(events);
        }
    }

    pub(super) fn start_mission(&mut self) {
        if !matches!(self.campaign.screen, Screen::Inventory(_)) {
            return;
        }
        if self.settings.mission_hints
            && let Some(frontend) = &mut self.frontend
            && frontend.page == Page::Shop
        {
            match frontend.enter_mission_hint(&self.campaign, &self.assets) {
                Ok(()) => {
                    self.controls.clear();
                    return;
                }
                Err(error) => eprintln!("Skipping unavailable mission hints: {error}"),
            }
        }
        self.action(Action::Confirm);
    }

    pub(super) fn frontend_events(&mut self, events: &ActiveEventLoop) {
        if self.multiplayer.client.is_some() {
            if let Some(frontend) = &mut self.frontend {
                frontend.events.clear();
            }
            return;
        }
        let Some(frontend) = &mut self.frontend else {
            return;
        };
        let pending = std::mem::take(&mut frontend.events);
        for event in pending {
            match event {
                Event::CampaignSaves => {
                    self.menu.open = true;
                    if let Err(error) = self
                        .menu
                        .campaigns
                        .open(crate::campaign_saves::Game::Tenchu1)
                    {
                        self.menu.notice = error;
                    }
                    self.controls.clear();
                    self.sync_pause();
                }
                #[cfg(not(target_arch = "wasm32"))]
                Event::SwitchTitle(title) => self.switch_from_gaisen(title),
                Event::Quit => events.exit(),
                Event::TrialEditor => self.open_trial(),
                Event::QuickLauncher => {
                    self.finish_recording();
                    self.campaign.quick_launcher = true;
                    self.campaign.screen = Screen::Launcher;
                    self.campaign.cursor = usize::from(self.campaign.saved.is_none());
                    if let Some(audio) = &mut self.audio {
                        audio.screen(&self.campaign.screen);
                    }
                    self.paused = false;
                    self.sync_pause();
                    self.update_view();
                }
                Event::Launch(source) => {
                    self.campaign.patrols = match source
                        .map(|edition| self.storage.load_patrols(edition))
                        .transpose()
                    {
                        Ok(patrols) => patrols,
                        Err(error) => {
                            self.frontend.as_mut().unwrap().notice = error;
                            continue;
                        }
                    };
                    if source.is_some() {
                        self.campaign.save_request = None;
                    }
                    self.campaign.quick_launcher = false;
                    self.campaign.inventory();
                    self.save();
                    if let Some(audio) = &mut self.audio {
                        audio.screen(&self.campaign.screen);
                    }
                    if let Err(error) =
                        self.frontend
                            .as_mut()
                            .unwrap()
                            .prepare(&self.campaign, &self.assets, true)
                    {
                        self.pause_error(error);
                    }
                    self.sync_pause();
                    self.update_view();
                }
                Event::StartMission => self.start_mission(),
                Event::CancelPreparation => self.action(Action::Back),
                Event::Results => {
                    if let Screen::Ending(results) =
                        std::mem::replace(&mut self.campaign.screen, Screen::Frontend)
                    {
                        self.campaign.screen = Screen::Results(results);
                    }
                    self.update_view();
                }
                Event::Preferences => {
                    self.settings.frontend = self.frontend.as_ref().unwrap().preferences.clone();
                    if !self.settings.frontend.rumble {
                        self.controls.stop_rumble();
                    }
                    if let Some(audio) = &mut self.audio {
                        audio.preferences(&self.settings.frontend);
                    }
                    if let Err(error) = self.settings_store.write(&self.settings) {
                        self.frontend.as_mut().unwrap().notice = error;
                    }
                    self.campaign.checkpoint(self.campaign.options);
                    self.save();
                }
                Event::Save => {
                    self.campaign.checkpoint(self.campaign.options);
                    if let Some(save) = self.campaign.save_request.take() {
                        match self.storage.write(&save) {
                            Ok(()) => {
                                self.campaign.saved = Some(save);
                                self.frontend.as_mut().unwrap().notice = "Campaign saved".into();
                            }
                            Err(error) => self.frontend.as_mut().unwrap().notice = error,
                        }
                    }
                }
                Event::Load => match self.storage.load() {
                    Ok(Some(save)) => {
                        self.campaign.progress = save.progress.clone();
                        self.campaign.seed = save.seed;
                        self.campaign.options.difficulty = save.selection.difficulty;
                        self.campaign.options.language = Some(save.selection.language);
                        self.campaign.saved = Some(save);
                        let frontend = self.frontend.as_mut().unwrap();
                        frontend.notice = match frontend.language(
                            &self.assets,
                            self.campaign.options.language.unwrap_or_default(),
                        ) {
                            Ok(()) => "Campaign loaded".into(),
                            Err(error) => error,
                        };
                    }
                    Ok(None) => {
                        self.frontend.as_mut().unwrap().notice = "No saved campaign yet".into()
                    }
                    Err(error) => self.frontend.as_mut().unwrap().notice = error,
                },
                event => {
                    if let Some(audio) = &mut self.audio {
                        audio.frontend(event);
                    }
                }
            }
        }
    }
}

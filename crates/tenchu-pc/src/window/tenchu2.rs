use super::*;
use crate::tenchu2::menu::{Event, Game as LauncherGame};
#[cfg(not(target_arch = "wasm32"))]
mod darkness;
mod theme;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use native::Native;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::network;

#[cfg(not(target_arch = "wasm32"))]
pub(super) enum Entry {
    Darkness {
        mission: Arc<tenchu_assets::stage::MissionAssets>,
        hero: usize,
        music: crate::tenchu2::Music,
    },
    Mission,
    Selection,
    Title,
}

impl Application {
    pub(super) fn tenchu2_action(&mut self, event: Event) {
        #[cfg(not(target_arch = "wasm32"))]
        let stage_action = matches!(event, Event::Darkness(_));
        if let Err(error) = self.apply_tenchu2(event) {
            #[cfg(not(target_arch = "wasm32"))]
            if stage_action {
                self.tenchu2.darkness.notice = error;
            } else {
                self.tenchu2.notice = error;
                self.tenchu2.open = true;
            }
            #[cfg(target_arch = "wasm32")]
            {
                self.tenchu2.notice = error;
            }
        }
        self.sync_pause();
        self.update_view();
    }

    pub(super) fn apply_tenchu2(&mut self, event: Event) -> Result<()> {
        match event {
            #[cfg(not(target_arch = "wasm32"))]
            Event::Darkness(action) => return self.darkness_action(action),
            #[cfg(not(target_arch = "wasm32"))]
            Event::SwitchTitle(game) => self.switch_title = Some(game),
            Event::ImportTheme => self.import_sandbox_theme_file()?,
            Event::RemoveTheme => self
                .tenchu2
                .set_theme(Default::default(), self.tenchu2.music)?,
            Event::ThemeEnabled(enabled) => {
                let mut theme = self.tenchu2.theme.clone();
                theme.enabled = enabled;
                self.tenchu2.set_theme(theme, self.tenchu2.music)?;
            }
            Event::ThemeFallback(music) => {
                self.tenchu2.set_theme(self.tenchu2.theme.clone(), music)?
            }
            Event::Quick => {
                if let Some(frontend) = &mut self.frontend {
                    frontend.leave();
                }
                self.campaign.screen = Screen::Launcher;
                self.campaign.quick_launcher = true;
                self.campaign.cursor = 1;
                self.tenchu2.open = false;
                self.randomizer.open = false;
                self.menu.open = false;
                self.paused = false;
                if let Some(audio) = &mut self.audio {
                    audio.screen(&self.campaign.screen);
                }
            }
            Event::Options(options) => self.campaign.options = options,
            Event::MissionSelection =>
            {
                #[cfg(not(target_arch = "wasm32"))]
                if self.tenchu2.native() {
                    return self.start_native_tenchu2(Entry::Selection);
                }
            }
            Event::Gaisen(continue_save) => {
                if self.frontend.is_none() {
                    self.frontend = Some(crate::frontend::Frontend::new(
                        &self.assets,
                        &self.disc,
                        &self.campaign,
                        self.settings.frontend.clone(),
                    )?);
                }
                self.campaign.frontend = true;
                self.campaign.cursor = usize::from(!continue_save);
                self.campaign_action(Action::Confirm);
            }
            Event::GaisenTenchu2 => {
                #[cfg(not(target_arch = "wasm32"))]
                if self.tenchu2.imported() {
                    return self.start_native_tenchu2(Entry::Mission);
                }
                return Err("Select Tenchu 2 gameplay rules for a Gaisen stage first".into());
            }
            Event::Select(game) => {
                self.tenchu2.notice.clear();
                match game {
                    LauncherGame::Gaisen => self.tenchu2.selected = game,
                    #[cfg(not(target_arch = "wasm32"))]
                    LauncherGame::Stages(edition)
                        if crate::darkness::active()
                            .is_some_and(|(active, _)| active == edition) =>
                    {
                        self.tenchu2.darkness.refresh()?;
                        self.tenchu2.selected = game;
                    }
                    _ => {
                        self.tenchu2.path = self
                            .tenchu2
                            .disc(game)
                            .ok_or("Connect this edition's disc first")?
                            .to_owned();
                        self.apply_tenchu2(Event::Connect)?;
                    }
                }
                self.campaign.cursor = 7;
                if self.tenchu2.open {
                    self.apply_tenchu2(Event::Close)?;
                }
            }
            Event::Close => {
                #[cfg(not(target_arch = "wasm32"))]
                self.tenchu2.close_storage();
                self.tenchu2.open = false;
                self.tenchu2.title = false;
                self.controls.clear();
            }
            #[cfg(not(target_arch = "wasm32"))]
            Event::Title => {
                self.tenchu2.title = true;
                self.tenchu2.open = true;
                self.tenchu2.notice.clear();
                self.controls.clear();
                self.tenchu2.refresh_discs();
                if let Some(path) = self.tenchu2.japanese_disc().map(str::to_owned) {
                    self.tenchu2.path = path;
                    return self.apply_tenchu2(Event::Connect);
                }
                self.tenchu2.path.clear();
            }
            Event::Open => {
                if self.campaign.playing() || self.demo.is_some() {
                    return Ok(());
                }
                self.tenchu2.open = true;
                self.tenchu2.title = false;
                self.tenchu2.notice.clear();
                self.tenchu2.path.clear();
                self.tenchu2.refresh_discs();
                self.randomizer.open = false;
                self.menu.open = false;
            }
            #[cfg(not(target_arch = "wasm32"))]
            Event::RemoveDisc(entry) => {
                if entry.gaisen() {
                    self.tenchu2.remove_on_exit = Some(entry);
                    return Ok(());
                }
                let result = entry.remove();
                if let Some(frontend) = &mut self.frontend {
                    frontend.invalidate_regional_art();
                }
                self.tenchu2.refresh_discs();
                let menu = &mut self.tenchu2;
                if let Some(path) = &entry.path {
                    if path == std::path::Path::new(&menu.path) {
                        menu.path.clear();
                    }
                    if path == std::path::Path::new(&menu.connected) {
                        menu.connected.clear();
                        if matches!(menu.selected, LauncherGame::Tenchu2(_)) {
                            menu.selected = LauncherGame::Gaisen;
                        }
                        menu.maps.clear();
                        menu.layouts.clear();
                        menu.music_tracks = 0;
                        menu.sequence = None;
                    }
                    if menu.japanese_disc().is_none() {
                        menu.gaisen_t2 = false;
                    }
                    if menu.darkness.path.as_ref() == Some(path) {
                        menu.darkness = Default::default();
                        crate::darkness::clear_cache();
                    }
                    if let LauncherGame::Stages(_) = menu.selected
                        && menu.disc(menu.selected).is_none()
                    {
                        menu.selected = LauncherGame::Gaisen;
                    }
                    if let Err(error) = menu.darkness.refresh() {
                        menu.darkness.notice = error;
                    }
                    if let Some(view) = &mut self.view {
                        view.model_library = None;
                        view.model_picker.clear();
                        view.refresh_actor_assets(&self.campaign.game, &self.settings)?;
                        view.load_bodies(
                            crate::visuals::pack::Pack::remembered_bodies(
                                &self.settings.model_directory,
                            ),
                            &self.campaign.game,
                            &self.settings,
                        )
                        .unwrap_or_else(|error| eprintln!("Refresh player models: {error}"));
                    }
                    self.menu.moveset_models.clear();
                    self.menu.weapon_models.clear();
                    self.menu.voice_models.clear();
                }
                menu.refresh_storage()?;
                result?;
                menu.notice = format!("Removed {}.", entry.name);
            }
            Event::Browse => {
                #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Select a Tenchu game or resource disc")
                    .add_filter("Game disc or archive", crate::source::DISC_EXTENSIONS)
                    .pick_file()
                {
                    self.tenchu2.path = path.to_string_lossy().into();
                    return self.apply_tenchu2(Event::Connect);
                }
                #[cfg(target_os = "android")]
                crate::android::import("tenchu2")?;
            }
            Event::Connect => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let path = PathBuf::from(self.tenchu2.path.trim());
                    let path = std::fs::canonicalize(&path)
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    let disc = crate::source::open_disc(&path)?;
                    let kurenai = crate::startup::is_kurenai(&disc);
                    if kurenai || disc.find("UMD_DATA.BIN").is_ok() {
                        use crate::{startup, storage::UserFile};
                        let (row, notice) = if kurenai {
                            startup::connect_kurenai(&path, disc)?;
                            (
                                21,
                                "Tenchu Kurenai connected. Choose Tenchu Kurenai to open its title screen.",
                            )
                        } else if tenchu_taizen::Localization::recognizes(&disc) {
                            tenchu_taizen::Localization::open(disc)?;
                            startup::save_path(&UserFile::Assassins.path()?, &path)?;
                            (
                                22,
                                "Time of the Assassins connected. Choose a language in F1 in Shinobi Taizen. Keep the Japanese disc connected.",
                            )
                        } else {
                            tenchu_taizen::Assets::open(disc)?;
                            startup::save_path(&UserFile::Taizen.path()?, &path)?;
                            (
                                22,
                                "Shinobi Taizen connected. Choose Shinobi Taizen to open its title screen.",
                            )
                        };
                        self.tenchu2.path.clear();
                        self.tenchu2.refresh_discs();
                        self.tenchu2.notice = notice.into();
                        if matches!(self.campaign.screen, Screen::Launcher) && !self.tenchu2.title {
                            self.campaign.cursor = row;
                        }
                        return Ok(());
                    }
                    if tenchu_assets::tenchu1::Edition::detect(&disc).is_ok() {
                        let edition = crate::tenchu1::discs::connect(&path)?;
                        if let Some(frontend) = &mut self.frontend {
                            frontend.invalidate_regional_art();
                        }
                        self.tenchu2.path.clear();
                        self.tenchu2.refresh_discs();
                        if let Some(view) = &mut self.view {
                            view.load_model_library(
                                &self.assets,
                                &self.campaign.game,
                                &self.settings,
                            )?;
                            view.refresh_actor_assets(&self.campaign.game, &self.settings)?;
                        }
                        self.menu.player_models.clear();
                        self.menu.moveset_models.clear();
                        let hint = if edition == tenchu_assets::tenchu1::Edition::Demo {
                            "Choose demo characters in F1 → Player model → T1 demo."
                        } else {
                            "Choose Enemy layouts at mission select or Layout in F6. Choose movies and menu artwork in F1 → General."
                        };
                        self.tenchu2.notice = format!(
                            "{} connected. {hint} Choose T1 HUD artwork in F1 → Graphics.",
                            edition.name()
                        );
                        return Ok(());
                    }
                    if tenchu_assets::darkness::supports(&disc) {
                        let edition = crate::darkness::Edition::of(&disc);
                        let name = edition.name();
                        let count = crate::darkness::connect(&path)?;
                        self.tenchu2.refresh_discs();
                        self.tenchu2.darkness.refresh()?;
                        self.tenchu2.selected = LauncherGame::Stages(edition);
                        self.campaign.cursor = 7;
                        self.tenchu2.path.clear();
                        if let Some(view) = &mut self.view {
                            view.model_picker.clear();
                            view.load_bodies(
                                crate::visuals::pack::Pack::remembered_bodies(
                                    &self.settings.model_directory,
                                ),
                                &self.campaign.game,
                                &self.settings,
                            )?;
                            if let Some(library) = &mut view.model_library {
                                crate::darkness::include_movesets(library)?;
                            }
                        }
                        self.menu.player_models.clear();
                        self.menu.moveset_models.clear();
                        self.tenchu2.notice = if disc.is_xbox()
                            && let Err(reason) = tenchu_rfd::verify(&disc)
                        {
                            format!(
                                "{name} connected for resources only. The Xbox campaign cannot start with this image.\n{reason}"
                            )
                        } else {
                            format!(
                                "{name} connected. Return to the launcher to play stages. Find {count} models and 3 combat styles in F1 → Player model."
                            )
                        };
                        return Ok(());
                    }
                    let maps = tenchu_assets::tenchu2::level::Level::available(&disc)?;
                    let layouts = tenchu_assets::tenchu2::layout::Layout::available(&disc)?;
                    let music = tenchu_assets::tenchu2::music::tracks(&disc)?;
                    if maps.is_empty() {
                        return Err("No Tenchu 2 maps found".into());
                    }
                    crate::tenchu2::menu::remember(&path)?;
                    self.tenchu2.refresh_discs();
                    let edition = tenchu_assets::tenchu2::Edition::detect(&disc)?;
                    self.tenchu2.selected = LauncherGame::Tenchu2(edition);
                    if self.tenchu2.open && !self.tenchu2.title {
                        self.campaign.cursor = 7;
                    }
                    self.tenchu2.connected = path.to_string_lossy().into();
                    self.tenchu2.path.clear();
                    self.tenchu2.maps = maps;
                    self.tenchu2.layouts = layouts;
                    self.tenchu2.music_tracks = music.len();
                    if !self.tenchu2.maps.contains(&self.tenchu2.map) {
                        self.tenchu2.map = self.tenchu2.maps[0];
                    }
                    self.tenchu2.sequence = self
                        .tenchu2
                        .layouts
                        .iter()
                        .find(|l| l.map == self.tenchu2.map)
                        .map(|l| l.sequence);
                    self.tenchu2.notice = format!(
                        "{} connected. {} areas available.",
                        edition.name(),
                        self.tenchu2.maps.len()
                    );
                    if let Some(view) = &mut self.view {
                        view.model_library = None;
                        view.model_picker.clear();
                        self.menu.moveset_models.clear();
                        self.menu.weapon_models.clear();
                        self.menu.voice_models.clear();
                    }
                    if self.tenchu2.title {
                        if edition != tenchu_assets::tenchu2::Edition::Japan {
                            return Err("This disc is connected. The native title menu currently requires the Japanese edition.".into());
                        }
                        return self.start_native_tenchu2(Entry::Title);
                    }
                }
            }
            Event::Play => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if !matches!(self.tenchu2.selected, LauncherGame::Tenchu2(_))
                        || self.tenchu2.connected.is_empty()
                    {
                        return Err("Load the selected disc first".into());
                    }
                    if self.tenchu2.native() {
                        return self.start_native_tenchu2(Entry::Mission);
                    }
                    let guard = self.tenchu2.sequence.and(self.tenchu2.guard);
                    let mut sandbox = crate::tenchu2::Sandbox::open(
                        self.tenchu2.connected.as_ref(),
                        Some(self.tenchu2.map),
                        self.tenchu2.sequence,
                        guard,
                    )?;
                    sandbox.source_models = self.tenchu2.source_models;
                    sandbox.music.selected = self.tenchu2.music;
                    sandbox.music.custom = self.tenchu2.theme.selected();
                    let previous = self.campaign.options;
                    self.campaign.options.character = self.tenchu2.character;
                    if let Err(error) = self.campaign.start_sandbox(sandbox, &self.assets) {
                        self.campaign.options = previous;
                        return Err(error);
                    }
                    self.finish_recording();
                    self.tenchu2.open = false;
                    self.reload_game()?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires TENCHU_DISC with the opening movie"]
    fn quick_launcher_button_during_opening_leaves_the_shop_interactive() {
        let mut app = super::super::tests::application(Options::default());
        app.campaign.screen = Screen::Frontend;
        app.campaign.frontend = true;
        let mut frontend = crate::frontend::Frontend::new(
            &app.assets,
            &app.disc,
            &app.campaign,
            Default::default(),
        )
        .unwrap();
        frontend
            .play_movie(tenchu_assets::frontend::Movie::Opening, &app.assets)
            .unwrap();
        assert!(frontend.notice.is_empty(), "{}", frontend.notice);
        app.frontend = Some(frontend);
        app.apply_tenchu2(Event::Quick).unwrap();
        app.apply_tenchu2(Event::Gaisen(false)).unwrap();
        let frontend = app.frontend.as_mut().unwrap();
        assert_eq!(frontend.page, crate::frontend::Page::Shop);
        for _ in 0..20 {
            frontend
                .advance(
                    std::time::Duration::from_millis(17),
                    false,
                    &mut app.campaign,
                    &app.assets,
                )
                .unwrap();
        }
        frontend
            .action(Action::Start, &mut app.campaign, &app.assets)
            .unwrap();
        assert!(
            frontend
                .events
                .iter()
                .any(|event| matches!(event, crate::frontend::Event::StartMission))
        );
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; switching back from a direct T2 launch must load the Gaisen shop"]
    fn returning_to_gaisen_initializes_the_shop() {
        let mut app = super::super::tests::application(Options::default());
        app.campaign.screen = Screen::Launcher;
        app.campaign.quick_launcher = true;
        assert!(app.frontend.is_none());
        app.apply_tenchu2(Event::Gaisen(false)).unwrap();
        assert!(app.fault.is_none(), "{:?}", app.fault);
        assert!(matches!(app.campaign.screen, Screen::Inventory(_)));
        assert!(app.frontend_visible());
        assert_eq!(
            app.frontend.as_ref().unwrap().page,
            crate::frontend::Page::Shop
        );
        assert!(
            !app.frontend
                .as_ref()
                .unwrap()
                .events
                .iter()
                .any(|event| { matches!(event, crate::frontend::Event::QuickLauncher) })
        );
    }

    #[test]
    #[ignore = "requires Gaisen, TENCHU2_DISC, TENCHU2_JP_DISC and isolated TENCHU_T2_CONFIG; both editions persist and remain independently selectable"]
    fn both_editions_remain_connected_after_switching_and_restarting() {
        let config = std::env::var_os("TENCHU_T2_CONFIG").expect("Isolate disc preferences");
        let europe = std::fs::canonicalize(std::env::var_os("TENCHU2_DISC").unwrap()).unwrap();
        let japan = std::fs::canonicalize(std::env::var_os("TENCHU2_JP_DISC").unwrap()).unwrap();
        std::fs::create_dir_all(Path::new(&config).parent().unwrap()).unwrap();
        // Upgrade the previously saved single-disc format.
        std::fs::write(&config, serde_json::to_vec(&europe).unwrap()).unwrap();
        let mut app = super::super::tests::application(Options::default());
        app.campaign.screen = Screen::Launcher;
        app.apply_tenchu2(Event::Open).unwrap();
        assert_eq!(app.tenchu2.discs.len(), 1);
        app.tenchu2.path = japan.to_string_lossy().into();
        app.apply_tenchu2(Event::Connect).unwrap();
        assert_eq!(app.tenchu2.maps.len(), 23);
        assert_eq!(app.tenchu2.discs.len(), 2);
        app.tenchu2 = Default::default();
        app.apply_tenchu2(Event::Open).unwrap();
        assert_eq!(app.tenchu2.selected, LauncherGame::Gaisen);
        app.apply_tenchu2(Event::Select(LauncherGame::Tenchu2(
            tenchu_assets::tenchu2::Edition::Japan,
        )))
        .unwrap();
        assert_eq!(Path::new(&app.tenchu2.connected), japan);
        app.tenchu2.path = europe.to_string_lossy().into();
        app.apply_tenchu2(Event::Connect).unwrap();
        assert_eq!(app.tenchu2.discs.len(), 2);
        let mission = app.campaign.options.mission;
        app.apply_tenchu2(Event::Close).unwrap();
        for edition in [
            tenchu_assets::tenchu2::Edition::Japan,
            tenchu_assets::tenchu2::Edition::Europe,
        ] {
            app.apply_tenchu2(Event::Select(LauncherGame::Tenchu2(edition)))
                .unwrap();
            assert_eq!(app.tenchu2.selected, LauncherGame::Tenchu2(edition));
            app.action(Action::Down);
            assert_eq!(app.campaign.cursor, 4);
            app.action(Action::Right);
            assert_eq!(app.campaign.options.mission, mission);
            assert!(
                app.tenchu2
                    .layouts
                    .iter()
                    .any(|l| l.map == app.tenchu2.map && Some(l.sequence) == app.tenchu2.sequence)
            );
        }
        app.apply_tenchu2(Event::Select(LauncherGame::Gaisen))
            .unwrap();
        for edition in [
            LauncherGame::Tenchu2(tenchu_assets::tenchu2::Edition::Europe),
            LauncherGame::Tenchu2(tenchu_assets::tenchu2::Edition::Japan),
            LauncherGame::Gaisen,
        ] {
            app.action(Action::Right);
            assert_eq!(app.tenchu2.selected, edition);
        }
        app.action(Action::Down);
        assert_eq!(app.campaign.cursor, 13);
        app.action(Action::Down);
        app.action(Action::Right);
        assert_eq!(app.campaign.options.mission, (mission + 1) % 11);
        app.apply_tenchu2(Event::Gaisen(false)).unwrap();
        assert!(matches!(app.campaign.screen, Screen::Inventory(_)));
        let library = crate::visuals::appearance::library::Library::load(&app.assets).unwrap();
        for name in [
            "rikimaru", "ayame", "tatumaru", "ayamea", "tatua_m", "tatu2_m",
        ] {
            let eu = library.get(&format!("tenchu2:{name}")).unwrap();
            let jp = library.get(&format!("tenchu2-jp:{name}")).unwrap();
            assert!(!std::ptr::eq(eu, jp));
            assert!(eu.has_moveset(), "{name}: EU moveset");
            assert!(jp.has_moveset(), "{name}: JP moveset");
        }
        assert!(
            library.get("tenchu2:rikimaru").unwrap().vram
                != library.get("tenchu2-jp:rikimaru").unwrap().vram
        );
        std::fs::remove_file(config).unwrap();
    }

    #[test]
    #[ignore = "requires TENCHU_DISC, TENCHU2_DISC and isolated TENCHU_T2_CONFIG; actual menu selection, retry and campaign isolation"]
    fn disc_menu_connects_and_switches_sandbox_without_campaign_writes() {
        let temporary = std::env::var_os("TENCHU_T2_CONFIG").expect("Isolate Tenchu 2 preferences");
        let disc = std::env::var_os("TENCHU2_DISC").unwrap();
        let mut app = super::super::tests::application(Options::default());
        app.campaign.screen = Screen::Launcher;
        app.apply_tenchu2(Event::Open).unwrap();
        app.tenchu2.path = disc.to_string_lossy().into();
        assert!(app.is_suspended());
        app.apply_tenchu2(Event::Connect).unwrap();
        assert_eq!(app.tenchu2.maps.len(), 23);
        assert_eq!(app.tenchu2.music_tracks, 8);
        assert_eq!(
            crate::tenchu2::menu::disc_path().unwrap(),
            std::fs::canonicalize(&disc).unwrap()
        );
        app.campaign.saved = Some(tenchu_core::progress::save::Save::default());
        let saved = app.campaign.saved.as_ref().unwrap().encode();
        for (map, character, guard) in [(1, 1, Some(0x11)), (20, 0, None)] {
            app.tenchu2.map = map;
            app.tenchu2.character = character;
            app.tenchu2.guard = guard;
            app.tenchu2.music = (map == 1).then_some(7);
            app.tenchu2.sequence = app
                .tenchu2
                .layouts
                .iter()
                .find(|l| l.map == map)
                .map(|l| l.sequence);
            app.apply_tenchu2(Event::Play).unwrap();
            assert!(app.campaign.playing());
            assert!(!app.is_suspended());
            assert_eq!(app.campaign.game.player().kind, character);
            assert!(app.campaign.game.mission.world_vram.is_some());
            assert_eq!(
                app.campaign.sandbox.as_ref().unwrap().music().selected,
                app.tenchu2.music
            );
            app.campaign.checkpoint(app.campaign.options);
            assert!(app.campaign.save_request.is_none());
            for _ in 0..60 {
                assert!(app.game_tick(tenchu_core::input::UP));
            }
            app.action(Action::Replay);
            assert_eq!(app.campaign.game.tick, 0);
            app.action(Action::Back);
            assert!(!app.campaign.playing());
            assert!(app.campaign.sandbox.is_none());
            assert_eq!(app.campaign.saved.as_ref().unwrap().encode(), saved);
            app.apply_tenchu2(Event::Open).unwrap();
        }
        app.tenchu2.path = format!("{}.missing", disc.to_string_lossy());
        assert!(app.apply_tenchu2(Event::Connect).is_err());
        assert_eq!(
            crate::tenchu2::menu::disc_path().unwrap(),
            std::fs::canonicalize(&disc).unwrap()
        );
        app.apply_tenchu2(Event::Close).unwrap();
        assert!(!app.is_suspended());
        std::fs::remove_file(temporary).unwrap();
    }
}

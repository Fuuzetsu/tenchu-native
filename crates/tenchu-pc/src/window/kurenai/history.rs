use super::{Duration, Result, Session};
use crate::{
    debug::Debug,
    rewind::{Recorder, Snapshot, recording::Input},
    savestate,
    settings::{Settings, menu::Item, overlay::Edit},
    storage,
    window::{
        kurenai::campaign::{Checkpoint, View},
        rewind::native,
    },
};
use std::path::Path;

impl native::Target for Session {
    const EXECUTABLE: &'static str = tenchu_assets::kurenai::EXECUTABLE;
    const NAME: &'static str = "Kurenai";

    type View = View;
    fn local_view(&self) -> Self::View {
        View::local(&self.settings)
    }
    fn apply_view(&mut self, view: Self::View) {
        view.apply(&mut self.settings);
    }
    fn settings(&mut self) -> &mut Settings {
        &mut self.settings
    }
    fn debug(&mut self) -> &mut Debug {
        &mut self.debug
    }
    fn restore_frame(&mut self, snapshot: &Snapshot, recorded: bool, imported: bool) -> Result<()> {
        let checkpoint = self.campaign.decode_checkpoint(&snapshot.bytes()?)?;
        self.restore_checkpoint(checkpoint, Some(recorded), imported)
    }
    fn report(&self) -> Result<Vec<u8>> {
        self.report()
    }
    fn resume(&mut self) {
        self.paused = false;
        self.close();
    }
    fn notice(&mut self, text: String) {
        self.notify(text)
    }
    fn reset_input(&mut self) {
        self.reset_input()
    }
}

impl Session {
    #[cfg(target_os = "android")]
    pub(super) fn poll_file(&mut self) {
        let Some(response) = crate::android::poll_file() else {
            return;
        };
        let result = response.and_then(|response| {
            if let Some(error) = response.error {
                return Err(error);
            }
            let Some(path) = response.path else {
                return Ok(());
            };
            let editor = &mut self.panel.combat_sounds;
            match response.kind.as_str() {
                "recording" => {
                    let bytes = savestate::read(&path)?;
                    let mut rewind = std::mem::take(&mut self.rewind);
                    let result = rewind.load(self, &bytes);
                    rewind.sync(&mut self.debug);
                    self.rewind = rewind;
                    result
                }
                "rfd-music" => editor
                    .mission
                    .as_mut()
                    .ok_or("Episode music unavailable")?
                    .import(&path, response.name),
                "sound-library" | "sound-pack" => {
                    editor
                        .library
                        .import_path(response.kind == "sound-pack", &path, response.name)
                }
                kind => {
                    if let Some(slot) = crate::audio::replacements::Slot::from_android_kind(kind) {
                        editor.import_path(
                            slot,
                            &path,
                            self.audio.as_ref().map(|pcm| pcm.output()),
                        )?;
                    }
                    Ok(())
                }
            }
        });
        if let Err(error) = result {
            self.notify(error);
        }
        self.reset_input();
    }

    fn notify(&mut self, text: String) {
        if self.panel.open {
            self.panel.notice = text;
        } else {
            self.notice = Some(text);
        }
    }

    fn restore_checkpoint(
        &mut self,
        mut checkpoint: Checkpoint,
        recorded: Option<bool>,
        imported: bool,
    ) -> Result<()> {
        let pads = std::mem::take(&mut checkpoint.pads);
        let visuals = recorded.filter(|&v| v).map(|_| checkpoint.take_graphics());
        self.campaign
            .restore(checkpoint, imported, recorded.is_some())?;
        self.silence_weather();
        self.death = Default::default();
        self.cinematic = Default::default();
        self.motion = Default::default();
        self.wardrobe = Default::default();
        self.springs = Default::default();
        self.debug.clear_trail();
        self.sync_practice(true);
        if let Some(view) = visuals {
            view.apply(&mut self.settings);
        }
        self.pads = pads;
        self.paused = true;
        self.debug.frame_step = false;
        self.debug.photo_mode = false;
        self.cancel_pick();
        self.debug.return_camera();
        self.reset_input();
        Ok(())
    }

    fn state_file(&mut self, path: &Path, save: bool) -> Result<()> {
        if save {
            self.restore_death()?;
            let snapshot =
                self.campaign
                    .checkpoint(&self.pads, &self.settings, &mut Recorder::default())?;
            storage::atomic_write(path, &savestate::encode_payload(&snapshot.bytes()?)?)?;
        } else {
            let payload = savestate::decode_payload(&savestate::read(path)?)?;
            let state = self.campaign.decode_checkpoint(&payload)?;
            self.restore_checkpoint(state, None, false)?;
            self.clear_history();
        }
        Ok(())
    }

    pub(super) fn state_slot(&mut self, save: bool) -> Result<()> {
        let slot = self.debug.state_slot + 1;
        let path = if let Some(path) = self.randomizer.slot_path(slot) {
            path
        } else {
            crate::campaign_saves::state_directory(crate::campaign_saves::Game::Kurenai)?
                .join(format!("kurenai-jp-slot-{slot}.tstate"))
        };
        self.state_file(&path, save)?;
        self.reset_input();
        self.notify(if save {
            format!("Saved state {slot}")
        } else {
            format!("Loaded state {slot} · F3 to resume")
        });
        Ok(())
    }

    pub(super) fn save_settings(&self) -> Result<()> {
        // A recording temporarily supplies display preferences. A volume
        // or control change should never persist another player's view.
        if let Some(view) = self.rewind.viewer_settings() {
            let mut local = self.settings.clone();
            view.clone().apply(&mut local);
            self.store.write(&local)
        } else {
            self.store.write(&self.settings)
        }
    }

    pub(super) fn clear_history(&mut self) {
        if let Some(view) = self.rewind.viewer_settings() {
            view.clone().apply(&mut self.settings);
        }
        self.springs = Default::default();
        self.debug.clear_trail();
        self.rewind = Default::default();
        self.rewind.sync(&mut self.debug);
    }

    pub(super) fn record_state(&mut self) {
        if let Some(world) = self.campaign.world()
            && world.phase() == tenchu_kurenai::world::Phase::Running
            && !world.mission.game.paused
        {
            let partner = world.partner.as_deref().filter(|p| p.visible);
            self.debug.record_trails(
                u64::from(world.mission.total_count),
                world.player.actor.stage_position,
                partner.map(|p| p.player.actor.stage_position),
            );
        }
        let seconds = self.settings.rewind_seconds;
        if seconds == 0 || self.campaign.world().is_none() {
            if !self.rewind.history.entries.is_empty() {
                self.clear_history();
            }
            return;
        }
        let r = &mut self.rewind;
        let frame = self
            .campaign
            .checkpoint(&self.pads, &self.settings, &mut r.history.recorder);
        r.tick += 1;
        let input = Input::view(&self.debug);
        if let Err(e) = frame.and_then(|s| r.history.push(r.tick, seconds, s, Some(input))) {
            self.clear_history();
            self.settings.rewind_seconds = 0;
            self.notify(format!("Rewind disabled. {e}"));
        } else {
            r.sync(&mut self.debug);
        }
    }

    pub(super) fn branch_rewind(&mut self) -> Result<()> {
        let viewer = self.rewind.viewer_settings().cloned();
        self.rewind.branch()?;
        if let Some(view) = viewer {
            view.apply(&mut self.settings);
        }
        self.rewind.sync(&mut self.debug);
        Ok(())
    }

    pub(super) fn rewind_action(&mut self, edit: Edit) -> Result<()> {
        if matches!(edit, Edit::ResumeRewind) {
            self.branch_rewind()?;
            native::Target::resume(self);
            self.reset_input();
            return Ok(());
        }
        let mut rewind = std::mem::take(&mut self.rewind);
        let close = matches!(
            edit,
            Edit::Change(Item::Rewind, _) | Edit::PlayRewindForward | Edit::ImportRewind
        );
        let result = rewind.action(self, edit);
        if result.is_err() {
            rewind.stop();
        } else if close && rewind.preview {
            self.close();
        }
        rewind.sync(&mut self.debug);
        self.rewind = rewind;
        self.reset_input();
        result
    }

    pub(super) fn preview(&mut self, elapsed: Duration, step: bool) -> bool {
        if !self.rewind.preview {
            return false;
        }
        if !self.paused || step {
            if let Err(e) = self.branch_rewind() {
                self.notify(e);
                self.paused = true;
                return true;
            }
            return false;
        }
        if self.rewind.playing
            && !self.menu_active()
            && (self.focused || !self.settings.pause_on_defocus)
        {
            let mut r = std::mem::take(&mut self.rewind);
            if let Err(e) = r.advance(self, elapsed) {
                r.stop();
                self.notify(e);
            }
            r.sync(&mut self.debug);
            self.rewind = r;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Campaign, Disc, Players, Storage, Store};
    use super::*;
    use tenchu_assets::kurenai::EXECUTABLE;
    use tenchu_kurenai::input::{L1, Pad};

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_guard_replacements() -> Result<()> {
        use crate::enemy_replacements::{Event, Lineup, Replacement};

        let root = std::env::temp_dir().join(format!("tenchu-krn-patrols-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let open = |coop: bool, settings| -> Result<Session> {
            let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
            Ok(Session::with_campaign(
                Campaign::open(disc, Storage::volatile(), Some((3, 0)), coop)?,
                settings,
                Store {
                    path: root.join("settings.json"),
                },
                Players::Keyboard,
                None,
                crate::settings::library::Manager::new(root.join("presets.json")),
            ))
        };
        let mut s = open(true, Settings::default())?;
        let advance = |s: &mut Session| -> Result<()> {
            for _ in 0..90 {
                s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
            }
            Ok(())
        };
        let capture = |s: &Session| {
            s.campaign
                .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?
                .bytes()
        };
        let guard = |s: &Session| {
            let w = s.campaign.world().unwrap();
            let row = &w.roster.layout.placements[2];
            let actor = (0..w.roster.slot_count())
                .filter_map(|slot| w.roster.get(slot))
                .find(|e| e.state.placement == 2)
                .unwrap();
            (
                actor.unit.actor.selector.unwrap(),
                row.guard_mode,
                row.position,
                row.routes[0].address,
            )
        };
        advance(&mut s)?;
        let before = capture(&s)?;
        let (original, ai, pos, route) = guard(&s);
        assert_eq!((original, ai), (16, 18));
        s.actor_catalog();
        s.edit_patrols(Event::Focus(2))?;
        assert!(s.debug.camera.is_some());
        s.edit_patrols(Event::ReturnCamera)?;
        assert!(s.debug.camera.is_none());
        let change = |slot, from, to| {
            (
                slot,
                Replacement {
                    original: from,
                    model: format!("kurenai:guard:{to}"),
                },
            )
        };
        let restart = |lineup| Event::Apply {
            key: "kurenai:3:0:1".into(),
            lineup,
        };
        // A protected actor, a nonexistent profile, and a stale source must
        // each reject the entire edit without committing a valid first row.
        for invalid in [change(5, 16, 17), change(3, 17, 24), change(3, 15, 17)] {
            assert!(
                s.edit_patrols(restart(Lineup::from([change(2, 16, 17), invalid])))
                    .is_err()
            );
            assert_eq!(capture(&s)?, before);
        }
        let lineup = Lineup::from([change(2, 16, 17), change(3, 17, 16)]);
        s.edit(Edit::EnemyReplacements(restart(lineup.clone())));
        assert_eq!(s.store.load()?.enemy_replacements["kurenai:3:0:1"], lineup);
        advance(&mut s)?;
        assert_eq!(guard(&s), (17, 19, pos, route));
        let altered = capture(&s)?;
        s.campaign.retry()?;
        advance(&mut s)?;
        assert_eq!(guard(&s), (17, 19, pos, route));
        let mut solo = open(false, s.store.load()?)?;
        advance(&mut solo)?;
        assert_eq!(guard(&solo), (17, 19, pos, route));
        // Restoring the same mission with a different lineup must reload
        // its placement table even when the rewind shortcut is available.
        s.restore_checkpoint(s.campaign.decode_checkpoint(&before)?, Some(false), false)?;
        assert_eq!(guard(&s), (16, 18, pos, route));
        s.edit_patrols(restart(Lineup::new()))?;
        assert!(
            !s.store
                .load()?
                .enemy_replacements
                .contains_key("kurenai:3:0:1")
        );
        s.restore_checkpoint(s.campaign.decode_checkpoint(&altered)?, Some(false), false)?;
        assert_eq!(guard(&s), (17, 19, pos, route));
        assert_eq!(altered, capture(&s)?);
        s.campaign.retry()?;
        advance(&mut s)?;
        assert_eq!(guard(&s), (16, 18, pos, route));
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_reset_equipment_after_state_load() -> Result<()> {
        use tenchu_assets::kurenai::player::Hero;
        use tenchu_kurenai::{menu::Request, save::Save};

        let root = std::env::temp_dir().join(format!("tenchu-krn-reset-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let storage = Storage::volatile();
        let mut save = Save::default();
        save.game.characters[0].unlocks = 1 << 12;
        save.game.characters[1].unlocks = 1 << 11;
        storage.write(&mut save)?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut s = Session::with_campaign(
            Campaign::open(disc, storage, None, true)?,
            Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        let launch = |s: &mut Session, hero| -> Result<()> {
            s.campaign.launch_with_costumes(
                Request::quick(0, 0, Some(hero))?,
                true,
                [Some(2), Some(0)],
            )?;
            s.sync_practice(false);
            Ok(())
        };
        let equipment = |s: &Session| {
            let w = s.campaign.world().unwrap();
            [&w.player.actor, &w.partner.as_ref().unwrap().player.actor]
                .map(|c| (c.status & 1 != 0, c.abilities))
        };
        let state = root.join("grant.tstate");
        launch(&mut s, Hero::Rin)?;
        let initial = equipment(&s);
        assert_eq!(initial, [(true, 0x10000), (false, 0x40)]);
        for _ in 0..2 {
            s.practice_edit(&Edit::Change(Item::KurenaiSkills, 1))?;
            s.practice_edit(&Edit::Change(Item::Armor, 1))?;
            s.practice_edit(&Edit::Change(Item::KurenaiPlayer, 1))?;
        }
        let granted = equipment(&s);
        assert_ne!(granted, initial);
        s.state_file(&state, true)?;
        let frame = s
            .campaign
            .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?;

        launch(&mut s, Hero::Ayame)?;
        assert_eq!(equipment(&s), [initial[1], initial[0]]);
        for from_title in [false, true] {
            if from_title {
                s.campaign.main_menu()?;
                s.sync_practice(false);
                native::Target::restore_frame(&mut s, &frame, true, true)?;
            } else {
                s.state_file(&state, false)?;
            }
            assert_eq!(equipment(&s), granted);
            for _ in 0..2 {
                s.practice_edit(&Edit::Reset(Item::KurenaiSkills))?;
                s.practice_edit(&Edit::Reset(Item::Armor))?;
                s.practice_edit(&Edit::Change(Item::KurenaiPlayer, 1))?;
            }
            assert_eq!(equipment(&s), initial, "from title {from_title}");
        }
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_state_and_rewind() -> Result<()> {
        let root = std::env::temp_dir().join(format!("tenchu-krn-history-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let file = root.join(tenchu_kurenai::save::CARD_FILE);
        let mut c = Campaign::open(disc, Storage::at(file.clone()), None, true)?;
        let request = tenchu_kurenai::menu::Request {
            episode: 3,
            ..Default::default()
        };
        c.launch_with_costumes(request, true, [Some(1), Some(2)])?;
        let mut s = Session::with_campaign(
            c,
            Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        let state = root.join("roundtrip.tstate");
        let bytes = |s: &Session| {
            s.campaign
                .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?
                .bytes()
        };
        let tick = |s: &mut Session| {
            s.campaign.read(
                &mut s.pads,
                [
                    Some(Pad::default()),
                    Some(Pad {
                        buttons: L1,
                        ..Default::default()
                    }),
                ],
            );
            s.campaign.tick(&mut s.pads.ports, &mut || 7)
        };
        s.settings.rewind_seconds = 2;
        s.settings.rewind_speed = 100;
        for _ in 0..90 {
            tick(&mut s)?;
        }
        s.actor_catalog();
        let from = s
            .campaign
            .world()
            .unwrap()
            .actor_templates()
            .find(|(_, d)| (1000..5100).contains(&d.category))
            .unwrap()
            .0;
        s.panel.spawn_model = from.to_string();
        assert!(
            s.panel
                .actor_models
                .iter()
                .any(|r| r.0 == s.panel.spawn_model)
        );
        s.panel.spawn_yaw = 90;
        s.debug.selected_actor = 0;
        s.actor_tool(Item::ActorPosition)?;
        // The east side of the spawn is above the floor probe in episode 3.
        s.debug.target[0] += 180;
        assert_eq!(
            s.actor_tool(Item::SpawnActor).unwrap_err(),
            "No floor below the destination."
        );
        assert_eq!(s.debug.selected_actor, 0);
        s.debug.target[0] -= 360;
        s.actor_tool(Item::SpawnActor)?;
        let spawned = s.debug.selected_actor;
        let slot = spawned - 0x100;
        assert_eq!(
            s.campaign
                .world()
                .unwrap()
                .roster
                .get(slot)
                .unwrap()
                .state
                .placement,
            from
        );
        use tenchu_kurenai::input::Pulse;
        s.pads.ports[1].vibration.request(Pulse::Grip, 0, 50, 30);
        tick(&mut s)?;
        s.pads.ports[1].vibration.request(Pulse::Alert, 1, 120, 5);
        // Earlier versions lack retained scene props or stream state.
        // Reject both slots and recordings even with a short body.
        let start = bytes(&s)?;
        for signature in [
            "kurenai-jp-15",
            "kurenai-jp-15/seed",
            "kurenai-jp-15/coop/seed",
            "kurenai-jp-12",
            "kurenai-jp-12/seed",
            "kurenai-jp-12/coop/seed",
            "kurenai-jp-13",
            "kurenai-jp-13/seed",
            "kurenai-jp-13/coop/seed",
            "kurenai-jp-14",
            "kurenai-jp-14/seed",
            "kurenai-jp-14/coop/seed",
            "kurenai-jp-11",
            "kurenai-jp-11/seed",
            "kurenai-jp-11/coop/seed",
            "kurenai-jp-10",
            "kurenai-jp-10/coop/seed",
            "kurenai-jp-9",
            "kurenai-jp-9/seed",
            "kurenai-jp-9/coop/seed",
        ] {
            let legacy = Snapshot::encode(&signature)?;
            let data = savestate::encode_payload(&legacy.bytes()?)?;
            std::fs::write(&state, data).map_err(|e| e.to_string())?;
            assert_eq!(
                s.state_file(&state, false).unwrap_err(),
                "Incompatible Kurenai state."
            );
            let error = native::Target::restore_frame(&mut s, &legacy, true, true).unwrap_err();
            assert_eq!(error, "Incompatible Kurenai state.");
            assert!(bytes(&s)? == start);
        }
        s.state_file(&state, true)?;
        let pcm = tick(&mut s)?;
        let next = bytes(&s)?;
        s.campaign.main_menu()?;
        s.state_file(&state, false)?;
        assert!(s.paused && s.campaign.world().unwrap().partner.is_some());
        let w = s.campaign.world().unwrap();
        assert_eq!(w.display.archive(5), 7);
        assert_eq!(w.partner.as_ref().unwrap().archive(), 1);
        let actor = w.roster.get(slot).unwrap();
        assert_eq!(
            (actor.unit.actor.id, actor.state.placement),
            (spawned, from)
        );
        assert!(bytes(&s)? == start);
        let v = s.pads.ports[1].vibration;
        assert_eq!((v.pulse, v.motors), (Pulse::Grip, [0, 50]));
        assert!(tick(&mut s)? == pcm);
        let v = s.pads.ports[1].vibration;
        assert_eq!((v.pulse, v.motors), (Pulse::Alert, [1, 120]));
        assert_eq!(s.pads.ports[1].digital.pressed & L1, 0);
        assert!(bytes(&s)? == next);

        use crate::settings::{KurenaiSplit, WeatherMode};
        s.settings.kurenai_split = KurenaiSplit::Stacked;
        s.settings.kurenai_partner_marker = false;
        s.settings.kurenai_bodies = [Some(2), Some(7)];
        s.settings.kurenai_weapons = [Some(21), None];
        s.settings.kurenai_all_areas = true;
        s.settings.graphics.weather.mode = WeatherMode::Snowstorm;
        s.settings.graphics.weather.heading = 315;
        s.settings.graphics.water.enabled = true;
        s.settings.graphics.water.flow = 17;
        s.settings.graphics.motion.hair = true;
        s.settings.graphics.motion.wind = 25;
        s.settings.graphics.sky.enabled = true;
        s.settings.graphics.sky.speed = 32;
        s.settings.graphics.sky.time = 370;
        s.settings.graphics.lighting.directional.radius = 55;
        let snapshot = s
            .campaign
            .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?;
        s.settings.kurenai_split = KurenaiSplit::Auto;
        s.settings.kurenai_partner_marker = true;
        s.settings.kurenai_bodies = [Some(5), None];
        s.settings.kurenai_weapons = [None, Some(0)];
        s.settings.kurenai_all_areas = false;
        s.settings.graphics.weather.mode = WeatherMode::Rain;
        s.settings.graphics.weather.heading = 20;
        s.settings.graphics.water.enabled = false;
        s.settings.graphics.water.flow = 43;
        s.settings.graphics.motion.hair = false;
        s.settings.graphics.motion.wind = 80;
        s.settings.graphics.sky = Default::default();
        s.settings.graphics.lighting.directional.radius = 10;
        s.settings.kurenai_widescreen = true;
        s.settings.sharp_text = true;
        s.settings.kurenai_hud_size = 85;
        s.settings.graphics.samples = 4;
        s.settings.graphics.set_filtering(5);
        s.settings.graphics.magnification = 2;
        let local = s.settings.clone();
        s.restore_checkpoint(snapshot.decode()?, Some(false), false)?;
        assert_eq!(s.options().split_layout, KurenaiSplit::Auto);
        assert_eq!(s.settings.kurenai_bodies, [Some(5), None]);
        assert_eq!(s.options().weapon_models, [None, Some(0)]);
        assert!(s.options().partner_marker && !s.settings.kurenai_all_areas);
        assert_eq!(s.options().samples, 4);
        assert_eq!(s.options().weather.mode, WeatherMode::Rain);
        assert_eq!(s.options().weather.heading, 20);
        assert!(!s.options().water.enabled);
        assert_eq!(s.options().water.flow, 43);
        assert!(!s.options().motion.hair);
        assert_eq!(s.options().motion.wind, 80);
        assert!(!s.options().sky.enabled);
        assert_eq!(s.options().lighting.directional.radius, 10);
        assert_eq!((s.options().filtering, s.options().magnification), (5, 2));
        assert!(s.settings.kurenai_widescreen && s.settings.sharp_text);
        assert_eq!(s.settings.kurenai_hud_size, 85);
        s.restore_checkpoint(snapshot.decode()?, Some(true), false)?;
        assert_eq!(s.options().split_layout, KurenaiSplit::Stacked);
        assert_eq!(s.settings.kurenai_bodies, [Some(2), Some(7)]);
        assert_eq!(s.options().weapon_models, [Some(21), None]);
        assert!(!s.options().partner_marker && s.settings.kurenai_all_areas);
        assert!(!s.settings.kurenai_widescreen && !s.settings.sharp_text);
        assert_eq!(s.settings.kurenai_hud_size, 100);
        assert_eq!(s.options().samples, 1);
        assert_eq!(s.options().weather.mode, WeatherMode::Snowstorm);
        assert_eq!(s.options().weather.heading, 315);
        assert!(s.options().water.enabled);
        assert_eq!(s.options().water.flow, 17);
        assert!(s.options().motion.hair);
        assert_eq!(s.options().motion.wind, 25);
        assert!(s.options().sky.enabled);
        assert_eq!((s.options().sky.time, s.options().sky.speed), (370, 32));
        assert_eq!(s.options().lighting.directional.radius, 55);
        assert_eq!((s.options().filtering, s.options().magnification), (0, 0));

        for _ in 0..65 {
            tick(&mut s)?;
            s.record_state();
        }
        let duration = s.debug.rewind.ok_or("Missing Kurenai timeline")?;
        assert_eq!((duration.rate, duration.start, duration.end), (60, 1, 65));
        let selection = [30, 35];
        let recording = s.rewind.history.export_for(
            selection,
            String::from_utf8(s.report()?).unwrap(),
            EXECUTABLE,
        )?;
        s.rewind_action(Edit::SeekRewind(30))?;
        let selected = bytes(&s)?;
        s.rewind_action(Edit::PlayRewindForward)?;
        assert!(s.preview(Duration::from_millis(100), false));
        assert_eq!(s.rewind.tick, 36);
        s.rewind_action(Edit::ResumeRewind)?;
        assert_eq!(s.debug.rewind.unwrap().end, 36);
        s.campaign.main_menu()?;
        s.clear_history();
        s.settings = local.clone();
        s.settings.kurenai_menu_guide = true;
        let mut incoming = native::Rewind::default();
        incoming.load(&mut s, &recording)?;
        assert!(s.paused && incoming.preview);
        assert!(bytes(&s)? == selected);
        assert!(s.settings.kurenai_menu_guide);
        assert_eq!(s.campaign.diagnostic()["quick"], true);
        // Opening a second clip directly should still return to the viewer's
        // preferences when recorded graphics are turned off.
        incoming.load(&mut s, &recording)?;
        incoming.action(&mut s, Edit::RecordedVisuals(false))?;
        assert_eq!(s.settings.graphics, local.graphics);
        assert!(s.settings.kurenai_widescreen && s.settings.sharp_text);
        assert_eq!(s.settings.kurenai_hud_size, 85);
        assert_eq!(s.options().split_layout, KurenaiSplit::Auto);
        assert!(s.options().partner_marker && !s.settings.kurenai_all_areas);
        assert_eq!(s.settings.kurenai_bodies, local.kurenai_bodies);
        assert_eq!(s.options().weapon_models, local.kurenai_weapons);
        s.settings.kurenai_hud_size = 120;
        s.settings.kurenai_bodies = [None, Some(0)];
        incoming.action(&mut s, Edit::RecordedVisuals(true))?;
        assert!(bytes(&s)? == selected);
        incoming.action(&mut s, Edit::RecordedVisuals(false))?;
        assert_eq!(s.settings.kurenai_hud_size, 120);
        assert_eq!(s.settings.kurenai_bodies, [None, Some(0)]);
        s.rewind = incoming;
        let report = crate::diagnostics::decode(&s.report()?)?;
        assert_eq!(report["recording_source"]["engine"], "tenchu-kurenai");
        assert_eq!(
            report["recording_source"]["settings"]["kurenai_hud_size"],
            100
        );
        assert_eq!(report["settings"]["kurenai_hud_size"], 120);
        s.rewind_action(Edit::RecordedVisuals(true))?;
        s.edit(Edit::Change(Item::Performance, 1));
        let persisted = s.store.load()?;
        assert!(persisted.show_performance);
        assert_eq!(persisted.graphics, local.graphics);
        assert_eq!(persisted.kurenai_hud_size, 120);
        assert_eq!(persisted.kurenai_bodies, [None, Some(0)]);
        assert_eq!(s.settings.kurenai_hud_size, 100);
        s.rewind_action(Edit::ResumeRewind)?;
        assert_eq!(s.settings.kurenai_hud_size, 120);
        assert_eq!(s.settings.kurenai_bodies, [None, Some(0)]);
        assert!(crate::diagnostics::decode(&s.report()?)?["recording_source"].is_null());
        assert!(!file.exists());
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}

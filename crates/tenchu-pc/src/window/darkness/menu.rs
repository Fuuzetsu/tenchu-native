use super::*;
use crate::{
    campaign::Action,
    controls,
    settings::{
        menu::Item,
        overlay::{self, Edit},
        runtime::Runtime,
    },
};

pub(super) fn bodies(game: &Game) -> Result<Vec<(String, String)>> {
    use crate::darkness::catalog;
    use tenchu_assets::darkness::{
        arena::{FIGHTERS, moveset},
        characters::BLUE_JONIN,
    };

    let mut bodies = game.body_names()?;
    if bodies.iter().any(|id| id == "em04") {
        bodies.push(BLUE_JONIN.into());
    }
    let mut choices = Vec::new();
    for id in bodies {
        let mut name = catalog::name(&id);
        if let Some(fighter) = moveset(&id).map(|i| &FIGHTERS[i]) {
            if fighter.body == id && !name.starts_with(fighter.name) {
                name = format!("{} · {name}", fighter.name);
            }
        } else if !catalog::humanoid(&id) {
            continue;
        }
        choices.push((id, name));
    }
    // Show the Versus roster first, then alternate costumes and other bodies.
    let order = |id: &str| {
        let index = moveset(id);
        let costume = index.is_none_or(|i| FIGHTERS[i].body != id);
        (costume, index.unwrap_or(usize::MAX))
    };
    choices.sort_by(|(a, name_a), (b, name_b)| order(a).cmp(&order(b)).then(name_a.cmp(name_b)));
    choices.insert(0, (String::new(), "Original".into()));
    Ok(choices)
}

impl Session {
    pub(super) fn load_portrait(&mut self, ctx: &egui::Context, id: &str) {
        if self.panel.cast.portraits.contains_key(id) {
            return;
        }
        let portrait = self
            .cast
            .preview(&self.game, &self.path, id)
            .map(|image| ctx.load_texture(id, image, egui::TextureOptions::LINEAR));
        self.panel.cast.portraits.insert(id.to_owned(), portrait);
    }

    pub(super) fn apply_players(&mut self) {
        self.game.set_extra_voices(self.settings.rfd_extra_voices);
        if self
            .settings
            .rfd_bodies
            .iter()
            .chain(&self.settings.rfd_styles)
            .any(|id| id.contains(':'))
        {
            self.cast.load(&mut self.panel, true);
        }
        for i in 0..2 {
            let id = &self.settings.rfd_styles[i];
            if !id.is_empty() {
                match self.cast.select_style(&mut self.game, &self.path, i, id) {
                    Ok(index) => self.settings.rfd_movesets[i] = index,
                    Err(e) => {
                        self.settings.rfd_movesets[i] = 0;
                        self.notice(e);
                    }
                }
            } else if let Err(e) = self.game.select_fighting_style(i, None) {
                self.notice(e);
            }
            if let Err(e) = self
                .cast
                .dress(&mut self.game, i, &self.settings.rfd_bodies[i])
            {
                let _ = self.game.set_player_body(i, "");
                self.notice(e);
            }
            if let Err(e) = self.game.set_player_weapon(i, self.settings.rfd_weapons[i]) {
                self.notice(e);
            }
            if let Err(e) = self.game.set_player_voice(i, self.settings.rfd_voices[i]) {
                self.notice(e);
            }
        }
    }

    fn edit_player(&mut self, item: Item, delta: Option<i32>) -> Result<()> {
        let step = |index: usize, size: usize| {
            delta.map_or(0, |n| (index as i32 + n).rem_euclid(size as i32) as usize)
        };
        match item {
            Item::RfdBody(i) => {
                let choices = &self.panel.player_models;
                let index = choices
                    .iter()
                    .position(|(id, _)| *id == self.settings.rfd_bodies[i])
                    .unwrap_or(0);
                let id = &choices[step(index, choices.len())].0;
                self.cast.dress(&mut self.game, i, id)?;
                self.settings.rfd_bodies[i].clone_from(id);
                self.environment.poses = Default::default();
            }
            Item::RfdMoveset(i) => {
                let choices = &self.panel.moveset_models;
                let current = choices
                    .iter()
                    .position(|(id, _)| id == self.settings.rfd_style(i))
                    .unwrap_or(0);
                let index = step(current, choices.len());
                if index <= tenchu_rfd::arena::FIGHTERS.len() {
                    self.game.select_fighting_style(i, None)?;
                    self.settings.rfd_styles[i].clear();
                    self.settings.rfd_movesets[i] = index;
                } else {
                    let id = &choices[index].0;
                    self.settings.rfd_movesets[i] =
                        self.cast.select_style(&mut self.game, &self.path, i, id)?;
                    self.settings.rfd_styles[i].clone_from(id);
                }
                self.practice
                    .configure(&mut self.game, &self.settings, &mut self.debug);
            }
            Item::RfdWeapon(i) => {
                let id = step(self.settings.rfd_weapons[i], tenchu_rfd::WEAPON_CHOICES);
                self.game.set_player_weapon(i, id)?;
                self.settings.rfd_weapons[i] = id;
            }
            Item::RfdExtraVoices => {
                self.settings.rfd_extra_voices = delta.is_none() || !self.settings.rfd_extra_voices;
                self.game.set_extra_voices(self.settings.rfd_extra_voices);
            }
            Item::RfdVoice(i) => {
                let id = step(
                    self.settings.rfd_voices[i],
                    tenchu_assets::darkness::sounds::bank_count(true),
                );
                self.game.set_player_voice(i, id)?;
                self.settings.rfd_voices[i] = id;
            }
            _ => unreachable!(),
        }
        Ok(())
    }

    fn prepare_audio(&mut self) {
        self.panel
            .combat_sounds
            .library
            .set_rfd(self.path.clone(), self.game.audio_shortcuts());
        self.step = false;
        self.stop_preview();
        self.reset_input();
    }

    pub(super) fn close_audio(&mut self) {
        self.panel.combat_sounds.open = false;
        self.edit(Edit::CombatSound(crate::audio::replacements::Event::Stop));
    }

    pub(super) fn edit(&mut self, edit: Edit) {
        if let Some(reason) = Runtime::Darkness.unavailable_edit(&edit) {
            self.panel.notice = reason.into();
            return;
        }
        self.panel.notice.clear();
        if matches!(
            edit,
            Edit::Change(Item::Rewind, _)
                | Edit::PlayRewindForward
                | Edit::ResumeRewind
                | Edit::SeekRewind(_)
                | Edit::SelectRewind(_)
                | Edit::RecordedVisuals(_)
                | Edit::ExportRewind
                | Edit::ImportRewind
        ) {
            return self.rewind_action(edit);
        }
        match edit {
            Edit::Multiplayer => return self.open_room(),
            Edit::Benchmark => {
                self.benchmarks.ui.open = true;
                self.step = false;
                self.reset_input();
                return;
            }
            Edit::Diagnostics => {
                self.reports.requested = true;
                return;
            }
            Edit::Change(Item::Reset, _) => {
                self.stop_preview();
                self.settings = Settings::default();
                self.randomizer.restore_defaults(&mut self.settings);
                self.inspection = Default::default();
                self.environment.poses = Default::default();
                self.practice
                    .restore_defaults(&mut self.game, &self.settings, &mut self.debug);
                self.apply_players();
                self.controls
                    .reserve_keyboard(self.settings.rfd_keyboard_first);
                self.reset_input();
                self.reset_drawing = true;
                return self.save_settings();
            }
            Edit::Change(Item::StateSlot, step) => {
                self.debug.state_slot =
                    (i32::from(self.debug.state_slot) + step.signum()).rem_euclid(5) as u8;
                return;
            }
            Edit::Reset(Item::StateSlot) => {
                self.debug.state_slot = 0;
                return;
            }
            Edit::Change(item @ (Item::SaveState | Item::LoadState), _) => {
                return self.state_action(item == Item::SaveState);
            }
            _ => {}
        }
        if matches!(edit, Edit::Change(Item::ReloadAssets, _)) {
            self.reload_artwork();
            return;
        }
        if let Edit::Change(item, _) | Edit::Reset(item) = edit {
            let delta = if let Edit::Change(_, step) = edit {
                Some(step)
            } else {
                None
            };
            if matches!(
                item,
                Item::RfdBody(0..2)
                    | Item::RfdMoveset(0..2)
                    | Item::RfdWeapon(0..2)
                    | Item::RfdVoice(0..2)
                    | Item::RfdExtraVoices
            ) {
                return match self.edit_player(item, delta) {
                    Ok(()) => self.save_settings(),
                    Err(e) => self.notice(e),
                };
            }
            match self.practice.change(
                &mut self.game,
                &mut self.settings,
                &mut self.debug,
                item,
                delta,
            ) {
                Ok(true) => {
                    if matches!(item, Item::GameplayPreset | Item::ResetTweaks) {
                        self.controls.clear();
                    }
                    return self.save_settings();
                }
                Err(e) => return self.notice(e),
                Ok(false) => {}
            }
            match inspection::change(&mut self.game, &mut self.debug, &self.panel, item, delta) {
                Err(e) => return self.notice(e),
                Ok(true) => {
                    if matches!(
                        item,
                        Item::FreeCamera
                            | Item::Overhead
                            | Item::FocusActor
                            | Item::FocusPlayer
                            | Item::FollowActor
                            | Item::RestoreCamera
                            | Item::PickActorPosition
                            | Item::PickTeleport
                            | Item::Teleport
                    ) && delta.is_some()
                    {
                        self.toggle();
                    }
                    return;
                }
                Ok(false) => {}
            }
        }
        match edit {
            Edit::Randomizer | Edit::Change(Item::Randomizer, _) => {
                return self.toggle_randomizer();
            }
            Edit::GameplayPreset(index) => {
                if let Err(e) =
                    self.practice
                        .preset(&mut self.game, &mut self.settings, &mut self.debug, index)
                {
                    return self.notice(e);
                }
                self.controls.clear();
            }
            Edit::Title(Runtime::Darkness) => {
                match self.restart(None) {
                    Ok(()) => self.panel.open = false,
                    Err(error) => self.notice(error),
                }
                return;
            }
            Edit::Title(target) => {
                self.destination = Some(target.destination());
                return;
            }
            Edit::Campaign(id) => {
                if let Err(error) = self.select_campaign(id) {
                    self.notice(error);
                }
                return;
            }
            Edit::Coordinate(axis, value) => {
                self.debug.target[axis] = value;
                return;
            }
            Edit::CombatSound(event) => {
                self.panel
                    .combat_sounds
                    .apply(event, self.audio.as_ref().map(Pcm::output));
                self.reset_input();
                return;
            }
            Edit::WeatherPreview(seconds) => {
                self.environment.weather.advance(
                    &self.game,
                    &self.settings.graphics.weather,
                    Some(seconds),
                );
                return;
            }
            Edit::Change(Item::ClearBlood, _) => {
                self.environment.blood.clear();
                return;
            }
            Edit::Change(Item::ClearFootprints, _) => {
                self.environment.weather.clear_tracks();
                return;
            }
            Edit::Change(Item::ClearWeather, _) => {
                self.environment.impacts.clear_weather();
                self.settings.graphics.weather.mode = settings::WeatherMode::Clear;
                self.environment.weather.advance(
                    &self.game,
                    &self.settings.graphics.weather,
                    Some(0),
                );
            }
            Edit::Change(Item::ShadowPreview, _) => {
                if !self.game.state().playing() {
                    return self.notice("Start a mission to preview shadows.".into());
                }
                if let Err(e) = self.debug.change_tool(&self.game, Item::PlayerLight, 1) {
                    return self.notice(e);
                }
                let blobs = self.settings.graphics.blob_shadows;
                self.settings.shadow_preview();
                self.settings.graphics.blob_shadows = blobs;
                self.settings.graphics.rfd_stencil_shadows = false;
                self.notice("Close F1 to see the shadow as you move.".into());
            }
            Edit::Change(Item::FocusLight, _) => {
                match lighting::focus(
                    &self.game,
                    &mut self.debug,
                    &self.settings.graphics.lighting,
                ) {
                    Ok(name) => {
                        self.settings.graphics.lighting.markers = true;
                        self.notice(format!("Focused on {name}"));
                    }
                    Err(e) => return self.notice(e),
                }
            }
            Edit::Change(Item::RecenterOrbit, _) => {
                self.recenter_orbit();
                return;
            }
            Edit::Controls => {
                self.controls.clear();
                self.controls.editor.open = true;
                return;
            }
            Edit::PresetLibrary => {
                self.presets.open = true;
                return;
            }
            Edit::Preference(pref) => pref.apply(&mut self.settings),
            Edit::Preset(choice) => {
                if let Err(e) = self.presets.library.apply(choice, &mut self.settings) {
                    self.panel.notice = e;
                    return;
                }
            }
            Edit::Change(Item::Preset, delta) => {
                let library = &self.presets.library;
                let list = library.choices();
                let current = library.current(&self.settings);
                let i = list.iter().position(|(choice, _)| Some(*choice) == current);
                let index = i.map_or(if delta < 0 { list.len() - 1 } else { 0 }, |i| {
                    (i as i32 + delta).rem_euclid(list.len() as i32) as usize
                });
                return self.edit(Edit::Preset(list[index].0));
            }
            Edit::Change(Item::Antialiasing, delta) => {
                let active = supported_samples(&self.samples, self.settings.graphics.samples);
                self.settings.graphics.samples =
                    settings::edit::cycle(active, &self.samples, delta);
            }
            Edit::Reset(Item::Antialiasing) => self.settings.graphics.samples = 1,
            Edit::Change(Item::Pause, _) => {
                if !self.resume_preview() {
                    return;
                }
                self.paused = !self.paused;
                self.toggle();
                return;
            }
            Edit::Change(Item::Step, _) => {
                if !self.resume_preview() {
                    return;
                }
                self.paused = true;
                self.step = true;
                self.toggle();
                return;
            }
            Edit::Change(Item::Screenshot, _) => {
                self.screenshot = true;
                self.toggle();
                return;
            }
            Edit::Change(Item::PhotoMode, _) => {
                self.debug.photo_mode = !self.debug.photo_mode;
                self.toggle();
                return;
            }
            Edit::Change(Item::Speed, delta) => {
                self.debug.speed =
                    settings::edit::cycle(self.debug.speed, &[25, 50, 100, 200, 400, 0], delta);
                return;
            }
            Edit::Reset(Item::Speed) => {
                self.debug.speed = 100;
                return;
            }
            Edit::Reset(Item::PhotoMode) => {
                self.debug.photo_mode = false;
                return;
            }
            Edit::Change(item, delta) => {
                if !item.change_setting(&mut self.settings, delta) {
                    return;
                }
            }
            Edit::Reset(item) => {
                if !item.reset_setting(&mut self.settings) {
                    return;
                }
            }
            _ => return,
        }
        self.save_settings();
    }

    fn panel_rows(&self) -> Vec<settings::menu::Row> {
        settings::menu::rows_for(
            Runtime::Darkness,
            self.panel.page,
            &self.settings,
            &self.debug,
            self.paused,
        )
    }

    fn navigate(&mut self, action: Action) {
        if matches!(action, Action::Back) {
            self.keyboard(KeyCode::Escape, true, false);
            return;
        }
        if self.controls.editor.open || self.presets.open || self.panel.campaigns.open {
            return;
        }
        let rows = self.panel_rows();
        self.panel.row = self.panel.row.min(rows.len().saturating_sub(1));
        let Some(row) = rows.get(self.panel.row) else {
            return;
        };
        if let Some(delta) = self.panel.action(action, rows.len())
            && (!row.item.button() || matches!(action, Action::Confirm | Action::Start))
        {
            self.edit(Edit::Change(row.item, delta));
        }
    }

    pub(super) fn controller(&mut self, pressed: u16) {
        use tenchu_core::input::{L1, R1};
        if self.controls.capturing() {
            return;
        }
        if self.panel.campaigns.open
            || self.panel.combat_sounds.open
            || self.panel.touch_controls
            || self.panel.model_picker
        {
            if let Some(controls::Command::Menu(Action::Back)) =
                controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
            {
                if self.panel.combat_sounds.open {
                    self.close_audio();
                } else {
                    self.panel.campaigns.open = false;
                    self.panel.model_picker = false;
                    self.panel.touch_controls = false;
                }
            }
            return;
        }
        if pressed & L1 != 0 {
            self.panel.page(-1);
        } else if pressed & R1 != 0 {
            self.panel.page(1);
        } else if let Some(controls::Command::Menu(action)) =
            controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
        {
            self.navigate(action);
        }
    }

    fn navigation(&mut self, ctx: &egui::Context) {
        if self.presets.open
            || self.controls.editor.open
            || self.panel.campaigns.open
            || self.panel.model_picker
            || self.panel.search.active()
            || ctx.wants_keyboard_input()
        {
            return;
        }
        ctx.input_mut(|keys| {
            use egui::{Key as K, Modifiers as M};
            if keys.consume_key(M::SHIFT, K::Tab) || keys.consume_key(M::NONE, K::PageUp) {
                self.panel.page(-1);
            }
            if keys.consume_key(M::NONE, K::Tab) || keys.consume_key(M::NONE, K::PageDown) {
                self.panel.page(1);
            }
            if self.panel.can_reset_selected() && keys.consume_key(M::NONE, K::R) {
                let rows = self.panel_rows();
                if let Some(item) = self
                    .panel
                    .hovered
                    .or_else(|| rows.get(self.panel.row).map(|r| r.item))
                {
                    self.edit(Edit::Reset(item));
                }
            }
            for (k, a) in [
                (K::ArrowLeft, Action::Left),
                (K::ArrowRight, Action::Right),
                (K::ArrowUp, Action::Up),
                (K::ArrowDown, Action::Down),
                (K::Space, Action::Confirm),
                (K::Enter, Action::Confirm),
            ] {
                if keys.consume_key(M::NONE, k) {
                    self.navigate(a);
                }
            }
        });
    }

    pub(super) fn show_touch(&mut self, ctx: &egui::Context) {
        use crate::touch::Mode;
        if self.panel.touch_controls {
            self.touch.suspend();
            self.controls.touch(self.touch.sample());
            return;
        }
        let tools = self.multiplayer.open
            || self.panel.open
            || self.launcher
            || self.randomizer.open()
            || self.benchmarks.active()
            || self.reports.dialog.active();
        let mode = if self.title() {
            Mode::Title
        } else if self.debug.camera.is_some() {
            Mode::FreeCamera
        } else if self.paused {
            Mode::Paused
        } else if self.game.state().playing() {
            Mode::Gameplay
        } else {
            Mode::Menus
        };
        self.touch.bandage = self.settings.rfd_bleeding.enabled;
        self.touch
            .layout(ctx.screen_rect(), self.settings.touch, mode, tools, true);
        self.controls.touch(self.touch.sample());
        if !self.debug.photo_mode || tools {
            self.touch.paint(ctx, self.settings.touch);
        }
    }

    pub(super) fn show(&mut self, ctx: &egui::Context) {
        if self.benchmarks.active() {
            self.benchmarks.show(ctx);
            if !self.benchmarks.active() {
                self.reset_input();
            }
            return;
        }
        if !self.debug.photo_mode && !self.launcher {
            self.bleeding_hud(ctx);
            self.inspection_overlay(ctx);
        }
        if self.launcher {
            self.launcher(ctx);
        }
        if self.panel.open
            || self.debug.rewind.is_some_and(|r| r.preview || r.playing)
                && !self.launcher
                && !self.randomizer.open()
        {
            let was_open = self.panel.open;
            let audio_open = self.panel.combat_sounds.open;
            if was_open && !audio_open && !self.panel.touch_controls {
                self.navigation(ctx);
            }
            if self.panel.page == settings::menu::Page::PlayerModel {
                self.cast.load(&mut self.panel, false);
                if let Some(id) = self.panel.cast.requested.take() {
                    self.load_portrait(ctx, &id);
                }
            }
            let edits = overlay::show(
                ctx,
                &mut self.panel,
                overlay::State {
                    runtime: Runtime::Darkness,
                    settings: &self.settings,
                    debug: &self.debug,
                    paused: self.paused,
                    lights: lighting::active(
                        &self.game,
                        &self.debug,
                        &self.settings.graphics,
                        &self.environment.impacts,
                    )
                    .len(),
                    samples: &self.samples,
                },
                Some(&self.presets.library),
                None,
            );
            if !audio_open && self.panel.combat_sounds.open {
                self.prepare_audio();
            }
            for edit in edits {
                self.edit(edit);
            }
            if was_open {
                if let Some(choice) = self.presets.show(ctx, &self.settings) {
                    self.edit(Edit::Preset(choice));
                }
                self.controls.show_bindings(ctx);
                if self.settings.rfd_keyboard_first != self.controls.keyboard_first() {
                    self.settings.rfd_keyboard_first = self.controls.keyboard_first();
                    self.save_settings();
                }
                if !self.panel.open {
                    self.reset_input();
                }
            }
        }
        if self.randomizer.open() {
            self.show_randomizer(ctx);
            return;
        }
        if self.debug.photo_mode {
            return;
        }
        if self.settings.show_performance {
            self.performance.show(
                ctx,
                &mut self.settings.show_performance,
                self.panel.open,
                false,
                false,
            );
        }
        if self.settings.show_fps {
            egui::Area::new("rfd-fps".into())
                .anchor(egui::Align2::RIGHT_TOP, [-12., 12.])
                .show(ctx, |ui| {
                    ui.label(format!("{:.0} FPS", self.fps));
                });
        }
        if let Some((message, time)) = &self.message
            && time.elapsed().as_secs() < 5
        {
            egui::Area::new("rfd-notice".into())
                .anchor(egui::Align2::CENTER_TOP, [0., 10.])
                .show(ctx, |ui| {
                    ui.label(message);
                });
        }
        if self.holding_death() && !self.launcher && !self.panel.open {
            egui::Area::new("rfd-death".into())
                .anchor(egui::Align2::CENTER_BOTTOM, [0., -16.])
                .show(ctx, |ui| {
                    if ui
                        .button("Proceed to game over  ·  Enter / Confirm / Start")
                        .clicked()
                    {
                        self.finish_death();
                    }
                });
        }
        if self.title() {
            egui::Area::new("rfd-title".into())
                .anchor(egui::Align2::CENTER_BOTTOM, [0., -6.])
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("◀ Tenchu 2").clicked() {
                            self.destination = Some(Destination::Tenchu2);
                        }
                        if ui.button("Tenchu Kurenai ▶").clicked() {
                            self.destination = Some(Destination::Kurenai);
                        }
                        if ui.button("Shinobi Gaisen").clicked() {
                            self.destination = Some(Destination::Gaisen);
                        }
                        if self.touch.visible(self.settings.touch) {
                            return;
                        }
                        if ui.button("Settings · F1").clicked() {
                            self.toggle();
                        }
                        if ui.button("Quick launcher · F6").clicked() {
                            self.launcher = true;
                            self.reset_input();
                        }
                    });
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign_saves::{Catalog, Game as SavedGame};

    #[test]
    #[ignore = "requires registered T2 JP and TENCHU_RFD_DISC"]
    fn combine_t2_and_xbox_on_both_players_and_restore_their_selections() -> Result<()> {
        use tenchu_rfd::fixtures;
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut s = Session::new(path.clone(), crate::source::open_disc(&path)?, false, false)?;
        s.settings = Settings::default();
        s.replace_game(
            Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?,
            false,
        );
        s.cast.load(&mut s.panel, true);
        let t2 = "tenchu2-jp:tatumaru";
        for (item, id) in [
            (Item::RfdBody(0), "bs02"),
            (Item::RfdMoveset(0), t2),
            (Item::RfdBody(1), t2),
            (Item::RfdMoveset(1), "Rikimaru"),
        ] {
            let choices = if matches!(item, Item::RfdBody(_)) {
                &s.panel.player_models
            } else {
                &s.panel.moveset_models
            };
            let index = choices
                .iter()
                .position(|(key, _)| key == id)
                .ok_or_else(|| format!("Missing {id} · {}", s.panel.cast.status))?;
            s.edit_player(item, Some(index as i32))?;
        }
        let saved = serde_json::to_vec(&s.settings).unwrap();
        s.settings = serde_json::from_slice(&saved).unwrap();
        s.reset_game(false);
        fixtures::split_screen(&mut s.game, true)?;
        let tick = |game: &mut Game| {
            game.tick([
                Some(tenchu_rfd::Pad::default()),
                Some(tenchu_rfd::Pad::default()),
                None,
                None,
            ])
        };
        tick(&mut s.game)?;
        let checkpoint = s.checkpoint(&mut crate::rewind::Recorder::default())?;
        for slot in 0..2 {
            s.edit_player(Item::RfdBody(slot), None)?;
            s.edit_player(Item::RfdMoveset(slot), None)?;
        }
        tick(&mut s.game)?;
        assert!(s.game.player_body(1).is_none());
        assert_eq!(s.settings.rfd_style(0), "Original");
        s.restore_state(checkpoint.decode()?, None)?;
        assert_eq!(s.game.player_body(0), Some("bs02"));
        assert_eq!(s.game.player_body(1), Some(t2));
        assert_eq!(s.settings.rfd_style(0), t2);
        assert_eq!(s.settings.rfd_style(1), "Rikimaru");
        assert_eq!(s.settings.rfd_movesets, [3, 1]);
        assert_eq!(s.game.state().players[0].model, 9);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn versus_movesets_are_selectable_and_persist_for_both_players() -> Result<()> {
        use tenchu_rfd::{Pad, arena::FIGHTERS, fixtures};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, false)?;
        session.settings = Settings::default();
        session.reset_game(false);
        for (i, f) in FIGHTERS.iter().enumerate() {
            let (id, label) = session
                .panel
                .player_models
                .iter()
                .find(|(id, _)| id == f.body)
                .ok_or_else(|| format!("Missing body for {}", f.name))?;
            assert_eq!(session.panel.moveset_models[i + 1].0, f.name);
            let mut saved = session.settings.clone();
            saved.rfd_movesets[0] = i + 1;
            saved.validate();
            assert_eq!(saved.rfd_style(0), f.name);
            if i < tenchu_assets::darkness::arena::GRID_FIGHTERS {
                assert_eq!(session.panel.player_models[i + 1].0, f.body);
                assert!(label.contains(f.name), "{label}");
            }
            let portrait = session.cast.preview(&session.game, &path, id)?;
            assert!(portrait.pixels.iter().any(|p| *p != egui::Color32::BLACK));
            if id == "em04-tex2" {
                let red = session.cast.preview(&session.game, &path, "em04")?;
                assert_ne!(portrait.pixels, red.pixels);
            }
        }
        assert!(session.settings.rfd_extra_voices);
        assert_eq!(Runtime::Darkness.unavailable(Item::RfdExtraVoices), None);
        session.edit_player(Item::RfdExtraVoices, Some(1))?;
        for (slot, body, moves) in [(0, "pl11", "Onikage"), (1, "em04-tex2", "Jonin (blue)")] {
            let index = session
                .panel
                .player_models
                .iter()
                .position(|(key, _)| key == body)
                .unwrap();
            session.edit_player(Item::RfdBody(slot), Some(index as i32))?;
            let index = session
                .panel
                .moveset_models
                .iter()
                .position(|(key, _)| key == moves)
                .unwrap();
            session.edit_player(Item::RfdMoveset(slot), Some(index as i32))?;
        }
        session.settings =
            serde_json::from_slice(&serde_json::to_vec(&session.settings).unwrap()).unwrap();
        session.settings.validate();
        session.reset_game(false);
        assert!(!session.settings.rfd_extra_voices);
        session.edit_player(Item::RfdExtraVoices, None)?;
        assert!(session.settings.rfd_extra_voices);
        assert_eq!(session.settings.rfd_style(0), "Onikage");
        assert_eq!(session.settings.rfd_style(1), "Jonin (blue)");
        fixtures::split_screen(&mut session.game, true)?;
        assert_eq!(session.game.state().players.map(|p| p.model), [17, 39]);
        assert_eq!(session.game.player_body(0), Some("pl11"));
        assert_eq!(session.game.player_body(1), Some("em04-tex2"));
        let checkpoint = session.checkpoint(&mut crate::rewind::Recorder::default())?;
        for i in 0..2 {
            session.edit_player(Item::RfdMoveset(i), None)?;
            assert_eq!(session.settings.rfd_style(i), "Original");
        }
        session.restore_state(checkpoint.decode()?, None)?;
        session
            .game
            .tick([Some(Pad::default()), Some(Pad::default()), None, None])?;
        assert_eq!(session.settings.rfd_style(1), "Jonin (blue)");
        assert_eq!(session.game.state().players.map(|p| p.model), [17, 39]);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn movesets_survive_retro_and_change_at_stage_load() -> Result<()> {
        use crate::settings::{
            gameplay,
            menu::{Page, rows_for},
        };
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, false)?;
        session.settings = Settings {
            retro: true,
            ..Default::default()
        };
        session.reset_game(false);
        for (slot, step, name) in [(0, 3, "Tesshu"), (1, 1, "Rikimaru")] {
            let item = Item::RfdMoveset(slot);
            assert!(Runtime::Darkness.unavailable(item).is_none());
            assert!(Runtime::Gaisen.unavailable(item).is_some());
            session.edit_player(item, Some(step))?;
            assert!(
                rows_for(
                    Runtime::Darkness,
                    Page::PlayerModel,
                    &session.settings,
                    &session.debug,
                    true
                )
                .iter()
                .any(|row| row.item == item && row.value == name)
            );
        }
        let saved: Settings =
            serde_json::from_slice(&serde_json::to_vec(&session.settings).unwrap()).unwrap();
        assert_eq!(saved.rendering().rfd_movesets, [3, 1]);
        assert!(
            gameplay::current_for(Runtime::Darkness, &session.settings, &session.debug).is_none()
        );
        tenchu_rfd::fixtures::enter_mission(
            &mut session.game,
            Mission {
                hero: Hero::Ayame,
                stage: 0,
                ..Default::default()
            },
        )?;
        assert_eq!(session.game.state().players[0].model, 9);
        assert!(session.game.allows_extra(0, 26));
        session.practice.preset(
            &mut session.game,
            &mut session.settings,
            &mut session.debug,
            0,
        )?;
        assert_eq!(session.settings.rfd_movesets, [0; 2]);
        session
            .game
            .tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
        assert_eq!(session.game.state().players[0].model, 9);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn restore_defaults_during_a_roll_preserves_both_missions() -> Result<()> {
        use crate::randomizer::{Document, Editor, Player, Range, Run, Source};
        use tenchu_rfd::{campaign::Mission, fixtures::wait_for_mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut s = Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        let root = std::env::temp_dir().join(format!("rfd-defaults-{}", std::process::id()));
        s.store.path = root.join("settings.json");
        s.randomizer.editor = Editor::for_source(root.join("run.json"), Source::Darkness);
        let mission = Mission::default();
        s.settings = Settings::default();
        s.settings.experiment.remember = true;
        s.settings.experiment.god_mode = true;
        s.settings.sight_percent = 25;
        s.settings.rfd_keyboard_first = true;
        s.controls.reserve_keyboard(true);
        s.settings.retro = true;
        s.settings.rfd_weapons = [1, 2];
        s.reset_game(true);
        s.game.start_mission(mission)?;
        wait_for_mission(&mut s.game, mission)?;
        s.practice.sync(&mut s.game, &s.settings, &mut s.debug)?;
        assert!(s.debug.god_mode);
        let original = *s.game.state();
        let save = s.game.save().map(<[u8]>::to_vec);
        let mut run = Run::new(Document::for_source(Source::Darkness));
        run.document.rules.player = Player::Chosen;
        run.document.rules.layout = 1;
        run.document.rules.keep_active = true;
        run.document.rules.sight = Range::new(50, 50);
        run.document.rules.item_count = Range::new(13, 13);
        s.start_roll(run)?;
        wait_for_mission(&mut s.game, mission)?;
        let rolled = *s.game.state();
        let actors = s.game.actors().to_vec();
        s.debug.hitboxes = true;
        s.debug.speed = 400;
        s.paused = true;
        s.edit(Edit::Change(Item::Reset, 1));
        assert!(s.panel.notice.is_empty(), "{}", s.panel.notice);
        assert!(!s.controls.keyboard_first() && !s.debug.hitboxes && s.paused);
        assert_eq!(s.debug.speed, 100);
        assert_eq!(s.game.player_weapon(0), 0);
        assert_eq!(s.game.player_weapon(1), 0);
        assert_eq!(s.debug.sight_percent, 50);
        assert!(s.settings.keep_enemies_active);
        assert!(!s.debug.inventory.is_empty());
        assert_eq!(s.game.state(), &rolled);
        assert_eq!(s.game.actors(), actors);
        assert_eq!(s.store.load()?, Settings::default());
        s.end_randomizer();
        assert_eq!(s.settings, Settings::default());
        assert!(!s.debug.god_mode);
        assert_eq!(s.debug.sight_percent, 100);
        assert_eq!(s.game.state(), &original);
        assert_eq!(s.game.save(), save.as_deref());
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn fast_loading_preserves_the_route_and_stops_at_the_intro() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = Settings::default();
        session.reset_game(true);
        let mission = Mission {
            hero: Hero::Ayame,
            stage: 1,
            layout: 0,
            difficulty: 1,
        };
        session.game.start_mission(mission)?;
        let mut reference = Game::open(
            crate::source::open_disc(&path)?,
            load(&session.save_path)?,
            Box::<tenchu_rfd::Xmv>::default(),
        )?;
        reference.advance_to_title()?;
        reference.start_mission(mission)?;
        let pads = session.controls.xbox_pads();
        for _ in 0..300 {
            if session.game.state().loading_stage() {
                break;
            }
            session.game.tick(pads)?;
            reference.tick(pads)?;
        }
        assert!(session.game.state().loading_stage());
        let mut ticks = 0;
        while reference.state().loading_stage() && ticks < 2000 {
            reference.tick(pads)?;
            ticks += 1;
        }
        assert!(!reference.state().loading_stage());
        assert!(ticks > 600);
        let start = session.game.state().total;
        session.paused = true;
        session.update(session.last, &mut Default::default())?;
        assert_eq!(session.game.state().total, start);
        session.step = true;
        session.update(session.last, &mut Default::default())?;
        assert_eq!(session.game.state().total, start + 1);
        session.paused = false;
        assert!(Item::RfdFastLoading.change_setting(&mut session.settings, 1));
        session.update(session.last, &mut Default::default())?;
        assert_eq!(session.game.state().total, start + 1);
        assert!(Item::RfdFastLoading.change_setting(&mut session.settings, 1));
        for _ in 0..200 {
            if !session.game.state().loading_stage() {
                break;
            }
            session.update(Instant::now(), &mut Default::default())?;
        }
        assert_eq!(session.game.state(), reference.state());
        assert_eq!(session.game.samples(), reference.samples());
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn death_hold_stops_fast_forward_and_respects_menus_and_step() -> Result<()> {
        use tenchu_rfd::{
            campaign::{Hero, Mission},
            fixtures,
        };
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings = Settings::default();
        session.settings.pause_in_menu = false;
        session.settings.wait_after_death = true;
        session.settings.live_death_scene = false;
        session.settings.cutscene_speed = 8;
        session.reset_game(true);
        let mission = Mission {
            hero: Hero::Ayame,
            stage: 1,
            layout: 1,
            difficulty: 1,
        };
        session.game.start_mission(mission)?;
        fixtures::wait_for_mission(&mut session.game, mission)?;
        session.game.defeat_player()?;
        for _ in 0..50 {
            session.update(
                session.last + Duration::from_millis(240),
                &mut Default::default(),
            )?;
            if session.holding_death() {
                break;
            }
        }
        assert!(session.holding_death());
        let state = *session.game.state();
        assert_eq!((state.mode, state.phase), (5, 3));
        session.update(
            session.last + Duration::from_secs(1),
            &mut Default::default(),
        )?;
        assert_eq!(session.game.state(), &state);
        session.toggle();
        session.keyboard(KeyCode::Enter, true, false);
        session.update(
            session.last + Duration::from_millis(100),
            &mut Default::default(),
        )?;
        assert!(session.holding_death());
        assert_eq!(session.game.state(), &state);
        session.toggle();
        session.keyboard(KeyCode::F3, true, false);
        session.keyboard(KeyCode::F4, true, false);
        session.update(session.last, &mut Default::default())?;
        assert_eq!(session.game.state(), &state);
        assert!(Item::LiveDeathScene.change_setting(&mut session.settings, 1));
        session.keyboard(KeyCode::F4, true, false);
        session.update(session.last, &mut Default::default())?;
        assert_eq!(session.game.state().total, state.total + 1);
        assert!(session.holding_death());
        session.keyboard(KeyCode::F3, true, false);
        session.update(
            session.last + Duration::from_millis(50),
            &mut Default::default(),
        )?;
        assert!(session.game.state().total > state.total + 1);
        session.keyboard(KeyCode::Enter, true, true);
        assert!(session.holding_death());
        session.keyboard(KeyCode::Enter, true, false);
        assert!(!session.holding_death());
        session.update(
            session.last + Duration::from_millis(50),
            &mut Default::default(),
        )?;
        assert_eq!(session.game.state().phase, 20);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn custom_audio_captures_shortcuts_and_pauses_even_with_live_menus() -> Result<()> {
        use crate::audio::output::{Command, Output};
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.settings.pause_in_menu = false;
        session.settings.music_while_paused = true;
        let (output, commands) = Output::recording();
        session.audio = Some(Pcm::connect(output));
        session.toggle();
        session.panel.combat_sounds.open(true);
        session.prepare_audio();
        let state = *session.game.state();
        let choices = &session.panel.combat_sounds.library.shortcuts;
        assert_eq!(
            choices
                .iter()
                .filter(|s| s.id.starts_with("rfd:music:"))
                .count(),
            66
        );
        session.keyboard(KeyCode::F4, true, false);
        session.keyboard(KeyCode::F7, true, false);
        session.update(
            session.last + Duration::from_millis(100),
            &mut Default::default(),
        )?;
        assert_eq!(session.game.state(), &state);
        assert!(!session.randomizer.open());
        session.keyboard(KeyCode::Escape, true, false);
        assert!(session.panel.open && !session.panel.combat_sounds.open);
        assert!(matches!(
            commands.try_iter().last(),
            Some(Command::Preview(None))
        ));
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn switch_campaigns_and_handle_a_damaged_copy() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut session =
            Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
        session.toggle();
        session.edit(Edit::Randomizer);
        assert!(session.randomizer.open() && !session.panel.open);
        session.keyboard(KeyCode::Escape, true, false);
        assert!(session.title());
        let root = std::env::temp_dir().join(format!("rfd-campaigns-{}", std::process::id()));
        let base = root.join("progress.sav");
        let mut data = tenchu_rfd::save::SaveData::default();
        data.difficulty = 2;
        let original = data.encode();
        store(&base, Some(&original))?;
        let mut catalog = Catalog::load(base.clone())?;
        let copy = catalog.create("Second", Some(0))?;
        let fresh = catalog.create("Fresh", None)?;
        session.toggle();
        session
            .panel
            .campaigns
            .open_at(SavedGame::Darkness, base.clone())?;
        session.edit(Edit::Campaign(copy));
        assert!(session.title());
        assert_eq!(session.game.state().difficulty, 2);
        assert_eq!(session.game.save(), Some(original.as_slice()));
        assert_eq!(session.save_path, catalog.path(copy)?);
        assert_eq!(Catalog::active_path(base.clone())?, session.save_path);

        session.restart(Some(tenchu_rfd::campaign::Mission::default()))?;
        session.toggle();
        session
            .panel
            .campaigns
            .open_at(SavedGame::Darkness, base.clone())?;
        session.edit(Edit::Campaign(fresh));
        assert!(session.title());
        assert!(!session.quick.practicing);
        assert!(session.game.save().is_none());
        assert_eq!(session.game.state().auto_load, 20);
        session.toggle();
        session
            .panel
            .campaigns
            .open_at(SavedGame::Darkness, base.clone())?;
        storage::atomic_write(&catalog.path(copy)?, b"damaged")?;
        let tick = session.game.state().total;
        session.edit(Edit::Campaign(copy));
        assert!(session.panel.campaigns.open);
        assert!(session.panel.notice.contains("Invalid"));
        assert_eq!(session.game.state().total, tick);
        assert_eq!(Catalog::active_path(base.clone())?, catalog.path(fresh)?);
        assert_eq!(session.save_path, catalog.path(fresh)?);
        session.edit(Edit::Campaign(0));
        assert!(session.title());
        assert_eq!(load(&base)?, Some(original));
        assert_eq!(session.save_path, base);
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}

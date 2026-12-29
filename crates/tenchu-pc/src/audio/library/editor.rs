use super::*;
use crate::audio::output::{Command, Output};
#[cfg(not(target_arch = "wasm32"))]
use crate::level_editor::custom::FILE_LIMIT;
use crate::level_editor::custom::{Asset, Kind};
use tenchu_audio::library::{Original, Recent};
#[cfg(not(target_arch = "wasm32"))]
mod darkness;
mod kurenai;

#[derive(Clone)]
pub enum Event {
    #[cfg(not(target_arch = "wasm32"))]
    Darkness(darkness::Event),
    #[cfg(not(target_arch = "wasm32"))]
    Music(Arc<tenchu_assets::audio::stream::Clip>),
    Save,
    ImportAudio,
    ImportPack,
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    LinkDirectory,
    Reload,
    Export,
    Original,
    Variant(usize),
    Pause(bool),
    Stop,
    RemoveVariant(usize),
    Restore,
    Enable(bool),
    PackEnabled(usize, bool),
    RemovePack(usize),
}

#[derive(Default)]
pub struct Editor {
    preferences: Preferences,
    effective: BTreeMap<String, Entry>,
    selected: Option<String>,
    draft: Entry,
    query: String,
    configured_only: bool,
    action_only: bool,
    original: Option<Original>,
    pub(crate) shortcuts: Vec<Recent>,
    #[cfg(not(target_arch = "wasm32"))]
    rfd_path: Option<std::path::PathBuf>,
    kurenai: Option<kurenai::Kurenai>,
    #[cfg(not(target_arch = "wasm32"))]
    loading: Option<crate::audio::loader::Loader>,
    pending: Option<String>,
    notice: String,
    preview: bool,
    preview_paused: bool,
    #[cfg(not(target_arch = "wasm32"))]
    darkness: darkness::Browser,
}

impl Editor {
    pub fn open(&mut self) {
        (self.preferences, self.notice) = Preferences::load();
        let (effective, warnings) = self.preferences.effective();
        self.effective = effective;
        if !warnings.is_empty() {
            self.notice.push_str(&warnings);
        }
        self.refresh_selection();
    }

    fn refresh_selection(&mut self) {
        self.draft = self
            .selected
            .as_ref()
            .and_then(|id| self.effective.get(id))
            .cloned()
            .unwrap_or_default();
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_rfd(&mut self, path: std::path::PathBuf, shortcuts: Vec<Recent>) {
        self.rfd_path = Some(path);
        self.shortcuts = shortcuts;
        self.action_only = false;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, shortcuts_only: bool) -> Vec<Event> {
        (self.preview, self.preview_paused) = runtime().lock().unwrap().preview;
        let mut events = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(loader) = &self.loading {
            if let Some(result) = loader.poll() {
                self.loading = None;
                match result {
                    Ok((clip, _)) => events.push(Event::Music(clip)),
                    Err(error) => self.notice = error,
                }
            } else {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Loading music from disc…");
                    if ui.button("Cancel preview").clicked() {
                        events.push(Event::Stop);
                    }
                });
            }
        }
        let kurenai = self.kurenai.is_some();
        if kurenai {
            ui.label("Choose a recording or episode to replace. Personal settings take priority over installed packs. Exports include your Kurenai replacements and shortcuts. Disc recordings and connected music selections stay local.");
        } else if shortcuts_only {
            ui.label("Choose a combat recording or music cue. Music repeats while the game plays the cue. Effects keep the original channel’s timing and position.");
        } else {
            ui.label("Game paused. Play the original sound to identify it, then add your own audio. Most recently triggered sounds appear first.");
        }
        ui.horizontal_wrapped(|ui| {
            let mut enabled = self.preferences.enabled;
            if ui.checkbox(&mut enabled, "Enable sound library").changed() {
                events.push(Event::Enable(enabled));
            }
            if ui.button("Import pack ZIP…").clicked() {
                events.push(Event::ImportPack);
            }
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
            if ui.button("Link pack directory…").clicked() {
                events.push(Event::LinkDirectory);
            }
            if ui.button("Export pack…").clicked() {
                events.push(Event::Export);
            }
            if ui.button("Reload packs").clicked() {
                events.push(Event::Reload);
            }
        });
        if !self.preferences.packs.is_empty() {
            ui.collapsing(
                "Installed packs (later packs take priority; personal edits override packs)",
                |ui| {
                    for (i, pack) in self.preferences.packs.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            let mut enabled = pack.enabled;
                            if ui.checkbox(&mut enabled, &pack.name).changed() {
                                events.push(Event::PackEnabled(i, enabled));
                            }
                            if ui.small_button("Remove").clicked() {
                                events.push(Event::RemovePack(i));
                            }
                            if pack.directory.is_some() {
                                ui.weak("Linked directory/archive");
                            }
                        });
                    }
                },
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search labels, sound IDs or filenames…")
                    .desired_width(300.0),
            );
            ui.checkbox(&mut self.configured_only, "Configured only");
            if let Some(mode) = &mut self.kurenai {
                ui.checkbox(&mut mode.shared_weather, "Show shared weather")
                    .on_hover_text("Include rain, wind and thunder used by all games. These sounds stay out of Kurenai exports.");
            } else if self.shortcuts.is_empty() {
                ui.checkbox(&mut self.action_only, "Actions only");
            }
        });
        let weather = self
            .kurenai
            .as_ref()
            .is_some_and(|mode| mode.shared_weather);
        let visible = |id: &str| {
            id.starts_with("kurenai:") == kurenai || weather && id.starts_with("generated:")
        };
        if kurenai && self.selected.as_deref().is_some_and(|id| !visible(id)) {
            self.selected = None;
            self.original = None;
            self.refresh_selection();
            events.push(Event::Stop);
        }
        let recent: Vec<Recent> = if shortcuts_only {
            self.shortcuts.clone()
        } else {
            runtime()
                .lock()
                .unwrap()
                .recent
                .iter()
                .filter(|r| visible(&r.id))
                .cloned()
                .collect()
        };
        if kurenai {
            self.episode_selector(ui, &recent);
        }
        let mut rows: Vec<_> = recent
            .iter()
            .map(|r| (r.id.clone(), r.name.clone(), Some(r)))
            .collect();
        if !shortcuts_only {
            for id in self.effective.keys() {
                if visible(id) && !rows.iter().any(|(key, _, _)| key == id) {
                    rows.push((
                        id.clone(),
                        tenchu_audio::library::context_source(id).map_or_else(
                            || {
                                if weather && id.starts_with("generated:") {
                                    "Shared weather".into()
                                } else if kurenai {
                                    kurenai::saved_name(id)
                                } else {
                                    "Saved shared recording".into()
                                }
                            },
                            |(context, _)| context.label().into(),
                        ),
                        None,
                    ));
                }
            }
        }
        let query = self.query.to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt(("recent-sounds", shortcuts_only))
            .max_height((ui.ctx().screen_rect().height() * 0.24).clamp(60.0, 230.0))
            .show(ui, |ui| {
            if rows.is_empty() {
                ui.weak("No sounds captured yet. Return to the game, cause a sound, then reopen Custom audio.");
            }
            for (id, name, recent) in rows {
                if self.action_only && !id.starts_with("action:") { continue; }
                let entry = self.effective.get(&id);
                if self.configured_only && entry.is_none() {
                    continue;
                }
                let label = entry
                    .filter(|e| !e.label.is_empty())
                    .map_or(name.as_str(), |e| e.label.as_str());
                let filenames = entry.map(|e| e.variants.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default();
                let scope = if weather && id.starts_with("generated:") { " · shared weather" } else { "" };
                let search = format!("{label} {name} {id} {filenames}{scope}").to_lowercase();
                if !search.contains(&query) {
                    continue;
                }
                let badge = entry.map_or("", |e| {
                    if !e.enabled { " · original" }
                    else if e.muted { " · muted" }
                    else if e.variants.is_empty() { " · labeled" }
                    else { " · replaced" }
                });
                let short = &id[..id.len().min(22)];
                let count = recent.filter(|r| r.count != 0).map_or(String::new(), |r| format!(" · ×{}", r.count));
                if ui.selectable_label(
                    self.selected.as_ref() == Some(&id),
                    format!("{label}{badge}{count}{scope} · {short}")
                ).on_hover_text(&id).clicked() {
                    self.selected = Some(id);
                    self.original = recent.map(|r| r.original.clone());
                    self.refresh_selection();
                }
            }
        });
        if let Some(id) = self.selected.clone() {
            if let Some(recent) = recent.iter().find(|r| r.id == id) {
                self.original = Some(recent.original.clone());
            }
            ui.separator();
            if id.starts_with("kurenai:episode:") {
                ui.strong(kurenai::saved_name(&id));
                ui.small("Replaces the regular mission loops in this episode. Boss and final battle cues keep their own settings.");
            } else if weather && id.starts_with("generated:") {
                ui.small("Changes to this weather sound apply to all games. Kurenai exports exclude shared weather.");
            } else if kurenai {
                ui.small("A recording rule overrides its shortcut. Episode music rules take priority over individual cues.");
            } else if id.starts_with("rfd:music:") {
                ui.small(
                    "This cue has its own setting, even if another cue uses the same disc track.",
                );
            } else if let Some((context, source)) = tenchu_audio::library::context_source(&id) {
                ui.label(format!(
                    "Scope: {}. This recording in this action only.",
                    context.label()
                ));
                ui.small("This action takes priority over its shared recording. Restore original or mute to bypass a shared replacement.");
                if ui
                    .small_button("Edit shared recording (all actions)")
                    .clicked()
                {
                    self.selected = Some(source.into());
                    self.refresh_selection();
                    return events;
                }
            } else if !self.shortcuts.is_empty() {
                ui.small("This setting applies wherever the game uses the same recording.");
            } else {
                ui.small("Scope: shared recording, including every action without its own entry. Select an action row above to change just that use.");
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        self.original.is_some(),
                        egui::Button::new("▶ Play original"),
                    )
                    .clicked()
                {
                    events.push(Event::Original);
                }
                if ui
                    .add_enabled(
                        self.preview,
                        egui::Button::new(if self.preview_paused {
                            "▶ Resume preview"
                        } else {
                            "⏸ Pause preview"
                        }),
                    )
                    .clicked()
                {
                    events.push(Event::Pause(!self.preview_paused));
                }
                if ui
                    .add_enabled(self.preview, egui::Button::new("Stop preview"))
                    .clicked()
                {
                    events.push(Event::Stop);
                }
                if ui.button("Copy sound ID").clicked() {
                    ui.ctx().copy_text(id);
                }
            });
            if self.original.is_none() {
                ui.small("Play this sound in-game to make its original preview available.");
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Label");
                ui.add(
                    egui::TextEdit::singleline(&mut self.draft.label)
                        .char_limit(256)
                        .desired_width(260.0),
                );
                ui.checkbox(&mut self.draft.enabled, "Replacement enabled");
                ui.checkbox(&mut self.draft.muted, "Mute this sound");
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::Slider::new(&mut self.draft.gain, 0.0..=4.0).text("Replacement volume"),
                );
                egui::ComboBox::from_id_salt("sound-variants")
                    .selected_text(match self.draft.selection {
                        Selection::Random => "Random, no immediate repeats",
                        Selection::Cycle => "In order",
                        Selection::First => "First file only",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.draft.selection,
                            Selection::Random,
                            "Random, no immediate repeats",
                        );
                        ui.selectable_value(
                            &mut self.draft.selection,
                            Selection::Cycle,
                            "In order",
                        );
                        ui.selectable_value(
                            &mut self.draft.selection,
                            Selection::First,
                            "First file only",
                        );
                    });
            });
            for (i, asset) in self.draft.variants.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{}. {}", i + 1, asset.name));
                    if ui.small_button("Play").clicked() {
                        events.push(Event::Variant(i));
                    }
                    if ui.small_button("Remove").clicked() {
                        events.push(Event::RemoveVariant(i));
                    }
                });
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        self.draft.variants.len() < 32,
                        egui::Button::new("Add replacement / variant…"),
                    )
                    .clicked()
                {
                    events.push(Event::ImportAudio);
                }
                if ui.button("Save label / settings").clicked() {
                    events.push(Event::Save);
                }
                if ui.button("Restore original sound").clicked() {
                    events.push(Event::Restore);
                }
            });
            ui.small("WAV, Ogg/Vorbis, MP3 or FLAC · up to 32 variants. Original preview ignores all replacements. Labels/settings are saved with the button above.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !kurenai
            && let Some(event) = self.darkness.show(
                ui,
                self.rfd_path.as_deref(),
                self.selected.is_some() && self.draft.variants.len() < 32,
            )
        {
            events.push(Event::Darkness(event));
        }
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        events
    }

    fn install(&mut self, mut preferences: Preferences) -> Result<()> {
        share_assets(
            preferences.entries.values_mut().chain(
                preferences
                    .packs
                    .iter_mut()
                    .flat_map(|p| p.entries.values_mut()),
            ),
        );
        let notice = preferences.install()?;
        self.effective = preferences.effective().0;
        self.preferences = preferences;
        self.notice = if notice.is_empty() {
            "Sound library saved".into()
        } else {
            notice
        };
        self.refresh_selection();
        Ok(())
    }

    pub fn apply(&mut self, event: Event, output: Option<&Output>) {
        if let Err(error) = self.action(event, output) {
            self.notice = error;
        }
    }

    fn action(&mut self, event: Event, output: Option<&Output>) -> Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(
            event,
            Event::Original
                | Event::Variant(_)
                | Event::Stop
                | Event::Darkness(darkness::Event::Preview)
        ) {
            self.loading = None;
        }
        let mut prefs = self.preferences.clone();
        match event {
            #[cfg(not(target_arch = "wasm32"))]
            Event::Darkness(event) => self.darkness_action(event, output),
            #[cfg(not(target_arch = "wasm32"))]
            Event::Music(clip) => {
                if let Some(output) = output {
                    output.send(Command::OriginalPreview(Original::Stream(clip)));
                }
                Ok(())
            }
            Event::Save => {
                prefs.entries.insert(
                    self.selected.clone().ok_or("Select a sound")?,
                    self.draft.clone(),
                );
                self.install(prefs)
            }
            Event::Enable(enabled) => {
                prefs.enabled = enabled;
                self.install(prefs)
            }
            Event::PackEnabled(i, enabled) => {
                prefs.packs.get_mut(i).ok_or("Missing pack")?.enabled = enabled;
                self.install(prefs)
            }
            Event::RemovePack(i) => {
                if i < prefs.packs.len() {
                    prefs.packs.remove(i);
                }
                self.install(prefs)
            }
            Event::RemoveVariant(i) => {
                if i < self.draft.variants.len() {
                    self.draft.variants.remove(i);
                }
                self.action(Event::Save, output)
            }
            Event::Restore => {
                self.draft.enabled = false;
                self.draft.muted = false;
                self.draft.variants.clear();
                self.action(Event::Save, output)
            }
            Event::Original => {
                let original = self
                    .original
                    .clone()
                    .ok_or("Trigger this sound again to preview it")?;
                if let Some(output) = output {
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Original::KurenaiMusic(id) = original {
                        output.send(Command::Preview(None));
                        return self.load_kurenai_music(id);
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Original::RfdMusic(name) = original {
                        output.send(Command::Preview(None));
                        return self.load_music(&name);
                    }
                    output.send(Command::OriginalPreview(original));
                }
                self.preview = output.is_some();
                self.preview_paused = false;
                Ok(())
            }
            Event::Variant(i) => {
                let asset = self.draft.variants.get(i).ok_or("Missing variant")?;
                if let Some(output) = output {
                    output.send(Command::ReplacementPreview(
                        asset.clip()?,
                        self.draft.gain,
                        matches!(
                            self.original,
                            Some(
                                Original::Stream(_)
                                    | Original::RfdMusic(_)
                                    | Original::KurenaiMusic(_)
                            )
                        ) || self.selected.as_deref().is_some_and(kurenai::music_target),
                    ));
                }
                self.preview = output.is_some();
                self.preview_paused = false;
                Ok(())
            }
            Event::Pause(paused) => {
                if let Some(output) = output {
                    output.send(Command::PausePreview(paused));
                }
                self.preview_paused = paused;
                Ok(())
            }
            Event::Stop => {
                if let Some(output) = output {
                    output.send(Command::Preview(None));
                }
                self.preview = false;
                Ok(())
            }
            Event::Reload => self.install(prefs),
            Event::ImportAudio => {
                self.pending = Some(self.selected.clone().ok_or("Select a sound")?);
                self.pick(false)
            }
            Event::ImportPack => self.pick(true),
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
            Event::LinkDirectory => self.link_directory(),
            Event::Export => {
                let bytes = self.pack_bytes()?;
                export(&bytes)
            }
        }
    }

    pub fn import_bytes(&mut self, is_pack: bool, name: String, bytes: Vec<u8>) -> Result<()> {
        let result = self.import_inner(is_pack, name, bytes);
        if let Err(error) = &result {
            self.notice = error.clone();
        }
        result
    }

    fn import_inner(&mut self, is_pack: bool, name: String, bytes: Vec<u8>) -> Result<()> {
        let mut prefs = self.preferences.clone();
        if is_pack {
            prefs.packs.push(pack::from_zip(&bytes)?);
        } else {
            let id = self
                .pending
                .take()
                .ok_or("Select a target sound before importing")?;
            let mut entry = if self.selected.as_ref() == Some(&id) {
                self.draft.clone()
            } else {
                self.effective.get(&id).cloned().unwrap_or_default()
            };
            entry
                .variants
                .push(Arc::new(Asset::import(name, Kind::Audio, bytes)?));
            entry.enabled = true;
            entry.muted = false;
            prefs.entries.insert(id, entry);
        }
        self.install(prefs)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_path(
        &mut self,
        is_pack: bool,
        path: &std::path::Path,
        name: Option<String>,
    ) -> Result<()> {
        let bytes = read(
            path,
            if is_pack {
                pack::ARCHIVE_BYTES
            } else {
                FILE_LIMIT
            },
        )
        .map_err(|e| e.to_string())?;
        self.import_bytes(
            is_pack,
            name.or_else(|| path.file_name().map(|n| n.to_string_lossy().into_owned()))
                .ok_or("Select a file")?,
            bytes,
        )
    }

    fn pick(&mut self, is_pack: bool) -> Result<()> {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            let extensions = if is_pack {
                &["zip"][..]
            } else {
                &["wav", "ogg", "mp3", "flac"][..]
            };
            if let Some(path) = rfd::FileDialog::new()
                .set_title(if is_pack {
                    "Import sound pack"
                } else {
                    "Import replacement audio"
                })
                .add_filter("Audio / sound pack", extensions)
                .pick_file()
            {
                self.import_path(is_pack, &path, None)?;
            }
            Ok(())
        }
        #[cfg(target_os = "android")]
        {
            crate::android::import(if is_pack {
                "sound-pack"
            } else {
                "sound-library"
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::recording::start(crate::web::recording::Kind::SoundLibrary(is_pack))
        }
    }

    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    fn link_directory(&mut self) -> Result<()> {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Choose a directory containing sound-pack.json")
            .pick_folder()
        {
            let pack = pack::load_path(&path)?;
            let mut prefs = self.preferences.clone();
            prefs.packs.push(Pack {
                name: pack.name,
                directory: Some(
                    path.canonicalize()
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .into_owned(),
                ),
                enabled: true,
                entries: BTreeMap::new(),
            });
            self.install(prefs)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

fn export(bytes: &[u8]) -> Result<()> {
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Export sound pack")
            .set_file_name("sound-pack.zip")
            .save_file()
        {
            crate::storage::atomic_write(&path, bytes)?;
        }
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        crate::android::export("sound-pack.zip", bytes)
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::recording::download("sound-pack.zip", bytes)
    }
}

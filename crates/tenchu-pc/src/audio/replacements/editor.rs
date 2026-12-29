use super::*;
use crate::audio::output::{Command, Output};

#[cfg(test)]
mod tests;

#[derive(Clone)]
pub enum Event {
    Library(crate::audio::library::editor::Event),
    Import(Slot),
    Remove(Slot),
    Preview(Slot),
    #[cfg(not(target_arch = "wasm32"))]
    MissionPreview,
    Stop,
}

#[derive(Default)]
pub(crate) struct Editor {
    pub open: bool,
    sounds: Replacements,
    notice: String,
    pub(crate) library: crate::audio::library::editor::Editor,
    legacy: bool,
    kurenai_store: Option<std::path::PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mission: Option<mission::Music>,
    #[cfg(not(target_arch = "wasm32"))]
    episodes: mission::Episodes,
}

impl Editor {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn connect_kurenai(&mut self, path: std::path::PathBuf, music: mission::Music) {
        self.legacy = true;
        self.episodes = mission::Episodes::default();
        self.mission = Some(music);
        self.kurenai_store = Some(path);
        self.load_shortcuts();
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn kurenai_clips(
        &mut self,
        episode: Option<u8>,
    ) -> (tenchu_kurenai::audio::CustomAudio, Option<Arc<Clip>>) {
        let fallback = self.mission.as_mut().and_then(|music| {
            music.poll();
            music.clip().cloned()
        });
        let selected = self
            .mission
            .as_ref()
            .and_then(|music| self.episodes.poll(episode, music));
        let [block, clash] = self.sounds.clips();
        let [boss, finale] = self.sounds.battle_music();
        let clips = tenchu_kurenai::audio::CustomAudio {
            block,
            clash,
            mission: selected.or_else(|| self.sounds.native_music()),
            boss,
            finale,
        };
        (clips, fallback)
    }

    fn set_shortcuts(&mut self, sounds: Replacements) {
        use tenchu_audio::library::kurenai;
        self.library.kurenai_shortcuts([
            (kurenai::BLOCK, &sounds.block),
            (kurenai::CLASH, &sounds.clash),
            (kurenai::MISSION, &sounds.native_music),
            (kurenai::BOSS, &sounds.native_boss),
            (kurenai::FINAL, &sounds.native_final),
        ]);
        self.sounds = sounds;
    }

    fn shortcuts(&self) -> (Replacements, Option<String>) {
        self.kurenai_store
            .as_deref()
            .map_or_else(load, Replacements::load)
    }

    fn load_shortcuts(&mut self) {
        let (sounds, notice) = self.shortcuts();
        self.set_shortcuts(sounds);
        self.notice = notice.unwrap_or_default();
    }

    pub fn open(&mut self, rfd: bool) {
        self.open = true;
        if self.kurenai_store.is_some() {
            self.legacy = true;
            self.load_shortcuts();
            return;
        }
        self.library.open();
        if rfd {
            return;
        }
        self.load_shortcuts();
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Vec<Event> {
        let mut edits = Vec::new();
        egui::Modal::new("combat-sounds".into()).show(ctx, |ui| {
            ui.set_max_width((ctx.screen_rect().width() - 48.0).min(780.0));
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 96.0).max(120.0))
                .show(ui, |ui| {
                    ui.heading("Custom audio");
                    let rfd=!self.library.shortcuts.is_empty();
                    let kurenai = self.kurenai_store.is_some();
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(music) = &mut self.mission {
                        ui.collapsing(if kurenai { "Default mission music and episodes" } else { "Mission music" }, |ui| self.episodes.show(music, ui, &mut edits));
                        ui.separator();
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_value(&mut self.legacy, false, "Recent sounds / packs").changed() && kurenai {
                            self.library.open();
                            edits.push(Event::Stop);
                        }
                        if ui.selectable_value(&mut self.legacy, true, if rfd{"RFD combat / music"}else{"Combat / music shortcuts"}).changed() && kurenai {
                            edits.push(Event::Stop);
                        }
                        if ui.button("Done").clicked() { self.open = false; edits.push(Event::Stop); }
                    });
                    if !self.legacy || rfd {
                        edits.extend(self.library.show(ui,self.legacy).into_iter().map(Event::Library));
                        return;
                    }
                    if kurenai {
                        ui.label("Music shortcuts override the default mission track. Leave both empty for disc music. Shortcuts skip menus, tutorials and one-shot cues.");
                    } else {
                        ui.label("Use your own sounds for player and enemy blocks and weapon clashes in both games. Other attacks and bow sounds keep their disc audio.");
                    }
                    for (sound, label) in [
                        (Slot::Block, "Blocked strike"),
                        (Slot::Clash, "Weapon clash"),
                        (Slot::NativeMusic, if kurenai { "Mission music" } else { "Native T2 background music" }),
                        (Slot::NativeBoss, if kurenai { "Boss battle music" } else { "Native T2 boss battle music" }),
                        (Slot::NativeFinal, if kurenai { "Final battle music" } else { "Native T2 final battle music" }),
                    ] {
                        if sound.music() && cfg!(target_arch = "wasm32") {
                            continue;
                        }
                        ui.separator();
                        ui.strong(label);
                        let asset = self.sounds.asset(sound);
                        let fallback = if kurenai && sound.music() { "Default mission music" } else { "Original disc sound" };
                        ui.label(asset.as_ref().map_or(fallback, |a| &a.name));
                        if !kurenai && sound == Slot::NativeMusic {
                            ui.small("Loops during normal native T2 play. Authored music and voices take priority; menus, cutscenes, death and imported T1 stages keep their own audio.");
                        } else if !kurenai && sound.music() {
                            ui.small("Replaces this authored battle cue. Short files loop and long files stop at the original cue's length; source restarts, pauses and voice interruptions are retained.");
                        }
                        if let Some(asset) = asset {
                            ui.weak(asset.description());
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Import audio…").clicked() {
                                edits.push(Event::Import(sound));
                            }
                            if ui.add_enabled(asset.is_some(), egui::Button::new("Preview")).clicked() {
                                edits.push(Event::Preview(sound));
                            }
                            let restore = if kurenai && sound.music() { "Use default music" } else { "Restore disc sound" };
                            if ui.add_enabled(asset.is_some(), egui::Button::new(restore)).clicked() {
                                edits.push(Event::Remove(sound));
                            }
                        });
                    }
                    ui.separator();
                    ui.weak("WAV, Ogg/Vorbis, MP3 or FLAC · up to 32 MiB per file · mono/stereo, 8–96 kHz. Combat sounds play once with normal spatial levels. Music loops with the music volume and pause controls.");
                    ui.weak("Files are copied into your local audio preferences. These choices apply to current playback, including loaded saves and replays; graphical presets do not change them.");
                    if !self.notice.is_empty() {
                        ui.label(&self.notice);
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Stop preview").clicked() {
                            edits.push(Event::Stop);
                        }
                        if ui.button("Done").clicked() {
                            self.open = false;
                            edits.push(Event::Stop);
                        }
                    });
                });
        });
        edits
    }

    pub fn apply(&mut self, event: Event, output: Option<&Output>) {
        self.notice.clear();
        let result = match event {
            Event::Library(event) => {
                self.library.apply(event, output);
                Ok(())
            }
            Event::Import(sound) => self.import(sound, output),
            Event::Remove(sound) => {
                let mut sounds = self.sounds.clone();
                sounds.set(sound, None);
                self.install(sounds, output)
            }
            #[cfg(not(target_arch = "wasm32"))]
            Event::MissionPreview => {
                if let Some(clip) = self
                    .mission
                    .as_ref()
                    .and_then(|music| self.episodes.preview(music))
                    && let Some(output) = output
                {
                    output.send(Command::Preview(Some(clip)));
                }
                Ok(())
            }
            Event::Preview(sound) => self
                .sounds
                .asset(sound)
                .as_ref()
                .map(|asset| asset.clip())
                .transpose()
                .map(|clip| {
                    if let Some(clip) = clip
                        && let Some(output) = output
                    {
                        output.send(if sound.music() {
                            Command::Preview(Some(clip))
                        } else {
                            Command::Clip(clip, 127, 64, true)
                        });
                    }
                }),
            Event::Stop => {
                #[cfg(not(target_arch = "wasm32"))]
                if !self.open {
                    self.episodes.close();
                }
                self.library
                    .apply(crate::audio::library::editor::Event::Stop, output);
                Ok(())
            }
        };
        if let Err(error) = result {
            self.notice = error;
        }
    }

    fn install(&mut self, sounds: Replacements, output: Option<&Output>) -> Result<()> {
        if let Some(path) = &self.kurenai_store {
            sounds.save(path)?;
        } else {
            sounds.save(&crate::storage::UserFile::CombatSounds.path()?)?;
        }
        if let Some(output) = output {
            output.send(Command::Preview(None));
            if self.kurenai_store.is_none() {
                output.send(Command::CombatSounds(sounds.clips()));
                output.send(Command::BackgroundTrack(sounds.native_music()));
                output.send(Command::BattleTracks(sounds.battle_music()));
            }
        }
        self.set_shortcuts(sounds);
        Ok(())
    }

    pub fn import_bytes(
        &mut self,
        sound: Slot,
        name: String,
        bytes: Vec<u8>,
        output: Option<&Output>,
    ) -> Result<()> {
        let result = (|| {
            let asset = Arc::new(Asset::import(name, Kind::Audio, bytes)?);
            let (mut sounds, _) = self.shortcuts();
            sounds.set(sound, Some(asset));
            self.install(sounds, output)
        })();
        self.notice = match &result {
            Ok(()) if self.kurenai_store.is_some() => "Custom Kurenai audio installed.".into(),
            Ok(()) => "Custom audio installed. Restore disc sound to remove it.".into(),
            Err(error) => error.clone(),
        };
        result
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_path(&mut self, sound: Slot, path: &Path, output: Option<&Output>) -> Result<()> {
        use std::io::Read;
        let result = (|| {
            let mut bytes = Vec::new();
            std::fs::File::open(path)
                .map_err(|e| e.to_string())?
                .take(FILE_LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            let name = path
                .file_name()
                .ok_or("Select an audio file")?
                .to_string_lossy()
                .into_owned();
            self.import_bytes(sound, name, bytes, output)
        })();
        if let Err(error) = &result {
            self.notice = error.clone();
        }
        result
    }

    fn import(&mut self, sound: Slot, output: Option<&Output>) -> Result<()> {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Import your audio")
                .add_filter("Audio", &["wav", "ogg", "mp3", "flac"])
                .pick_file()
            else {
                return Ok(());
            };
            self.import_path(sound, &path, output)
        }
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        let _ = output;
        #[cfg(target_os = "android")]
        return crate::android::import(match sound {
            Slot::Block => "combat-block",
            Slot::Clash => "combat-clash",
            Slot::NativeMusic => "native-music",
            Slot::NativeBoss => "native-boss",
            Slot::NativeFinal => "native-final",
        });
        #[cfg(target_arch = "wasm32")]
        crate::web::recording::start(crate::web::recording::Kind::CombatSound(sound))
    }
}

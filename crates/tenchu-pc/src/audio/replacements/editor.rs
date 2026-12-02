use super::*;
use crate::audio::output::{Command, Output};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
pub enum Event {
    Import(CombatSound),
    Remove(CombatSound),
    Preview(CombatSound),
    Stop,
}

#[derive(Default)]
pub(crate) struct Editor {
    pub open: bool,
    sounds: Replacements,
    notice: String,
}

impl Editor {
    pub fn open(&mut self) {
        let (sounds, notice) = load();
        self.sounds = sounds;
        self.notice = notice.unwrap_or_default();
        self.open = true;
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Vec<Event> {
        let mut edits = Vec::new();
        egui::Modal::new("combat-sounds".into()).show(ctx, |ui| {
            ui.set_max_width((ctx.screen_rect().width() - 48.0).min(520.0));
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 96.0).max(120.0))
                .show(ui, |ui| {
                    ui.heading("Combat sounds");
                    ui.label("Use your own sounds for player and enemy blocks and weapon clashes in both games. Other attacks and bow sounds keep their disc audio.");
                    for (sound, label) in [
                        (CombatSound::Block, "Blocked strike"),
                        (CombatSound::Clash, "Weapon clash"),
                    ] {
                        ui.separator();
                        ui.strong(label);
                        let asset = self.sounds.asset(sound);
                        ui.label(asset.as_ref().map_or("Original disc sound", |a| &a.name));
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
                            if ui.add_enabled(asset.is_some(), egui::Button::new("Restore disc sound")).clicked() {
                                edits.push(Event::Remove(sound));
                            }
                        });
                    }
                    ui.separator();
                    ui.weak("WAV, Ogg/Vorbis, MP3 or FLAC · up to 32 MiB per file · mono/stereo, 8–96 kHz. Plays once with normal effect volume, spatial levels and pause behavior.");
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
            Event::Import(sound) => self.import(sound, output),
            Event::Remove(sound) => {
                let mut sounds = self.sounds.clone();
                sounds.set(sound, None);
                self.install(sounds, output)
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
                        output.send(Command::Clip(clip, 127, 64, true));
                    }
                }),
            Event::Stop => {
                if let Some(output) = output {
                    output.send(Command::Preview(None));
                }
                Ok(())
            }
        };
        if let Err(error) = result {
            self.notice = error;
        }
    }

    fn install(&mut self, sounds: Replacements, output: Option<&Output>) -> Result<()> {
        sounds.save(&crate::storage::UserFile::CombatSounds.path()?)?;
        if let Some(output) = output {
            output.send(Command::Preview(None));
            output.send(Command::CombatSounds(sounds.clips()));
        }
        self.sounds = sounds;
        Ok(())
    }

    pub fn import_bytes(
        &mut self,
        sound: CombatSound,
        name: String,
        bytes: Vec<u8>,
        output: Option<&Output>,
    ) -> Result<()> {
        let result = (|| {
            let asset = Arc::new(Asset::import(name, Kind::Audio, bytes)?);
            let (mut sounds, _) = load();
            sounds.set(sound, Some(asset));
            self.install(sounds, output)
        })();
        self.notice = match &result {
            Ok(()) => "Custom sound installed. Restore disc sound to remove it.".into(),
            Err(error) => error.clone(),
        };
        result
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_path(
        &mut self,
        sound: CombatSound,
        path: &Path,
        output: Option<&Output>,
    ) -> Result<()> {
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

    fn import(&mut self, sound: CombatSound, output: Option<&Output>) -> Result<()> {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Import your combat sound")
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
            CombatSound::Block => "combat-block",
            CombatSound::Clash => "combat-clash",
        });
        #[cfg(target_arch = "wasm32")]
        crate::web::recording::start(crate::web::recording::Kind::CombatSound(sound))
    }
}

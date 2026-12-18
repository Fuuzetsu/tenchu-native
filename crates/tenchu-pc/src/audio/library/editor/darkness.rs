use super::*;
use tenchu_assets::{audio::stream::Clip, darkness::sounds};

#[derive(Clone)]
pub enum Event {
    Load,
    Preview,
    Music(Arc<Clip>),
    Stop,
    Import,
}

#[derive(Default)]
pub struct Browser {
    source: Option<(crate::darkness::Edition, std::path::PathBuf)>,
    bank: usize,
    japanese: bool,
    samples: Vec<Arc<Clip>>,
    sample: usize,
}

impl Browser {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        rfd: Option<&std::path::Path>,
        target: bool,
    ) -> Option<Event> {
        let source = rfd
            .map(|path| (crate::darkness::Edition::Xbox, path.to_owned()))
            .or_else(crate::darkness::active)?;
        let edition = source.0;
        let xbox = edition == crate::darkness::Edition::Xbox;
        if self.source.as_ref() != Some(&source) {
            *self = Self {
                source: Some(source),
                ..Default::default()
            };
        }
        let mut event = None;
        ui.collapsing(format!("{} · disc sounds",edition.name()), |ui| {
            ui.label("Preview the connected disc's effects and character recordings, then use a recording for the selected game sound.");
            let previous = (self.bank, self.japanese);
            egui::ComboBox::from_id_salt("rfd-sound-bank")
                .selected_text(sounds::label(self.bank,xbox))
                .show_ui(ui, |ui| {
                    for bank in 0..sounds::bank_count(xbox) {
                        ui.selectable_value(&mut self.bank, bank, sounds::label(bank,xbox));
                    }
                });
            ui.add_enabled(
                self.bank != 0,
                egui::Checkbox::new(&mut self.japanese, "Japanese recording"),
            );
            if previous != (self.bank, self.japanese) {
                self.samples.clear();
            }
            if self.samples.is_empty() {
                if ui.button("Load recordings").clicked() {
                    event = Some(Event::Load);
                }
                return;
            }
            egui::ComboBox::from_id_salt("rfd-sound-sample")
                .selected_text(format!("Recording {:02}", self.sample + 1))
                .show_ui(ui, |ui| {
                    for (i, clip) in self.samples.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.sample,
                            i,
                            format!(
                                "Recording {:02} · {:.2} s",
                                i + 1,
                                clip.frames.len() as f64 / f64::from(clip.rate)
                            ),
                        );
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Preview recording").clicked() {
                    event = Some(Event::Preview);
                }
                if ui.button("Stop preview").clicked() {
                    event = Some(Event::Stop);
                }
                if ui.add_enabled(target, egui::Button::new("Use for selected game sound")).clicked() {
                    event = Some(Event::Import);
                }
            });
            if !target {
                ui.weak("Select a target game sound above to add this recording.");
            }
        });
        event
    }
}

impl Editor {
    pub(super) fn load_music(&mut self, name: &str) -> Result<()> {
        let path = self
            .rfd_path
            .clone()
            .or_else(|| {
                crate::darkness::known_discs()
                    .into_iter()
                    .find(|(edition, _)| *edition == crate::darkness::Edition::Xbox)
                    .map(|(_, path)| path)
            })
            .ok_or("Connect a Return from Darkness disc to preview this cue")?;
        let disc = crate::source::open_disc(&path)?;
        let member = format!("bgm/{name}");
        let track = tenchu_assets::darkness::music::tracks(&disc)?
            .into_iter()
            .find(|t| t.path.eq_ignore_ascii_case(&member))
            .ok_or("Track unavailable on this disc")?;
        let mut loader = crate::audio::loader::Loader::new(&path)?;
        loader.request(Some(track));
        self.loading = Some(loader);
        Ok(())
    }

    pub(super) fn darkness_action(&mut self, event: Event, output: Option<&Output>) -> Result<()> {
        match event {
            Event::Stop => self.action(super::Event::Stop, output),
            Event::Music(clip) => {
                if let Some(output) = output {
                    output.send(Command::OriginalPreview(Original::Stream(clip)));
                }
                Ok(())
            }
            Event::Load => {
                let (_, path) = self
                    .darkness
                    .source
                    .as_ref()
                    .ok_or("Connect Return from Darkness or Wrath of Heaven first")?;
                let disc = crate::source::open_disc(path)?;
                self.darkness.samples =
                    sounds::load(&disc, self.darkness.bank, self.darkness.japanese)?
                        .into_iter()
                        .map(Arc::new)
                        .collect();
                self.darkness.sample = 0;
                Ok(())
            }
            Event::Preview => {
                let clip = self
                    .darkness
                    .samples
                    .get(self.darkness.sample)
                    .ok_or("Choose a recording")?;
                if let Some(output) = output {
                    output.send(Command::ReplacementPreview(clip.clone(), 1.0, false));
                }
                self.preview = output.is_some();
                self.preview_paused = false;
                Ok(())
            }
            Event::Import => {
                if self.draft.variants.len() >= 32 {
                    return Err("A sound can have at most 32 variants".into());
                }
                let clip = self
                    .darkness
                    .samples
                    .get(self.darkness.sample)
                    .ok_or("Choose a recording")?;
                let &(edition, _) = self
                    .darkness
                    .source
                    .as_ref()
                    .ok_or("Resource disc disconnected")?;
                let name = format!(
                    "{} {} {} {:02}.wav",
                    edition.prefix().to_uppercase(),
                    sounds::label(
                        self.darkness.bank,
                        edition == crate::darkness::Edition::Xbox
                    ),
                    if self.darkness.japanese { "JP" } else { "EN" },
                    self.darkness.sample + 1
                );
                let bytes = wav(clip);
                self.pending = Some(self.selected.clone().ok_or("Select a target game sound")?);
                self.import_bytes(false, name, bytes)
            }
        }
    }
}

fn wav(clip: &Clip) -> Vec<u8> {
    let size = clip.frames.len() as u32 * 4;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + size).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(clip.rate.to_le_bytes());
    bytes.extend((clip.rate * 4).to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(size.to_le_bytes());
    bytes.extend(clip.frames.iter().flatten().flat_map(|s| s.to_le_bytes()));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_recording_retains_rate_channels_and_signed_samples() {
        let clip = Clip {
            rate: 11027,
            frames: vec![[i16::MIN, i16::MAX], [-100, 200], [0, 0], [500, -400]],
        };
        let asset = Asset::import("RFD recording.wav".into(), Kind::Audio, wav(&clip)).unwrap();
        let decoded = asset.clip().unwrap();
        assert_eq!(decoded.rate, clip.rate);
        assert_eq!(decoded.frames, clip.frames);
    }
}

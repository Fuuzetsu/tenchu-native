//! An episode holds only a disc selection. Keep the current episode and
//! the editor's current selection decoded, releasing other albums after
//! any in-flight save has completed.
use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Episodes {
    selected: Option<u8>,
    tracks: BTreeMap<u8, Music>,
}

impl Episodes {
    fn track(&mut self, id: u8, defaults: &Music) -> &mut Music {
        self.tracks.entry(id).or_insert_with(|| {
            Music::with_discs(
                defaults
                    .store
                    // Keep existing one-based filenames even though the UI uses disc IDs.
                    .with_extension(format!("episode-{:02}.json", id + 1)),
                defaults.rfd.clone(),
                defaults.kurenai.clone(),
                defaults.gaisen.clone(),
                defaults.tenchu2.clone(),
            )
        })
    }

    pub(crate) fn poll(&mut self, episode: Option<u8>, defaults: &Music) -> Option<Arc<Clip>> {
        let active = episode.filter(|&id| id < 18);
        if let Some(id) = active {
            self.track(id, defaults);
        }
        self.tracks.retain(|&id, music| {
            music.poll();
            active == Some(id)
                || self.selected == Some(id)
                || music
                    .album
                    .as_ref()
                    .is_some_and(|album| matches!(album.pending, Some((_, true))))
        });
        self.tracks.get(&active?)?.clip().cloned()
    }

    pub(crate) fn preview(&self, defaults: &Music) -> Option<Arc<Clip>> {
        match self.selected {
            Some(id) => self.tracks.get(&id)?.clip().cloned(),
            None => defaults.clip().cloned(),
        }
    }

    pub(crate) fn close(&mut self) {
        self.selected = None;
    }

    pub(crate) fn show(
        &mut self,
        defaults: &mut Music,
        ui: &mut egui::Ui,
        edits: &mut Vec<Event>,
        kurenai: bool,
    ) {
        if kurenai {
            let before = self.selected;
            let label = tenchu_kurenai::menu::stage_label;
            egui::ComboBox::from_id_salt("kurenai-music-scope")
                .selected_text(self.selected.map_or_else(|| "All missions".into(), label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.selected, None, "All missions");
                    for id in 0..18 {
                        ui.selectable_value(&mut self.selected, Some(id), label(id));
                    }
                });
            if self.selected != before {
                edits.push(Event::Stop);
            }
        }
        if let Some(id) = self.selected {
            self.track(id, defaults).show(ui, edits, true);
        } else {
            defaults.show(ui, edits, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_editor::custom::tests::wav;
    use std::fs;

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_episode_music_keeps_only_local_cue_references() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "tenchu-kurenai-episode-music-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let disc = PathBuf::from(std::env::var_os("TENCHU_KURENAI_DISC").unwrap());
        let path = root.join("music.json");
        let personal = root.join("personal.wav");
        fs::write(&personal, wav()).unwrap();
        let mut defaults = Music::for_kurenai(path.clone(), disc, None, None, None);
        defaults.import(&personal, None)?;
        let initial = fs::read(&path).unwrap();
        let mut episodes = Episodes {
            selected: Some(17),
            ..Default::default()
        };
        let track = episodes.track(17, &defaults);
        track.open(Game::Kurenai)?.request(55, true)?;
        let local = track.store.clone();
        assert_eq!(local, root.join("music.episode-18.json"));
        super::super::tests::wait(track)?;
        let cue = episodes.preview(&defaults).unwrap();
        assert!(Arc::ptr_eq(
            &cue,
            &episodes.poll(Some(17), &defaults).unwrap()
        ));
        assert!(episodes.poll(Some(16), &defaults).is_none());
        assert!(Arc::ptr_eq(&cue, &episodes.preview(&defaults).unwrap()));
        episodes.close();
        assert!(episodes.poll(None, &defaults).is_none());
        assert!(episodes.tracks.is_empty());
        assert!(Arc::ptr_eq(
            defaults.clip().unwrap(),
            &episodes.preview(&defaults).unwrap()
        ));
        let bytes = fs::read(local).unwrap();
        assert!(
            bytes.len() < 128
                && matches!(
                    serde_json::from_slice::<Selection>(&bytes).unwrap(),
                    Selection::Disc(Game::Kurenai, 55)
                )
        );
        let mut restored = Episodes::default();
        let restored_music = restored.track(17, &defaults);
        super::super::tests::wait(restored_music)?;
        assert!(restored_music.clip().unwrap().frames == cue.frames);
        restored_music.original()?;
        assert!(Episodes::default().poll(Some(17), &defaults).is_none());
        assert_eq!(fs::read(&path).unwrap(), initial);
        fs::remove_dir_all(root).unwrap();
        Ok(())
    }
}

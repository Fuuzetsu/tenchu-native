//! The selected cue is a disc reference until the user asks to hear it.
//! Only personal Kurenai assets go into a Kurenai ZIP. Preview recordings,
//! imported packs, linked directories and other games stay on this machine.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use tenchu_audio::library::kurenai;

pub(super) struct Kurenai {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) path: PathBuf,
    personal: BTreeMap<String, Entry>,
    pub(super) shared_weather: bool,
}

impl Editor {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_kurenai(&mut self, path: PathBuf) {
        self.kurenai = Some(Kurenai {
            path,
            personal: BTreeMap::new(),
            shared_weather: false,
        });
        self.action_only = false;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn kurenai_runtime(&self) -> Option<Shared> {
        self.kurenai.as_ref().map(|_| runtime())
    }

    pub(crate) fn kurenai_shortcuts<'a>(
        &mut self,
        shortcuts: impl IntoIterator<Item = (&'static str, &'a Option<Arc<Asset>>)>,
    ) {
        if let Some(mode) = &mut self.kurenai {
            mode.personal = shortcuts
                .into_iter()
                .filter_map(|(id, asset)| {
                    Some((
                        id.to_owned(),
                        Entry {
                            label: shortcut_name(id).into(),
                            selection: Selection::First,
                            variants: vec![asset.clone()?],
                            ..Entry::default()
                        },
                    ))
                })
                .collect();
        }
    }

    pub(super) fn pack_bytes(&self) -> Result<Vec<u8>> {
        let Some(mode) = &self.kurenai else {
            let mut entries = self.effective.clone();
            entries.retain(|id, _| !id.starts_with("kurenai:"));
            return pack::export(&entries, "Custom sound pack");
        };
        let mut entries: BTreeMap<_, _> = self
            .preferences
            .entries
            .iter()
            .filter(|(id, _)| id.starts_with("kurenai:"))
            .map(|(id, entry)| (id.clone(), entry.clone()))
            .collect();
        entries.extend(mode.personal.clone());
        pack::export(&entries, "Kurenai sound pack")
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn load_kurenai_music(&mut self, id: u8) -> Result<()> {
        let mode = self
            .kurenai
            .as_ref()
            .ok_or("Connect a Kurenai disc first.")?;
        let disc = crate::source::open_disc(&mode.path)?;
        let (source, tracks) = tenchu_assets::kurenai::Assets::open(disc)?.into_music_catalog()?;
        let track = tracks
            .into_iter()
            .nth(id as usize)
            .ok_or("Missing Kurenai music cue")?;
        let mut loader = crate::audio::loader::Loader::from_disc(source)?;
        loader.request(Some(track));
        self.loading = Some(loader);
        Ok(())
    }

    pub(super) fn episode_selector(&mut self, ui: &mut egui::Ui, recent: &[Recent]) {
        egui::ComboBox::from_id_salt("kurenai-episode")
            .selected_text(
                self.selected
                    .as_deref()
                    .and_then(episode_name)
                    .unwrap_or_else(|| "Edit episode music…".into()),
            )
            .show_ui(ui, |ui| {
                for episode in 0..18 {
                    let id = kurenai::episode(episode);
                    let name = tenchu_kurenai::menu::stage_label(episode);
                    let label = if self.effective.contains_key(&id) {
                        format!("{name} · configured")
                    } else {
                        name
                    };
                    if ui
                        .selectable_label(self.selected.as_ref() == Some(&id), label)
                        .clicked()
                    {
                        self.original = recent
                            .iter()
                            .find(|r| r.id == id)
                            .map(|r| r.original.clone());
                        self.selected = Some(id);
                        self.refresh_selection();
                    }
                }
            });
    }
}

pub(super) fn saved_name(id: &str) -> String {
    if let Some(name) = episode_name(id) {
        name
    } else if let Some(track) = id.strip_prefix("kurenai:music:") {
        format!("Kurenai · music {track}")
    } else {
        shortcut_name(id).into()
    }
}

fn episode_name(id: &str) -> Option<String> {
    let index = id.strip_prefix("kurenai:episode:")?.parse::<u8>().ok()?;
    (index < 18).then(|| format!("{} music", tenchu_kurenai::menu::stage_label(index)))
}

fn shortcut_name(id: &str) -> &'static str {
    match id {
        kurenai::BLOCK => "Blocked strike",
        kurenai::CLASH => "Weapon clash",
        kurenai::MISSION => "Mission music",
        kurenai::BOSS => "Boss battle music",
        kurenai::FINAL => "Final battle music",
        _ => "Kurenai recording",
    }
}

pub(super) fn music_target(id: &str) -> bool {
    id.starts_with("kurenai:episode:")
        || id.starts_with("kurenai:music:")
        || matches!(id, kurenai::MISSION | kurenai::BOSS | kurenai::FINAL)
}

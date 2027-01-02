//! A local override for looping mission cues. Only the cue number is
//! stored for disc music. Personal files use the existing audio importer.
use super::{Asset, Event, FILE_LIMIT, Kind};
use crate::{
    audio::{library::read, loader::Loader, theme},
    source::open_disc,
    storage,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tenchu_assets::{
    Result,
    audio::{
        catalog::Catalog,
        stream::{Clip, Track},
    },
    darkness,
    game::GameAssets,
    script::Language,
    tenchu2,
};

const LIMIT: usize = FILE_LIMIT.div_ceil(3) * 4 + 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Game {
    Darkness,
    Gaisen,
    Tenchu2,
    Kurenai,
    Taizen,
}

impl Game {
    fn label(self) -> &'static str {
        match self {
            Self::Darkness => "RFD",
            Self::Gaisen => "Tenchu 1",
            Self::Tenchu2 => "Tenchu 2",
            Self::Kurenai => "Kurenai",
            Self::Taizen => "Taizen / ToTA",
        }
    }
}

#[derive(Serialize, Deserialize)]
enum Selection {
    Original,
    Disc(Game, usize),
    File(Arc<Asset>),
}

struct Cue {
    id: usize,
    name: String,
    track: Track,
}

struct Album {
    game: Game,
    cues: Vec<Cue>,
    loader: Loader,
    pending: Option<(usize, bool)>,
}

impl Album {
    fn open(game: Game, path: &Path) -> Result<Self> {
        let mut disc = open_disc(path)?;
        let mut cues = Vec::new();
        match game {
            Game::Gaisen => {
                let assets = GameAssets::open(disc)?;
                let stages = assets.stages()?;
                let catalog = Catalog::load(&assets.executable, Language::Japanese)?;
                for i in 0..19 {
                    if let Some(track) = catalog.music(i).filter(|t| t.end > t.start) {
                        let id = i as usize;
                        let name = stages.get(id).map_or_else(
                            || {
                                track
                                    .path
                                    .rsplit('/')
                                    .next()
                                    .unwrap_or(&track.path)
                                    .to_owned()
                            },
                            |stage| stage.name.clone(),
                        );
                        cues.push(Cue {
                            id,
                            name: format!("{id:02} · {name}"),
                            track: track.clone(),
                        });
                    }
                }
                disc = assets.disc;
            }
            Game::Tenchu2 => {
                for ((id, name), track) in tenchu2::music::THEMES
                    .into_iter()
                    .zip(tenchu2::music::tracks(&disc)?)
                {
                    cues.push(Cue {
                        id: id.into(),
                        name: name.into(),
                        track,
                    });
                }
            }
            Game::Taizen => {
                use tenchu_assets::{ReadAt, audio::stream::Encoding};
                let id = disc.find("UMD_DATA.BIN")?;
                // Both editions have the same 30 AT3 files in the same order.
                let serial = disc.file(&id).read(0, 10)?;
                if serial != b"ULJS-00018" && serial != b"ULES-00277" {
                    return Err(
                        "Select Shinobi Taizen ULJS-00018 or Time of the Assassins ULES-00277"
                            .into(),
                    );
                }
                let root = "PSP_GAME/USRDIR/SOUND";
                let mut files = disc.entries(&disc.find(root)?)?;
                files.retain(|f| !f.directory && f.name.ends_with(".AT3"));
                files.sort_by(|a, b| a.name.cmp(&b.name));
                for (id, file) in files.into_iter().enumerate() {
                    let label = file.name.trim_end_matches(".AT3");
                    let group = match label.split('_').next() {
                        Some("MI") => "Mission",
                        Some("BN" | "BS") => "Battle",
                        Some("TU") => "Tutorial",
                        Some("NA") => "Narration",
                        Some("CT") => "Scene",
                        _ => "Cue",
                    };
                    cues.push(Cue {
                        id,
                        name: format!("{label} · {group}"),
                        track: Track {
                            encoding: Encoding::PspAtrac,
                            path: format!("{root}/{}", file.name),
                            channel: 0,
                            start: 0,
                            end: file.size,
                            repeat: true,
                        },
                    });
                }
            }
            Game::Kurenai => {
                let (source, tracks) =
                    tenchu_assets::kurenai::Assets::open(disc)?.into_music_catalog()?;
                disc = source;
                for (id, track) in tracks.into_iter().enumerate() {
                    let group = match id {
                        0 => "Title",
                        1 => "Player selection",
                        2 => "Mission selection",
                        4 => "Item selection",
                        5 => "Results",
                        6 => "Game Over",
                        7 => "Options",
                        8 => "Boss practice and survival",
                        9 => "Gallery",
                        10..=21 => "Mission",
                        22 | 23 => "Battle",
                        24 | 25 => "Final battle",
                        26 => "Tutorial",
                        _ => "Cue",
                    };
                    cues.push(Cue {
                        id,
                        name: format!("{id:02} · {group}"),
                        track,
                    });
                }
            }
            Game::Darkness => {
                let tracks = darkness::music::tracks(&disc)?;
                let names = darkness::music::names(&darkness::executable(&disc)?)?;
                for (id, name) in names.into_iter().enumerate() {
                    let member = format!("bgm/{name}");
                    if let Some(track) =
                        tracks.iter().find(|t| t.path.eq_ignore_ascii_case(&member))
                    {
                        cues.push(Cue {
                            id,
                            name: format!("{id:02} · {name}"),
                            track: track.clone(),
                        });
                    }
                }
            }
        }
        if cues.is_empty() {
            return Err(format!("No music found on the {} disc", game.label()));
        }
        Ok(Self {
            game,
            cues,
            loader: Loader::from_disc(disc)?,
            pending: None,
        })
    }

    fn request(&mut self, id: usize, save: bool) -> Result<()> {
        let index = self
            .cues
            .iter()
            .position(|c| c.id == id)
            .ok_or("Track unavailable on this disc")?;
        self.loader.request(Some(self.cues[index].track.clone()));
        self.pending = Some((index, save));
        Ok(())
    }
}

mod episodes;
#[cfg(test)]
mod tests;
pub(crate) use episodes::Episodes;

pub(crate) struct Music {
    store: PathBuf,
    rfd: Option<PathBuf>,
    kurenai: Option<PathBuf>,
    taizen: Option<PathBuf>,
    gaisen: Option<PathBuf>,
    tenchu2: Option<PathBuf>,
    album: Option<Album>,
    clip: Option<Arc<Clip>>,
    title: String,
    error: String,
}

impl Music {
    pub fn new(
        store: PathBuf,
        rfd: PathBuf,
        kurenai: Option<PathBuf>,
        gaisen: Option<PathBuf>,
        tenchu2: Option<PathBuf>,
    ) -> Self {
        Self::with_discs(store, Some(rfd), kurenai, gaisen, tenchu2)
    }

    pub fn for_kurenai(
        store: PathBuf,
        kurenai: PathBuf,
        rfd: Option<PathBuf>,
        gaisen: Option<PathBuf>,
        tenchu2: Option<PathBuf>,
    ) -> Self {
        Self::with_discs(store, rfd, Some(kurenai), gaisen, tenchu2)
    }

    pub(crate) fn for_taizen(store: PathBuf) -> Self {
        use crate::startup::Destination;
        Self::with_discs(
            store,
            Destination::Darkness.connected().ok().flatten(),
            Destination::Kurenai.connected().ok().flatten(),
            Destination::Gaisen.connected().ok().flatten(),
            Destination::Tenchu2.connected().ok().flatten(),
        )
    }

    fn with_discs(
        store: PathBuf,
        rfd: Option<PathBuf>,
        kurenai: Option<PathBuf>,
        gaisen: Option<PathBuf>,
        tenchu2: Option<PathBuf>,
    ) -> Self {
        let mut music = Self {
            store,
            rfd,
            kurenai,
            taizen: crate::startup::Destination::Taizen
                .connected()
                .ok()
                .flatten()
                .or_else(crate::startup::assassins_disc),
            gaisen,
            tenchu2,
            album: None,
            clip: None,
            title: "Original soundtrack".into(),
            error: String::new(),
        };
        if let Err(error) = music.restore() {
            music.error = format!("Using the original soundtrack. {error}");
        }
        music
    }

    pub fn clip(&self) -> Option<&Arc<Clip>> {
        self.clip.as_ref()
    }

    fn restore(&mut self) -> Result<()> {
        let bytes = match read(&self.store, LIMIT) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        match serde_json::from_slice(&bytes).map_err(|e| e.to_string())? {
            Selection::Original => Ok(()),
            Selection::Disc(game, id) => self.open(game)?.request(id, false),
            Selection::File(asset) => self.file(asset, false),
        }
    }

    fn open(&mut self, game: Game) -> Result<&mut Album> {
        let path = match game {
            Game::Darkness => self
                .rfd
                .as_ref()
                .ok_or("Connect a Return from Darkness disc first.")?,
            Game::Taizen => self
                .taizen
                .as_ref()
                .ok_or("Connect Shinobi Taizen or Time of the Assassins first.")?,
            Game::Kurenai => self
                .kurenai
                .as_ref()
                .ok_or("Connect a Kurenai disc first.")?,
            Game::Gaisen => self
                .gaisen
                .as_ref()
                .ok_or("Connect a Shinobi Gaisen disc first.")?,
            Game::Tenchu2 => self
                .tenchu2
                .as_ref()
                .ok_or("Connect a Tenchu 2 disc first.")?,
        };
        self.error.clear();
        Ok(self.album.insert(Album::open(game, path)?))
    }

    fn save(store: &Path, selection: &Selection) -> Result<()> {
        let bytes = serde_json::to_vec(selection).map_err(|e| e.to_string())?;
        if bytes.len() > LIMIT {
            return Err("Mission music exceeds the storage limit".into());
        }
        storage::atomic_write(store, &bytes)
    }

    fn file(&mut self, asset: Arc<Asset>, save: bool) -> Result<()> {
        theme::validate(&asset)?;
        let clip = asset.clip()?;
        if save {
            Self::save(&self.store, &Selection::File(asset.clone()))?;
        }
        self.album = None;
        self.clip = Some(clip);
        self.title = asset.name.clone();
        self.error.clear();
        Ok(())
    }

    pub fn import(&mut self, path: &Path, name: Option<String>) -> Result<()> {
        let name = name
            .or_else(|| path.file_name().map(|s| s.to_string_lossy().into_owned()))
            .ok_or("Select an audio file")?;
        let bytes = read(path, FILE_LIMIT).map_err(|e| e.to_string())?;
        self.file(Arc::new(Asset::import(name, Kind::Audio, bytes)?), true)
    }

    fn pick(&mut self) -> Result<()> {
        #[cfg(target_os = "android")]
        return crate::android::import("rfd-music");
        #[cfg(not(target_os = "android"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Choose mission music")
                .add_filter("Audio", &["wav", "ogg", "mp3", "flac"])
                .pick_file()
            {
                self.import(&path, None)?;
            }
            Ok(())
        }
    }

    fn original(&mut self) -> Result<()> {
        Self::save(&self.store, &Selection::Original)?;
        self.album = None;
        self.clip = None;
        self.title = "Original soundtrack".into();
        self.error.clear();
        Ok(())
    }

    pub fn poll(&mut self) {
        let Some(album) = &mut self.album else { return };
        let Some((index, save)) = album.pending else {
            return;
        };
        let Some(result) = album.loader.poll() else {
            return;
        };
        album.pending = None;
        let cue = &album.cues[index];
        let loaded = result.and_then(|(clip, _)| {
            if clip.frames.is_empty() {
                return Err("Empty music cue".into());
            }
            if save {
                Self::save(&self.store, &Selection::Disc(album.game, cue.id))?;
            }
            Ok(clip)
        });
        match loaded {
            Ok(clip) => {
                self.title = format!("{} · {}", album.game.label(), cue.name);
                self.clip = Some(clip);
                self.error.clear();
            }
            Err(error) => self.error = error,
        }
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Event>, episode: bool) {
        if episode {
            ui.label("Choose a disc track for this episode’s regular mission loops. Your replacement rules under Recent sounds / packs take priority.");
        } else {
            ui.label("Choose one track for all looping mission music. Menus and one-shot cues keep their own audio.");
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(if episode && self.clip.is_none() {
                "Using mission settings"
            } else {
                &self.title
            });
            if self.clip.is_some() {
                if ui.button("Preview").clicked() {
                    edits.push(Event::MissionPreview);
                }
                if ui.button("Stop preview").clicked() {
                    edits.push(Event::Stop);
                }
            }
            if ui
                .button(if episode {
                    "Use mission settings"
                } else {
                    "Original soundtrack"
                })
                .clicked()
            {
                edits.push(Event::Stop);
                if let Err(e) = self.original() {
                    self.error = e;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (game, connected) in [
                (Game::Kurenai, self.kurenai.is_some()),
                (Game::Taizen, self.taizen.is_some()),
                (Game::Darkness, self.rfd.is_some()),
                (Game::Gaisen, self.gaisen.is_some()),
                (Game::Tenchu2, self.tenchu2.is_some()),
            ] {
                let selected = self.album.as_ref().is_some_and(|a| a.game == game);
                if ui
                    .add_enabled(
                        connected,
                        egui::Button::new(game.label()).selected(selected),
                    )
                    .on_disabled_hover_text("Connect this game's disc first")
                    .clicked()
                    && !selected
                    && let Err(e) = self.open(game)
                {
                    self.error = e;
                }
            }
            if !episode && ui.button("Import audio…").clicked() {
                edits.push(Event::Stop);
                if let Err(e) = self.pick() {
                    self.error = e;
                }
            }
        });
        if self.gaisen.is_none()
            || self.tenchu2.is_none()
            || self.rfd.is_none()
            || self.kurenai.is_none()
        {
            ui.small("Open the other game once to connect its disc and enable its music here.");
        }
        if let Some(album) = &mut self.album {
            egui::ComboBox::from_id_salt("mission-music")
                .selected_text(format!("Choose a {} track…", album.game.label()))
                .show_ui(ui, |ui| {
                    for i in 0..album.cues.len() {
                        let cue = &album.cues[i];
                        if ui.selectable_label(false, &cue.name).clicked() {
                            edits.push(Event::Stop);
                            if let Err(e) = album.request(cue.id, true) {
                                self.error = e;
                            }
                        }
                    }
                });
            if let Some((index, _)) = album.pending {
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    ui.label(format!("Loading {}…", album.cues[index].name));
                    if ui.button("Cancel").clicked() {
                        album.loader.request(None);
                        album.pending = None;
                    }
                });
            }
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
    }
}

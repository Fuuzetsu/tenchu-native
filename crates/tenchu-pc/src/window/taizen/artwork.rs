//! A loose PSP folder can override individual entries of the installed pack.
use super::*;
use crate::visuals::pack;
use std::{
    cell::RefCell,
    collections::{BTreeSet, VecDeque},
    fs,
    io::ErrorKind,
    sync::Arc,
};
use tenchu_assets::pixels::Image;
use tenchu_taizen::render::{Artwork, Replacements};

#[derive(Default)]
pub(super) struct Library {
    root: Option<PathBuf>,
    direct: Artwork,
    imported: std::collections::BTreeMap<String, tenchu_taizen::render::Levels>,
    recipes: pack::Recipes,
    loose: Artwork,
    cache: RefCell<Cache>,
}

#[derive(Default)]
struct Cache {
    images: Artwork,
    order: VecDeque<String>,
    failed: BTreeSet<String>,
    bytes: usize,
}

impl Library {
    pub(super) fn equip(&mut self, discs: Option<&crate::window::roster::Discs>, id: &str) {
        self.imported.clear();
        if let Some(discs) = discs.filter(|_| !id.is_empty()) {
            for (key, image) in discs.artwork(id) {
                self.imported
                    .insert(key, [Arc::unwrap_or_clone(image)].into());
            }
        }
    }
    pub(super) fn status(&self) -> String {
        let count = self.direct.len() + self.recipes.len();
        let pack = self.root.as_ref().map_or_else(
            || "No Taizen pack selected".to_owned(),
            |path| format!("{count} Taizen textures from {}", path.display()),
        );
        format!("{pack}. {} loose PNG overrides.", self.loose.len())
    }
}

impl Replacements for Library {
    fn imported(&self, id: &str) -> Option<&tenchu_taizen::render::Levels> {
        self.imported.get(id)
    }
    fn is_empty(&self) -> bool {
        self.imported.is_empty()
            && self.direct.is_empty()
            && self.loose.is_empty()
            && self.recipes.len() == 0
    }

    fn resolve<'a>(&self, id: &str, original: &dyn Fn() -> &'a Image) -> Option<Arc<Image>> {
        if let Some(image) = self.loose.get(id).or_else(|| self.direct.get(id)) {
            return Some(image.clone());
        }
        if !self.recipes.contains(id) {
            return None;
        }
        let mut cache = self.cache.borrow_mut();
        if let Some(image) = cache.images.get(id) {
            return Some(image.clone());
        }
        if cache.failed.contains(id) {
            return None;
        }
        let image = match self.recipes.apply(id, original()) {
            Ok(image) => Arc::new(image),
            Err(error) => {
                cache.failed.insert(id.to_owned());
                eprintln!("Taizen texture {id} unavailable. Using disc artwork. {error}");
                return None;
            }
        };
        // Keep resolved pages across camera changes, independently of the
        // rasterizer's PSP address cache. A reload drops the entire snapshot.
        while cache.bytes + image.rgba.len() > 96 * 1024 * 1024 {
            let oldest = cache.order.pop_front()?;
            if let Some(previous) = cache.images.remove(&oldest) {
                cache.bytes -= previous.rgba.len();
            }
        }
        cache.bytes += image.rgba.len();
        cache.order.push_back(id.to_owned());
        cache.images.insert(id.to_owned(), image.clone());
        Some(image)
    }
}

pub(super) fn load(path: Option<&Path>) -> Result<Library> {
    load_from(pack::configured_taizen_root().as_deref(), path)
}

fn load_from<'a>(mut root: Option<&'a Path>, path: Option<&'a Path>) -> Result<Library> {
    let mut library = Library::default();
    if let Some(path) = path {
        if path.is_file() || path.join("pack.json").is_file() {
            root = Some(path);
        } else {
            library.loose = loose(path)?;
        }
    }
    if let Some(root) = root {
        let (pack, recipes) =
            pack::Recipes::load(root).map_err(|error| format!("{} — {error}", root.display()))?;
        for id in pack.textures.keys().chain(recipes.ids()) {
            if id.len() != 32
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                return Err(format!("Invalid Taizen texture ID {id:?}"));
            }
        }
        library.root = Some(root.to_owned());
        library.direct = pack.textures;
        library.recipes = recipes;
    }
    Ok(library)
}

fn loose(root: &Path) -> Result<Artwork> {
    let mut art = Artwork::new();
    let mut size = 0;
    for file in fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
        let file = file.map_err(|e| e.to_string())?;
        let path = file.path();
        let Some(id) = path.file_stem().and_then(|v| v.to_str()) else {
            continue;
        };
        if path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("png"))
            || id.len() != 32
            || !id.bytes().all(|b| b.is_ascii_hexdigit())
        {
            continue;
        }
        if !file.file_type().is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        let bytes = crate::audio::library::read(&path, 32 * 1024 * 1024)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let image = crate::visuals::pack::decode_png(&bytes)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        size += image.rgba.len();
        if size > 512 * 1024 * 1024 {
            return Err("Taizen texture folder exceeds 512 MiB decoded.".into());
        }
        art.insert(id.to_ascii_lowercase(), Arc::new(image));
    }
    Ok(art)
}

pub(super) fn export(game: &Game, root: &Path) -> Result<usize> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let mut count = 0;
    for (id, image) in game.artwork() {
        let path = root.join(format!("{id}.png"));
        let file = match fs::File::create_new(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        if let Err(error) = command::encode(file, image.size, &image.rgba) {
            let _ = fs::remove_file(&path);
            return Err(error);
        }
        count += 1;
    }
    Ok(count)
}

#[cfg(not(target_os = "android"))]
impl Session {
    pub(super) fn texture_settings(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.strong(format!(
            "Texture replacements   ·   {} loose PNGs",
            self.artwork.loose.len()
        ));
        ui.label("Export textures from the current frame. Use the same filenames in your PNG folder. Loose PNGs take priority over the pack. Unmatched textures use the disc.");
        let previous = self.settings.taizen.artwork.clone();
        let mut refresh = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export originals…").clicked()
                && let Some(dir) = rfd::FileDialog::new().pick_folder()
            {
                self.panel.notice = match export(&self.game, &dir) {
                    Ok(n) => format!("Exported {n} new textures to {}.", dir.display()),
                    Err(e) => e,
                };
            }
            if ui.button("Use folder…").clicked()
                && let Some(dir) = rfd::FileDialog::new().pick_folder()
            {
                self.settings.taizen.artwork = Some(dir);
                refresh = true;
            }
            if previous.is_some() {
                refresh |= ui.button("Reload").clicked();
                if ui.button("Reset").clicked() {
                    self.settings.taizen.artwork = None;
                    refresh = true;
                }
            }
        });
        if !refresh {
            return false;
        }
        match load(self.settings.taizen.artwork.as_deref()) {
            Ok(art) => {
                self.panel.artwork_status = art.status();
                self.artwork = art;
                self.artwork
                    .equip(self.roster.discs.as_ref(), &self.settings.taizen.imported);
                self.update = true;
                self.panel.notice.clear();
                true
            }
            Err(e) => {
                self.panel.notice = e;
                self.settings.taizen.artwork = previous;
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "artwork_tests.rs"]
mod tests;

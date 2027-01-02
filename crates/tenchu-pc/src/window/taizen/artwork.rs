//! Shared image IDs make overrides independent of texture slot and language.
use super::*;
use std::{fs, io::ErrorKind};

pub(super) fn load(root: Option<&Path>) -> Result<Artwork> {
    let mut art = Artwork::new();
    let Some(root) = root else { return Ok(art) };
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
        art.insert(id.to_ascii_lowercase(), image);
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
            "Texture replacements   ·   {} loaded",
            self.artwork.len()
        ));
        ui.label("Export textures from the current frame. Use the same filenames in your PNG folder. Missing textures use the disc.");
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
                self.artwork = art;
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

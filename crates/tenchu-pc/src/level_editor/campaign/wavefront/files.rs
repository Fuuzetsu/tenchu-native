use super::*;
use custom::Asset;
use flate2::{Compression, write::ZlibEncoder};
use std::{
    fs,
    io::Write,
    path::{Component, Path},
};

fn read(root: &Path, name: &str, extension: &str, limit: usize) -> Result<Vec<u8>> {
    let name = name.replace('\\', "/");
    let path = Path::new(&name);
    if name.contains(':')
        || !path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        || !path
            .extension()
            .is_some_and(|v| v.eq_ignore_ascii_case(extension))
    {
        return Err(format!(
            "Use a relative .{extension} file inside the map folder: {name}"
        ));
    }
    let file = root
        .join(path)
        .canonicalize()
        .map_err(|e| format!("{name}: {e}"))?;
    if !file.starts_with(root) || !file.is_file() {
        return Err(format!("Expected a file inside the map folder: {name}"));
    }
    let mut bytes = Vec::new();
    fs::File::open(file)
        .and_then(|f| f.take((limit + 1) as u64).read_to_end(&mut bytes))
        .map_err(|e| format!("{name}: {e}"))?;
    if bytes.len() > limit {
        return Err(format!("{name} exceeds {} MiB", limit >> 20));
    }
    Ok(bytes)
}

fn compress(bytes: &[u8]) -> Result<Payload> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes).map_err(|e| e.to_string())?;
    Payload::new(encoder.finish().map_err(|e| e.to_string())?)
}

fn statements(data: &[u8]) -> Result<impl Iterator<Item = (&str, &str)>> {
    Ok(std::str::from_utf8(data)
        .map_err(|_| "Use UTF-8 OBJ and MTL files")?
        .lines()
        .filter_map(|l| {
            let (key, value) = l
                .split('#')
                .next()?
                .trim()
                .split_once(char::is_whitespace)?;
            Some((key, value.trim()))
        }))
}

impl Files {
    pub(super) fn read_folder(path: &Path) -> Result<Self> {
        let root = path.canonicalize().map_err(|e| e.to_string())?;
        let art = read(&root, "art.obj", "obj", MAX_OBJ)?;
        let mut out = Self {
            name: root
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            art: compress(&art)?,
            collision: compress(&read(&root, "collision.obj", "obj", MAX_OBJ)?)?,
            textures: Default::default(),
            materials: Default::default(),
        };
        let mut total = out.art.bytes().len() + out.collision.bytes().len();
        let mut decoded = 0;
        let mut loaded = BTreeMap::<String, String>::new();
        let mut libraries = 0;
        for (_, file) in statements(&art)?.filter(|(k, _)| *k == "mtllib") {
            libraries += 1;
            if libraries > 16 {
                return Err("Use up to 16 material libraries".into());
            }
            let file = file.replace('\\', "/");
            let mtl = read(&root, &file, "mtl", 1024 * 1024)?;
            let mut name = "";
            for (key, value) in statements(&mtl)? {
                if key == "newmtl" {
                    name = value;
                }
                if key != "map_Kd" {
                    continue;
                }
                if name.is_empty() || name.len() > 256 || out.materials.len() >= 2048 {
                    return Err(
                        "Expected a named material before map_Kd (up to 2,048 materials)".into(),
                    );
                }
                let parent = Path::new(&file).parent().unwrap_or(Path::new(""));
                let png = parent.join(value).to_string_lossy().into_owned();
                if !loaded.contains_key(&png) {
                    if loaded.len() >= 1024 {
                        return Err("Use up to 1,024 PNG textures".into());
                    }
                    let bytes = read(&root, &png, "png", custom::FILE_LIMIT)?;
                    total += bytes.len();
                    if total > MAX_BYTES {
                        return Err("Compressed OBJ and PNG files exceed 64 MiB".into());
                    }
                    let asset = Asset::import(png.clone(), Kind::Texture, bytes)?;
                    decoded += asset.image()?.rgba.len();
                    if decoded > MAX_DECODED {
                        return Err("Map textures exceed 192 MiB decoded".into());
                    }
                    loaded.insert(png.clone(), asset.id().into());
                    out.textures.insert(asset.id().into(), asset);
                }
                out.materials.insert(name.into(), loaded[&png].clone());
            }
        }
        out.validate()?;
        Ok(out)
    }
}

impl Editor {
    pub(crate) fn import_map(
        &mut self,
        assets: &GameAssets<DiscSource>,
        path: &Path,
        keep: bool,
    ) -> Result<()> {
        let files = Arc::new(Files::read_folder(path)?);
        let base = match self.project.campaign.as_ref().map(|c| &c.source) {
            Some(Source::Obj { base, .. }) => base.clone(),
            Some(s) => Box::new(s.clone()),
            None => Box::new(Source::Tenchu {
                stage: 0,
                layout: 1,
            }),
        };
        let source = Source::Obj { base, files };
        if keep {
            let mut next = self.project.clone();
            let c = next
                .campaign
                .as_mut()
                .ok_or("Open a campaign or OBJ map first")?;
            c.source = source.clone();
            c.terrain.clear();
            next.encode()?;
            let cache = Cache::load(assets, source, next.character)?;
            cache.build(next.campaign.as_ref().unwrap())?;
            self.commit();
            self.history.begin(&self.project);
            self.project = next;
            self.campaign_cache = Some(cache);
            self.commit();
        } else {
            self.open_campaign(assets, source)?;
        }
        self.panel = Panel::Terrain;
        self.campaign_surface = None;
        self.campaign_pick_collision = true;
        self.notice =
            "Imported OBJ map. Check the player start under Characters and use F5 to playtest."
                .into();
        self.pending = Some(Command::Rebuild);
        Ok(())
    }

    pub(in crate::level_editor) fn map_exchange(
        &mut self,
        ui: &mut egui::Ui,
        assets: &GameAssets<DiscSource>,
    ) {
        ui.collapsing("OBJ maps · T1 / T2 / T3", |ui| {
            ui.small("Export the open map or choose a folder with art.obj, collision.obj and optional MTL and PNG files. Use metres and Y up.");
            if ui.button("Export map to folder…").clicked()
                && let Some(path) = rfd::FileDialog::new().pick_folder()
            {
                self.pending = Some(Command::ExportMap(path));
            }
            ui.small("A new map starts with the player alone. Replace keeps placements and events and clears previous terrain edits. Both use the current template and Gaisen playtests.");
            for (keep, label) in [
                (false, "New map from OBJ…"),
                (true, "Replace terrain from OBJ…"),
            ] {
                let enabled = !keep || self.project.campaign.is_some();
                if ui.add_enabled(enabled, egui::Button::new(label)).clicked()
                    && let Some(path) = rfd::FileDialog::new().pick_folder()
                    && let Err(e) = self.import_map(assets, &path, keep)
                {
                    self.notice = format!("Cannot import map: {e}");
                }
            }
            ui.small("Collision materials include floor, wall, wood, water, damage, death, void and vertex_flags. You can also click a face in Terrain to edit its flags.");
        });
    }
}

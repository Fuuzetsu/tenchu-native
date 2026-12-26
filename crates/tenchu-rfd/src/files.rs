mod media;
mod queue;
mod textures;

pub(crate) use media::{Container, unpack};
pub(crate) use queue::MapRead;

use crate::host::Memory;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};
use tenchu_assets::{
    ReadAt, Result, darkness,
    disc::{Disc, Entry},
};

use tenchu_assets::darkness::GAME_DATA_SHA256;
const CACHE_LIMIT: usize = 1024 * 1024 * 1024;

pub struct Files<S> {
    disc: Disc<S>,
    pub(crate) executable_sha256: String,
    queue: queue::Queue,
    archives: BTreeMap<Container, media::Archive>,
    textures: textures::Cache,
    stages: Vec<darkness::collision::StageData>,
    pub animals: darkness::animals::Animals,
    pub cameras: darkness::camera::Cameras,
    pub skies: darkness::sky::Skies,
    pub rain: darkness::rain::Rain,
    pub blood: darkness::blood::Tiles,
    pub impacts: darkness::blood::Impacts,
    pub rig: crate::model::Rig,
    pub item_definitions: darkness::items::Items,
    pub air: crate::actors::air::Scripts,
    pub projectiles: [u8; 7 * 16],
    pub strides: crate::actors::frame::Tracks,
    pub views: [darkness::motions::WallView; 3],
    pub commands: darkness::motions::commands::Commands,
    pub combo_tracks: crate::actors::frame::Tracks,
    pub bites: darkness::motions::Bites,
    pub combo_windows: [u8; 100 * 6],
    pub profiles: darkness::motions::profiles::Profiles,
    pub cues: darkness::motions::cues::Cues,
    pub warps: darkness::motions::Warps,
    pub backward: [darkness::motions::BackwardTurn; 2],
    pub weapons: [crate::model::weapons::Profile; 36],
    pub disguises: darkness::motions::Disguises,
    pub priorities: [u16; darkness::motions::MODEL_SLOTS],
    pub expressions: darkness::expressions::Expressions,
    pub stealth: crate::actors::stealth::Scripts,
    pub joint: crate::actors::stealth::joint::Scripts,
    pub ambient: darkness::ambient::Ambient,
    pub snow: darkness::snow::Snow,
    pub ordnance: darkness::ordnance::Tables,
    pub night: darkness::night::Tables,
    pub lava: darkness::lava::Sites,
    pub splash: darkness::splash::Tables,
    pub objectives: darkness::objectives::Tables,
    pub hud: darkness::hud::Atlas,
    pub regions: darkness::areas::Regions,
    pub events: darkness::events::Events,
    pub bosses: darkness::layout::combat::Bosses,
    pub guards: darkness::layout::combat::Guards,
    pub resources: darkness::layout::resources::Resources,
    pub missions: darkness::layout::mission::Missions,
    pub flares: darkness::lighting::flares::Flares,
    pub rooms: Vec<darkness::lighting::rooms::Room>,
    pub lights: Vec<darkness::lighting::Stage>,
    pub game_over: [u16; 3],
    music: Vec<String>,
    pub movie_names: Vec<[u8; 64]>,
    pub sounds: darkness::sounds::Catalog,
    pub places: darkness::sounds::places::Locations,
    pub patches: darkness::lighting::Patches,
    areas: Vec<Option<darkness::areas::Stage>>,
    entries: HashMap<String, Entry>,
    cache: HashMap<String, Arc<Vec<u8>>>,
}

pub fn path(value: &str) -> Result<String> {
    let name = value.replace('\\', "/").to_ascii_lowercase();
    if !matches!(name.as_bytes(), [b'd' | b'z', b':', b'/', ..])
        || name.split('/').any(|part| matches!(part, "." | ".."))
    {
        return Err(format!("Invalid RFD media path {value:?}"));
    }
    Ok(name)
}

pub fn verify(disc: &Disc<impl ReadAt>) -> Result<()> {
    verified_executable(disc).map(drop)
}

fn verified_executable(disc: &Disc<impl ReadAt>) -> Result<Vec<u8>> {
    if !disc.is_xbox() {
        return Err("This image opened as a non-Xbox disc. Select a full Xbox ISO or game-partition XISO for Return from Darkness (USA/Asia, 41560026).".into());
    }
    let exe = darkness::executable(disc)?;
    let actual = darkness::game_data_sha256(&exe)?;
    if actual != GAME_DATA_SHA256 {
        return Err(format!(
            "Return from Darkness (USA/Asia, 41560026) detected. The game tables in DEFAULT.XBE differ from the supported revision. Check your disc image.\n\nGame data SHA-256\nFound {actual}\nExpected {GAME_DATA_SHA256}"
        ));
    }
    for name in [
        "t.con",
        "g.con",
        "e.con",
        "s.con",
        "m.con",
        "i.con",
        "k2/arc/en_sdata.bin",
    ] {
        let path = format!("media/{name}");
        if disc
            .find(&path)
            .map_err(|e| format!("Cannot open required RFD file {path}. {e}"))?
            .directory
        {
            return Err(format!(
                "Expected an RFD file at {path}, found a directory."
            ));
        }
    }
    Ok(exe)
}

impl<S: ReadAt> Files<S> {
    pub(crate) fn disc(&self) -> &Disc<S> {
        &self.disc
    }

    pub fn open(disc: Disc<S>) -> Result<Self> {
        let exe = verified_executable(&disc)?;
        let profiles = darkness::motions::profiles::Profiles::read(&exe)?;
        let resources = darkness::layout::resources::Resources::read(&exe, &profiles)?;
        let mut stages = (0..31)
            .map(|id| darkness::collision::stage_data(&exe, id))
            .collect::<Result<Vec<_>>>()?;
        // Extra maps use the mansion's native surface/footstep palette, with
        // their own collision allocation and no retail archive span.
        let mut extra = stages[0];
        extra.offset = 0;
        extra.size = 0;
        stages.push(extra);
        Ok(Self {
            disc,
            executable_sha256: format!("{:x}", Sha256::digest(&exe)),
            queue: Default::default(),
            archives: BTreeMap::new(),
            textures: textures::Cache::new(&exe)?,
            stages,
            animals: darkness::animals::Animals::read(&exe)?,
            cameras: darkness::camera::Cameras::read(&exe)?,
            skies: darkness::sky::Skies::read(&exe)?,
            rain: darkness::rain::Rain::read(&exe)?,
            blood: darkness::blood::Tiles::read(&exe)?,
            impacts: darkness::blood::Impacts::read(&exe)?,
            expressions: darkness::expressions::Expressions::read(&exe)?,
            stealth: crate::actors::stealth::Scripts::read(&exe)?,
            joint: crate::actors::stealth::joint::Scripts::read(&exe)?,
            item_definitions: darkness::items::Items::read(&exe)?,
            air: crate::actors::air::Scripts::read(&exe)?,
            projectiles: darkness::motions::projectile_actions(&exe)?,
            strides: crate::actors::frame::Tracks::read(&exe, &crate::actors::player::SCRIPTS)?,
            views: darkness::motions::WallView::read(&exe)?,
            commands: darkness::motions::commands::Commands::read(&exe)?,
            combo_tracks: crate::actors::frame::Tracks::read(
                &exe,
                &crate::actors::player::sequence::TRACKS,
            )?,
            bites: darkness::motions::Bites::read(&exe)?,
            combo_windows: darkness::motions::combo_windows(&exe)?,
            profiles,
            cues: darkness::motions::cues::Cues::read(&exe)?,
            warps: darkness::motions::Warps::read(&exe)?,
            backward: darkness::motions::BackwardTurn::read(&exe)?,
            priorities: darkness::motions::draw_priorities(&exe)?,
            disguises: darkness::motions::disguises(&exe)?,
            weapons: bytemuck::pod_read_unaligned(darkness::motions::weapon_profiles(&exe)?),
            rig: crate::model::Rig::new(darkness::motions::Proportions::read(&exe)?),
            ambient: darkness::ambient::Ambient::read(&exe)?,
            snow: darkness::snow::Snow::read(&exe)?,
            ordnance: darkness::ordnance::Tables::read(&exe)?,
            night: darkness::night::Tables::read(&exe)?,
            lava: darkness::lava::Sites::read(&exe)?,
            splash: darkness::splash::Tables::read(&exe)?,
            objectives: darkness::objectives::Tables::read(&exe)?,
            hud: darkness::hud::Atlas::read(&exe)?,
            regions: darkness::areas::Regions::read(&exe)?,
            events: darkness::events::Events::read(&exe)?,
            bosses: darkness::layout::combat::Bosses::read(&exe)?,
            guards: darkness::layout::combat::Guards::read(&exe)?,
            resources,
            missions: darkness::layout::mission::Missions::read(&exe)?,
            flares: darkness::lighting::flares::Flares::read(&exe)?,
            rooms: darkness::lighting::rooms::Room::all(&exe)?,
            lights: darkness::lighting::Stage::all(&exe)?,
            sounds: darkness::sounds::Catalog::read(&exe)?,
            places: darkness::sounds::places::Locations::read(&exe)?,
            movie_names: darkness::movies::paths(&exe)?,
            game_over: darkness::music::game_over(&exe)?,
            music: darkness::music::names(&exe)?
                .into_iter()
                .map(|name| format!("z:\\BGM\\{name}"))
                .collect(),
            patches: darkness::lighting::Patches::read(&exe)?,
            areas: (0..31)
                .map(|id| darkness::areas::Stage::read(&exe, id))
                .collect::<Result<_>>()?,
            entries: HashMap::new(),
            cache: HashMap::new(),
        })
    }
    pub fn areas(&self, id: u32) -> Result<&darkness::areas::Stage> {
        self.areas
            .get(id as usize)
            .and_then(Option::as_ref)
            .ok_or_else(|| format!("Missing RFD stage areas {id}"))
    }

    pub fn stage(&self, id: u32) -> Result<&darkness::collision::StageData> {
        self.stages
            .get(id as usize)
            .ok_or_else(|| format!("Invalid RFD stage {id}"))
    }

    pub fn music_path(&self, id: u16) -> &str {
        &self.music[usize::from(id)]
    }

    pub fn evict_music(&mut self, id: u16) -> Result<()> {
        let name = path(self.music_path(id))?;
        self.cache.remove(&name);
        Ok(())
    }

    pub fn clear_banks(&mut self) {
        self.cache.retain(|key, _| {
            !["z:/english/", "z:/english2/", "z:/japan/"]
                .iter()
                .any(|p| key.starts_with(p))
        });
    }

    pub fn cached(&self, name: &str) -> Result<&[u8]> {
        self.shared(name).map(|bytes| bytes.as_slice())
    }

    pub fn shared(&self, name: &str) -> Result<&Arc<Vec<u8>>> {
        self.cache
            .get(name)
            .ok_or_else(|| format!("Uncached RFD file {name}"))
    }
    fn entry(&mut self, name: &str) -> Result<Entry> {
        if let Some(entry) = self.entries.get(name) {
            return Ok(entry.clone());
        }
        let relative = name
            .strip_prefix("d:/")
            .ok_or("Expected an RFD disc path")?;
        let entry = self.disc.find(relative)?;
        if entry.directory {
            return Err(format!("Expected disc file {relative}"));
        }
        self.entries.insert(name.to_owned(), entry.clone());
        Ok(entry)
    }
    pub(crate) fn caption_group(
        &mut self,
        language: usize,
        row: usize,
        layout: usize,
        scene: usize,
    ) -> Result<Option<darkness::events::CaptionGroup>> {
        let span = self.events.captions(language, row, layout)?;
        if span.bytes == 0 {
            return Ok(None);
        }
        let path = format!("d:/media/k2/csbin/t{language}p{layout}td.tcd");
        let entry = self.entry(&path)?;
        let data = self
            .disc
            .file(&entry)
            .read(span.offset.into(), span.bytes as usize)?;
        darkness::events::CaptionGroup::read(data, scene)
    }

    pub fn movie(&mut self, name: &str) -> Result<Vec<u8>> {
        let entry = self.entry(name)?;
        if !name.starts_with("d:/media/movie/")
            || !name.ends_with(".xmv")
            || entry.size > 128 * 1024 * 1024
        {
            return Err(format!("Invalid RFD movie {name}"));
        }
        self.disc.file(&entry).read(0, entry.size as usize)
    }

    fn length(&mut self, name: &str) -> Result<u32> {
        if name.starts_with("d:/") {
            Ok(self.entry(name)?.size)
        } else {
            Ok(self.cached(name)?.len() as u32)
        }
    }

    pub(crate) fn read_into(
        &mut self,
        ram: &mut Memory<'_>,
        name: &str,
        offset: u32,
        data: u32,
        size: u32,
    ) -> Result<u32> {
        let len = self.length(name)?.saturating_sub(offset).min(size);
        if len > 0 {
            if name.starts_with("d:/") {
                let entry = self.entry(name)?;
                ram.fill(data, len as usize, |out| {
                    self.disc.file(&entry).read_exact_at(offset.into(), out)
                })?;
            } else {
                let first = offset as usize;
                ram.write(data, &self.cached(name)?[first..first + len as usize])?;
            }
        }
        Ok(len)
    }

    fn write(&mut self, name: &str, offset: u32, bytes: &[u8]) -> Result<()> {
        if !name.starts_with("z:/") {
            return Err(format!("RFD write denied for {name}"));
        }
        let first = offset as usize;
        let end = first.checked_add(bytes.len()).ok_or("RFD file overflow")?;
        let used = self.cache.values().map(|v| v.len()).sum::<usize>();
        let current = self.cache.get(name).map_or(0, |v| v.len());
        if end > 128 * 1024 * 1024 || used - current + end > CACHE_LIMIT {
            return Err(format!("Excessive RFD file size {name}"));
        }
        // Both transfer paths truncate at the end of the written range.
        let file = Arc::make_mut(self.cache.entry(name.to_owned()).or_default());
        file.resize(end, 0);
        file[first..].copy_from_slice(bytes);
        Ok(())
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct Resources {
    joints: [u8; 31],
    mapped: bool,
    styles: [crate::model::motion::styles::PlayerStyle; crate::arena::SLOTS],
    stealth: Option<u32>,
    queue: queue::Queue,
    archives: BTreeMap<Container, media::Archive>,
    textures: textures::Cache,
    cache: HashMap<String, crate::checkpoint::Bytes>,
}

impl<S> Files<S> {
    pub(crate) fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        out.value(&(self.rig.joints, self.rig.mapped))?;
        for style in &self.rig.styles {
            style.capture(out)?;
        }
        out.value(&self.stealth.base)?;
        out.value(&self.queue)?;
        out.value(&self.archives.len())?;
        for (kind, archive) in &self.archives {
            out.value(kind)?;
            archive.capture(out)?;
        }
        out.value(&self.textures)?;
        out.value(&self.cache.len())?;
        let mut entries: Vec<_> = self.cache.iter().collect();
        entries.sort_unstable_by_key(|(key, _)| key.as_str());
        for (name, data) in entries {
            out.value(name)?;
            out.shared_arc(data, true)?;
        }
        Ok(())
    }
    pub(crate) fn resume(&mut self, state: Resources) {
        self.rig.joints = state.joints;
        self.rig.mapped = state.mapped;
        self.rig.styles = state.styles;
        self.stealth.base = state.stealth;
        self.queue = state.queue;
        self.archives = state.archives;
        self.textures = state.textures;
        self.cache = state
            .cache
            .into_iter()
            .map(|(k, v)| (k, Arc::new(v.0)))
            .collect();
    }
}

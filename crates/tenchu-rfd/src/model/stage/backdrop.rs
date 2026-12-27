//! Additional stage scenery belongs to the renderer. Never issue a room
//! request, take a live texture slot or step an animation to fill a view.
use super::*;
use crate::{Command, Draw, EffectLayer, Game, Texture};
use std::collections::{BTreeMap, HashMap};
use tenchu_assets::{
    ReadAt,
    darkness::{
        areas::Stage,
        stages::{BackgroundGroup, Backgrounds},
    },
    disc::Disc,
};

fn paths(stage: &Stage, id: i32) -> Vec<String> {
    let mut paths = Vec::new();
    for entry in &stage.geometry {
        // Gohda's storm selects one of two lighting overlays on top of
        // area 11. Only the live room callback knows which one to submit.
        if id == 2 && matches!(entry.mesh, 12 | 13) {
            continue;
        }
        let Some(file) = stage.files.get(entry.mesh as usize) else {
            continue;
        };
        // The stage table also contains empty slots and scene swaps into
        // another map. Only combine files from this stage's own directory.
        if file.is_empty() || !file.starts_with(&stage.directory) {
            continue;
        }
        let file = file.replace('\\', "/").to_ascii_lowercase();
        if let Some(stem) = file.strip_suffix(".bgm")
            && let Some((_, path)) = stem.split_once('/')
            && !paths.iter().any(|p| p == path)
        {
            paths.push(path.to_owned());
        }
    }
    paths
}

fn group(path: &str) -> &str {
    path.rsplit('/').next().unwrap()
}

struct Loader<'a, S> {
    disc: &'a Disc<S>,
    archives: Backgrounds,
    paths: &'a [String],
    ids: HashMap<String, u32>,
    textures: BTreeMap<u32, Texture>,
}

impl<S: ReadAt> Loader<'_, S> {
    fn texture(&mut self, path: &str, name: &[u8]) -> Result<u32> {
        let name = std::str::from_utf8(name).map_err(|_| "Invalid RFD scenery material")?;
        let name = format!("{}.dds", name.to_ascii_lowercase());
        let key = |path: &str| format!("{}.con/{name}", group(path));
        let mut source = key(path);
        if let Some(&id) = self.ids.get(&source) {
            return Ok(id);
        }
        if !self.archives.has_texture(&source) {
            // A few meshes use a material supplied by a neighbouring room.
            source = self
                .paths
                .iter()
                .map(|p| key(p))
                .find(|p| self.archives.has_texture(p))
                .ok_or_else(|| format!("Missing RFD scenery material {source}"))?;
            if let Some(&id) = self.ids.get(&source) {
                return Ok(id);
            }
        }
        let image = self.archives.texture(self.disc, &source)?;
        // Game textures count up from one. Reserve the opposite end below WHITE.
        let id = u32::MAX - 1 - self.textures.len() as u32;
        let [width, height] = image.size;
        self.textures.insert(
            id,
            Texture {
                name: Some(name),
                width,
                height,
                pixels: Some(image.rgba.into()),
                format: 0,
                revision: 0,
            },
        );
        self.ids.insert(source, id);
        Ok(id)
    }

    fn mesh(&mut self, path: &str, strips: &mut Vec<Strip>) -> Result<()> {
        let first = self.archives.group(self.disc, path, 0)?;
        let header = first.get(..36).ok_or("Truncated RFD scenery header")?;
        let animated = label(&header[..32]);
        let last = u32::from_le_bytes(header[32..].try_into().unwrap());
        if last >= 6 {
            return Err("Invalid RFD scenery group count".into());
        }
        let mut texture = 0;
        for i in 0..=last {
            let next;
            let bytes = if i == 0 {
                &first[36..]
            } else {
                next = self.archives.group(self.disc, path, i)?;
                &next[..]
            };
            let data = BackgroundGroup::parse(bytes)?;
            let parts: Vec<Part> = data
                .parts
                .chunks_exact(size_of::<Part>())
                .map(bytemuck::pod_read_unaligned)
                .collect();
            for part in &parts {
                if part.vertices <= 0 || part.indices < 3 {
                    continue;
                }
                // A negative reference continues the last texture across groups.
                if part.texture >= 0 {
                    let material = parts
                        .get(part.texture as usize)
                        .ok_or("Invalid RFD scenery material index")?;
                    if let Some(name) = material.texture_name(animated) {
                        texture = self.texture(path, name)?;
                    }
                }
                strips.push(Strip::new(&data, *part, texture)?);
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Strip {
    draw: Box<Draw>,
    part: Part,
}

impl Strip {
    fn new(data: &BackgroundGroup<'_>, part: Part, texture: u32) -> Result<Self> {
        let start = usize::try_from(part.first).map_err(|_| "Invalid RFD scenery strip")?;
        let count = part.indices as usize;
        if start > data.indices.len() / 2 || count > data.indices.len() / 2 - start {
            return Err("Truncated RFD scenery strip".into());
        }
        let mut indices: Vec<u16> = data.indices[2 * start..2 * (start + count)]
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        let (low, high) = Draw::rebase(&mut indices)?;
        let vertices = data
            .vertices
            .get(usize::from(low) * 24..(usize::from(high) + 1) * 24)
            .ok_or("Invalid RFD scenery vertex")?;
        let mut device = Device::zeroed();
        device.textures[0] = texture;
        let name = label(&part.name);
        let animated = matches!(name, b"yajirusi" | b"0kusa_anim" | b"zsusuki");
        let layer = if part.cutout == 0 && !animated && part.name[0] != b'~' {
            EffectLayer::OpaqueStage
        } else {
            EffectLayer::None
        };
        Ok(Self {
            draw: Box::new(Draw {
                device,
                primitive: 6,
                indices,
                streams: [vertices.to_vec(), Vec::new(), Vec::new()],
                strides: [24, 0, 0],
                queue_slot: None,
                letterbox: false,
                background: false,
                culled: false,
                layer,
                skin: None,
                resting_eyes: Vec::new(),
            }),
            part,
        })
    }

    fn set_view(
        &mut self,
        template: &Device,
        animation: &Animation,
        textures: &BTreeMap<u32, Texture>,
    ) {
        let state = &mut self.draw.device;
        let texture = state.textures[0];
        *state = *template;
        state.textures[0] = texture;
        // The live stage is submitted first. Strict depth leaves shared walls
        // and seams to that pass, then to the first supplemental surface.
        state.render[57] = 0x201;
        state.render[61] = if self.part.cutout != 0 { 128 } else { 1 };
        state.render[147] = pass::COUNTERCLOCKWISE;
        state.stage[0][21] = 0;
        blend(state, self.part.name[0] == b'~');
        match label(&self.part.name) {
            b"yajirusi" => {
                let name = textures.get(&texture).and_then(|t| t.name.as_deref());
                let immediate = matches!(name, Some("ayougan1.dds" | "st03suimen.dds"));
                blend(state, !immediate && name != Some("st01sea.dds"));
                transform(state, [0., animation.water[usize::from(!immediate)][0]]);
            }
            name @ (b"0kusa_anim" | b"zsusuki") => {
                state.render[147] = 0;
                state.render[64] = 0;
                transform(state, animation.grass[usize::from(name == b"zsusuki")].uv);
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct View {
    after: Option<usize>,
    strips: Vec<Strip>,
    missing: Vec<usize>,
}

#[derive(Default)]
pub(crate) struct Backdrop {
    stage: Option<i32>,
    pub(crate) textures: BTreeMap<u32, Texture>,
    // Index the same rebased strips as Draw::read. A full comparison also
    // works after rewind or a slot replacement, without storing GPU IDs in saves.
    starts: HashMap<[u8; 24], Vec<usize>>,
    views: [View; 2],
}

impl Backdrop {
    fn load(game: &Game<impl ReadAt>, stage: i32) -> Result<Self> {
        let files = &game.host.files;
        let paths = paths(files.areas(stage as u32)?, stage);
        let mut scene = Self {
            stage: Some(stage),
            ..Self::default()
        };
        if paths.len() < 2 {
            return Ok(scene);
        }
        let disc = files.disc();
        let mut loader = Loader {
            disc,
            archives: Backgrounds::open(disc)?,
            paths: &paths,
            ids: HashMap::new(),
            textures: BTreeMap::new(),
        };
        let strips = &mut scene.views[0].strips;
        for path in &paths {
            loader
                .mesh(path, strips)
                .map_err(|e| format!("{path}: {e}"))?;
        }
        strips.sort_by_key(|s| s.draw.layer != EffectLayer::OpaqueStage);
        for (index, strip) in strips.iter().enumerate() {
            scene
                .starts
                .entry(*strip.draw.streams[0].first_chunk().unwrap())
                .or_default()
                .push(index);
        }
        scene.textures = loader.textures;
        Ok(scene)
    }

    pub(crate) fn prepare(&mut self, game: &Game<impl ReadAt>, enabled: bool) -> Result<bool> {
        let state = game.state();
        let commands = &game.frame().commands;
        let stage = (enabled
            && matches!(state.mode, 3 | 5)
            && game.host.extra.is_none()
            && game
                .host
                .files
                .areas(state.stage as u32)
                .is_ok_and(|s| s.geometry.len() > 1))
        .then_some(state.stage);
        let changed = self.stage != stage;
        if changed {
            *self = match stage {
                Some(id) => Self::load(game, id)?,
                None => Self::default(),
            };
        }
        if self.starts.is_empty() {
            return Ok(changed);
        }
        if self.views[1].strips.is_empty() && game.frame().world_view(320).is_some() {
            self.views[1].strips = self.views[0].strips.clone();
        }
        for (side, view) in self.views.iter_mut().enumerate() {
            view.after = None;
            if view.strips.is_empty() {
                continue;
            }
            let mut live = vec![false; view.strips.len()];
            for (index, command) in commands.iter().enumerate() {
                let Command::Draw(draw) = command else {
                    continue;
                };
                if draw.device.target != 0
                    || draw.device.viewport[0] != side as u32 * 320
                    || draw.device.shader != 0x142
                    || draw.primitive != 6
                    || draw.strides[0] != 24
                {
                    continue;
                }
                let Some(key) = draw.streams[0].first_chunk::<24>() else {
                    continue;
                };
                for &i in self.starts.get(key).into_iter().flatten() {
                    let cached = &view.strips[i].draw;
                    if cached.indices == draw.indices && cached.streams[0] == draw.streams[0] {
                        live[i] = true;
                        if draw.layer == EffectLayer::OpaqueStage {
                            view.after = Some(index);
                        }
                    }
                }
            }
            view.missing.clear();
            if let Some(index) = view.after
                && let Command::Draw(template) = &commands[index]
            {
                for (i, strip) in view.strips.iter_mut().enumerate() {
                    if !live[i] {
                        strip.set_view(
                            &template.device,
                            &game.host.graphics.landscape,
                            &self.textures,
                        );
                        view.missing.push(i);
                    }
                }
            }
        }
        Ok(changed)
    }

    // Keep indices into the submitted frame stable for the effects passes.
    pub(crate) fn draws<'a>(
        &'a self,
        index: Option<usize>,
        draw: &'a Draw,
    ) -> impl Iterator<Item = (Option<usize>, &'a Draw)> + Clone {
        std::iter::once((index, draw)).chain(
            self.views
                .iter()
                .filter(move |view| index.is_some() && view.after == index)
                .flat_map(View::additional)
                .map(|d| (None, d)),
        )
    }
}

impl View {
    fn additional(&self) -> impl Iterator<Item = &Draw> + Clone {
        self.missing.iter().map(|&i| self.strips[i].draw.as_ref())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires TENCHU_RFD_DISC"]
    fn all_areas_resolves_streamed_maps_and_shared_textures() -> Result<()> {
        let game = Game::open(
            crate::tests::disc()?,
            None,
            Box::new(crate::fixtures::EndMovies),
        )?;
        for (stage, expected) in [
            (0, 4),
            (1, 12),
            (2, 11),
            (3, 13),
            (4, 9),
            (5, 11),
            (6, 9),
            (7, 14),
            (8, 8),
            (9, 5),
            (17, 3),
            (26, 3),
            (29, 2),
        ] {
            let paths = paths(game.host.files.areas(stage as u32)?, stage);
            assert_eq!(paths.len(), expected, "{stage}: {paths:?}");
            let scene = Backdrop::load(&game, stage)?;
            assert!(!scene.starts.is_empty());
            let strips = &scene.views[0].strips;
            assert!(
                strips
                    .iter()
                    .all(|strip| scene.textures.contains_key(&strip.draw.device.textures[0])),
                "missing material on stage {stage}"
            );
        }
        Ok(())
    }
}

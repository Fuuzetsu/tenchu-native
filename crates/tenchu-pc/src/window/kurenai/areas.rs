//! Display-only scenery for distant co-op partners and the free camera.
//! Distant buildings reuse model slots. Only the story streamer owns
//! their live contents and clocks.
use super::{Mesh, Scenery, World};
use std::{cmp::Reverse, ops::Range};
use tenchu_assets::kurenai::scenery::{Layout, Residency, Visibility};

// STG07 event 93 selects file 12 except in episode ID 17, where event
// 94 selects file 13. A cutscene can have installed the other variant.
fn arena_file(resident: &Residency, episode: u8) -> u8 {
    resident
        .file(0)
        .filter(|&file| matches!(file, 12 | 13))
        .unwrap_or(if episode == 17 { 13 } else { 12 })
}

fn room_slots(layout: &Layout, resident: Residency, episode: u8, room: Visibility) -> Residency {
    // An out-of-grid fallback mask is not a request for every file.
    if matches!(room.areas, 0 | 0x7fff_ffff | u32::MAX) {
        return resident;
    }
    let arena = arena_file(&resident, episode);
    let mut requested = Residency::default();
    for model in layout.area_models(room.areas) {
        if !matches!(model.file, 12 | 13) || model.file == arena {
            requested.install(model);
        }
    }
    // A neighbouring camera can already have its complete scenery,
    // including live prefetches beyond its stage mask. Otherwise draw
    // just its own files to avoid stale pieces from the distant room.
    if layout
        .visible_models(&requested, room.background)
        .any(|m| resident.file(m.model) != Some(m.file))
    {
        requested
    } else {
        resident
    }
}

/// MapManDispTask uses the player's cell for both visibility tables.
/// Co-op has two cells but still has only one BackMdlCtrlProc queue.
pub(super) fn room(world: &World, index: usize, player: [f32; 3], split: bool) -> (Residency, u32) {
    let stream = &world.streaming;
    let Some(partner) = world
        .partner
        .as_deref()
        .filter(|_| split && world.stage.episode < 18)
    else {
        return (stream.resident, world.background_mask(player));
    };
    let other = if index == 0 {
        &partner.player
    } else {
        &world.player
    };
    let g = &world.mission.game;
    let visibility = |point| {
        stream
            .layout
            .visibility(&world.stage, point, g.cutscene_status, g.judgment, 0)
    };
    let room = visibility(player);
    let slots = if room.areas == visibility(other.actor.position.into()).areas {
        stream.resident
    } else {
        room_slots(&stream.layout, stream.resident, world.stage.episode, room)
    };
    (slots, room.background)
}

#[cfg(test)]
#[path = "room_tests.rs"]
mod room_tests;

pub(super) struct Areas {
    shared: Vec<Vec<Face>>,
    cached: Option<View>,
}

#[derive(Clone, Copy)]
struct Face {
    chunk: usize,
    offset: u32,
}

pub(super) struct View {
    resident: Residency,
    pub visible: Vec<usize>,
    pub mesh: Mesh,
    pub chunks: Vec<Range<usize>>,
}

impl Areas {
    /// The SMP stores signed 16-bit world coordinates. Compare exact
    /// triangles, independent of winding and local material numbering.
    pub fn new(scene: &Scenery) -> Self {
        let mut faces = Vec::new();
        let mut offset = 0;
        for (chunk, model) in scene.chunks.iter().enumerate() {
            for batch in &model.batches {
                for indices in batch.indices.chunks_exact(3) {
                    let mut points: [[i16; 3]; 3] = std::array::from_fn(|i| {
                        batch.vertices[indices[i] as usize]
                            .position
                            .map(|v| v as i16)
                    });
                    points.sort_unstable();
                    faces.push((points, Face { chunk, offset }));
                    offset += 3;
                }
            }
        }
        faces.sort_unstable_by_key(|f| f.0);
        let mut shared = Vec::new();
        for group in faces.chunk_by(|a, b| a.0 == b.0) {
            let a = &scene.chunks[group[0].1.chunk];
            if group.iter().skip(1).any(|(_, face)| {
                let b = &scene.chunks[face.chunk];
                a.file != b.file && (a.model, a.block) != (b.model, b.block)
            }) {
                shared.push(group.iter().map(|f| f.1).collect());
            }
        }
        Self {
            shared,
            cached: None,
        }
    }

    fn selection(scene: &Scenery, resident: &Residency, episode: u8) -> Vec<usize> {
        let mut visible: Vec<_> = scene.visible_mask(resident, u32::MAX).collect();
        let live = visible.len();
        let alternate = arena_file(resident, episode) == 13;
        let mut extra: Vec<_> = (0..scene.chunks.len()).collect();
        extra.sort_unstable_by_key(|&i| {
            let c = &scene.chunks[i];
            (alternate && c.file == 12, c.file, Reverse(i))
        });
        for i in extra {
            let c = &scene.chunks[i];
            if !visible.iter().any(|&j| {
                let other = &scene.chunks[j];
                c.model == other.model && (c.block == other.block || c.file == other.file)
            }) {
                // Later directory entries overwrite earlier assignments to
                // the same slot, as in STG01 file 3, slot 12.
                visible.push(i);
            }
        }
        visible[live..].sort_unstable();
        visible.sort_by_key(|&i| scene.chunks[i].late());
        visible
    }

    fn omissions(&self, scene: &Scenery, visible: &[usize]) -> Vec<u32> {
        let mut order = vec![usize::MAX; scene.chunks.len()];
        for (n, &i) in visible.iter().enumerate() {
            order[i] = n;
        }
        let mut omit = Vec::new();
        for group in &self.shared {
            let first = group.iter().min_by_key(|f| order[f.chunk]).unwrap();
            let file = scene.chunks[first.chunk].file;
            for face in group {
                if order[face.chunk] != usize::MAX && scene.chunks[face.chunk].file != file {
                    omit.push(face.offset);
                }
            }
        }
        omit.sort_unstable();
        omit
    }

    pub fn view(
        &mut self,
        scene: &Scenery,
        mesh: &Mesh,
        chunks: &[Range<usize>],
        resident: Residency,
        episode: u8,
    ) -> &View {
        if self
            .cached
            .as_ref()
            .is_none_or(|view| view.resident != resident)
        {
            let visible = Self::selection(scene, &resident, episode);
            let omit = self.omissions(scene, &visible);
            let (mesh, chunks) = mesh.without_faces(chunks, &omit);
            self.cached = Some(View {
                resident,
                visible,
                mesh,
                chunks,
            });
        }
        self.cached.as_ref().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture;
    use tenchu_assets::Result;
    use tenchu_kurenai::{Assets, mission::Mission, player::View as Camera, save::Save};

    #[test]
    fn kurenai_all_areas_persists_independently_of_presets_and_rfd() {
        use crate::settings::{
            Settings,
            menu::{Item, Page, rows_for},
            presets::{MODERN_HIGH, MODERN_ULTRA},
            runtime::Runtime,
        };
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        let item = Item::KurenaiAllAreas;
        for runtime in [Runtime::Darkness, Runtime::Kurenai] {
            let rows = rows_for(runtime, Page::Camera, &settings, &Default::default(), false);
            assert_eq!(
                rows.iter().any(|r| r.item == item),
                runtime == Runtime::Kurenai
            );
        }
        assert!(!settings.kurenai_all_areas);
        assert!(item.change_setting(&mut settings, 1));
        for preset in [MODERN_HIGH, MODERN_ULTRA] {
            settings.set_visual_preset(preset);
            assert!(settings.kurenai_all_areas && !settings.rfd_all_areas);
        }
        let mut saved: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        saved.retro = true;
        assert!(saved.kurenai_all_areas && !saved.rendering().kurenai_all_areas);
        assert!(item.reset_setting(&mut saved));
        assert!(!saved.kurenai_all_areas);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_all_areas_variants_and_seams() -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut seen = std::collections::BTreeSet::new();
        let mut models = [0; 2];
        let mut seams = Vec::new();
        for episode in (0..=17).chain(19..=39) {
            let stage = assets.stage(episode)?;
            if !seen.insert(stage.background.clone()) {
                continue;
            }
            let scene = assets.scenery(&stage)?;
            let resident = scene.initial();
            let areas = Areas::new(&scene);
            let visible = Areas::selection(&scene, &resident, episode);
            models[0] += scene.chunks.len();
            models[1] += visible.len();
            assert!(visible.is_sorted_by_key(|&i| scene.chunks[i].late()));
            for id in scene.visible_mask(&resident, u32::MAX) {
                assert!(visible.contains(&id));
            }
            let mut slots = std::collections::BTreeSet::new();
            let mut keys = std::collections::BTreeSet::new();
            for &i in &visible {
                let c = &scene.chunks[i];
                assert!(slots.insert((c.file, c.model)));
                assert!(keys.insert((c.block, c.model)));
            }
            let omit = areas.omissions(&scene, &visible);
            if !omit.is_empty() {
                seams.push((episode, omit.len()));
            }
            for group in &areas.shared {
                let mut files = group
                    .iter()
                    .filter(|face| {
                        visible.contains(&face.chunk) && omit.binary_search(&face.offset).is_err()
                    })
                    .map(|face| scene.chunks[face.chunk].file);
                let keep = files.next().unwrap();
                assert!(files.all(|f| f == keep));
            }
            if episode == 3 {
                let replacements: Vec<_> = scene
                    .chunks
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.file == 3 && c.model == 12)
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(replacements.len(), 2);
                assert!(!visible.contains(&replacements[0]));
                assert!(visible.contains(&replacements[1]));
            }
            if episode == 15 {
                for (id, preferred) in [(16, 12), (17, 13)] {
                    for loaded in [None, Some(12), Some(13)] {
                        let mut slots = Residency::default();
                        if let Some(file) = loaded {
                            // Step 6 installs one model per tick. Even before
                            // the late model arrives, use its matching file.
                            slots.install(&scene.layout.entries(file)[0]);
                        }
                        let variants: Vec<_> = Areas::selection(&scene, &slots, id)
                            .into_iter()
                            .map(|i| scene.chunks[i].file)
                            .filter(|&f| f >= 12)
                            .collect();
                        assert_eq!(variants, [loaded.unwrap_or(preferred); 2]);
                    }
                }
            }
        }
        assert_eq!((seen.len(), models), (17, [245, 242]));
        assert_eq!(
            seams,
            [
                (0, 39),
                (3, 3326),
                (5, 2),
                (7, 755),
                (11, 714),
                (13, 630),
                (15, 5)
            ]
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_all_areas_isolated_free_camera() -> Result<()> {
        use super::super::{Graphics, Hero};
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let save = Save::default();
        let mut world =
            save.loadout(Hero::Rin)
                .load_world(&assets, 0, Mission::new(0, 1), &save)?;
        world.story = None;
        world.mission.game.hidden = false;
        world.mission.game.cutscene_status = 0;
        world.mission.game.fade.alpha = 0.;
        world.mission.game.paused = true;
        let resident = world.streaming.resident;
        assert_ne!(resident.file(2), Some(3));
        let random = world.mission.random;
        let mut graphics = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        let target = graphics.gpu.capture_target([480, 360]);
        // File 3 starts past X=5700. Both starting files end before X=3300.
        let camera = Camera {
            eye: glam::Vec3::new(8800., -2600., -6700.),
            target: glam::Vec3::new(10100., -1700., -6500.),
            ..Default::default()
        };
        graphics.options.focal = 360.;
        graphics.options.fog = None;
        let mut render = |free: bool, enabled: bool, tag: &str| -> Result<_> {
            graphics.options.camera = free.then_some(camera);
            graphics.options.all_areas = enabled;
            graphics.draw(&assets, &world, &target)?;
            if !tag.is_empty()
                && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
            {
                capture::read_image(
                    &graphics.gpu.device,
                    &graphics.gpu.queue,
                    &target,
                    &std::path::Path::new(&path).join(format!("kurenai-all-areas-{tag}.png")),
                )?;
            }
            capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
        };
        let player = render(false, false, "")?;
        let before = render(true, false, "off")?;
        let after = render(true, true, "on")?;
        let changes = before
            .chunks_exact(4)
            .zip(after.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count();
        assert!(changes > 10_000, "{changes} pixels");
        assert!(after == render(true, true, "")?);
        assert!(before == render(true, false, "")?);
        assert!(player == render(false, true, "")?);
        assert_eq!(world.streaming.resident, resident);
        assert_eq!(world.mission.random, random);
        Ok(())
    }
}

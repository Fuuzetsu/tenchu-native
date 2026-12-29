//! Rebuild the single non-banked texture of each animated SMP model.
//! Scroll phases, pattern frames and water rows belong to the game tick.
use super::{
    geometry::{Mesh, Page},
    gpu::{Gpu, ImageTarget, Mode},
};
use std::ops::Range;
use tenchu_assets::kurenai::{
    scenery::{Residency, Scenery},
    ui::{Blend, SOLID},
};
use tenchu_kurenai::scenery::Animations;
#[path = "blade.rs"]
mod blade;
use blade::Blade;
#[path = "clouds.rs"]
mod clouds;
use clouds::Clouds;

struct Surface {
    source: Page,
    index: usize,
    destination: ImageTarget,
    previous: Option<(i16, u32, bool)>,
}

pub(super) struct Materials {
    blade: Option<Blade>,
    clouds: Option<Clouds>,
    surfaces: Vec<Option<Surface>>,
    mesh: Mesh,
    pending: Vec<(usize, Range<usize>)>,
}

impl Materials {
    pub fn new(gpu: &mut Gpu, scene: &Scenery, base: usize) -> Self {
        let surfaces = scene
            .chunks
            .iter()
            .map(|chunk| {
                let page = chunk.animated_texture?;
                let size = scene.textures[page].size;
                let (index, destination) = gpu.material_target(size);
                Some(Surface {
                    source: Page {
                        image: base + page,
                        size,
                        origin: [0; 2],
                    },
                    index,
                    destination,
                    previous: None,
                })
            })
            .collect();
        Self {
            blade: None,
            clouds: None,
            surfaces,
            mesh: Mesh::default(),
            pending: Vec::new(),
        }
    }

    pub fn texture(&self, chunk: usize) -> Option<usize> {
        self.surfaces[chunk].as_ref().map(|s| s.index)
    }

    /// The first weapon task builds the shared page, even when the
    /// following blade belongs to a different actor.
    pub fn weapon(&mut self, gpu: &mut Gpu, image: usize, x: i16, highlight: [u8; 4]) -> usize {
        let blade = self.blade.get_or_insert_with(|| Blade::new(gpu));
        blade.prepare(gpu, image, x, highlight);
        blade.index
    }

    pub fn clouds(
        &mut self,
        gpu: &mut Gpu,
        image: usize,
        layers: tenchu_kurenai::scenery::SkyLayers,
    ) -> usize {
        let clouds = self.clouds.get_or_insert_with(|| Clouds::new(gpu));
        clouds.prepare(gpu, image, layers);
        clouds.index
    }

    pub fn prepare(
        &mut self,
        gpu: &Gpu,
        scene: &Scenery,
        state: &Animations,
        resident: &Residency,
        visible: &[usize],
    ) {
        if let Some(blade) = &mut self.blade {
            blade.pending = false;
        }
        if let Some(clouds) = &mut self.clouds {
            clouds.pending = false;
        }
        self.pending.clear();
        self.mesh.clear();
        for &index in visible {
            let Some(surface) = &mut self.surfaces[index] else {
                continue;
            };
            let chunk = &scene.chunks[index];
            // A static camera preview may contain several buildings using
            // the same slot. Only the installed model owns its UV clock.
            let animation = if resident.file(chunk.model) == Some(chunk.file) {
                state.get(chunk.model)
            } else {
                Default::default()
            };
            let key = (
                animation.frame,
                animation.phase.to_bits(),
                gpu.painted(surface.source.image),
            );
            if surface.previous == Some(key) {
                continue;
            }
            surface.previous = Some(key);
            let [width, height] = surface.source.size.map(|v| v as f32);
            let start = self.mesh.screen_boundary();
            for mut q in animation.quads(chunk, surface.source.size) {
                let page = if q.page == SOLID {
                    Page::SOLID
                } else {
                    surface.source
                };
                let mode = if q.blend == Blend::Add {
                    Mode::TextureAdd
                } else {
                    Mode::TextureCopy
                };
                for p in &mut q.xy {
                    *p = [2. * p[0] / width - 1., 1. - 2. * p[1] / height];
                }
                self.mesh.quad_mode(page, &q, mode);
            }
            self.pending.push((index, start..self.mesh.batches.len()));
        }
        self.mesh.upload(gpu);
    }

    pub fn encode(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder) {
        if let Some(clouds) = self.clouds.as_ref().filter(|clouds| clouds.pending) {
            clouds.encode(gpu, encoder);
        }
        if let Some(blade) = self.blade.as_ref().filter(|blade| blade.pending) {
            blade.encode(gpu, encoder);
        }
        for (index, range) in &self.pending {
            let destination = &self.surfaces[*index].as_ref().unwrap().destination;
            let mut pass = gpu.color_pass(encoder, destination);
            self.mesh.bind(&mut pass);
            gpu.batch(&mut pass, &self.mesh, range.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::{Result, kurenai::ui::Quad, pixels::Image};
    use tenchu_kurenai::Assets;

    fn expected(source: &Image, native: [u32; 2], quads: &[Quad], x: f32, y: f32) -> [u8; 4] {
        let mut current = [0; 4];
        let [w, h] = source.size;
        for q in quads {
            let [l, t] = q.xy[0];
            let [r, b] = q.xy[3];
            if !(l..r).contains(&x) || !(t..b).contains(&y) {
                continue;
            }
            if q.page == SOLID {
                current[3] = q.color[0][3].saturating_mul(2);
                continue;
            }
            let [u, v] = q.uv[0];
            let sx = ((u + (x - l) * (q.uv[3][0] - u) / (r - l)) * w as f32 / native[0] as f32)
                .floor() as i32;
            let sy = ((v + (y - t) * (q.uv[3][1] - v) / (b - t)) * h as f32 / native[1] as f32)
                .floor() as i32;
            let i = (sy.rem_euclid(h as i32) * w as i32 + sx.rem_euclid(w as i32)) as usize * 4;
            let pixel = &source.rgba[i..i + 4];
            if q.blend == Blend::Add {
                let alpha = u16::from(pixel[3]).div_ceil(2) * u16::from(q.color[0][3]) / 128;
                for j in 0..3 {
                    current[j] =
                        current[j].saturating_add((u16::from(pixel[j]) * alpha / 128) as u8);
                }
            } else {
                current.copy_from_slice(pixel);
            }
        }
        current
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_animated_materials() -> Result<()> {
        animated_materials(0)
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_animated_materials_with_anisotropy() -> Result<()> {
        animated_materials(6)
    }

    fn animated_materials(filtering: u16) -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut gpu = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        let mut seen = std::collections::BTreeSet::new();
        let mut coverage = [0; 3];
        for episode in (0..=17).chain(19..=39) {
            let stage = assets.stage(episode)?;
            if !seen.insert(stage.background.clone()) {
                continue;
            }
            let scene = assets.scenery(&stage)?;
            gpu.release_scene();
            gpu.filtering = filtering;
            gpu.mipmaps = filtering >= 2;
            let replacement = Image {
                size: [7, 11],
                rgba: (0..77).flat_map(|i| [i, 124, 255 - i, 135]).collect(),
            };
            let pack = (filtering != 0).then(|| {
                crate::window::kurenai::artwork::Images::fixture(
                    scene
                        .chunks
                        .iter()
                        .filter_map(|c| c.animated_texture.map(|p| &scene.textures[p])),
                    replacement.clone(),
                )
            });
            gpu.set_artwork(pack.clone());
            let base = gpu.upload_world(&scene.textures, &[]);
            let mut materials = Materials::new(&mut gpu, &scene, base);
            for (id, chunk) in scene.chunks.iter().enumerate() {
                let Some(page) = chunk.animated_texture else {
                    continue;
                };
                let ticks = if chunk.material >= 12 {
                    coverage[2] += 1;
                    chunk.speed as i32 + 1
                } else if chunk.flags & 0x40000000 != 0 {
                    coverage[1] += 1;
                    313
                } else {
                    coverage[0] += 1;
                    11
                };
                let entry = scene
                    .layout
                    .entries(chunk.file)
                    .iter()
                    .find(|m| m.model == chunk.model)
                    .unwrap();
                let mut resident = tenchu_assets::kurenai::scenery::Residency::default();
                resident.install(entry);
                let mut state = Animations::default();
                for _ in 0..ticks {
                    state.tick(&scene.layout, &resident, 1 << chunk.model, false, |_| 0);
                }
                // In the free camera a distant model can share a slot
                // with a completely different active texture. Its own
                // clock must stay at the initial frame in that case.
                let initial = scene.initial();
                let alias = initial
                    .file(chunk.model)
                    .is_some_and(|file| file != chunk.file);
                for (resident, animation) in std::iter::once((resident, state.get(chunk.model)))
                    .chain(alias.then_some((initial, Default::default())))
                {
                    // Flip F8 with the animation clock held still.
                    for art in [None, pack.as_ref(), None]
                        .into_iter()
                        .take(if pack.is_some() { 3 } else { 1 })
                    {
                        assert!(!gpu.select_artwork(art));
                        materials.prepare(&gpu, &scene, &state, &resident, &[id]);
                        let mut encoder = gpu.device.create_command_encoder(&Default::default());
                        materials.encode(&gpu, &mut encoder);
                        gpu.queue.submit([encoder.finish()]);
                        let surface = materials.surfaces[id].as_ref().unwrap();
                        let pixels = crate::capture::read_pixels(
                            &gpu.device,
                            &gpu.queue,
                            &surface.destination.texture,
                        )?;
                        let source = if art.is_some() {
                            &replacement
                        } else {
                            &scene.textures[page]
                        };
                        let native = scene.textures[page].size;
                        let [w, h] = native;
                        let quads = animation.quads(chunk, native);
                        for y in [0, 3, h / 2 - 1, h / 2, h - 1] {
                            for x in [0, 5, w / 2 - 1, w / 2, w - 1] {
                                let at = ((y * w + x) * 4) as usize;
                                let expected = expected(
                                    source,
                                    native,
                                    &quads,
                                    x as f32 + 0.5,
                                    y as f32 + 0.5,
                                );
                                assert_eq!(
                                    pixels[at..at + 4],
                                    expected,
                                    "{} file {} model {} at {x},{y}",
                                    stage.background,
                                    chunk.file,
                                    chunk.model
                                );
                            }
                        }
                        materials.prepare(&gpu, &scene, &state, &resident, &[id]);
                        assert!(materials.pending.is_empty());
                    }
                }
            }
        }
        assert_eq!(coverage, [50, 3, 13]);
        Ok(())
    }
}

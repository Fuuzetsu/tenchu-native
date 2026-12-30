//! Optional scene multisampling. Only the world and its depth-dependent
//! masks need additional samples. Keep textures, raw captures and the
//! final overlay at the same resolution and sampling as Original.
use super::{Gpu, Pipelines, Targets, w};

#[derive(Clone)]
struct Sampled {
    count: u32,
    mask: w::BindGroupLayout,
    pipelines: Box<Pipelines>,
}

#[derive(Clone)]
pub(super) struct Selection {
    counts: Vec<u32>,
    globals: w::BindGroupLayout,
    enabled: bool,
    cached: Option<Sampled>,
}

impl Selection {
    pub fn new(
        adapter: &w::Adapter,
        features: w::Features,
        color: w::TextureFormat,
        globals: w::BindGroupLayout,
    ) -> Self {
        let counts = tenchu_rfd::gpu::sample_counts_for(
            adapter,
            features,
            &[color, w::TextureFormat::R8Unorm],
            w::TextureFormat::Depth32Float,
        );
        Self {
            counts,
            globals,
            enabled: false,
            cached: None,
        }
    }

    fn active(&self) -> Option<&Sampled> {
        self.cached.as_ref().filter(|_| self.enabled)
    }
}

impl Gpu {
    pub(crate) fn sample_counts(&self) -> &[u32] {
        &self.edges.counts
    }

    pub(crate) fn samples(&self) -> u32 {
        self.edges.active().map_or(1, |scene| scene.count)
    }

    pub(crate) fn set_samples(&mut self, wanted: u32) {
        let count = crate::settings::edit::supported_samples(self.sample_counts(), wanted);
        if count == self.samples() {
            return;
        }
        // Keep the last compiled set warm for F8 and menu transitions.
        // Release only the large sample planes, leaving history intact.
        if count > 1 && self.edges.cached.as_ref().is_none_or(|c| c.count != count) {
            let mask = self
                .device
                .create_bind_group_layout(&w::BindGroupLayoutDescriptor {
                    label: Some("Kurenai per-sample mask layout"),
                    entries: &[w::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: w::ShaderStages::FRAGMENT,
                        count: None,
                        ty: w::BindingType::Texture {
                            sample_type: w::TextureSampleType::Float { filterable: false },
                            view_dimension: w::TextureViewDimension::D2,
                            multisampled: true,
                        },
                    }],
                });
            let pipelines = Self::pipelines(
                &self.device,
                self.format,
                &self.edges.globals,
                &self.images,
                self.gl,
                Some((count, &self.pipelines, &mask)),
            );
            self.edges.cached = Some(Sampled {
                count,
                mask,
                pipelines: Box::new(pipelines),
            });
        }
        self.edges.enabled = count > 1;
        if let Some(targets) = &mut self.targets {
            targets.edges = None;
        }
    }

    pub(super) fn scene_pipelines(&self) -> &Pipelines {
        self.edges
            .active()
            .map_or(&self.pipelines, |scene| &scene.pipelines)
    }

    pub(super) fn prepare_samples(&mut self) {
        let Some(scene) = self.edges.active() else {
            return;
        };
        let targets = self.targets.as_mut().unwrap();
        if targets.edges.is_some() {
            return;
        }
        let plane = |label, format, usage| {
            self.device
                .create_texture(&w::TextureDescriptor {
                    label: Some(label),
                    size: targets.size,
                    format,
                    dimension: w::TextureDimension::D2,
                    mip_level_count: 1,
                    sample_count: scene.count,
                    usage: w::TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let mask = plane(
            "Kurenai sampled mask",
            w::TextureFormat::R8Unorm,
            w::TextureUsages::TEXTURE_BINDING,
        );
        let coverage = self.device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai per-sample mask"),
            layout: &scene.mask,
            entries: &[w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::TextureView(&mask),
            }],
        });
        let depth = plane(
            "Kurenai sampled depth",
            w::TextureFormat::Depth32Float,
            w::TextureUsages::TEXTURE_BINDING,
        );
        let read_z = Self::depth_binding(&self.device, &scene.pipelines, &depth, true);
        targets.edges = Some(Buffers {
            color: plane(
                "Kurenai sampled color",
                self.format,
                w::TextureUsages::empty(),
            ),
            depth,
            read_z,
            mask,
            coverage,
        });
    }
}

pub(super) struct Buffers {
    color: w::TextureView,
    depth: w::TextureView,
    mask: w::TextureView,
    coverage: w::BindGroup,
    pub(super) read_z: w::BindGroup,
}

pub(super) enum Plane<'a> {
    Scene(&'a w::TextureView),
    Mask,
    Output(&'a w::TextureView),
}

impl Targets {
    pub(super) fn planes<'a>(
        &'a self,
        plane: Plane<'a>,
    ) -> (
        &'a w::TextureView,
        Option<&'a w::TextureView>,
        &'a w::TextureView,
    ) {
        match (plane, &self.edges) {
            (Plane::Scene(color), Some(ms)) => (&ms.color, Some(color), &ms.depth),
            (Plane::Mask, Some(ms)) => (&ms.mask, Some(&self.accumulation), &ms.depth),
            (Plane::Mask, None) => (&self.accumulation, None, &self.depth),
            (Plane::Scene(color), None) | (Plane::Output(color), _) => (color, None, &self.depth),
        }
    }

    pub(super) fn coverage(&self) -> &w::BindGroup {
        self.edges.as_ref().map_or(&self.mask, |ms| &ms.coverage)
    }
}

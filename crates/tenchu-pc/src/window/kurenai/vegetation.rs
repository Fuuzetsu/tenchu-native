//! SMP uses named textures, sometimes with the same name for unrelated
//! images in different stages. Keep each addition on its source triangle.
use super::{Mesh, Patch, StageView, Vertex};
use crate::visuals::contact::foliage::{Canopy, Tint};
use crate::{
    render_mesh,
    visuals::{
        catalog::Region,
        models::Material,
        vegetation::{self, Kind, botanical::Shape},
    },
    window::kurenai::graphics::weather::UNITS,
};
use bytemuck::Zeroable;
use glam::Vec3;
use std::{collections::BTreeMap, ops::Range, sync::Arc};
use tenchu_assets::kurenai::scenery::Scenery;

// Verified SMP images and their placements. Exclude shadow textures, the
// distant forest cards, bark mixed with branches and ground litter.
fn kind(episode: u8, name: &str) -> Option<Kind> {
    Some(match name {
        "00ztree" | "0ztree08" | "6ztree07" | "7_zha" => Kind::Autumn,
        "0ztree07" if matches!(episode, 5 | 6 | 21 | 23 | 24 | 35) => Kind::Autumn,
        "00ztree01" | "1ztree01" | "1ztree01b" | "1ztree01c" | "2ztree01" | "2ztree01b"
        | "2ztree01c" | "2ztree01d" | "3ztree01" | "4ztree01" | "4ztree01b" | "10ztree01"
        | "20ztree01" | "21ztree01" | "22ztree01" | "0z_ha" | "1z_ha" | "2z_ha" | "3z_ha1"
        | "4z_ha1" | "11z_wod2" | "12zha" | "1kiha" | "2kiha" | "3kiha1" | "1xha" | "2xha"
        | "3xha" | "4xha" | "4xha2" | "5xha" | "5xha2" | "1ztree04" | "33tree01" | "43tree01"
        | "53tree01" | "83tree02" | "4z_take2" | "7z_take2" | "6sasa" | "6take2" => Kind::Leaves,
        "0kusa3" | "0kusa5" | "1kusa3" | "1kusa5" | "3kusa3" | "11sigemi" | "21sigemi"
        | "32sigemi" | "42sigemi" | "52sigemi" | "62sigemi" | "82sigemi" => Kind::Shrub,
        "1whappa" if matches!(episode, 15..=17) => Kind::Grass,
        "4hana1" | "4zz_k1" if matches!(episode, 0..=2) => Kind::Grass,
        "00zkusa1" | "00zkusa2" | "00zkusa3" | "05zkusa1" | "05zkusa2" | "05zkusa3"
        | "10zkusa1" | "10zkusa2" | "10zkusa3" | "1zkusa1" | "1zkusa1b" | "1zkusa1c"
        | "1zkusa2" | "1zkusa2b" | "1zkusa2c" | "1zkusa3" | "1zkusa3b" | "1zkusa3c" | "2zkusa1"
        | "2zkusa1b" | "2zkusa1c" | "2zkusa1d" | "2zkusa2" | "2zkusa2b" | "2zkusa3"
        | "2zkusa3b" | "2zkusa3c" | "2zkusa3d" | "2zkusa3e" | "3zkusa1" | "3zkusa2" | "3zkusa3"
        | "4zkusa1" | "4zkusa1b" | "4zkusa1c" | "4zkusa2" | "4zkusa2b" | "4zkusa2c"
        | "4zkusa2d" | "4zkusa3" | "4zkusa3b" | "0kusa1" | "0kusa2" | "0z_hana1" | "0z_hana2"
        | "0zasou04" | "0zkusa" | "0zz_kusa4" | "11zz_ku1" | "12zz_k1" | "12zzzz3" | "1hana"
        | "1hana2" | "1kusa4" | "1z_k4" | "1zasou04" | "2hana01" | "2kusa01" | "2z_kusa"
        | "2zasou04" | "2zzz_ku" | "3z_ha2" | "3z_hana" | "3za1" | "3zzz_ku" | "3zzz_ku2"
        | "3zzz_ku3" | "4z_ha2" | "4z_hana" | "4za1" | "5zz_k1" | "63kusa03" | "6zz_k1"
        | "7zz_k1" | "zsusuki00" | "zsusuki01" => Kind::Grass,
        _ => return None,
    })
}

struct Plant {
    kind: Kind,
    material: Material,
    patches: Vec<Patch>,
}

#[derive(Default)]
pub(super) struct Plants {
    base: usize,
    textures: BTreeMap<usize, Plant>,
    style: (u16, bool),
    active: bool,
}

impl Plants {
    pub(super) fn patches(&self, image: usize) -> &[Patch] {
        if self.active
            && let Some(plant) = self.textures.get(&image)
        {
            &plant.patches
        } else {
            &[]
        }
    }

    fn grow(&mut self, source: &mut Mesh) {
        let (detail, variation) = self.style;
        for plant in self.textures.values_mut() {
            plant.patches.clear();
        }
        let mut remaining = source
            .batches
            .iter()
            .filter(|b| self.textures.contains_key(&b.image))
            .map(|b| b.indices.len())
            .sum::<usize>();
        // Split the shared scene budget among the source batches, so a
        // distant room and the second camera also get a share.
        let mut budget = 524_288;
        for i in 0..source.batches.len() {
            let batch = &source.batches[i];
            let Some(plant) = self.textures.get_mut(&batch.image) else {
                continue;
            };
            let count = batch.indices.len();
            let mut share = (budget as u64 * count as u64 / remaining as u64) as usize;
            let allowed = share;
            remaining -= count;
            plant.build(source, batch.indices.clone(), detail, variation, &mut share);
            budget -= allowed - share;
        }
    }
}

impl Plant {
    fn build(
        &mut self,
        source: &mut Mesh,
        range: Range<u32>,
        detail: u16,
        variation: bool,
        budget: &mut usize,
    ) {
        let varied = variation && self.kind != Kind::Grass;
        if !varied && detail == 0 {
            return;
        }
        let [width, height] = self.material.image.size.map(|n| n as f32);
        let mut vertices = Vec::with_capacity(range.len());
        for at in range.step_by(3) {
            let tri = [0, 1, 2].map(|i| {
                let v = source.vertices[source.indices[at as usize + i] as usize];
                let [x, y, z, _] = v.position;
                let [r, g, b, a] = v.color;
                render_mesh::Vertex {
                    position: [x, y, z].map(|v| v * UNITS),
                    color: [r, g, b],
                    opacity: a,
                    material: 1,
                    uv: [v.uv[0] * width, v.uv[1] * height],
                    // Native SMP pages use image bindings. The otherwise
                    // unused page tag survives each subdivision and fold.
                    page: at,
                    ..render_mesh::Vertex::zeroed()
                }
            });
            let [a, b, c] = tri.map(|v| Vec3::from(v.position));
            if (b - a).cross(c - a) != Vec3::ZERO {
                vertices.extend(tri);
            }
        }
        if varied {
            let clusters = vegetation::clusters(&vertices, false);
            vertices.clear();
            for mut cluster in clusters.into_values() {
                let origin = cluster[0].position.map(|p| p.round() as i32);
                let variant = Shape::new(&cluster).variant(origin);
                for v in &mut cluster {
                    variant.vertex(v);
                }
                vertices.extend(cluster);
            }
        }
        if detail > 0 {
            let rules = BTreeMap::from([(self.material.id.clone(), self.kind)]);
            vegetation::prepare(
                &mut vertices,
                std::slice::from_ref(&self.material),
                &rules,
                detail,
                budget,
            );
        }
        vertices.sort_by_key(|v| v.page);
        for patch in vertices.chunk_by(|a, b| a.page == b.page) {
            if !varied && patch.len() == 3 {
                continue;
            }
            let at = patch[0].page;
            let cutoff = source.vertices[source.indices[at as usize] as usize].cutoff;
            self.patches.push(Patch::new(
                &mut source.vertices,
                at,
                patch.iter().map(|v| {
                    let [r, g, b] = v.color;
                    Vertex {
                        position: (Vec3::from(v.position) / UNITS).extend(0.).into(),
                        color: [r, g, b, v.opacity],
                        uv: [v.uv[0] / width, v.uv[1] / height],
                        cutoff,
                    }
                }),
            ));
        }
    }
}

impl StageView {
    pub(in crate::window::kurenai::graphics) fn new(
        episode: u8,
        first: usize,
        scene: &mut Scenery,
        base: usize,
    ) -> Self {
        let mut view = Self::default();
        view.plants.base = base;
        for (i, image) in std::mem::take(&mut scene.textures).into_iter().enumerate() {
            let name = &scene.texture_names[i];
            let Some(kind) = kind(episode, name) else {
                continue;
            };
            let [w, h] = image.size.map(|n| n as u16);
            view.plants.textures.insert(
                first + i,
                Plant {
                    kind,
                    material: Material {
                        id: name.clone(),
                        animation: None,
                        image: Arc::new(image),
                        region: Some(Region {
                            page: 0,
                            palette: 0,
                            rect: [0, 0, w, h],
                        }),
                    },
                    patches: Vec::new(),
                },
            );
        }
        view
    }

    /// As in RFD, one SMP batch can span an entire grove. Use 10 m
    /// patches and sample the original branch colors, regardless of F1
    /// mesh detail, replacement pages or which camera asked first.
    pub(in crate::window::kurenai::graphics) fn canopies(
        &self,
        source: &Mesh,
    ) -> BTreeMap<usize, Vec<Canopy>> {
        let mut trees = BTreeMap::new();
        for (&image, plant) in &self.plants.textures {
            // 00ztree lies below the playable valley floor.
            if plant.kind != Kind::Autumn || plant.material.id == "00ztree" {
                continue;
            }
            let mut tint = Tint::default();
            tint.sample(&plant.material.image.rgba);
            let color = Vec3::from(tint.color(false));
            let mut cells = BTreeMap::new();
            for batch in source.batches.iter().filter(|b| b.image == image) {
                for at in batch.indices.clone() {
                    let v = source.vertices[source.indices[at as usize] as usize];
                    let [x, y, z, _] = v.position;
                    let point = Vec3::new(x, y, z) * UNITS;
                    let cell = [x, z].map(|n| (n / 1000.).floor() as i32);
                    let (min, max, light, count) =
                        cells
                            .entry(cell)
                            .or_insert((point, point, Vec3::ZERO, 0u32));
                    *min = min.min(point);
                    *max = max.max(point);
                    let [r, g, b, _] = v.color;
                    *light += Vec3::new(r, g, b);
                    *count += 1;
                }
            }
            trees.insert(
                image,
                cells
                    .into_values()
                    .filter(|(min, max, _, _)| min != max)
                    .map(|(min, max, light, count)| Canopy {
                        min,
                        max,
                        color: (color * (light / count as f32).map(f32::sqrt)).to_array(),
                        blossom: false,
                    })
                    .collect(),
            );
        }
        trees
    }

    pub(in crate::window::kurenai::graphics) fn configure_plants(
        &mut self,
        source: &mut Mesh,
        detail: u16,
        variation: bool,
    ) {
        let style = (detail, variation);
        let plants = &mut self.plants;
        if plants.textures.is_empty() {
            return;
        }
        let active = style != (0, false);
        if plants.active == active && (!active || plants.style == style) {
            return;
        }
        plants.active = active;
        self.visible.clear();
        // F8 disables the patch index list without re-uploading any
        // static vertices. Waterfall curves occupy the suffix after plants.
        if active && plants.style != style {
            plants.style = style;
            self.falls = None;
            source.vertices.truncate(plants.base);
            plants.grow(source);
            self.mesh = Mesh::default();
        }
    }
}

#[cfg(test)]
#[path = "vegetation_tests.rs"]
mod tests;

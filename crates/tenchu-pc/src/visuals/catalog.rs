use std::collections::{BTreeMap, BTreeSet, HashMap};
pub use tenchu_assets::pixels::image_id;
use tenchu_assets::{
    model::{Geometry, Texture},
    stage::MissionAssets,
    texture::Vram,
};

use tenchu_assets::texture::{FaceTexture, face_texture};
pub use tenchu_assets::texture::{Region, face_region};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Terrain,
    Prop,
    Actor,
    Grapple,
    Other,
}

impl Role {
    pub fn scenery(self) -> bool {
        matches!(self, Self::Terrain | Self::Prop)
    }
}

#[derive(Clone)]
pub struct ModelSource<'a> {
    pub role: Role,
    // Canonical fifteen-part hero rig, independent of the source model's bone order.
    pub hero_part: Option<usize>,
    pub id: String,
    pub label: String,
    pub geometry: &'a [Geometry],
}

pub fn models(mission: &MissionAssets) -> Vec<ModelSource<'_>> {
    let mut out = if mission.world_vram.is_none() {
        world_models(mission)
    } else {
        Vec::new()
    };
    out.extend(actor_models(mission));
    out
}

pub fn world_models(mission: &MissionAssets) -> Vec<ModelSource<'_>> {
    let mut out = Vec::new();
    for (index, part) in mission.map.iter().enumerate() {
        out.push(ModelSource {
            id: format!("stages/{}/map/{index}", mission.stage.directory),
            role: Role::Terrain,
            hero_part: None,
            label: format!("Map part {index}"),
            geometry: &part.geometry,
        });
    }
    for (index, part) in mission.objects.iter().enumerate() {
        out.push(ModelSource {
            id: format!("stages/{}/objects/{index}", mission.stage.directory),
            role: Role::Prop,
            hero_part: None,
            label: mission
                .object_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("Object {index}")),
            geometry: &part.geometry,
        });
    }
    out
}

fn actor_models(mission: &MissionAssets) -> Vec<ModelSource<'_>> {
    let mut out = Vec::new();
    for (&kind, parts) in mission.models.iter() {
        if mission.imported_models.contains_key(&kind) {
            continue;
        }
        for (index, part) in parts.iter().enumerate() {
            out.push(ModelSource {
                id: format!("actors/{kind:04x}/{index}"),
                role: Role::Actor,
                hero_part: matches!(kind, 0 | 1).then_some(index).filter(|&i| i < 15),
                label: format!(
                    "{}, part {index}",
                    mission
                        .characters
                        .iter()
                        .find(|c| c.kind == kind)
                        .map_or("Actor", |c| c.model.as_str())
                ),
                geometry: &part.geometry,
            });
        }
    }
    for (&kind, geometry) in mission.weapons.models.iter() {
        if mission.weapons.imported_models.contains_key(&kind) {
            continue;
        }
        out.push(ModelSource {
            id: format!("weapons/{kind:04x}"),
            role: Role::Other,
            hero_part: None,
            label: mission.weapons.names[&kind].clone(),
            geometry,
        });
    }
    for (&kind, geometry) in mission.common_models.iter() {
        out.push(ModelSource {
            id: format!("common/{kind}"),
            hero_part: None,
            role: if kind == 26 {
                Role::Grapple
            } else {
                Role::Other
            },
            label: format!("Common model {kind}"),
            geometry,
        });
    }
    out
}

pub fn regions(mission: &MissionAssets) -> BTreeMap<Region, String> {
    model_regions(&mission.vram, &models(mission))
}

pub fn model_regions(vram: &Vram, models: &[ModelSource<'_>]) -> BTreeMap<Region, String> {
    Textures::new(vram, models).regions
}

// One preparation pass inspects each face for several light rules and again for
// its material. Resolve its source image only once for this VRAM.
pub(crate) struct Textures {
    pub regions: BTreeMap<Region, String>,
    faces: HashMap<FaceTexture, Region>,
    models: HashMap<(usize, usize), BTreeSet<String>>,
}

#[derive(Default)]
pub(crate) struct TextureCache {
    vram: Option<Vram>,
    regions: BTreeMap<Region, String>,
}

impl TextureCache {
    pub fn build(&mut self, vram: &Vram, models: &[ModelSource<'_>]) -> Textures {
        let unchanged = self.vram.as_ref() == Some(vram);
        let out = Textures::with_regions(vram, models, unchanged.then_some(&self.regions));
        if !unchanged {
            self.vram = Some(vram.clone());
        }
        self.regions.clone_from(&out.regions);
        out
    }
}

impl Textures {
    pub fn new(vram: &Vram, models: &[ModelSource<'_>]) -> Self {
        Self::with_regions(vram, models, None)
    }

    fn with_regions(
        vram: &Vram,
        models: &[ModelSource<'_>],
        cached: Option<&BTreeMap<Region, String>>,
    ) -> Self {
        let mut out = Self {
            regions: BTreeMap::new(),
            faces: HashMap::new(),
            models: HashMap::new(),
        };
        for model in models {
            let mut textures = BTreeSet::new();
            for geometry in model.geometry {
                for face in crate::render_mesh::draw_tmd_faces(geometry) {
                    let Some(key) = face_texture(face) else {
                        continue;
                    };
                    let region = *out.faces.entry(key).or_insert_with(|| {
                        Region::find(
                            vram,
                            Texture {
                                page: key.0,
                                palette: key.1,
                            },
                            key.2,
                        )
                    });
                    out.regions.entry(region).or_insert_with(|| {
                        cached
                            .and_then(|regions| regions.get(&region))
                            .cloned()
                            .unwrap_or_else(|| {
                                image_id(
                                    [region.rect[2], region.rect[3]],
                                    &region.original_pixels(vram),
                                )
                            })
                    });
                    textures.insert(region);
                }
            }
            out.models.insert(
                (model.geometry.as_ptr() as usize, model.geometry.len()),
                textures
                    .into_iter()
                    .map(|r| out.regions[&r].clone())
                    .collect(),
            );
        }
        out
    }

    pub fn face(&self, face: &tenchu_assets::model::Face) -> Option<Region> {
        face_texture(face).map(|key| self.faces[&key])
    }

    pub fn contains(&self, model: &ModelSource<'_>, id: &str) -> bool {
        self.models[&(model.geometry.as_ptr() as usize, model.geometry.len())].contains(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::texture::Image;

    #[test]
    fn texture_index_keeps_palettes_bounds_and_draw_terminators_separate() {
        use tenchu_assets::model::{Corner, Face};
        let mut vram = Vram::default();
        vram.words[1024] = 31;
        vram.words[2048] = 31 << 5;
        let face = |palette, uv| Face {
            mode: 0x24,
            flags: 1,
            corners: vec![
                Corner {
                    vertex: 0,
                    normal: None,
                    color: [128; 3],
                    uv
                };
                3
            ],
            texture: Some(Texture { page: 0, palette }),
            double_sided: false,
            translucent: false,
        };
        let geometry = [Geometry {
            vertices: vec![[0; 3]],
            joints: vec![],
            normals: vec![],
            faces: vec![
                face(64, [0, 0]),
                face(128, [0, 0]),
                face(64, [1, 0]),
                Face {
                    flags: 0,
                    ..face(64, [2, 0])
                },
                face(128, [3, 0]),
            ],
        }];
        let model = ModelSource {
            id: "fixture".into(),
            label: "Fixture".into(),
            role: Role::Terrain,
            hero_part: None,
            geometry: &geometry,
        };
        let mut cache = TextureCache::default();
        for _ in 0..2 {
            let indexed = Textures::new(&vram, std::slice::from_ref(&model));
            let cached = cache.build(&vram, std::slice::from_ref(&model));
            assert_eq!(cached.regions, indexed.regions);
            assert_eq!(cached.faces, indexed.faces);
            assert_eq!(cached.models, indexed.models);
            let expected: BTreeMap<_, _> = geometry[0].faces[..3]
                .iter()
                .map(|f| {
                    let region = face_region(&vram, f).unwrap();
                    assert_eq!(indexed.face(f), Some(region));
                    let id = image_id(
                        [region.rect[2], region.rect[3]],
                        &region.original_pixels(&vram),
                    );
                    assert!(indexed.contains(&model, &id));
                    (region, id)
                })
                .collect();
            assert_eq!(indexed.regions, expected);
            assert_eq!(indexed.regions.len(), 3);
            assert_ne!(
                indexed.regions[&indexed.face(&geometry[0].faces[0]).unwrap()],
                indexed.regions[&indexed.face(&geometry[0].faces[1]).unwrap()]
            );
            let mut edited = geometry.clone();
            edited[0].faces[2].corners[1].uv = [3, 0];
            let moved = ModelSource {
                geometry: &edited,
                ..model.clone()
            };
            let fresh = Textures::new(&vram, std::slice::from_ref(&moved));
            let cached = cache.build(&vram, std::slice::from_ref(&moved));
            assert_eq!(cached.regions, fresh.regions);
            assert_eq!(cached.faces, fresh.faces);
            assert_eq!(cached.models, fresh.models);
            vram.words[1024] = 31 << 10;
        }
        vram.authored_colors.insert(1024, 31 << 5);
        let fresh = Textures::new(&vram, std::slice::from_ref(&model));
        let cached = cache.build(&vram, std::slice::from_ref(&model));
        assert_eq!(cached.regions, fresh.regions);
        assert_eq!(cached.models, fresh.models);
    }

    #[test]
    fn scrolling_identity_is_independent_of_first_visible_frame_and_pixel_mode() {
        for mode in 0..3 {
            let mut vram = Vram::default();
            let image = Image {
                page: mode << 7,
                palette: 480 << 6,
                uv: [0; 2],
                size: [8, 4],
            };
            let width = image.word_rect()[2];
            for i in 0..256 {
                vram.words[480 * 1024 + i] = i as u16;
            }
            for y in 0..4 {
                for x in 0..width {
                    vram.words[usize::from(y) * 1024 + usize::from(x)] = 0x1234 + y * 15 + x;
                }
            }
            vram.images.push(image);
            for y in 0..2 {
                for x in 0..2 {
                    vram.copy_rect(image.word_rect(), [832 + x * width, 256 + y * 4])
                        .unwrap();
                }
            }
            vram.scrolling.push(tenchu_assets::texture::ScrollingImage {
                image,
                source: [832, 256],
                offset: [0; 2],
            });
            let region = Region::find(
                &vram,
                Texture {
                    page: image.page,
                    palette: image.palette,
                },
                [0, 0, 7, 3],
            );
            let original = region.pixels(&vram);
            for (dx, dy) in [(1, 3), (0, 1), (width - 1, 2), (0, 0)] {
                vram.copy_rect([832 + dx, 256 + dy, width, 4], [0, 0])
                    .unwrap();
                assert_eq!(region.scroll_offset(&vram), Some([dx * (4 >> mode), dy]));
                assert_eq!(region.original_pixels(&vram), original);
                assert_eq!(region.pixels(&vram) == original, dx == 0 && dy == 0);
            }
        }
    }

    #[test]
    fn regions_cross_page_origins_and_keep_palette_and_transparency_classes() {
        let mut vram = Vram::default();
        vram.images.push(Image {
            page: 0x86,
            palette: 64,
            uv: [0, 16],
            size: [32, 16],
        });
        let texture = Texture {
            page: 0xe5,
            palette: 64,
        };
        let region = Region::find(&vram, texture, [128, 16, 160, 32]);
        assert_eq!(region.rect, [128, 16, 32, 16]);
        assert_eq!(region.page, 0x85);
        vram.words[1024] = 0;
        vram.words[1025] = 31;
        vram.words[1026] = 0x8000;
        vram.words[1027] = 0x83e0;
        vram.words[16 * 1024 + 384] = 0x0100;
        vram.words[16 * 1024 + 385] = 0x0302;
        assert_eq!(
            &region.pixels(&vram)[..16],
            &[0, 0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 128, 0, 255, 0, 128,]
        );
        assert_eq!(
            Region::find(
                &vram,
                Texture {
                    palette: 65,
                    ..texture
                },
                [128, 16, 143, 23]
            )
            .rect,
            [128, 16, 16, 8]
        );
    }
}

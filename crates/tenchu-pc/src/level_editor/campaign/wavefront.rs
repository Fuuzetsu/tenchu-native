//! Shared Level Studio map interchange. OBJ uses metres, Y up. The scene
//! builder and the triangle collision index use centimetres, Y down.
use super::*;
use crate::visuals::obj;
use custom::{Kind, Payload};
use glam::Vec3;
use std::io::Read;
use tenchu_assets::{
    darkness::{
        collision::Triangle,
        scene::Scene,
        stages::{Area, Triangle as Art, Vertex},
    },
    pixels::Image,
    terrain::AreaMap,
};

mod collision;
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
mod export;
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
mod files;
#[cfg(all(test, not(target_arch = "wasm32"), not(target_os = "android")))]
mod tests;

const MAX_OBJ: usize = 128 * 1024 * 1024;
const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_DECODED: usize = 192 * 1024 * 1024;
const FLOOR: u32 = 0x20000;
const WALL: u32 = 0x40000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Files {
    pub(super) name: String,
    art: Payload,
    collision: Payload,
    materials: BTreeMap<String, String>,
    textures: custom::Assets,
}

pub(super) struct Imported {
    pub(super) triangles: Vec<Triangle>,
}

fn triangles(data: &Payload) -> Result<Vec<obj::Triangle>> {
    let mut text = String::new();
    flate2::read::ZlibDecoder::new(data.bytes())
        .take((MAX_OBJ + 1) as u64)
        .read_to_string(&mut text)
        .map_err(|e| format!("Cannot read compressed OBJ: {e}"))?;
    if text.len() > MAX_OBJ {
        return Err("OBJ exceeds 128 MiB".into());
    }
    obj::decode(&text)
}

fn world([x, y, z]: [f32; 3]) -> Result<[f32; 3]> {
    if [x, y, z].iter().any(|v| !(-327.5..=327.5).contains(v)) {
        return Err(
            "OBJ coordinates exceed ±327.5 m. Use metres and move the map closer to its origin"
                .into(),
        );
    }
    Ok([x * 100., -y * 100., z * 100.])
}

impl Files {
    pub(super) fn validate(&self) -> Result<()> {
        if self.name.is_empty()
            || self.name.len() > 512
            || self.materials.len() > 2048
            || self.textures.len() > 1024
        {
            return Err("Invalid map name or too many materials or textures".into());
        }
        let mut bytes = self.art.bytes().len() + self.collision.bytes().len();
        let mut decoded = 0;
        for (id, asset) in &self.textures {
            if asset.id() != id || asset.kind != Kind::Texture {
                return Err("Invalid map texture".into());
            }
            bytes += asset.bytes();
            decoded += asset.image()?.rgba.len();
            if decoded > MAX_DECODED {
                return Err("Map textures exceed 192 MiB decoded".into());
            }
        }
        if bytes > MAX_BYTES {
            return Err("Compressed map exceeds 64 MiB".into());
        }
        for (name, key) in &self.materials {
            if name.len() > 256 || !self.textures.contains_key(key) {
                return Err("Missing map texture".into());
            }
        }
        Ok(())
    }

    fn scene(&self) -> Result<Scene> {
        let mut area = Area {
            offset: 0,
            triangles: Vec::new(),
            textures: vec![Image {
                size: [1, 1],
                rgba: vec![255; 4],
            }],
            texture_names: vec!["plain".into()],
        };
        let mut indices = BTreeMap::new();
        for (id, asset) in &self.textures {
            indices.insert(id, area.textures.len());
            area.texture_names.push(id.clone());
            area.textures.push((*asset.image()?).clone());
        }
        let mut transparent = Vec::new();
        for image in &area.textures {
            transparent.push(image.rgba.chunks_exact(4).any(|p| p[3] != 255 && p[3] != 0));
        }
        for mut triangle in triangles(&self.art)? {
            triangle.corners.swap(1, 2);
            let texture = self
                .materials
                .get(&triangle.material)
                .map_or(0, |id| indices[id]);
            let vertex = |i: usize| -> Result<Vertex> {
                let v = triangle.corners[i];
                Ok(Vertex {
                    position: world(v.position)?,
                    uv: [v.uv[0], 1. - v.uv[1]],
                    color: v.color.map(|x| (128. * x).round() as u8),
                })
            };
            area.triangles.push(Art {
                vertices: [vertex(0)?, vertex(1)?, vertex(2)?],
                texture,
                translucent: triangle.material.starts_with("studio_blend_")
                    || (!triangle.material.starts_with("studio_opaque_") && transparent[texture]),
            });
        }
        Scene::studio(area)
    }

    pub(super) fn install(&self, cache: &mut Cache) -> Result<()> {
        self.validate()?;
        let scene = self.scene()?;
        let imported = Imported::read(&self.collision)?;
        cache.mission.terrain = imported.terrain(&[])?;
        cache.nodes = imported.nodes();
        cache.mission.map = Arc::new(scene.map());
        cache.mission.darkness = Some(Arc::new(scene));
        cache.native_collision = None;
        cache.initial.start = imported.spawn()?;
        cache.initial.props.clear();
        cache.initial.pickups.clear();
        for actor in &mut cache.initial.actors {
            actor.enabled = false;
        }
        cache.imported = Some(imported);
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn third_game(
    assets: &GameAssets<DiscSource>,
    stage: u8,
    xbox: bool,
    character: i16,
) -> Result<MissionAssets> {
    let (_, path) = crate::darkness::known_discs()
        .into_iter()
        .find(|(edition, _)| (*edition == crate::darkness::Edition::Xbox) == xbox)
        .ok_or("Connect the corresponding T3 disc in the launcher")?;
    let choice = tenchu_assets::darkness::layout::Selection {
        stage,
        ..Default::default()
    };
    let mission = crate::darkness::stages::prepare(
        &path,
        choice,
        32,
        assets,
        crate::session::Options {
            character,
            ..Default::default()
        },
    )?;
    Ok(Arc::unwrap_or_clone(mission))
}

#[cfg(target_arch = "wasm32")]
pub(super) fn third_game(
    _: &GameAssets<DiscSource>,
    _: u8,
    _: bool,
    _: i16,
) -> Result<MissionAssets> {
    Err("Connect your T3 disc in the desktop game".into())
}

impl Editor {
    pub(crate) fn studio_surfaces(
        &self,
        map: &AreaMap,
    ) -> Result<Vec<crate::debug::terrain::Surface>> {
        if map
            .darkness
            .as_ref()
            .is_some_and(|d| !d.source.grounds.is_empty())
            && self.project.campaign.is_some()
            && let Some(cache) = &self.campaign_cache
            && let Some(imported) = &cache.imported
        {
            return Ok(imported
                .triangles
                .iter()
                .enumerate()
                .filter(|(_, t)| t.attributes & FLOOR != 0)
                .map(|(i, t)| {
                    crate::debug::terrain::Surface::from_triangle(cache.nodes[&[0, i]], t.points)
                })
                .collect());
        }
        crate::debug::terrain::surfaces(map)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod stage;
use super::{
    obj,
    pack::{Material, Pack},
    pixels::Image,
};
use glam::Vec3;
use std::sync::Arc;
use tenchu_assets::stage::MissionAssets;

pub fn pack(mission: &MissionAssets) -> Pack {
    mission
        .darkness
        .as_ref()
        .map_or_else(Pack::default, |scene| {
            scene_pack(scene, &mission.stage.directory)
        })
}

pub fn scene_pack(scene: &tenchu_assets::darkness::scene::Scene, directory: &str) -> Pack {
    let mut pack = Pack::default();
    let prefix = format!("darkness/stages/{}/{}", scene.stage, scene.variant);
    for (index, image) in scene.textures.iter().enumerate() {
        let id = format!("{prefix}/{index}");
        pack.images.insert(
            id.clone(),
            Arc::new(Image {
                size: image.size,
                rgba: image.rgba.clone(),
            }),
        );
        for translucent in [false, true] {
            pack.materials.insert(
                format!("{id}/{}", u8::from(translucent)),
                Material {
                    texture: Some(id.clone()),
                    double_sided: scene.stage == tenchu_assets::darkness::scene::Scene::STUDIO,
                    blend: if translucent { 5 } else { 0 },
                },
            );
        }
    }
    for (index, chunk) in scene.chunks.iter().enumerate() {
        let origin = Vec3::from(chunk.position.map(f32::from));
        let triangles = chunk
            .triangles
            .iter()
            .enumerate()
            .map(|(index, triangle)| {
                let [a, b, c] = triangle.vertices.map(|v| Vec3::from(v.position));
                let normal = -(b - a).cross(c - a).normalize_or_zero();
                obj::Triangle {
                    corners: std::array::from_fn(|i| {
                        let v = triangle.vertices[i];
                        obj::Corner {
                            index: index * 3 + i,
                            position: ((Vec3::from(v.position) - origin) * 10.0).to_array(),
                            normal: normal.to_array(),
                            color: v.color.map(|v| f32::from(v) / 128.0),
                            uv: [v.uv[0], 1.0 - v.uv[1]],
                        }
                    }),
                    material: format!(
                        "{prefix}/{}/{}",
                        triangle.texture,
                        u8::from(triangle.translucent)
                    ),
                }
            })
            .collect();
        pack.models
            .insert(format!("stages/{directory}/map/{index}"), triangles);
    }
    pack
}

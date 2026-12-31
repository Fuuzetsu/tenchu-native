use crate::visuals::{
    appearance::{
        Body, BodyPart,
        skin::{Influence, InverseBind},
    },
    obj,
    pack::{Material, Pack},
    pixels::Image,
};
use glam::{Mat3, Mat4, Vec3};
use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    darkness::characters::{self, Character},
    disc::Disc,
};

pub(super) use characters::{PSX_JOINTS as ANCHORS, PSX_SCALE as SCALE};
pub(super) const PARENTS: [Option<usize>; 15] = [
    None,
    Some(0),
    Some(1),
    Some(1),
    Some(3),
    Some(1),
    Some(5),
    Some(0),
    Some(7),
    Some(8),
    Some(0),
    Some(10),
    Some(11),
    Some(4),
    Some(6),
];
const JOINTS: [u8; 33] = [
    0, 0, 9, 12, 13, 13, 14, 14, 1, 1, 2, 2, 1, 3, 4, 13, 1, 5, 6, 14, 0, 0, 7, 8, 9, 9, 0, 10, 11,
    12, 12, 2, 2,
];

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Pack> {
    let mut pack = Pack::default();
    for character in characters::load(disc)? {
        include(&mut pack, character, super::Edition::of(disc))?;
    }
    Ok(pack)
}

pub(super) fn rest_rotation(joint: usize) -> Mat3 {
    Mat3::from_rotation_z(characters::psx_rest_angle(joint))
}

fn include(pack: &mut Pack, character: Character, edition: super::Edition) -> Result<()> {
    let id = format!("{}/{}", edition.prefix(), character.id);
    let (name, humanoid) = label(&character.id, edition)?;
    include_character(pack, character, id, name, humanoid)
}

pub(crate) fn label(key: &str, edition: super::Edition) -> Result<(String, bool)> {
    Ok(match edition {
        super::Edition::Xbox => (super::catalog::name(key), super::catalog::humanoid(key)),
        super::Edition::Ps2 => {
            let offset = usize::from_str_radix(key, 16).map_err(|_| "Invalid PS2 model offset")?;
            let name = super::catalog::ps2::name(offset)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("Model {offset:08X}"));
            (name, super::catalog::ps2::humanoid(offset))
        }
    })
}

pub(crate) fn include_character(
    pack: &mut Pack,
    character: Character,
    id: String,
    name: String,
    humanoid: bool,
) -> Result<()> {
    let positions: Vec<Vec3> = ANCHORS
        .iter()
        .map(|&joint| {
            Mat4::from_cols_array(&character.mesh.inverse_bind[joint])
                .inverse()
                .transform_point3(Vec3::ZERO)
                * SCALE
        })
        .collect();
    if positions.iter().any(|p| !p.is_finite()) {
        return Err("Invalid imported character bind pose".into());
    }
    let rotations: Vec<_> = (0..15)
        .map(|joint| {
            if humanoid {
                rest_rotation(joint)
            } else {
                Mat3::IDENTITY
            }
        })
        .collect();
    let mut rest = positions.clone();
    for (shoulder, joints) in [(3, [4, 13]), (5, [6, 14])] {
        for joint in joints {
            rest[joint] =
                positions[shoulder] + rotations[joint] * (positions[joint] - positions[shoulder]);
        }
    }
    let mut parts = Vec::new();
    let mut roots = Vec::new();
    for i in 0..15 {
        let delta = rest[i] - PARENTS[i].map_or(Vec3::ZERO, |p| rest[p]);
        if delta.abs().max_element() > i16::MAX as f32 {
            return Err("Imported character model exceeds the animation rig range".into());
        }
        let position = delta.to_array().map(|v| v.round() as i16);
        roots.push(
            Vec3::from(position.map(f32::from)) + PARENTS[i].map_or(Vec3::ZERO, |p| roots[p]),
        );
        parts.push(BodyPart {
            file: None,
            skin: None,
            parent: PARENTS[i],
            position,
        });
    }
    let bind = (0..15)
        .map(|i| InverseBind {
            rotation: rotations[i].transpose().to_cols_array_2d(),
            translation: (-rotations[i] * positions[i]).to_array(),
        })
        .collect();
    for (i, texture) in character.textures.into_iter().enumerate() {
        let material = format!("darkness/{id}/{i}");
        pack.images.insert(
            material.clone(),
            Arc::new(Image {
                size: texture.size,
                rgba: texture.rgba,
            }),
        );
        pack.materials.insert(
            material.clone(),
            Material {
                texture: Some(material),
                blend: 0,
                double_sided: false,
            },
        );
    }
    let mut triangles: [Vec<obj::Triangle>; 15] = std::array::from_fn(|_| Vec::new());
    let mut weights: [Vec<Influence>; 15] = std::array::from_fn(|_| Vec::new());
    for triangle in character.mesh.triangles {
        let skin = triangle.vertices.map(|v| Influence {
            joints: [
                JOINTS[usize::from(v.joints[0])],
                JOINTS[usize::from(v.joints[1])],
                0,
                0,
            ],
            weights: [v.weights[0], v.weights[1], 0.0, 0.0],
        });
        let mut totals = [0.0; 15];
        for influence in skin {
            for (joint, weight) in influence.joints.into_iter().zip(influence.weights) {
                totals[usize::from(joint)] += weight;
            }
        }
        let part = (0..15)
            .max_by(|&a, &b| totals[a].total_cmp(&totals[b]))
            .unwrap();
        let index = weights[part].len();
        let corners = std::array::from_fn(|i| {
            let v = triangle.vertices[i];
            obj::Corner {
                index: index + i,
                position: (Vec3::from(v.position) * SCALE - roots[part]).to_array(),
                normal: Vec3::from(v.normal).normalize_or_zero().to_array(),
                color: [1.0; 3],
                uv: [v.uv[0], 1.0 - v.uv[1]],
            }
        });
        weights[part].extend(skin);
        triangles[part].push(obj::Triangle {
            corners,
            material: format!("darkness/{id}/{}", triangle.texture),
        });
    }
    for (i, (triangles, weights)) in triangles.into_iter().zip(weights).enumerate() {
        let key = format!("player/{id}/{i}");
        if !triangles.is_empty() {
            parts[i].file = Some(key.clone());
            parts[i].skin = Some(key.clone());
            pack.skins.insert(key.clone(), weights);
        }
        pack.models.insert(key, triangles);
    }
    let body = Body {
        name,
        parts,
        inverse_bind: Some(bind),
        ambient_shading: false,
    };
    body.validate()?;
    pack.player_models.insert(id, body);
    Ok(())
}

//! Exchange the connected discs' player meshes in S4 bind space. The owning
//! game always animates, collides with and equips its original actor.
use crate::{settings::menu::KURENAI_BODIES, startup::Destination, visuals::pack::Pack};
use tenchu_assets::{
    ReadAt, Result,
    darkness::characters::{Character, Mesh, Triangle, Vertex},
    kurenai::{
        Assets,
        skin::{self, Geometry, Skin},
    },
};

pub(crate) type Bind = [[f32; 16]; 31];
// TgMD has neither the S4 hip helpers nor separate toe joints. Its two
// extra skin matrices repeat the upper chest and head.
const KURENAI: [usize; 31] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 20, 21, 22, 23, 23,
    20, 24, 25, 26, 26,
];
const S4: [u8; 29] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 23, 24, 27, 28,
    29, 10, 11,
];

pub(crate) fn bind(skin: &Skin) -> Result<Bind> {
    let Geometry::Character(c) = &skin.geometry else {
        return Err("Missing player rig".into());
    };
    let rig = &c.level(0).ok_or("Missing player mesh")?.rig;
    Ok(KURENAI.map(|i| rig.bind[i]))
}

fn export(skin: Skin) -> Result<Character> {
    let inverse_bind = bind(&skin)?;
    let Geometry::Character(c) = skin.geometry else {
        unreachable!()
    };
    let level = c.level(0).unwrap();
    let mut triangles = Vec::new();
    let mut submit = |mesh: &skin::Mesh, attachment: Option<usize>| {
        for batch in mesh {
            for indices in tenchu_kurenai::skin::triangle_indices(batch) {
                let vertices = indices.map(|i| {
                    let corner = batch.corners[i];
                    let p = batch.points[corner.index as usize];
                    let mut v = Vertex {
                        position: p.position,
                        normal: p.normal,
                        uv: corner.uv,
                        joints: p.bones.map(|b| S4[b as usize]),
                        weights: p.weights.map(|w| f32::from(w) / 4096.),
                    };
                    if let Some(parent) = attachment {
                        // The chain mesh already uses the actor's bind space.
                        // Keep it on its parent when no hair simulation exists.
                        v.joints = [S4[parent]; 2];
                        v.weights = [1., 0.];
                    }
                    v
                });
                triangles.push(Triangle {
                    vertices,
                    texture: batch.texture,
                });
            }
        }
    };
    submit(&level.mesh, None);
    for channel in 0..4 {
        if let Some(mesh) = c.shape(0, channel, 0) {
            submit(mesh, None);
        }
    }
    let parts = if skin.resource < 5 { 0x81 } else { 0x80 };
    for (i, mesh) in c.optional.iter().enumerate() {
        if parts & (1 << i) != 0
            && let Some(mesh) = mesh
        {
            submit(mesh, None);
        }
    }
    if let Some(mesh) = &c.detail[0] {
        submit(mesh, None);
    }
    for chain in c.attachments.iter().flatten() {
        submit(&chain.level.mesh, Some(chain.parent));
    }
    Ok(Character {
        id: format!("kurenai/{}", skin.resource),
        mesh: Mesh {
            inverse_bind,
            triangles,
        },
        textures: skin.textures.into_iter().take(skin.texture_slots).collect(),
    })
}

pub(crate) fn outfits() -> impl Iterator<Item = (u16, String)> {
    KURENAI_BODIES
        .into_iter()
        .filter_map(|(id, name)| Some((id?, name.replace(" · ", " "))))
}

pub(crate) fn connected(mut add: impl FnMut(String, Character) -> Result<()>) -> Result<()> {
    let Some(path) = Destination::Kurenai.connected()? else {
        return Ok(());
    };
    let assets = Assets::open(crate::source::open_disc(&path)?)?;
    for (id, name) in outfits() {
        let skin = assets.skin(id)?.ok_or("Missing Kurenai outfit")?;
        add(name, export(skin)?)?;
    }
    Ok(())
}

pub(crate) fn include_models(pack: &mut Pack) -> Result<()> {
    connected(|name, character| {
        let id = character.id.clone();
        crate::darkness::models::include_character(pack, character, id, name, true)
    })
}

pub(crate) fn template(assets: &Assets<impl ReadAt>, hero: usize) -> Result<Skin> {
    assets
        .skin([0, 5][hero])?
        .ok_or_else(|| "Missing Kurenai outfit".into())
}

pub(crate) fn import(mut skin: Skin, resource: u16, model: Character) -> Result<Skin> {
    let Geometry::Character(c) = &mut skin.geometry else {
        return Err("Missing player rig".into());
    };
    let level = c.levels[0].as_mut().ok_or("Missing player mesh")?;
    level.rig.parts = 0;
    level.mesh.clear();
    for triangle in model.mesh.triangles {
        if level
            .mesh
            .last()
            .is_none_or(|b| b.points.len() >= 72 || b.texture != triangle.texture)
        {
            level.mesh.push(skin::Batch {
                points: Vec::new(),
                corners: Vec::new(),
                colors: None,
                texture: triangle.texture,
                primitive: 3,
                scissor: false,
            });
        }
        let batch = level.mesh.last_mut().unwrap();
        for v in triangle.vertices {
            let first = (v.weights[0] * 4096.).round() as i16;
            batch.corners.push(skin::Corner {
                index: batch.points.len() as u8,
                uv: v.uv,
                skip: false,
            });
            batch.points.push(skin::Point {
                position: v.position,
                normal: v.normal,
                bones: v.joints.map(|b| KURENAI[b as usize] as u8),
                weights: [first, 4096 - first],
            });
        }
    }
    for other in &mut c.levels[1..] {
        *other = None;
    }
    c.detail = Default::default();
    c.optional = Default::default();
    c.attachments = Default::default();
    c.cloth = None;
    c.shapes = Default::default();
    c.scripts = Default::default();
    c.shadow = None;
    skin.textures = model.textures;
    skin.texture_slots = skin.textures.len();
    skin.resource = resource;
    Ok(skin)
}

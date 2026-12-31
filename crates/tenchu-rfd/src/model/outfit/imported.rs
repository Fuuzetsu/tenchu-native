use super::*;
use tenchu_assets::darkness::characters::{Character, Vertex};
use tenchu_assets::pixels::Image;

use glam::Mat4;

/// The two games share a rest pose, but their actors have different
/// proportions. Translate each weighted anchor to the host's rest position.
pub fn fit_body(mesh: &mut characters::Mesh, target: [[f32; 16]; 31]) {
    let center = |m: &[f32; 16]| Mat4::from_cols_array(m).inverse().w_axis.truncate();
    let shifts: [_; 31] =
        std::array::from_fn(|i| center(&target[i]) - center(&mesh.inverse_bind[i]));
    for v in mesh.triangles.iter_mut().flat_map(|t| &mut t.vertices) {
        // WoH also skins to the pelvis, foot and hand helpers (0..7)
        // and to duplicate neck/head matrices. S4 stores only 8..30.
        v.joints = v.joints.map(|joint| match joint {
            0 | 1 => 20,
            2 => 24,
            3 => 29,
            4 | 5 => 15,
            6 | 7 => 19,
            31 => 10,
            32 => 11,
            _ => joint,
        });
        let [a, b] = v.joints.map(|i| shifts[i as usize]);
        v.position =
            (glam::Vec3::from(v.position) + a * v.weights[0] + b * v.weights[1]).to_array();
    }
    mesh.inverse_bind = target;
}

impl<S: ReadAt> Game<S> {
    fn imported_data(&self, model: &Character) -> Result<Vec<u8>> {
        let template = characters::body(self.host.files.disc(), "pl00")?;
        let (rig, skeleton) = characters::player_skeleton(&template)?;
        let mut mesh = model.mesh.clone();
        fit_body(&mut mesh, rig.inverse_bind);
        encode(&mesh, &model.textures, skeleton)
    }

    pub fn preview_imported_body(&self, model: &Character) -> Result<Character> {
        characters::preview(&model.id, &self.imported_data(model)?)
    }

    /// Convert a connected disc's skinned character once. The normal loader
    /// and rewind state own the resulting S4 data just like a local costume.
    pub fn set_imported_body(&mut self, player: usize, model: &Character) -> Result<()> {
        let outfit = self.host.outfits.get(player).ok_or("Invalid RFD player")?;
        if model.id.is_empty() {
            return Err("Missing imported character ID".into());
        }
        if outfit.name != model.id {
            let data = self.imported_data(model)?;
            let outfit = &mut self.host.outfits[player];
            outfit.pending = Some(data);
            outfit.name.clone_from(&model.id);
        }
        Ok(())
    }
}

fn dds(bytes: &mut Vec<u8>, image: &Image) {
    let [width, height] = image.size;
    let mut header = [0u32; 32];
    header[..8].copy_from_slice(&[
        u32::from_le_bytes(*b"DDS "),
        124,
        0x100f,
        height,
        width,
        width * 4,
        0,
        1,
    ]);
    header[19..28].copy_from_slice(&[32, 0x41, 0, 32, 0xff0000, 0xff00, 0xff, 0xff000000, 0x1000]);
    bytes.extend_from_slice(bytes_of(&header));
    for rgba in image.rgba.chunks_exact(4) {
        bytes.extend_from_slice(&[rgba[2], rgba[1], rgba[0], rgba[3]]);
    }
}

fn vertex(bytes: &mut Vec<u8>, v: Vertex) -> Result<()> {
    let mirror = |[x, y, z]: [f32; 3]| [x, -y, z];
    bytes.extend_from_slice(bytes_of(&mirror(v.position)));
    bytes.extend_from_slice(bytes_of(&mirror(v.normal)));
    bytes.extend_from_slice(bytes_of(&v.uv));
    bytes.extend_from_slice(bytes_of(&[v.weights[0], v.weights[1], 0.]));
    let mut slots = [0u16; 4];
    for (i, joint) in v.joints.into_iter().enumerate() {
        if v.weights[i] != 0. {
            if !(8..=30).contains(&joint) {
                return Err("Invalid outfit bone".into());
            }
            slots[i] = u16::from(joint - 8);
        }
    }
    bytes.extend_from_slice(bytes_of(&slots));
    Ok(())
}

pub(super) fn encode(
    mesh: &characters::Mesh,
    images: &[Image],
    skeleton: &[u8],
) -> Result<Vec<u8>> {
    let count = mesh.triangles.len() * 3;
    if count == 0 || count > u16::MAX as usize || !(1..=30).contains(&images.len()) {
        return Err("Invalid outfit size".into());
    }
    let mut bytes = Vec::with_capacity(count * 54);
    bytes.extend_from_slice(bytes_of(&[1u32, count as u32]));
    let mut materials = Vec::new();
    let mut index = 0usize;
    let mut table = Vec::new();
    let mut textures = Vec::new();
    for (slot, image) in images.iter().enumerate() {
        let first = index;
        for tri in mesh.triangles.iter().filter(|tri| tri.texture == slot) {
            for v in tri.vertices {
                vertex(&mut bytes, v)?;
                index += 1;
            }
        }
        if index == first {
            continue;
        }
        let key = format!("skin{slot}");
        let mut material = material::Material::default();
        material.option = 1;
        material.first_index = first as u16;
        material.primitives = ((index - first) / 3) as u16;
        material.vertices = count as i32;
        material.name[..4].copy_from_slice(b"Body");
        material.texture[..key.len()].copy_from_slice(key.as_bytes());
        materials.push(material);
        let filename = format!("{key}.dds");
        let mut name = [0u8; 32];
        name[..filename.len()].copy_from_slice(filename.as_bytes());
        table.extend_from_slice(bytes_of(&(128 + image.rgba.len() as u32)));
        table.extend_from_slice(&name);
        dds(&mut textures, image);
    }
    if index != count {
        return Err("Missing outfit texture".into());
    }
    bytes.extend_from_slice(bytes_of(&(count as u32)));
    for index in 0..count as u16 {
        bytes.extend_from_slice(bytes_of(&index));
    }
    bytes.extend_from_slice(bytes_of(&(materials.len() as u32)));
    for m in materials {
        bytes.extend_from_slice(bytes_of(&m));
    }
    bytes.extend_from_slice(skeleton);
    let size = textures.len() as u32;
    bytes.extend_from_slice(bytes_of(&[0u32, size, (table.len() / 36) as u32]));
    bytes.extend_from_slice(&table);
    bytes.extend_from_slice(&textures);
    Ok(bytes)
}

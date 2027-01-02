use super::{archive::Archive, float, motions::Rig, texture};
use crate::{ReadAt, Result, disc::Disc, i16_le, slice, text, u16_le, u32_le};

mod ps2;

/// PlayStation body part to S4 joint, in the order used by the shared
/// fifteen-part rig. The two engines use different units and arm rests.
pub const PSX_JOINTS: [usize; 15] = [20, 8, 11, 13, 14, 17, 18, 22, 23, 24, 27, 28, 29, 15, 19];
pub const PSX_SCALE: f32 = 10.0;
pub fn psx_rest_angle(joint: usize) -> f32 {
    match joint {
        3 | 4 | 13 => -std::f32::consts::FRAC_PI_2,
        5 | 6 | 14 => std::f32::consts::FRAC_PI_2,
        _ => 0.,
    }
}

/// Index into the three playable heroes' motion archives, including costumes.
pub fn fighter(id: &str) -> Option<usize> {
    match id {
        "pl00" | "pl10" | "pl20" => Some(0),
        "pl01" | "pl11" => Some(1),
        "pl02" | "pl12" => Some(2),
        _ => None,
    }
}

// WEP number and first matching entry of equipmentFiles. Repeated
// entries share their mesh and do not need additional menu choices.
const EQUIPMENT: &[(u8, u32)] = &[
    (4, 5),
    (6, 7),
    (11, 8),
    (12, 0),
    (13, 10),
    (15, 12),
    (16, 13),
    (17, 14),
    (18, 4),
    (19, 16),
    (20, 17),
    (21, 18),
    (22, 19),
    (23, 2),
    (24, 21),
    (25, 22),
    (26, 23),
    (27, 24),
    (28, 25),
    (29, 26),
    (30, 27),
    (31, 28),
    (34, 31),
    (36, 33),
    (37, 34),
    (38, 35),
];
pub const WEAPON_CHOICES: usize = EQUIPMENT.len() + 2;

pub fn weapon_label(index: usize) -> String {
    match index {
        1 => "Hidden".into(),
        2..WEAPON_CHOICES => match EQUIPMENT[index - 2].0 {
            12 => "Rikimaru · WEP12".into(),
            23 => "Ayame · WEP23".into(),
            n => format!("WEP{n:02}"),
        },
        _ => "Original".into(),
    }
}

pub fn equipment_index(choice: usize) -> Option<u32> {
    choice
        .checked_sub(2)
        .and_then(|i| EQUIPMENT.get(i))
        .map(|v| v.1)
}

#[derive(Clone)]
pub struct Character {
    pub id: String,
    pub mesh: Mesh,
    pub textures: Vec<texture::Image>,
}

#[derive(Clone)]
pub struct Mesh {
    pub inverse_bind: [[f32; 16]; 31],
    pub triangles: Vec<Triangle>,
}

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub joints: [u8; 2],
    pub weights: [f32; 2],
    pub uv: [f32; 2],
}

#[derive(Clone)]
pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub texture: usize,
}

/// Names the standalone S4 files without decoding the meshes or textures.
pub fn bodies(disc: &Disc<impl ReadAt>) -> Result<Vec<String>> {
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let mut names: Vec<_> = archive
        .files
        .iter()
        .filter_map(|member| body_name(&member.name).map(str::to_owned))
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

fn body_name(path: &str) -> Option<&str> {
    path.rsplit('/').next()?.strip_suffix(".s4")
}

/// Both Versus Jonin use EM04. The blue profile selects its third texture set.
pub const BLUE_JONIN: &str = "em04-tex2";

fn body_file(id: &str) -> &str {
    if id == BLUE_JONIN { "em04" } else { id }
}

/// Resolve a catalog entry only within the disc's character archive.
pub fn body(disc: &Disc<impl ReadAt>, id: &str) -> Result<Vec<u8>> {
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let id = body_file(id);
    let entry = archive
        .files
        .iter()
        .find(|f| body_name(&f.name) == Some(id))
        .ok_or("Unknown RFD body")?;
    archive.read(disc, &entry.name)
}

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Character>> {
    super::executable(disc)?;
    if !disc.is_xbox() {
        return ps2::parse(&super::read(disc, "ARC/CHARA.BIN", 128 * 1024 * 1024)?);
    }
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let mut out = Vec::new();
    for member in &archive.files {
        let Some(id) = body_name(&member.name) else {
            continue;
        };
        let data = archive.prefix(disc, member, member.size as usize)?;
        parse(id, &data, &mut out).map_err(|e| format!("{}: {e}", member.name))?;
    }
    if out.is_empty() {
        return Err("Missing RFD character models".into());
    }
    Ok(out)
}

struct Part<'a> {
    vertices: &'a [u8],
    indices: &'a [u8],
    materials: &'a [u8],
}

fn array<'a>(data: &'a [u8], at: &mut usize, stride: usize, limit: usize) -> Result<&'a [u8]> {
    let count = u32_le(data, *at)? as usize;
    if count > limit {
        return Err("Excessive S4 array".into());
    }
    let bytes = slice(data, *at + 4, count * stride)?;
    *at += 4 + bytes.len();
    Ok(bytes)
}

fn parts(data: &[u8]) -> Result<(Vec<Part<'_>>, usize)> {
    let n = u32_le(data, 0)?;
    if !(1..=16).contains(&n) {
        return Err("Invalid S4 mesh count".into());
    }
    let mut at = 4;
    let mut parts = Vec::new();
    for _ in 0..n {
        parts.push(Part {
            vertices: array(data, &mut at, 52, 65535)?,
            indices: array(data, &mut at, 2, 65535)?,
            materials: array(data, &mut at, 76, 1024)?,
        });
    }
    Ok((parts, at))
}

pub(super) fn rig(data: &[u8]) -> Result<Rig> {
    Ok(player_skeleton(data)?.0)
}

pub fn player_skeleton(data: &[u8]) -> Result<(Rig, &[u8])> {
    let start = parts(data)?.1;
    let mut end = start;
    Ok((skeleton(data, &mut end)?, &data[start..end]))
}

fn skeleton(data: &[u8], at: &mut usize) -> Result<Rig> {
    let bones = array(data, at, 272, 31)?;
    if bones.len() != 31 * 272 {
        return Err("Incomplete RFD skeleton".into());
    }
    let mut rig = Rig {
        parents: [None; 31],
        translations: [[0.; 3]; 31],
        inverse_bind: [[0.; 16]; 31],
    };
    let mut seen = [false; 31];
    for (index, bone) in bones.chunks_exact(272).enumerate() {
        // S4 stores bones in tree order. V2 keys and skin indices use joint IDs.
        let id = u32_le(bone, 268)? as usize;
        if id >= 31 || std::mem::replace(&mut seen[id], true) {
            return Err("Invalid S4 joint ID".into());
        }
        let parent = u32_le(bone, 256)? as usize;
        if parent < index {
            rig.parents[id] = Some(u32_le(bones, parent * 272 + 268)? as usize);
        } else if index != 0 || parent != u32::MAX as usize {
            return Err("Invalid S4 parent".into());
        }
        rig.translations[id] = [float(bone, 176)?, -float(bone, 180)?, float(bone, 184)?];
        for (k, entry) in rig.inverse_bind[id].iter_mut().enumerate() {
            // Reflect both sides of the bind transform into host Y-down space.
            let value = float(bone, 64 + k * 4)?;
            *entry = if (k % 4 == 1) != (k / 4 == 1) {
                -value
            } else {
                value
            };
        }
    }
    Ok(rig)
}

fn vertex(data: &[u8], id: usize) -> Result<Vertex> {
    let v = slice(data, id * 52, 52)?;
    let xyz = |i| -> Result<_> { Ok([float(v, i)?, -float(v, i + 4)?, float(v, i + 8)?]) };
    let mut weights = [float(v, 32)?, float(v, 36)?];
    let mut joints = [0; 2];
    for (i, joint) in joints.iter_mut().enumerate() {
        let bone = i16_le(v, 44 + 2 * i)?;
        *joint = match bone {
            0..=22 => bone as u8 + 8,
            23 => 19, // BS11 carries the separate head mesh in its left hand.
            -1 => {
                weights[i] = 0.;
                0
            }
            _ => return Err("Invalid S4 skin influence".into()),
        };
    }
    let total = weights[0] + weights[1];
    if total > 0. {
        weights = weights.map(|v| v / total);
    } else {
        weights = [1., 0.];
    }
    Ok(Vertex {
        position: xyz(0)?,
        normal: xyz(12)?,
        weights,
        joints,
        uv: [float(v, 24)?, float(v, 28)?],
    })
}

/// Decode the selected costume from a standalone S4 file.
pub fn preview(id: &str, data: &[u8]) -> Result<Character> {
    let mut bodies = Vec::new();
    parse(body_file(id), data, &mut bodies)?;
    bodies
        .into_iter()
        .find(|body| body.id == id)
        .ok_or_else(|| "Missing RFD body".into())
}

fn parse(id: &str, data: &[u8], out: &mut Vec<Character>) -> Result<()> {
    let (parts, mut at) = parts(data)?;
    let rig = skeleton(data, &mut at)?;
    // Cloth simulation data follows the bind pose. Use the authored resting mesh.
    array(data, &mut at, 12836, 128)?;
    let size = u32_le(data, at)? as usize;
    at += 4;
    let table = array(data, &mut at, 36, 64)?;
    let mut names = Vec::new();
    let mut textures = Vec::new();
    let mut variants = Vec::new();
    let start = at;
    for row in table.chunks_exact(36) {
        let len = u32_le(row, 0)? as usize;
        let name = text(&row[4..])?.to_ascii_lowercase();
        let (folder, key) = name.split_once('\\').unwrap_or(("", &name));
        if variants.last().is_none_or(|(prefix, _)| prefix != folder) {
            variants.push((folder.to_owned(), Vec::new()));
        }
        let images = &mut variants.last_mut().unwrap().1;
        if folder.is_empty() {
            names.push(key.trim_end_matches(".dds").to_owned());
        } else if names
            .get(images.len())
            .is_none_or(|v| v != key.trim_end_matches(".dds"))
        {
            return Err("Invalid S4 alternate texture".into());
        }
        let image = texture::dds(slice(data, at, len)?)?;
        images.push(image);
        at += len;
    }
    if at - start != size || names.is_empty() {
        return Err("Incomplete S4 texture list".into());
    }
    let mut mesh = Mesh {
        inverse_bind: rig.inverse_bind,
        triangles: Vec::new(),
    };
    for part in parts {
        for row in part.materials.chunks_exact(76) {
            if text(&row[23..39])? == "Shadow" {
                continue;
            }
            let key = text(&row[39..71])?.to_ascii_lowercase();
            let texture = names
                .iter()
                .position(|v| v == &key)
                .ok_or_else(|| format!("Missing S4 texture {key}"))?;
            let first = u16_le(row, 0)? as usize;
            let count = u16_le(row, 2)? as usize;
            let (step, len) = match row[22] {
                0 => (6, count * 3),
                1 => (2, count + 2),
                _ => return Err("Invalid S4 model primitive".into()),
            };
            let indices = slice(part.indices, first * 2, len * 2)?;
            for j in 0..count {
                let base = j * step;
                let mut ids = [
                    u16_le(indices, base)?,
                    u16_le(indices, base + 2)?,
                    u16_le(indices, base + 4)?,
                ];
                if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                    continue;
                }
                if step == 2 && j % 2 == 1 {
                    ids.swap(0, 1);
                }
                let [a, b, c] = ids.map(|v| vertex(part.vertices, v as usize));
                mesh.triangles.push(Triangle {
                    vertices: [a?, b?, c?],
                    texture,
                });
            }
        }
    }
    if mesh.triangles.is_empty() {
        return Err("Empty S4 character mesh".into());
    }
    for (folder, images) in variants {
        if images.len() != names.len() {
            return Err("Incomplete S4 texture variant".into());
        }
        if folder.is_empty() {
            textures = images;
        } else {
            out.push(Character {
                id: format!("{id}-{folder}"),
                mesh: mesh.clone(),
                textures: images,
            });
        }
    }
    out.push(Character {
        id: id.to_owned(),
        mesh,
        textures,
    });
    Ok(())
}

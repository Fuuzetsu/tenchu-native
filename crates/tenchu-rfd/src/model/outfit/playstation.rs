//! Convert the selected PlayStation mesh to one skinned S4 group. The
//! normal outfit loader then owns it, including its lifetime across rewind.
use super::*;
use glam::{Mat3, Mat4};
use std::collections::BTreeMap;
use tenchu_assets::{
    darkness::characters::{PSX_JOINTS, PSX_SCALE, psx_rest_angle},
    model::{Face, Part, Texture},
    texture::{Vram, rgba8},
};

impl<S: ReadAt> Game<S> {
    /// A challenge's ordinary patrol may borrow a connected disc body. The
    /// native guard still owns AI, attacks, weapons, routes and story roles.
    pub fn set_playstation_patrol_body(
        &mut self,
        placement: usize,
        id: &str,
        parts: &[Part],
        vram: &Vram,
    ) -> Result<()> {
        if placement >= 128 || id.is_empty() || self.host.tools.challenge.is_none() {
            return Err("Expected a challenge patrol and a PlayStation body ID".into());
        }
        if !self.host.patrol_outfits.contains_key(id) {
            let template = characters::body(self.host.files.disc(), "pl00")?;
            let outfit = Outfit {
                name: id.to_owned(),
                pending: Some(convert(&template, parts, vram)?),
                ..Default::default()
            };
            self.host.patrol_outfits.insert(id.to_owned(), outfit);
        }
        let challenge = self.host.tools.challenge.as_mut().unwrap();
        challenge.bodies.resize(128, None);
        challenge.bodies[placement] = Some(id.to_owned());
        Ok(())
    }

    pub fn patrol_body(&self, placement: usize) -> Option<&str> {
        self.host.tools.challenge.as_ref()?.body(placement)
    }

    pub fn preview_body(
        &self,
        id: &str,
        imported: Option<(&[Part], &Vram)>,
    ) -> Result<characters::Character> {
        let disc = self.host.files.disc();
        let data = if let Some((parts, vram)) = imported {
            convert(&characters::body(disc, "pl00")?, parts, vram)?
        } else {
            characters::body(disc, id)?
        };
        characters::preview(id, &data)
    }

    pub fn set_playstation_body(
        &mut self,
        player: usize,
        id: &str,
        parts: &[Part],
        vram: &Vram,
    ) -> Result<()> {
        let outfit = self
            .host
            .outfits
            .get_mut(player)
            .ok_or("Invalid RFD player")?;
        if id.is_empty() {
            return Err("Missing PlayStation character ID".into());
        }
        if outfit.name != id {
            let template = characters::body(self.host.files.disc(), "pl00")?;
            outfit.pending = Some(convert(&template, parts, vram)?);
            outfit.name = id.to_owned();
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tile {
    Page(Texture),
    Color([u8; 3]),
}

struct Region {
    lo: [u8; 2],
    hi: [u8; 2],
    origin: [usize; 2],
}

impl Tile {
    fn of(face: &Face) -> Self {
        face.texture
            .map_or_else(|| Self::Color(face.corners[0].color), Self::Page)
    }

    fn uv(self, uv: [u8; 2]) -> [u8; 2] {
        if matches!(self, Self::Page(_)) {
            uv
        } else {
            [0; 2]
        }
    }

    fn pixel(self, vram: &Vram, uv: [u16; 2]) -> [u8; 4] {
        match self {
            Self::Color([r, g, b]) => [b, g, r, 255],
            Self::Page(t) => {
                let word = vram.texel(t.page, t.palette, uv);
                let [r, g, b, _] = rgba8(word);
                [b, g, r, if word == 0 { 0 } else { 255 }]
            }
        }
    }
}

struct Atlas {
    tiles: BTreeMap<Tile, Region>,
    side: usize,
}

impl Atlas {
    fn new(parts: &[Part]) -> Result<Self> {
        let mut tiles = BTreeMap::new();
        for geometry in parts.iter().flat_map(|p| &p.geometry) {
            for face in geometry.faces.iter().take_while(|f| f.flags & 1 != 0) {
                if !(3..=4).contains(&face.corners.len()) {
                    return Err("Invalid PlayStation face".into());
                }
                let tile = Tile::of(face);
                let region = tiles.entry(tile).or_insert(Region {
                    lo: [255; 2],
                    hi: [0; 2],
                    origin: [0; 2],
                });
                for c in &face.corners {
                    for (axis, value) in tile.uv(c.uv).into_iter().enumerate() {
                        region.lo[axis] = region.lo[axis].min(value);
                        region.hi[axis] = region.hi[axis].max(value);
                    }
                }
            }
        }
        // A PSX page can be used with several palettes. Pack just the used
        // rectangle of each pair with a border for linear filtering.
        let mut order: Vec<_> = tiles.values_mut().collect();
        order.sort_by_key(|r| std::cmp::Reverse(r.hi[1] - r.lo[1]));
        'pack: for side in [128, 256, 512, 1024, 2048] {
            let (mut x, mut y, mut next) = (0, 0, 0);
            for region in &mut order {
                let [w, h] = region.extent();
                if x + w > side {
                    x = 0;
                    y = next;
                }
                if w > side || y + h > side {
                    continue 'pack;
                }
                region.origin = [x + 2, y + 2];
                x += w;
                next = next.max(y + h);
            }
            return Ok(Self { tiles, side });
        }
        Err("PlayStation body textures exceed the RFD texture limit".into())
    }

    fn uv(&self, tile: Tile, uv: [u8; 2]) -> [f32; 2] {
        let region = &self.tiles[&tile];
        let xy = tile.uv(uv);
        std::array::from_fn(|i| {
            let offset = region.origin[i] + usize::from(xy[i] - region.lo[i]);
            (offset as f32 + 0.5) / self.side as f32
        })
    }

    fn append(&self, bytes: &mut Vec<u8>, vram: &Vram) {
        let side = self.side as u32;
        let mut header = [0u32; 32];
        header[..8].copy_from_slice(&[
            u32::from_le_bytes(*b"DDS "),
            124,
            0x100f,
            side,
            side,
            side * 4,
            0,
            1,
        ]);
        header[19..28]
            .copy_from_slice(&[32, 0x41, 0, 32, 0xff0000, 0xff00, 0xff, 0xff000000, 0x1000]);
        bytes.extend_from_slice(bytes_of(&header));
        let start = bytes.len();
        bytes.resize(start + self.side * self.side * 4, 0);
        for (&tile, region) in &self.tiles {
            let [w, h] = region.extent();
            let [u, v] = region.lo.map(u16::from);
            for y in 0..h {
                let row = (region.origin[1] + y - 2) * self.side + region.origin[0] - 2;
                for x in 0..w {
                    let at = start + 4 * (row + x);
                    let uv = [
                        u + x.clamp(2, w - 3) as u16 - 2,
                        v + y.clamp(2, h - 3) as u16 - 2,
                    ];
                    bytes[at..at + 4].copy_from_slice(&tile.pixel(vram, uv));
                }
            }
        }
    }
}

impl Region {
    fn extent(&self) -> [usize; 2] {
        std::array::from_fn(|i| usize::from(self.hi[i] - self.lo[i]) + 5)
    }
}

fn convert(template: &[u8], parts: &[Part], vram: &Vram) -> Result<Vec<u8>> {
    if parts.len() != PSX_JOINTS.len() {
        return Err("Expected a fifteen-part PlayStation character".into());
    }
    let (rig, skeleton) = characters::player_skeleton(template)?;
    let atlas = Atlas::new(parts)?;
    let mut roots = [Vec3::ZERO; 15];
    let mut bind = [Vec3::ZERO; 15];
    let mut rest = [Mat3::IDENTITY; 15];
    for (i, part) in parts.iter().enumerate() {
        let mut p = part;
        for _ in 0..parts.len() {
            roots[i] += Vec3::from(p.position.map(f32::from));
            if p.parent < 0 {
                break;
            }
            p = parts
                .get(p.parent as usize)
                .ok_or("Invalid PlayStation parent")?;
        }
        if p.parent >= 0 {
            return Err("Cyclic PlayStation joints".into());
        }
        bind[i] = Mat4::from_cols_array(&rig.inverse_bind[PSX_JOINTS[i]])
            .inverse()
            .w_axis
            .truncate();
        rest[i] = Mat3::from_rotation_z(-psx_rest_angle(i));
    }
    // Match the next joint without scaling the limb's cross section. The
    // PS1 wrist and ankle origins need to meet the actual RFD hands and feet.
    for (parent, child) in [
        (1, 2),
        (3, 4),
        (4, 13),
        (5, 6),
        (6, 14),
        (7, 8),
        (8, 9),
        (10, 11),
        (11, 12),
    ] {
        let from = (roots[child] - roots[parent]) / PSX_SCALE;
        if from.length_squared() > 0. {
            let delta = bind[child] - bind[parent] - rest[parent] * from;
            let v = from / from.length_squared();
            rest[parent] += Mat3::from_cols(delta * v.x, delta * v.y, delta * v.z);
        }
    }
    let spine = [8, 9, 10].map(|joint| {
        Mat4::from_cols_array(&rig.inverse_bind[joint])
            .inverse()
            .w_axis
            .y
    });
    let reflect = Vec3::new(1., -1., 1.);
    let mut bytes = vec![0; 8];
    for (i, part) in parts.iter().enumerate() {
        for g in &part.geometry {
            for face in g.faces.iter().take_while(|f| f.flags & 1 != 0) {
                let tile = Tile::of(face);
                let mut points = [Vec3::ZERO; 4];
                let mut slots = [[0u16; 4]; 4];
                let mut weights = [[1f32, 0., 0.]; 4];
                for (k, c) in face.corners.iter().enumerate() {
                    let vertex = usize::from(c.vertex);
                    let xyz = g.vertices.get(vertex).ok_or("Invalid PlayStation vertex")?;
                    // T2 faces may cross joints. Coordinates are stored relative
                    // to the face owner even for vertices following another bone.
                    let joint = g.joints.get(vertex).map_or(i, |j| usize::from(*j));
                    let anchor = PSX_JOINTS
                        .get(joint)
                        .ok_or("Invalid PlayStation influence")?;
                    let local = Vec3::from(xyz.map(f32::from)) + roots[i] - roots[joint];
                    let position = bind[joint] + rest[joint] * local / PSX_SCALE;
                    points[k] = position * reflect;
                    slots[k] = [(*anchor - 8) as u16; 4];
                    // The PS1 torso is one rigid part. Its upper vertices must
                    // bend with the S4 chest or the head separates on twists.
                    if joint == 1 {
                        let i = usize::from(position.y < spine[1]);
                        let t = ((spine[i] - position.y) / (spine[i] - spine[i + 1])).clamp(0., 1.);
                        slots[k] = [i as u16, i as u16 + 1, 0, 0];
                        weights[k] = [1. - t, t, 0.];
                    }
                }
                let order: &[usize] = if face.corners.len() == 4 {
                    &[0, 1, 2, 1, 3, 2]
                } else {
                    &[0, 1, 2]
                };
                for tri in order.chunks_exact(3) {
                    let [a, b, c] = [points[tri[0]], points[tri[1]], points[tri[2]]];
                    let Some(normal) = (b - a).cross(c - a).try_normalize() else {
                        continue;
                    };
                    for &k in tri {
                        let uv = atlas.uv(tile, face.corners[k].uv);
                        bytes.extend_from_slice(bytes_of(&points[k].to_array()));
                        bytes.extend_from_slice(bytes_of(&normal.to_array()));
                        bytes.extend_from_slice(bytes_of(&uv));
                        bytes.extend_from_slice(bytes_of(&weights[k]));
                        bytes.extend_from_slice(bytes_of(&slots[k]));
                    }
                }
                if bytes.len() > 8 + 52 * u16::MAX as usize {
                    return Err("Too many PlayStation outfit vertices".into());
                }
            }
        }
    }
    let count = ((bytes.len() - 8) / 52) as u32;
    if count == 0 {
        return Err("Empty PlayStation body".into());
    }
    bytes[..8].copy_from_slice(bytes_of(&[1, count]));
    bytes.extend_from_slice(bytes_of(&count));
    for index in 0..count as u16 {
        bytes.extend_from_slice(bytes_of(&index));
    }
    let mut material = material::Material::default();
    material.option = 1;
    material.primitives = (count / 3) as u16;
    material.vertices = count as i32;
    material.name[..4].copy_from_slice(b"Body");
    material.texture[..4].copy_from_slice(b"skin");
    bytes.extend_from_slice(bytes_of(&1u32));
    bytes.extend_from_slice(bytes_of(&material));
    bytes.extend_from_slice(skeleton);
    let size = (atlas.side * atlas.side * 4 + 128) as u32;
    bytes.extend_from_slice(bytes_of(&[0u32, size, 1, size]));
    let mut filename = [0u8; 32];
    filename[..8].copy_from_slice(b"skin.dds");
    bytes.extend_from_slice(&filename);
    atlas.append(&mut bytes, vram);
    Ok(bytes)
}

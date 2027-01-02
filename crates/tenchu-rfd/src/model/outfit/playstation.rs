//! Convert the selected PlayStation mesh to one skinned S4 group. The
//! normal outfit loader then owns it, including its lifetime across rewind.
use super::*;
use glam::{Mat3, Mat4};
use std::collections::BTreeMap;
use tenchu_assets::{
    darkness::characters::{
        Character, Mesh, PSX_JOINTS, PSX_SCALE, Triangle, Vertex, psx_rest_angle,
    },
    model::{Face, Part, Texture},
    pixels::Image,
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
            Self::Color([r, g, b]) => [r, g, b, 255],
            Self::Page(t) => {
                let word = vram.texel(t.page, t.palette, uv);
                let [r, g, b, _] = rgba8(word);
                [r, g, b, if word == 0 { 0 } else { 255 }]
            }
        }
    }
}

/// Rebuild the selected model's atlas at a higher texel density while
/// preserving its existing UVs, padding and unpainted palette variants.
pub fn playstation_artwork(
    parts: &[Part],
    vram: &Vram,
    pages: &BTreeMap<tenchu_assets::texture::Region, std::sync::Arc<Image>>,
) -> Result<Option<(String, Image)>> {
    if pages.is_empty() {
        return Ok(None);
    }
    let atlas = Atlas::new(parts)?;
    let scale = pages
        .iter()
        .flat_map(|(r, image)| {
            [
                image.size[0].div_ceil(u32::from(r.rect[2])),
                image.size[1].div_ceil(u32::from(r.rect[3])),
            ]
        })
        .max()
        .unwrap_or(1)
        .clamp(1, 4) as usize;
    let scale = scale.min(4096 / atlas.side);
    let disc = atlas.image(vram);
    let key = tenchu_assets::pixels::image_id(disc.size.map(|s| s as u16), &disc.rgba);
    let side = atlas.side * scale;
    let mut rgba = vec![0; side * side * 4];
    for (&tile, region) in &atlas.tiles {
        let [w, h] = region.extent();
        let [left, top] = region.origin.map(|n| (n - 2) * scale);
        let [u, v] = region.lo.map(usize::from);
        let mut images = Vec::new();
        if let Tile::Page(t) = tile {
            let page = t.page & 0x19f;
            let palette = if page & 0x180 == 0x100 { 0 } else { t.palette };
            for (r, image) in pages {
                if r.page == page && r.palette == palette {
                    images.push((r.rect.map(usize::from), image));
                }
            }
        }
        images.sort_by_key(|([_, _, w, h], _)| w * h);
        for y in 0..h * scale {
            for x in 0..w * scale {
                let tx = u * scale + x.clamp(2 * scale, (w - 2) * scale - 1) - 2 * scale;
                let ty = v * scale + y.clamp(2 * scale, (h - 2) * scale - 1) - 2 * scale;
                let base = ((top + y) / scale * atlas.side + (left + x) / scale) * 4;
                let mut pixel = &disc.rgba[base..base + 4];
                for &([a, b, width, height], image) in &images {
                    if (a..a + width).contains(&(tx / scale))
                        && (b..b + height).contains(&(ty / scale))
                    {
                        let [iw, ih] = image.size.map(|n| n as usize);
                        let ix = ((tx - a * scale) * 2 + 1) * iw / (2 * width * scale);
                        let iy = ((ty - b * scale) * 2 + 1) * ih / (2 * height * scale);
                        let offset = (iy * iw + ix) * 4;
                        pixel = &image.rgba[offset..offset + 4];
                        break;
                    }
                }
                let offset = ((top + y) * side + left + x) * 4;
                rgba[offset..offset + 4].copy_from_slice(pixel);
            }
        }
    }
    Ok(Some((
        key,
        Image {
            size: [side as u32; 2],
            rgba,
        },
    )))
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

    fn image(&self, vram: &Vram) -> Image {
        let mut bytes = vec![0; self.side * self.side * 4];
        for (&tile, region) in &self.tiles {
            let [w, h] = region.extent();
            let [u, v] = region.lo.map(u16::from);
            for y in 0..h {
                let row = (region.origin[1] + y - 2) * self.side + region.origin[0] - 2;
                for x in 0..w {
                    let at = 4 * (row + x);
                    let uv = [
                        u + x.clamp(2, w - 3) as u16 - 2,
                        v + y.clamp(2, h - 3) as u16 - 2,
                    ];
                    bytes[at..at + 4].copy_from_slice(&tile.pixel(vram, uv));
                }
            }
        }
        Image {
            size: [self.side as u32; 2],
            rgba: bytes,
        }
    }
}

impl Region {
    fn extent(&self) -> [usize; 2] {
        std::array::from_fn(|i| usize::from(self.hi[i] - self.lo[i]) + 5)
    }
}

fn convert(template: &[u8], parts: &[Part], vram: &Vram) -> Result<Vec<u8>> {
    let (rig, skeleton) = characters::player_skeleton(template)?;
    let model = playstation_character("", parts, vram, rig.inverse_bind)?;
    super::imported::encode(&model.mesh, &model.textures, skeleton)
}

/// Fit a fifteen-part PlayStation actor to a destination bind pose.
/// Kurenai supplies equivalent anchors without requiring an Xbox disc.
pub fn playstation_character(
    id: &str,
    parts: &[Part],
    vram: &Vram,
    inverse_bind: [[f32; 16]; 31],
) -> Result<Character> {
    if parts.len() != PSX_JOINTS.len() {
        return Err("Expected a fifteen-part PlayStation character".into());
    }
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
        bind[i] = Mat4::from_cols_array(&inverse_bind[PSX_JOINTS[i]])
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
        Mat4::from_cols_array(&inverse_bind[joint])
            .inverse()
            .w_axis
            .y
    });
    let mut triangles = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        for g in &part.geometry {
            for face in g.faces.iter().take_while(|f| f.flags & 1 != 0) {
                let tile = Tile::of(face);
                let mut points = [Vec3::ZERO; 4];
                let mut slots = [[8u8; 2]; 4];
                let mut weights = [[1f32, 0.]; 4];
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
                    points[k] = position;
                    slots[k] = [*anchor as u8; 2];
                    // The PS1 torso is one rigid part. Its upper vertices must
                    // bend with the S4 chest or the head separates on twists.
                    if joint == 1 {
                        let i = usize::from(position.y < spine[1]);
                        let t = ((spine[i] - position.y) / (spine[i] - spine[i + 1])).clamp(0., 1.);
                        slots[k] = [8 + i as u8, 9 + i as u8];
                        weights[k] = [1. - t, t];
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
                    // The S4 file mirrors Y. Its stored cross product is
                    // negated again when converted back to world space.
                    triangles.push(Triangle {
                        vertices: std::array::from_fn(|j| {
                            let k = tri[j];
                            Vertex {
                                position: points[k].to_array(),
                                normal: (-normal).to_array(),
                                uv: atlas.uv(tile, face.corners[k].uv),
                                weights: weights[k],
                                joints: slots[k],
                            }
                        }),
                        texture: 0,
                    });
                }
                if triangles.len() > u16::MAX as usize / 3 {
                    return Err("Too many PlayStation outfit vertices".into());
                }
            }
        }
    }
    if triangles.is_empty() {
        return Err("Empty PlayStation body".into());
    }
    Ok(Character {
        id: id.to_owned(),
        mesh: Mesh {
            inverse_bind,
            triangles,
        },
        textures: vec![atlas.image(vram)],
    })
}

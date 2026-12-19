//! The Xbox groups plants by material. Convert static strips to the
//! shared vegetation format and reuse them across both player views.
use super::{Kind, Material, botanical::Shape, clusters};
use crate::visuals::{catalog::Region, darkness::stage, pixels::Image};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};
use tenchu_rfd::{
    Command, Draw, EffectLayer, Game, Texture,
    gpu::{PlantVertex, Vegetation},
};

fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        "zmoon13.dds" => Kind::Blossoms,
        "z_1kareha1.dds" | "z_1kareha2.dds" | "z_1kareha3.dds" | "z_2kareha1.dds"
        | "z_2kareha2.dds" | "z_2kareha3.dds" => Kind::Autumn,
        "zkusa.dds" | "z_kusa1.dds" | "z_ashi.dds" | "03zkusa.dds" | "03zkusa2.dds"
        | "z02kusa.dds" | "0zz_kusa_long.dds" => Kind::Grass,
        "z_takeha2a.dds" | "z_takeha3.dds" | "0z_sasa_a.dds" | "0z_sasa_b.dds"
        | "0z_sasa_c.dds" | "zzsakura03.dds" | "miki3.dds" | "zmiki3.dds" | "zhappa.dds"
        | "zhappa4.dds" | "happa.dds" | "z_happa1.dds" | "kusa1.dds" | "kusa2.dds"
        | "kusa3.dds" | "zha.dds" | "zha3.dds" | "sugi_ha.dds" | "zkaedehapa.dds"
        | "03whappa.dds" | "03z_ha.dds" | "03z_ha2.dds" | "z01happa2.dds" | "z02happa2.dds"
        | "z01kusanuki2.dds" | "z02kusanuki2.dds" => Kind::Leaves,
        "matu.dds" | "matu3.dds" | "matu4.dds" | "wsugi.dds" | "zki.dds" | "zki2.dds" => {
            Kind::Shrub
        }
        _ => return None,
    })
}

#[derive(Default)]
pub(crate) struct Plants {
    style: (u16, bool, bool),
    meshes: HashMap<Key, Cached>,
}

#[derive(Hash, PartialEq, Eq)]
struct Key {
    texture: u32,
    revision: u32,
    first: [u8; 12],
    count: usize,
}

struct Cached {
    input: Vec<u8>,
    indices: Vec<u16>,
    triangles: Arc<[PlantVertex]>,
    used: bool,
}

impl Plants {
    pub fn prepare(
        &mut self,
        game: &Game<impl tenchu_assets::ReadAt>,
        detail: u16,
        variation: bool,
        breeze: bool,
    ) -> Vegetation {
        let mut out = Vegetation::new();
        if self.style != (detail, variation, breeze) {
            self.meshes.clear();
            self.style = (detail, variation, breeze);
        }
        if self.style == (0, false, false) || !matches!(game.state().mode, 3 | 5) {
            return out;
        }
        self.meshes.retain(|_, m| std::mem::take(&mut m.used));
        let textures: HashMap<_, _> = game
            .textures()
            .filter_map(|(id, t)| Some((id, (t, kind(t.name.as_deref()?)?))))
            .collect();
        for (index, command) in game.frame().commands.iter().enumerate() {
            let Command::Draw(draw) = command else {
                continue;
            };
            if draw.layer != EffectLayer::OpaqueStage
                || draw.primitive != 6
                || draw.strides[0] != 24
                || draw.device.shader != 0x142
            {
                continue;
            }
            let texture = draw.device.textures[0];
            let Some(&(image, plant)) = textures.get(&texture) else {
                continue;
            };
            if !breeze && detail == 0 && plant == Kind::Grass {
                continue;
            }
            let key = Key {
                texture,
                revision: image.revision,
                first: draw.streams[0][..12].try_into().unwrap(),
                count: draw.indices.len(),
            };
            let build = || Cached {
                input: draw.streams[0].clone(),
                indices: draw.indices.clone(),
                triangles: triangles(draw, image, plant, detail, variation, breeze).into(),
                used: true,
            };
            let entry = self.meshes.entry(key).or_insert_with(build);
            if entry.input != draw.streams[0] || entry.indices != draw.indices {
                *entry = build();
            }
            entry.used = true;
            if !entry.triangles.is_empty() {
                out.insert(index, entry.triangles.clone());
            }
        }
        out
    }
}

fn triangles(
    draw: &Draw,
    texture: &Texture,
    kind: Kind,
    detail: u16,
    variation: bool,
    breeze: bool,
) -> Vec<PlantVertex> {
    let Some(pixels) = &texture.pixels else {
        return Vec::new();
    };
    let size = [texture.width, texture.height];
    let extent = size.map(|n| n as f32);
    let mut group = Vec::new();
    for index in draw.triangle_indices().flatten() {
        let offset = usize::from(index) * 24;
        let source = bytemuck::pod_read_unaligned(&draw.streams[0][offset..offset + 24]);
        let mut v = stage::vertex(source);
        v.material = 1;
        for (uv, n) in v.uv.iter_mut().zip(extent) {
            *uv *= n;
        }
        group.push(v);
    }
    let Some(mut budget) = usize::from(u16::MAX).checked_sub(group.len()) else {
        return Vec::new();
    };
    let material = Material {
        id: texture.name.clone().unwrap(),
        image: Arc::new(Image {
            size,
            rgba: pixels.to_vec(),
        }),
        animation: None,
        region: Some(Region {
            page: 0,
            palette: 0,
            rect: [0, 0, size[0] as u16, size[1] as u16],
        }),
    };
    let rules = BTreeMap::from([(material.id.clone(), kind)]);
    if variation || breeze {
        let parts = clusters(&group, false);
        group.clear();
        for mut vertices in parts.into_values() {
            if variation && kind != Kind::Grass {
                let origin = vertices[0].position.map(|x| x.round() as i32);
                let variant = Shape::new(&vertices).variant(origin);
                for v in &mut vertices {
                    variant.vertex(v);
                }
            }
            if breeze {
                super::wind(&mut vertices, std::slice::from_ref(&material), &rules);
            }
            group.extend(vertices);
        }
    }
    if detail != 0 {
        super::prepare(&mut group, &[material], &rules, detail, &mut budget);
    }
    group
        .iter()
        .map(|v| {
            let mut p = stage::point(v);
            for (uv, n) in p.uv.iter_mut().zip(extent) {
                *uv /= n;
            }
            PlantVertex {
                vertex: p,
                flags: v.flags,
            }
        })
        .collect()
}

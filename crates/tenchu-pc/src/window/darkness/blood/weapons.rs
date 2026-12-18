use super::*;
use crate::visuals::{blood::WeaponPose, interpolation::Part};
use bytemuck::Zeroable;
use glam::Mat3;
use std::collections::BTreeSet;
use tenchu_rfd::{Command, Draw, Weapon};

#[derive(Default)]
pub(super) struct Weapons {
    coated: BTreeSet<Part>,
    visible: [BTreeMap<Part, WeaponPose>; 2],
    last: Option<u64>,
}

fn part(w: &Weapon) -> Part {
    Part::Actor {
        root: w.actor,
        model: w.attachment,
        kind: w.kind as i16,
        inspection: false,
    }
}

fn geometry(game: &Game, draws: &[&Draw]) -> Vec<Vertex> {
    let metal: BTreeSet<_> = game
        .textures()
        .filter_map(|(id, t)| {
            t.name
                .as_deref()?
                .eq_ignore_ascii_case("weap01.dds")
                .then_some(id)
        })
        .collect();
    let mut vertices = Vec::new();
    for &draw in draws {
        let flags = if metal.contains(&draw.device.textures[0]) {
            render_mesh::WEAPON_METAL
        } else {
            0
        };
        let stride = draw.strides[0] as usize;
        if stride < 12 {
            continue;
        }
        for &index in &draw.indices {
            let start = usize::from(index) * stride;
            let point = |offset: usize| {
                let i = start + offset;
                let raw = bytemuck::pod_read_unaligned::<[f32; 3]>(&draw.streams[0][i..i + 12]);
                Vec3::new(raw[0], -raw[1], raw[2])
            };
            vertices.push(Vertex {
                position: (point(0) * UNITS).to_array(),
                normal: if stride == 32 {
                    point(12).to_array()
                } else {
                    [0.; 3]
                },
                flags,
                ..Vertex::zeroed()
            });
        }
    }
    vertices
}

impl Weapons {
    pub fn advance(
        &mut self,
        game: &Game,
        blood: &mut Blood,
        tick: u64,
        ground: &crate::visuals::surfaces::Surfaces,
    ) {
        for half in &mut self.visible {
            half.clear();
        }
        let mut live = BTreeMap::new();
        let mut poses = BTreeMap::new();
        self.coated
            .retain(|key| game.weapons().iter().any(|w| w.bleeding && part(w) == *key));
        let stained: BTreeSet<_> = blood.weapon_parts().collect();
        for w in game.weapons() {
            let key = part(w);
            if !w.bleeding && !stained.contains(&key) {
                continue;
            }
            live.insert(key, w.swinging);
            let pose = WeaponPose {
                rotation: Mat3::from_mat4(w.transform),
                translation: w.transform.w_axis.truncate() * UNITS,
            };
            let mut geometry_pass = None;
            let mut materials = Vec::new();
            for command in &game.frame().commands {
                let Command::Draw(d) = command else { continue };
                if !w.submitted(d) {
                    continue;
                }
                let half = usize::from(d.device.viewport[0] != 0);
                self.visible[half].insert(key, pose);
                poses.insert(key, pose);
                if w.bleeding
                    && !self.coated.contains(&key)
                    && *geometry_pass.get_or_insert(half) == half
                {
                    materials.push(d.as_ref());
                }
            }
            if !materials.is_empty() {
                blood.coat_weapon(key, pose, tick, || geometry(game, &materials));
                self.coated.insert(key);
            }
        }
        if self.last != Some(tick) {
            self.last = Some(tick);
            blood.advance_weapons(tick, &live, &poses);
            blood.advance_wounds(tick, &BTreeMap::new(), ground, &[tile(0), tile(4), tile(8)]);
        }
    }

    pub fn append(&self, blood: &Blood, projection: Mat4, half: usize, vertices: &mut Vec<Vertex>) {
        blood.append_weapon_blood(vertices, &self.visible[half], 1.);
        if blood.has_drops() {
            let axes = projection.transpose();
            let basis = Mat3::from_cols(
                axes.x_axis.truncate().normalize_or_zero(),
                -axes.y_axis.truncate().normalize_or_zero(),
                axes.w_axis.truncate().normalize_or_zero(),
            );
            blood.append_facing_drops(basis, 1., tile(0), vertices);
        }
    }
}

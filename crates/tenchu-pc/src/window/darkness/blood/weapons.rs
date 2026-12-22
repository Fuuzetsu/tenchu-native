use super::*;
use crate::visuals::{blood::PartPose, interpolation::Part};
use bytemuck::Zeroable;
use glam::Mat3;
use std::collections::BTreeSet;
use tenchu_rfd::{Command, Draw, Weapon};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Weapons {
    coated: BTreeSet<Part>,
    visible: [BTreeMap<Part, PartPose>; 2],
}

fn part(game: &Game, w: &Weapon) -> Part {
    let choice = w.player.map_or(0, |i| game.player_weapon(i));
    Part::Actor {
        root: w.actor,
        model: w.attachment,
        kind: if choice == 0 {
            w.kind as i16
        } else {
            (0x100 + choice) as i16
        },
        inspection: false,
    }
}

fn geometry(game: &Game, draws: &[&Draw]) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for &draw in draws {
        let flags = if game.blade_material(draw) {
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
    pub fn advance(&mut self, game: &Game, blood: &mut Blood, tick: u64, step: bool) {
        for half in &mut self.visible {
            half.clear();
        }
        let mut live = BTreeMap::new();
        let mut poses = BTreeMap::new();
        self.coated.retain(|key| {
            game.weapons()
                .iter()
                .any(|w| w.bleeding && part(game, w) == *key)
        });
        let stained: BTreeSet<_> = blood.weapon_parts().collect();
        for w in game.weapons() {
            let key = part(game, w);
            if !w.bleeding && !stained.contains(&key) {
                continue;
            }
            live.insert(key, w.swinging);
            let pose = PartPose {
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
        if step {
            blood.advance_weapons(tick, &live, &poses);
        }
    }

    pub fn append(&self, blood: &Blood, half: usize, vertices: &mut Vec<Vertex>) {
        blood.append_weapon_blood(vertices, &self.visible[half], 1.);
    }

    pub fn append_display(
        &self,
        game: &Game,
        blood: &Blood,
        half: usize,
        renderer: &gpu::Renderer,
        vertices: &mut Vec<Vertex>,
    ) {
        let poses: BTreeMap<_, _> = game
            .weapons()
            .iter()
            .filter_map(|weapon| {
                let key = part(game, weapon);
                self.visible[half].get(&key)?;
                let displayed = renderer.weapon_transform(weapon.transform);
                Some((
                    key,
                    PartPose {
                        rotation: Mat3::from_mat4(displayed),
                        translation: displayed.w_axis.truncate() * UNITS,
                    },
                ))
            })
            .collect();
        blood.append_weapon_blood(vertices, &poses, 1.);
    }
}

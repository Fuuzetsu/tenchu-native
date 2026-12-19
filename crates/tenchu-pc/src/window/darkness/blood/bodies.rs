use super::*;
use crate::visuals::{
    blood::{Attachment, BodyPart, PartPose, View},
    interpolation::Part,
};
use bytemuck::Zeroable;
use glam::Mat3;
use std::collections::BTreeSet;
use tenchu_rfd::Command;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Bodies {
    visible: [BTreeMap<Part, PartPose>; 2],
    armed: BTreeSet<usize>,
    dead: BTreeSet<usize>,
}

// Each face can span several joints. Store the two edge coordinates
// and the lift along the normal so a clipped patch follows the triangle.
fn pose([a, b, c]: [Vec3; 3]) -> Option<PartPose> {
    let (u, v) = (b - a, c - a);
    Some(PartPose {
        rotation: Mat3::from_cols(u, v, u.cross(v).try_normalize()?),
        translation: a,
    })
}

fn part(root: usize, model: usize) -> Part {
    Part::Actor {
        root,
        model,
        kind: 0,
        inspection: false,
    }
}

impl Bodies {
    // A stealth kill can take health to zero long before the first cut.
    pub fn track(&mut self, game: &Game, blood: &mut Blood, s: &settings::Blood) {
        let gush = s.gush(false) && game.state().mode == 3;
        if !gush {
            self.armed.clear();
            self.dead.clear();
        }
        let marked = blood.attached_parts().next().is_some();
        if !marked && !gush && blood.gush_parts().next().is_none() {
            return;
        }
        let mut present = BTreeSet::new();
        self.dead.clear();
        for actor in game.characters() {
            present.insert(actor.model);
            if gush && s.gush(actor.player) {
                if actor.health > 0. {
                    self.armed.insert(actor.model);
                } else {
                    self.dead.insert(actor.model);
                }
            } else {
                self.armed.remove(&actor.model);
            }
        }
        self.armed.retain(|root| present.contains(root));
        blood.retain_gushes(|root| self.dead.contains(&root));
        if marked && game.state().mode == 3 {
            blood.retain_attached_parts(
                |key| matches!(key,Part::Actor{root,..} if present.contains(&root)),
            );
        }
    }

    pub fn advance(
        &mut self,
        game: &Game,
        blood: &mut Blood,
        s: &settings::Blood,
        fresh: bool,
        motion: Option<&tenchu_rfd::Deformations>,
    ) {
        for half in &mut self.visible {
            half.clear();
        }
        let mut wounds = BTreeMap::<usize, Vec<Vec3>>::new();
        if fresh {
            for wound in game.wounds() {
                if !s.wounds()
                    && !(self.dead.contains(&wound.model) && self.armed.contains(&wound.model))
                {
                    continue;
                }
                wounds
                    .entry(wound.model)
                    .or_default()
                    .push(wound.position * UNITS);
            }
        }
        let mut tracked = BTreeMap::<usize, BTreeSet<usize>>::new();
        for key in blood
            .attached_parts()
            .chain(blood.wound_parts())
            .chain(blood.gush_parts())
        {
            if let Part::Actor { root, model, .. } = key {
                tracked.entry(root).or_default().insert(model);
            }
        }
        if tracked.is_empty() && wounds.is_empty() {
            return;
        }
        let mut bodies = BTreeMap::<usize, (usize, Vec<BodyPart<[Vertex; 3]>>)>::new();
        for command in &game.frame().commands {
            let Command::Draw(d) = command else { continue };
            let Some(mesh) = d.skin() else { continue };
            let root = mesh.model;
            let half = usize::from(d.device.viewport[0] != 0);
            let visible = &mut self.visible[half];
            if wounds.contains_key(&root) {
                let (view, parts) = bodies.entry(root).or_insert_with(|| (half, Vec::new()));
                for face in mesh.faces() {
                    let Some(triangle) = mesh.deformed_triangle(face, motion) else {
                        continue;
                    };
                    let triangle = triangle.map(|p| p * UNITS);
                    let Some(pose) = pose(triangle) else { continue };
                    let key = part(root, face);
                    if visible.insert(key, pose).is_none() && *view == half {
                        let vertices = triangle.map(|p| Vertex {
                            position: p.to_array(),
                            ..Vertex::zeroed()
                        });
                        parts.push(BodyPart {
                            key,
                            pose,
                            vertices,
                        });
                    }
                }
            } else if let Some(faces) = tracked.get(&root) {
                for &face in faces {
                    if let Some(triangle) = mesh.deformed_triangle(face, motion)
                        && let Some(pose) = pose(triangle.map(|p| p * UNITS))
                    {
                        visible.insert(part(root, face), pose);
                    }
                }
            }
        }
        for (root, (_, parts)) in bodies {
            for &position in &wounds[&root] {
                if let Some((key, local)) = blood.wound_body(&parts, position, None, s)
                    && self.dead.contains(&root)
                    && self.armed.remove(&root)
                {
                    blood.start_gush(root, key, local);
                }
            }
        }
    }

    pub fn emitters(&self, blood: &Blood) -> BTreeMap<Part, PartPose> {
        blood
            .wound_parts()
            .chain(blood.gush_parts())
            .filter_map(|key| {
                self.visible
                    .iter()
                    .find_map(|poses| poses.get(&key))
                    .map(|&pose| (key, pose))
            })
            .collect()
    }

    pub fn append(&self, blood: &Blood, half: usize, vertices: &mut Vec<Vertex>) {
        blood.append_attached(
            &View::default(),
            |key| {
                Some(Attachment {
                    pose: *self.visible[half].get(&key)?,
                    deformation: None,
                })
            },
            vertices,
        );
    }
}

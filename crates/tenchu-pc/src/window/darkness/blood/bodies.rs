use super::*;
use crate::visuals::{
    blood::{Attachment, BodyPart, Mark, PartPose, View},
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
            // One call to wound_body projects onto a single actor. Checking
            // the owner once avoids walking every old triangle each tick.
            blood.retain_body_marks(|mark| {
                matches!(mark.body_patches().next(), Some((Part::Actor{root,..}, _)) if present.contains(&root))
            });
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
        // Only live emitters need world poses on simulation ticks. The
        // renderer samples persistent marks on the displayed skin directly.
        for key in blood.wound_parts().chain(blood.gush_parts()) {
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
                if let Some((key, local)) = blood.wound_body(&parts, position, None, s, true)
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

    pub fn append(
        game: &Game,
        blood: &Blood,
        half: usize,
        motion: Option<&tenchu_rfd::Deformations>,
        vertices: &mut Vec<Vertex>,
    ) {
        // CPU previews have no prepared display mesh.
        let mut poses = BTreeMap::new();
        if blood.body_marks().next().is_some() {
            for command in &game.frame().commands {
                let Command::Draw(draw) = command else {
                    continue;
                };
                if usize::from(draw.device.viewport[0] != 0) != half {
                    continue;
                }
                let Some(mesh) = draw.skin() else { continue };
                for face in mesh.faces() {
                    if let Some(triangle) = mesh.deformed_triangle(face, motion)
                        && let Some(pose) = pose(triangle.map(|p| p * UNITS))
                    {
                        poses.insert(part(mesh.model, face), pose);
                    }
                }
            }
        }
        blood.append_attached(
            &View::default(),
            |key| {
                Some(Attachment {
                    pose: *poses.get(&key)?,
                    deformation: None,
                })
            },
            vertices,
        );
    }
}

// Hold the source Arcs so that rewind branches, evictions and same-tick
// changes cannot alias a previous mark with the same serial number.
#[derive(Default)]
pub(crate) struct BodyStains {
    marks: Vec<Arc<Mark>>,
    faces: BTreeMap<usize, BTreeMap<usize, usize>>,
    count: usize,
    amount: f32,
}

impl BodyStains {
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut gpu::Renderer,
        stains: &Stains,
        settings: &settings::Blood,
    ) {
        let amount = options(settings).amount;
        let active = stains.active(settings);
        let mut marks = stains.blood.body_marks().filter(|_| active);
        let mut clear = self.amount != amount
            || !self
                .marks
                .iter()
                .all(|old| marks.next().is_some_and(|mark| Arc::ptr_eq(old, mark)));
        let mut first = self.marks.len();
        if clear {
            self.marks.clear();
            self.faces.clear();
            self.count = 0;
            self.amount = amount;
            first = 0;
            if active {
                self.marks.extend(stains.blood.body_marks().cloned());
            }
        } else {
            self.marks.extend(marks.cloned());
            if first == self.marks.len() {
                return;
            }
        }
        for mark in &self.marks[first..] {
            for (part, _) in mark.body_patches() {
                if let Part::Actor { root, model, .. } = part {
                    self.faces
                        .entry(root)
                        .or_default()
                        .entry(model)
                        .or_insert_with(|| {
                            let index = self.count;
                            self.count += 1;
                            index
                        });
                }
            }
        }
        if renderer.prepare_stains(device, self.count) {
            first = 0;
            clear = true;
        }
        let vertices = self.marks[first..]
            .iter()
            .flat_map(|mark| mark.body_patches())
            .filter_map(|(part, vertices)| {
                let Part::Actor { root, model, .. } = part else {
                    return None;
                };
                let tile = self.faces[&root][&model];
                Some(vertices.iter().map(move |v| gpu::StainVertex {
                    tile,
                    position: [v.position[0], v.position[1]],
                    uv: [v.color[0], v.color[1]],
                    opacity: v.opacity * amount,
                }))
            })
            .flatten();
        renderer.paint_stains(device, queue, clear, vertices);
    }

    pub fn append_display(
        &self,
        game: &Game,
        half: usize,
        renderer: &mut gpu::Renderer,
        options: gpu::BloodOptions,
        particles: &mut Vec<Particle>,
    ) {
        if self.faces.is_empty() {
            return;
        }
        let mut requested = self.faces.clone();
        for command in &game.frame().commands {
            let Command::Draw(draw) = command else {
                continue;
            };
            if usize::from(draw.device.viewport[0] != 0) != half {
                continue;
            }
            let Some(skin) = draw.skin() else { continue };
            let Some(faces) = requested.get_mut(&skin.model) else {
                continue;
            };
            if faces.is_empty() {
                continue;
            }
            renderer.append_body_stains(draw, faces, options.pigment, particles);
        }
    }
}

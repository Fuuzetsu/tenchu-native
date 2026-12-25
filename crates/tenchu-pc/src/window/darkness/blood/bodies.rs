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
        hits: &[tenchu_rfd::Wound],
        motion: Option<&tenchu_rfd::Deformations>,
    ) {
        for half in &mut self.visible {
            half.clear();
        }
        let mut wounds = BTreeMap::<usize, Vec<Vec3>>::new();
        for wound in hits {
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
                for (face, triangle) in mesh.deformed_triangles(motion) {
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
        if !wounds.is_empty() {
            // Only live emitters need poses after the initial projection.
            // Avoid carrying a whole impact mesh through rewind snapshots.
            let live: BTreeSet<_> = blood.wound_parts().chain(blood.gush_parts()).collect();
            for half in &mut self.visible {
                half.retain(|key, _| live.contains(key));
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

// Hold the source Arcs so that rewind branches and same-tick changes
// cannot alias a previous hit with the same serial number.
struct Hit {
    mark: Arc<Mark>,
    page: Option<gpu::StainPage>,
}

#[derive(Default)]
pub(crate) struct BodyStains {
    hits: std::collections::VecDeque<Hit>,
    tiles: gpu::StainTiles,
    uses: Vec<usize>,
    free: Vec<usize>,
    amount: f32,
}

fn patches(mark: &Mark) -> impl Iterator<Item = (usize, usize, &[Vertex])> {
    mark.body_patches().filter_map(|(part, vertices)| {
        let Part::Actor { root, model, .. } = part else {
            return None;
        };
        Some((root, model, vertices))
    })
}

// blood_mask is zero beyond 0.82 + 0.045, even at the largest ripple.
// Bound the whole triangle in UV space, leaving room for rasterization.
fn covers_mask(triangle: &[Vertex; 3]) -> bool {
    use glam::Vec2;
    let [a, b, c] = triangle.map(|v| Vec2::new(v.color[0], v.color[1]));
    let nearest = Vec2::ZERO.clamp(a.min(b).min(c), a.max(b).max(c));
    nearest.length_squared() <= 0.875_f32.powi(2)
}

impl BodyStains {
    fn add(&mut self, mark: &Arc<Mark>) {
        for (root, face, _) in patches(mark) {
            let slot = self
                .tiles
                .entry(root)
                .or_default()
                .entry(face)
                .or_insert_with(|| {
                    self.free.pop().unwrap_or_else(|| {
                        self.uses.push(0);
                        self.uses.len() - 1
                    })
                });
            self.uses[*slot] += 1;
        }
        self.hits.push_back(Hit {
            mark: mark.clone(),
            page: None,
        });
    }

    // Reclaim only tiles no longer referenced by any retained hit. All
    // surviving GPU stamps can then be replayed in their original order.
    fn remove(&mut self, hit: Hit) {
        for (root, face, _) in patches(&hit.mark) {
            let faces = self.tiles.get_mut(&root).unwrap();
            let slot = faces[&face];
            self.uses[slot] -= 1;
            if self.uses[slot] == 0 {
                self.free.push(slot);
                faces.remove(&face);
                if faces.is_empty() {
                    self.tiles.remove(&root);
                }
            }
        }
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut gpu::Renderer,
        stains: &Stains,
        settings: &settings::Blood,
    ) {
        let amount = options(settings).amount;
        let mut marks = stains.blood.body_marks();
        let Some(front) = marks.next().filter(|_| stains.active(settings)) else {
            if !self.hits.is_empty() {
                *self = Self::default();
                renderer.prepare_stains(device, 0, &self.tiles);
            }
            return;
        };
        // Normal play appends to the history, possibly retiring its oldest
        // hits. A rewind or branch rebuilds tile order just like a fresh view.
        let start = self.hits.iter().position(|h| Arc::ptr_eq(&h.mark, front));
        let mut clear = start != Some(0);
        if let Some(offset) = start
            && self
                .hits
                .iter()
                .skip(offset + 1)
                .all(|h| marks.next().is_some_and(|m| Arc::ptr_eq(m, &h.mark)))
        {
            for _ in 0..offset {
                let old = self.hits.pop_front().unwrap();
                self.remove(old);
            }
        } else {
            *self = Self::default();
            marks = stains.blood.body_marks();
            clear = true;
        }
        let mut first = self.hits.len();
        for mark in marks {
            self.add(mark);
        }
        if !clear && first == self.hits.len() && self.amount == amount {
            return;
        }
        let count = self.uses.len() - self.free.len();
        let resized = renderer.prepare_stains(device, count, &self.tiles);
        if resized || self.amount != amount {
            self.amount = amount;
            clear = true;
            // Compact gaps when changing tile resolution.
            if !self.free.is_empty() {
                self.tiles.clear();
                self.free.clear();
                self.uses.clear();
                for old in std::mem::take(&mut self.hits) {
                    self.add(&old.mark);
                }
                renderer.prepare_stains(device, count, &self.tiles);
            }
            for hit in &mut self.hits {
                hit.page = None;
            }
        }
        if clear {
            first = 0;
        }
        for hit in self.hits.iter_mut().skip(first) {
            hit.page.get_or_insert_with(|| {
                let vertices = patches(&hit.mark).flat_map(|(root, face, vertices)| {
                    let tile = self.tiles[&root][&face];
                    vertices
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .filter(|triangle| covers_mask(triangle))
                        .flatten()
                        .map(move |v| gpu::StainVertex {
                            tile,
                            position: [v.position[0], v.position[1]],
                            uv: [v.color[0], v.color[1]],
                            opacity: v.opacity * amount,
                        })
                });
                renderer.stain_page(device, vertices)
            });
        }
        renderer.paint_stains(
            device,
            queue,
            clear,
            self.hits
                .iter()
                .skip(first)
                .filter_map(|hit| hit.page.as_ref()),
        );
        // Even unlimited blood history must not reserve unlimited GPU replay storage.
        let mut remaining = 64 << 20;
        for hit in self.hits.iter_mut().rev() {
            if let Some(page) = &hit.page {
                if page.bytes() > remaining {
                    hit.page = None;
                } else {
                    remaining -= page.bytes();
                }
            }
        }
    }
}

//! Optional subdivision is done once on bind positions. The live PS2
//! palette, bone transforms, visibility and additional shape draws remain
//! those of the selected model and camera.
use super::super::pack_motion;
use crate::{
    render_mesh::Vertex,
    visuals::{appearance::skin::Influence, refine, smooth},
};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use tenchu_assets::kurenai::skin::Point;
use tenchu_kurenai::skin::{Body, Material, Vertex as SkinVertex, triangle_indices};

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct Detail {
    pub heroes: bool,
    pub surfaces: u16,
    pub contours: u16,
    pub lighting: bool,
}

#[derive(Default)]
pub(super) struct Bodies {
    detail: Detail,
    models: HashMap<(u16, usize), Option<Surface>>,
}

impl Bodies {
    pub fn configure(&mut self, detail: Detail) {
        if self.detail != detail {
            self.models.clear();
            self.detail = detail;
        }
    }

    pub fn draw(
        &mut self,
        id: u16,
        body: Body<'_>,
        (owner, springs): (Option<usize>, &pack_motion::Frame),
        (paint, view, light): (
            &mut super::spray::Paint,
            &tenchu_kurenai::skin::ModelView,
            &tenchu_assets::kurenai::scenery::ModelLighting,
        ),
        emit: &mut impl FnMut(Material, [SkinVertex; 3]),
    ) -> bool {
        let adjustment = springs.surface(owner, id, body.bones);
        if !paint.active() && !adjustment.active() {
            return self.refined(id, &body, &adjustment, &mut |m, t, _| emit(m, t));
        }
        let mut paint_face = |mat, tri, bind: Option<[Vec3; 3]>| {
            emit(mat, tri);
            if paint.active()
                && let Some(bind) = bind
            {
                paint.project(view, light, mat, tri, bind);
            }
        };
        if !self.refined(id, &body, &adjustment, &mut paint_face) {
            if adjustment.active() {
                body.draw_adjusted(
                    |slot, p| {
                        let (position, normal) = adjustment.adjust(
                            slot,
                            influence(p),
                            p.position.into(),
                            p.normal.into(),
                        );
                        Point {
                            position: position.into(),
                            normal: normal.into(),
                            ..p
                        }
                    },
                    paint_face,
                );
            } else {
                body.draw(paint_face);
            }
        }
        true
    }

    fn refined(
        &mut self,
        id: u16,
        body: &Body<'_>,
        adjustment: &pack_motion::Surface<'_>,
        emit: &mut impl FnMut(Material, [SkinVertex; 3], Option<[Vec3; 3]>),
    ) -> bool {
        let mut detail = self.detail;
        if detail.heroes && id < 10 {
            detail.surfaces = 2;
        }
        if body.lod >= 2 || (detail.surfaces == 0 && detail.contours == 0 && !detail.lighting) {
            return false;
        }
        let mesh = self
            .models
            .entry((id, body.lod))
            .or_insert_with(|| Surface::new(body, detail));
        let Some(mesh) = mesh else { return false };
        for (batch, vertices) in &mesh.faces {
            emit(
                body.material(*batch),
                vertices.map(|mut v| {
                    if adjustment.active() {
                        (v.position, v.normal) = adjustment.adjust(
                            body.mesh[*batch].texture,
                            v.skin,
                            v.position,
                            v.normal,
                        );
                    }
                    v.pose(body.bones)
                }),
                Some(vertices.map(|v| v.position)),
            );
        }
        true
    }
}

#[derive(Clone, Copy)]
struct Corner {
    position: Vec3,
    normal: Vec3,
    uv: [f32; 2],
    skin: Influence,
}

impl Corner {
    fn pose(self, bones: &[Mat4]) -> SkinVertex {
        let mut position = Vec3::ZERO;
        let mut normal = Vec3::ZERO;
        for (index, weight) in self.skin.joints.into_iter().zip(self.skin.weights) {
            if weight != 0. {
                let bone = bones[usize::from(index)];
                position += bone.transform_point3(self.position) * weight;
                normal += bone.transform_vector3(self.normal) * weight;
            }
        }
        SkinVertex {
            position,
            normal: normal.normalize_or_zero(),
            uv: self.uv,
            color: [1.; 4],
            w: 1.,
            screen: None,
        }
    }
}

fn influence(p: Point) -> Influence {
    Influence {
        joints: [p.bones[0], p.bones[1], 0, 0],
        weights: [
            f32::from(p.weights[0]) / 4096.,
            f32::from(p.weights[1]) / 4096.,
            0.,
            0.,
        ],
    }
}

struct Surface {
    faces: Vec<(usize, [Corner; 3])>,
}

impl Surface {
    fn new(body: &Body<'_>, detail: Detail) -> Option<Self> {
        let mut vertices = Vec::new();
        let mut skin = Vec::new();
        for (i, batch) in body.mesh.iter().enumerate() {
            if batch.colors.is_some() || batch.scissor {
                return None;
            }
            for indices in triangle_indices(batch) {
                for j in indices {
                    let c = batch.corners[j];
                    let p = batch.points[usize::from(c.index)];
                    let [a, b] = p.weights;
                    if a < 0 || b < 0 || i32::from(a) + i32::from(b) != 4096 {
                        return None;
                    }
                    skin.push(influence(p));
                    vertices.push(Vertex {
                        position: p.position,
                        uv: c.uv,
                        normal: p.normal,
                        material: i as u32,
                        page: 0,
                        palette: 0,
                        flags: 0,
                        color: [1.; 3],
                        opacity: 1.,
                    });
                }
            }
        }
        if vertices.is_empty() {
            return None;
        }
        if detail.lighting || detail.surfaces > 0 {
            smooth_normals(&mut vertices, &skin);
        }
        if detail.surfaces > 0 {
            // The PS2 strips mix both windings. Carry the authored normal in
            // the linearly interpolated RGB channels of this uncolored mesh.
            for v in &mut vertices {
                v.color = v.normal;
            }
            let mut budget = 256_000;
            refine::prepare_skinned(
                &mut vertices,
                detail.surfaces,
                0.0025,
                &mut budget,
                &mut skin,
            );
            for v in &mut vertices {
                v.normal = v.color;
            }
        } else if detail.contours > 0 {
            smooth::prepare_skinned(&mut vertices, false, detail.contours, &mut skin);
        }
        let faces = vertices
            .as_chunks::<3>()
            .0
            .iter()
            .zip(skin.as_chunks::<3>().0)
            .map(|(face, skin)| {
                (
                    face[0].material as usize,
                    std::array::from_fn(|i| Corner {
                        position: face[i].position.into(),
                        normal: face[i].normal.into(),
                        uv: face[i].uv,
                        skin: skin[i],
                    }),
                )
            })
            .collect();
        Some(Self { faces })
    }
}

fn smooth_normals(vertices: &mut [Vertex], skin: &[Influence]) {
    let mut groups = HashMap::new();
    for (v, influence) in vertices.iter().zip(skin) {
        let key = (v.position.map(f32::to_bits), influence.key());
        groups
            .entry(key)
            .or_insert_with(Vec::new)
            .push(Vec3::from(v.normal));
    }
    for (v, influence) in vertices.iter_mut().zip(skin) {
        let n = Vec3::from(v.normal);
        let group = &groups[&(v.position.map(f32::to_bits), influence.key())];
        let sum = group
            .iter()
            .filter(|other| n.dot(**other) > 0.65)
            .sum::<Vec3>();
        v.normal = sum.try_normalize().unwrap_or(n).to_array();
    }
}

//! Optional stains on the skinned body. Resolve the wound once in the
//! victim's pose, and keep only the corresponding point in bind space.
//! The cameras can choose different skin levels and refine either one.
use super::{
    super::geometry::{Mesh, Vertex},
    Settings, UNITS, World,
};
use crate::{settings::blood_palette, visuals::surfaces, window::kurenai::wardrobe::Wardrobe};
use glam::{Mat3, Vec3};
use std::collections::{BTreeMap, VecDeque};
use tenchu_assets::kurenai::{scenery::ModelLighting, skin::Skin};
use tenchu_kurenai::{motion::Model, player::Actor, skin};

#[derive(serde::Serialize, serde::Deserialize)]
struct Mark {
    owner: usize,
    definition: u16,
    archive: u16,
    center: Vec3,
    normal: Vec3,
    radius: f32,
    field: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Marks(VecDeque<Mark>);

fn archive(w: &World, victim: &Actor) -> u16 {
    if let Some(partner) = &w.partner
        && partner.player.actor.id == victim.actor.id
    {
        partner.archive()
    } else {
        w.display.archive(victim.actor.model_resource)
    }
}

fn bind_point([a, b, c]: [Vec3; 3], [p, q, r]: [Vec3; 3], contact: Vec3) -> Option<(Vec3, Vec3)> {
    let (u, v) = (b - a, c - a);
    let n = u.cross(v);
    let normal = (q - p).cross(r - p).try_normalize()?;
    if n.length_squared() < 1e-7 {
        return None;
    }
    // Use the two edge coordinates even when the three vertices are
    // controlled by different pairs of bones.
    let d = n / n.length_squared();
    let uv = contact - a;
    Some((
        p + (q - p) * uv.cross(v).dot(d) + (r - p) * u.cross(uv).dot(d),
        normal,
    ))
}

fn locate(skin: &Skin, model: &Model, point: Vec3, direction: Vec3) -> Option<(Vec3, Vec3)> {
    // Match the shared body wound's approach segment and nearest-surface
    // fallback. JP hit positions often lie inside the body at joint 8.
    let start = point + direction * (2000. / UNITS);
    let end = point - direction * (600. / UNITS);
    let mut best = None;
    let mut score = f32::INFINITY;
    skin::draw_with_body(
        skin,
        model,
        model.position,
        450.,
        Default::default(),
        |body, _| {
            body.draw(|_, tri, bind| {
                let Some(bind) = bind else { return };
                let face = tri.map(|v| v.position);
                let (candidate, contact) =
                    if let Some(hit) = surfaces::intersect_points(face, start, end, 0) {
                        (hit.fraction - 1., hit.position)
                    } else if score >= 0. {
                        let p = surfaces::closest_point(face, point);
                        (p.distance_squared(point), p)
                    } else {
                        return;
                    };
                if candidate < score
                    && contact.distance_squared(point) <= (1200. / UNITS).powi(2)
                    && let Some(hit) = bind_point(face, bind, contact)
                {
                    best = Some(hit);
                    score = candidate;
                }
            });
            true
        },
        |_, _| {},
    );
    best
}

impl Marks {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn hit(
        &mut self,
        w: &World,
        s: &Settings,
        wardrobe: &Wardrobe,
        victim: &Actor,
        point: Vec3,
        yaw: f32,
    ) {
        let Some(skin) = wardrobe
            .skin(victim.actor.id)
            .or_else(|| w.display.skins.get(&archive(w, victim)))
        else {
            return;
        };
        let (sin, cos) = yaw.sin_cos();
        let Some((center, normal)) = locate(skin, &victim.model, point, Vec3::new(sin, 0., cos))
        else {
            return;
        };
        let owner = victim.actor.id;
        let radius = (120. + f32::from(s.amount.min(200)) * 0.8) / UNITS;
        // Repeated hits on the same contact freshen it, even with an
        // unlimited history and a long-running invulnerability session.
        self.0
            .retain(|mark| mark.owner != owner || mark.center.distance_squared(center) > 1.);
        self.0.push_back(Mark {
            owner,
            definition: victim.actor.definition,
            archive: skin.resource,
            center,
            normal,
            radius,
            field: w.mission.particles.stage.weather_fields(),
        });
    }

    pub fn retain(
        &mut self,
        w: &World,
        actors: &BTreeMap<usize, &Actor>,
        s: &Settings,
        wardrobe: &Wardrobe,
    ) {
        self.0.retain(|m| {
            actors.get(&m.owner).is_some_and(|unit| {
                unit.actor.definition == m.definition
                    && wardrobe
                        .skin(m.owner)
                        .map_or_else(|| archive(w, unit), |skin| skin.resource)
                        == m.archive
            })
        });
        let limit = s.mark_limit().min(if s.memory_mib == 0 {
            usize::MAX
        } else {
            (u64::from(s.memory_mib) * 1024 * 1024 / size_of::<Mark>() as u64) as usize
        });
        self.0.drain(..self.0.len().saturating_sub(limit));
    }
}

struct Stamp {
    center: Vec3,
    radius: f32,
    axes: Mat3,
}

/// Transient scratch for one body's visible geometry. The stain reuses
/// the exact same GS positions so no depth lift or extra occluder is needed.
#[derive(Default)]
pub(crate) struct Paint {
    stamps: Vec<Stamp>,
    vertices: Vec<Vertex>,
    tint: Vec3,
}

impl Paint {
    pub fn prepare(
        &mut self,
        marks: Option<&Marks>,
        owner: Option<usize>,
        archive: u16,
        s: &Settings,
    ) {
        self.stamps.clear();
        self.vertices.clear();
        let Some((marks, owner)) = marks.zip(owner) else {
            return;
        };
        let [r, g, b, mode] = blood_palette::uniform(s, [64. / 255., 0., 0.]);
        self.tint = if mode == 0. {
            Vec3::new(0.38, 0.008, 0.016)
        } else {
            Vec3::new(r, g, b)
        };
        for m in marks
            .0
            .iter()
            .filter(|m| m.owner == owner && m.archive == archive)
        {
            let n = m.normal;
            let t = n.any_orthonormal_vector();
            let angle = (m.field % 1024) as f32 * (std::f32::consts::TAU / 1024.);
            let axes = Mat3::from_rotation_z(angle) * Mat3::from_cols(t, n.cross(t), n).transpose();
            self.stamps.push(Stamp {
                center: m.center,
                radius: m.radius,
                axes: axes / m.radius,
            });
        }
    }

    pub fn active(&self) -> bool {
        !self.stamps.is_empty()
    }

    pub fn project(
        &mut self,
        view: &skin::ModelView,
        light: &ModelLighting,
        mat: skin::Material,
        tri: [skin::Vertex; 3],
        bind: [Vec3; 3],
    ) {
        let [a, b, c] = bind;
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        for stamp in &self.stamps {
            let nearest = stamp.center.clamp(lo, hi);
            if nearest.distance_squared(stamp.center) > 2. * stamp.radius.powi(2) {
                continue;
            }
            let local = bind.map(|p| stamp.axes * (p - stamp.center));
            let [a, b, c] = local;
            if a.min(b).min(c).max_element() > 1. || a.max(b).max(c).min_element() < -1. {
                continue;
            }
            let Some(packet) = view.packet(mat, &tri) else {
                return;
            };
            for ((v, p), delta) in tri.into_iter().zip(packet).zip(local) {
                let [r, g, b, _] = if mat.lit { v.lit_color(light) } else { v.color };
                self.vertices.push(Vertex::wound(
                    [p.x, p.y, p.z * view.depth_scale, -p.w],
                    delta,
                    self.tint * Vec3::new(r, g, b),
                ));
            }
        }
    }

    pub fn submit(&self, mesh: &mut Mesh) {
        mesh.wounds(&self.vertices);
    }
}

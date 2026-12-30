//! Background object collision, including VU0's two projections per face.
use crate::math::normalized;
use glam::Vec3;
use tenchu_assets::kurenai::collision::{Face, Group, Sphere};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contact {
    pub position: Vec3,
    pub distance: f32,
    pub group: usize,
    pub face: usize,
}

impl Contact {
    pub fn surface<'a>(&self, groups: &'a [Group]) -> &'a Face {
        &groups[self.group].faces[self.face]
    }

    /// HitInfoSetingService recomputes the result normal with reversed winding.
    pub fn normal(&self, groups: &[Group]) -> Vec3 {
        let [a, b, c] = self.surface(groups).vertices.map(Vec3::from);
        normalized((c - a).cross(b - a))
    }
}

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Hits {
    pub groups: usize,
    pub line: Option<Contact>,
    pub near: Option<Contact>,
    pub contacts: Vec<Contact>,
}

impl Hits {
    pub fn count(&self) -> usize {
        self.groups + usize::from(!self.contacts.is_empty())
    }
}

pub fn player_hit_point(stage: &crate::Stage, position: Vec3, height: f32) -> Option<f32> {
    let query = Query {
        mask: 0x20000,
        exclude: 0,
        player: false,
    };
    let hits = query.search(&stage.groups, position, Vec3::Y * height, Search::Line);
    if let Some(contact) = hits.line {
        return Some(position.y - contact.position.y);
    }
    let ground = crate::ground::Ground::new(stage).height(position);
    (ground.y < position.y + height).then_some(position.y - ground.y)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Search {
    Line,
    Eyes,
    Nearest { radius: f32 },
    Many { radius: f32, capacity: usize },
}

#[derive(Clone, Copy, Debug)]
pub struct Query {
    pub mask: u32,
    pub exclude: u32,
    pub player: bool,
}

fn overlaps(group: &Group, low: Vec3, high: Vec3) -> bool {
    group.flags & 0x10 == 0
        && Vec3::from(group.minimum).cmple(high).all()
        && Vec3::from(group.maximum).cmpge(low).all()
}

fn in_sphere(origin: Vec3, direction: Vec3, sphere: Sphere) -> bool {
    let center = Vec3::from(sphere.center);
    let projection = direction.dot(center - origin);
    (direction * projection + origin).distance(center) <= sphere.radius
}

fn inside(face: &Face, point: Vec3, margin: f32) -> bool {
    let [a, b, c] = face.vertices.map(Vec3::from);
    let normal = Vec3::from(face.normal);
    [(a, b), (b, c), (c, a)].into_iter().all(|(start, end)| {
        let v = (end - start).cross(point - start) * normal;
        v.x + (v.z + v.y) - margin > 0.0
    })
}

fn closer(current: &mut Option<Contact>, candidate: Contact) {
    if current.is_none_or(|c| candidate.distance < c.distance) {
        *current = Some(candidate);
    }
}

fn merge(current: &mut Option<Contact>, candidate: Option<Contact>) {
    // The first face wins ties within a group, the last group wins across groups.
    if let Some(hit) = candidate
        && current.is_none_or(|c| hit.distance <= c.distance)
    {
        *current = Some(hit);
    }
}

impl Query {
    pub fn search(&self, groups: &[Group], origin: Vec3, delta: Vec3, search: Search) -> Hits {
        let length = delta.length();
        let direction = normalized(delta);
        let mut hits = Hits::default();
        let radius = match search {
            Search::Line | Search::Eyes => 0.0,
            Search::Nearest { radius } | Search::Many { radius, .. } => radius,
        };
        let low = origin.min(origin + delta) - Vec3::splat(radius);
        let high = origin.max(origin + delta) + Vec3::splat(radius);
        let margin = if self.player && search != Search::Eyes {
            -1.0
        } else {
            -800.0
        };
        for (group_index, group) in groups.iter().enumerate() {
            if !overlaps(group, low, high)
                || (matches!(search, Search::Line | Search::Eyes)
                    && !in_sphere(origin, direction, group.sphere))
            {
                continue;
            }
            let mut line = None;
            let mut near = None;
            for (index, face) in group.faces.iter().enumerate() {
                if face.flags & self.mask == 0
                    || face.flags & self.exclude != 0
                    || !in_sphere(origin, direction, face.sphere)
                {
                    continue;
                }
                let normal = Vec3::from(face.normal);
                let dot = normal.dot(direction);
                if dot > f32::from_bits(0x3f800001) {
                    continue;
                }
                let start = origin - normal;
                if (Vec3::from(face.vertices[0]) - start).dot(normal) < -0.001 {
                    continue;
                }
                let plane = normal.dot(start) + face.plane_offset;
                let projection = |axis: Vec3, divisor: f32| {
                    if divisor == 0.0 {
                        return None;
                    }
                    let distance = -(plane / divisor);
                    if distance <= 0.0 || distance > length {
                        return None;
                    }
                    let position = axis * distance + start;
                    inside(face, position, margin).then_some(Contact {
                        position,
                        distance,
                        group: group_index,
                        face: index,
                    })
                };
                if let Some(contact) = projection(direction, dot) {
                    closer(&mut line, contact);
                    if search == Search::Eyes {
                        break;
                    }
                }
                match search {
                    Search::Nearest { .. } => {
                        if let Some(contact) = projection(normal, face.normal_squared) {
                            closer(&mut near, contact);
                        }
                    }
                    Search::Many { capacity, .. } if hits.contacts.len() < capacity => {
                        if let Some(contact) = projection(normal, face.normal_squared) {
                            hits.contacts.push(contact);
                        }
                    }
                    _ => {}
                }
            }
            if line.is_some() || near.is_some() {
                hits.groups += 1;
                if search == Search::Eyes {
                    hits.line = line;
                } else {
                    merge(&mut hits.line, line);
                    merge(&mut hits.near, near);
                }
            }
        }
        hits
    }

    /// BOH_CheckBallMove mutates the center and both extents after each correction.
    /// Its motion argument is unused. The last group supplies the returned face.
    pub fn ball(
        &self,
        groups: &[Group],
        position: &mut Vec3,
        height: f32,
        radius: f32,
    ) -> Option<Contact> {
        let mut low = *position + Vec3::splat(-height - radius);
        let mut high = *position + Vec3::splat(height + radius);
        let mut last = None;
        for (group_index, group) in groups.iter().enumerate() {
            if !overlaps(group, low, high) {
                continue;
            }
            for (index, face) in group.faces.iter().enumerate() {
                if face.flags & self.mask == 0 || face.flags & self.exclude != 0 {
                    continue;
                }
                let [a, b, c] = face.vertices.map(Vec3::from);
                if !a.max(b).max(c).cmpgt(low).all() || !a.min(b).min(c).cmplt(high).all() {
                    continue;
                }
                let normal = Vec3::from(face.normal);
                let start = *position - normal;
                if (a - start).dot(normal) < -0.001 {
                    continue;
                }
                let divisor = normal.dot(normal);
                let distance = if divisor == 0.0 {
                    -1.0
                } else {
                    -((-normal.dot(a) + normal.dot(start)) / divisor)
                };
                if distance < radius && inside(face, normal * distance + start, -800.0) {
                    let correction = normal * -(radius - distance);
                    *position += correction;
                    low += correction;
                    high += correction;
                    last = Some(Contact {
                        position: *position,
                        distance,
                        group: group_index,
                        face: index,
                    });
                }
            }
        }
        last
    }
}

pub fn enemy_eyes(
    stage: &crate::Stage,
    origin: Vec3,
    direction: Vec3,
    mask: u32,
    exclude: u32,
) -> bool {
    eye_terrain(stage, origin, direction).is_none()
        && Query {
            mask,
            exclude,
            player: false,
        }
        .search(&stage.groups, origin, direction, Search::Eyes)
        .line
        .is_none()
}
fn eye_terrain(stage: &crate::Stage, origin: Vec3, direction: Vec3) -> Option<Vec3> {
    let ground = crate::ground::Ground::new(stage);
    let spacing = ground.grid_size();
    let count = (direction.length() / spacing) as i32;
    let step = normalized(direction) * spacing;
    let mut probe = origin + step;
    for _ in 0..count {
        let Some(cell) = ground.quad(probe) else {
            return Some(probe);
        };
        if cell.vertices.iter().any(|corner| corner.y < probe.y) {
            return Some(probe);
        }
        probe += step;
    }
    None
}

/// Clip a diagnostic sight ray at the closest blocking object or terrain sample.
/// The actual eyes check only asks whether any object is in the way.
pub fn sight_limit(stage: &crate::Stage, origin: Vec3, direction: Vec3) -> Vec3 {
    let end = eye_terrain(stage, origin, direction).unwrap_or(origin + direction);
    Query {
        mask: !0x10,
        exclude: 0x4010,
        player: false,
    }
    .search(&stage.groups, origin, direction, Search::Line)
    .line
    .filter(|hit| hit.distance < origin.distance(end))
    .map_or(end, |hit| hit.position)
}

#[cfg(test)]
mod tests;

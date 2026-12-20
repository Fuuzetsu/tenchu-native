use super::{Bounds, Group, Hit, Scene, Vec3, Vector, normalize, plane_side, xyz};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Search {
    Both,
    Nearest,
    First,
    Collect,
}

pub(super) struct Trace {
    pub origin: Vec3,
    pub delta: Vec3,
    pub mask: u32,
    pub exclude: u32,
    pub mode: Search,
    pub strict: bool,
    pub radius: f32,
    pub capacity: usize,
}

#[derive(Default)]
pub(super) struct Contacts<'a> {
    pub count: u32,
    pub line: Option<Hit<'a>>,
    pub normal: Option<Hit<'a>>,
    pub list: Vec<Hit<'a>>,
}

struct Ray<'a> {
    trace: &'a Trace,
    direction: Vec3,
    length: f32,
    bounds: Bounds,
}

impl Scene {
    pub(super) fn trace(&self, trace: &Trace, projection_w: &mut f32) -> Contacts<'_> {
        let end = trace.origin + trace.delta;
        let padding = if matches!(trace.mode, Search::Both | Search::Collect) {
            Vec3::splat(trace.radius)
        } else {
            Vec3::ZERO
        };
        let ray = Ray {
            trace,
            direction: normalize(trace.delta),
            length: trace.delta.length(),
            bounds: Bounds {
                min: trace.origin.min(end) - padding,
                max: trace.origin.max(end) + padding,
            },
        };
        let mut contacts = Contacts::default();
        if let Some(tree) = &self.tree {
            tree.walk(ray.bounds, &mut |indices, right| {
                let strict = trace.strict && !(right && trace.mode == Search::Collect);
                for &id in indices {
                    if ray.group(&self.groups[id], strict, &mut contacts, projection_w)
                        && trace.mode == Search::First
                    {
                        return true;
                    }
                }
                false
            });
        } else {
            // On flat stages even a first-hit query continues into later groups.
            for group in &self.groups {
                ray.group(group, trace.strict, &mut contacts, projection_w);
            }
        }
        if !contacts.list.is_empty() {
            contacts.count += 1;
        }
        contacts
    }
}

impl Ray<'_> {
    fn misses(&self, sphere: Vector) -> bool {
        let origin = self.trace.origin;
        let center = xyz(sphere);
        let offset = self.direction.dot(center - origin);
        let closest = self.direction * offset + origin;
        (closest - center).length() > sphere[3]
    }

    fn group<'a>(
        &self,
        group: &'a Group,
        strict: bool,
        best: &mut Contacts<'a>,
        projection_w: &mut f32,
    ) -> bool {
        let trace = self.trace;
        if group.disabled || !group.bounds.overlaps(self.bounds) {
            return false;
        }
        let project = matches!(trace.mode, Search::Both | Search::Collect);
        if !project && self.misses(group.sphere) {
            return false;
        }
        let threshold = if strict { -1.0 } else { -800.0 };
        let mut line: Option<Hit> = None;
        let mut normal: Option<Hit> = None;
        for (index, triangle) in group.triangles.iter().enumerate() {
            // A zero material stalls the pointer in these two loops.
            if project && triangle.a[3] == 0.0 {
                break;
            }
            let flags = triangle.flags();
            if flags & trace.mask == 0 || flags & trace.exclude != 0 || self.misses(triangle.sphere)
            {
                continue;
            }
            let n = xyz(triangle.normal);
            let facing = n.dot(self.direction);
            if !(facing <= 1.0 || facing.to_bits() == 0x3f800001) {
                continue;
            }
            let start = trace.origin - n;
            if plane_side(start, xyz(triangle.a), n) == 16 {
                continue;
            }

            let numerator = n.dot(start) + triangle.b[3];
            *projection_w += triangle.normal[3];
            let candidate = |distance: f32, dir: Vec3| {
                if !(distance > 0.0 && distance <= self.length) {
                    return None;
                }
                let p = dir * distance + start;
                if !triangle.contains(p, threshold) {
                    return None;
                }
                Some(Hit {
                    triangle,
                    point: p.extend(*projection_w).to_array(),
                    distance,
                    index,
                    offset: group.offset + (index as u32 + 1) * 80,
                })
            };
            if facing != 0.0
                && let Some(hit) = candidate(-(numerator / facing), self.direction)
                && line.is_none_or(|old| hit.distance < old.distance)
            {
                line = Some(hit);
                if trace.mode == Search::First {
                    break;
                }
            }
            if project && let Some(hit) = candidate(-(numerator / triangle.c[3]), n) {
                if trace.mode == Search::Collect {
                    if best.list.len() < trace.capacity {
                        best.list.push(hit);
                    }
                } else if normal.is_none_or(|old| hit.distance < old.distance) {
                    normal = Some(hit);
                }
            }
        }
        if line.is_none() && normal.is_none() {
            return false;
        }
        // Equal distances favor the earlier face within the group and
        // the later group when merging candidates.
        if let Some(hit) = line
            && (trace.mode == Search::First
                || best.line.is_none_or(|old| hit.distance <= old.distance))
        {
            best.line = Some(hit);
        }
        if let Some(hit) = normal
            && best.normal.is_none_or(|old| hit.distance <= old.distance)
        {
            best.normal = Some(hit);
        }
        best.count += 1;
        true
    }
}

impl super::Stage {
    pub(crate) fn segment(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        mask: u32,
        radius: f32,
    ) -> Option<(Vector, u32)> {
        self.segment_hit(origin, delta, mask, radius)
            .map(|hit| (hit.point, hit.index as u32))
    }

    pub(crate) fn shard_wall(&mut self, origin: Vec3, delta: Vec3) -> Option<([f32; 4], u32)> {
        self.segment_hit(origin, delta, 0x40000, 30.).map(|hit| {
            let normal = hit.triangle.face_normal();
            (
                [normal.x, normal.z, hit.point[0], hit.point[2]],
                hit.index as u32,
            )
        })
    }
    pub(crate) fn joint_wall(&mut self, p: Vec3, delta: Vec3) -> Option<(Vec3, u32)> {
        self.segment_hit(p, delta, 0x40000, 30.)
            .map(|hit| (hit.triangle.face_normal(), hit.index as u32))
    }

    fn segment_hit(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        mask: u32,
        radius: f32,
    ) -> Option<Hit<'_>> {
        let trace = Trace {
            origin,
            delta,
            mask,
            exclude: 0,
            mode: Search::Both,
            strict: false,
            radius,
            capacity: 0,
        };
        self.scene.trace(&trace, &mut self.projection_w).line
    }

    pub(crate) fn shot_hit(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        radius: f32,
        mask: u32,
        exclude: u32,
    ) -> Option<Vec3> {
        let query = Trace {
            origin,
            delta,
            radius,
            mask,
            exclude,
            mode: Search::Nearest,
            strict: false,
            capacity: 0,
        };
        self.scene
            .trace(&query, &mut self.projection_w)
            .line
            .map(|hit| xyz(hit.point))
    }

    pub(crate) fn spray_wall(&mut self, p: Vec3, delta: Vec3) -> Option<(Vector, Vec3)> {
        let query = Trace {
            origin: p,
            delta,
            mask: 0x40000,
            exclude: 0x200050,
            mode: Search::Nearest,
            strict: false,
            radius: 40.,
            capacity: 0,
        };
        self.scene
            .trace(&query, &mut self.projection_w)
            .line
            .map(|hit| (hit.point, hit.triangle.face_normal()))
    }

    pub(crate) fn capture_floor(&mut self, origin: Vec3) -> Option<(f32, u32)> {
        self.vertical(origin, 15., 0., true)
            .line
            .map(|hit| (hit.point[1], hit.index as u32))
    }

    pub(super) fn vertical(
        &mut self,
        origin: Vec3,
        dy: f32,
        radius: f32,
        strict: bool,
    ) -> Contacts<'_> {
        self.vertical_mask(origin, dy, radius, strict, 0x20000)
    }

    pub(super) fn vertical_mask(
        &mut self,
        origin: Vec3,
        dy: f32,
        radius: f32,
        strict: bool,
        mask: u32,
    ) -> Contacts<'_> {
        let query = Trace {
            origin,
            delta: Vec3::new(0., dy, 0.),
            mask,
            exclude: 0,
            mode: Search::Both,
            strict,
            radius,
            capacity: 0,
        };
        self.scene.trace(&query, &mut self.projection_w)
    }

    pub(crate) fn effect_clearance(
        &mut self,
        terrain: &crate::terrain::Terrain,
        p: Vec3,
        radius: f32,
    ) -> (f32, Option<u32>) {
        let hits = self.vertical(p, -p.y, radius, false);
        let y = if hits.count != 0 {
            10.
        } else {
            terrain.height(p, false).0
        };
        (y, hits.line.map(|h| h.index as u32))
    }

    fn item_floor(&mut self, origin: Vec3, radius: f32, drop: f32, mask: u32) -> Option<Hit<'_>> {
        let query = Trace {
            origin,
            delta: Vec3::new(0., drop, 0.),
            mask,
            exclude: 0,
            mode: Search::Nearest,
            strict: false,
            radius,
            capacity: 0,
        };
        self.scene.trace(&query, &mut self.projection_w).line
    }

    pub(crate) fn enemy_floor(&mut self, origin: Vec3) -> Option<f32> {
        self.item_floor(origin, 0., 1150., 0x20000)
            .map(|hit| hit.point[1])
    }

    pub(crate) fn placement_floor(&mut self, origin: Vec3, radius: f32) -> Option<(f32, u32)> {
        let hit = self.item_floor(origin, radius, 1000., 0x60000)?;
        Some((hit.point[1], hit.triangle.flags()))
    }

    pub(crate) fn item_ground(&mut self, origin: Vec3, radius: f32) -> Option<(Vec3, [Vec3; 3])> {
        let hit = self.item_floor(origin, radius, 300., 0x20000)?;
        let t = hit.triangle;
        Some((xyz(hit.point), [t.a, t.b, t.c].map(xyz)))
    }

    pub(crate) fn effect_ground(
        &mut self,
        terrain: &crate::terrain::Terrain,
        p: Vec3,
    ) -> (f32, Vec3, Option<u32>, bool) {
        let hits = self.vertical(p, 5., 1., false);
        if let Some(hit) = hits.line {
            (
                hit.point[1],
                xyz(hit.triangle.normal),
                Some(hit.index as u32),
                true,
            )
        } else if hits.count != 0 {
            (0., Vec3::ZERO, None, true)
        } else {
            let height = terrain.height(p, false).0;
            (height, terrain.normal_at(p), None, height <= p.y + 5.)
        }
    }

    pub(crate) fn mist_height(
        &mut self,
        terrain: &crate::terrain::Terrain,
        p: Vec3,
        castle: bool,
    ) -> (f32, Option<u32>) {
        if !castle {
            return self.effect_clearance(terrain, p, 1.);
        }
        self.effect_floor(terrain, p)
    }

    pub(crate) fn effect_floor(
        &mut self,
        terrain: &crate::terrain::Terrain,
        p: Vec3,
    ) -> (f32, Option<u32>) {
        let hits = self.vertical(p, 0. - p.y, 1., false);
        let y = if hits.count == 0 {
            terrain.height(p, false).0
        } else {
            hits.line.map_or(0., |h| h.point[1])
        };
        (y, hits.line.map(|h| h.index as u32))
    }

    pub(crate) fn model_floor(
        &mut self,
        terrain: &crate::terrain::Terrain,
        point: Vec3,
        offset: f32,
    ) -> (f32, Option<u32>) {
        let query = Trace {
            origin: point - Vec3::Y * offset,
            delta: Vec3::new(0., 0. - point.y + 10., 0.),
            mask: 0x20000,
            exclude: 0,
            mode: Search::Both,
            strict: false,
            radius: 0.,
            capacity: 0,
        };
        let hits = self.scene.trace(&query, &mut self.projection_w);
        if let Some(hit) = hits.line {
            return (hit.point[1], Some(hit.index as u32));
        }
        if hits.count != 0 {
            return (0., None);
        }
        let height = terrain.height(point, false).0;
        (
            if height >= point.y && height <= 0. {
                height
            } else {
                10.
            },
            None,
        )
    }
}

//! Original group-3 character shadow requests. Sides and caps modify an
//! accumulation buffer in order against the already rendered scene depth.
use crate::{
    math::sin_cos_degrees,
    motion::{Model, product, transform},
    projection::Projection,
};
use glam::{Mat4, Vec3, Vec4};
use tenchu_assets::kurenai::skin::{Geometry, Shadow, Skin};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Operation {
    Add,
    Subtract,
}

type Point = Option<Vec3>;
type Edge = [Point; 2];
type Triangle = [Vec3; 3];

fn winding([a, b, c]: Triangle) -> i32 {
    let d = (b - a) * 16.;
    let e = (c - b) * 16.;
    d.x as i32 * e.y as i32 - d.y as i32 * e.x as i32
}

fn cap(points: &[Edge], face: [usize; 3], end: usize) -> Option<Triangle> {
    let [a, b, c] = face.map(|i| points[i][end]);
    Some([a?, b?, c?])
}

struct Volume<'a> {
    upper: Projection,
    lower: Projection,
    emit: &'a mut dyn FnMut(Operation, Triangle),
}

impl Volume<'_> {
    fn edge(&self, mut p: Vec3) -> Edge {
        // SHADOW_CALC limits transformed Y using vf13.y.
        p.y = p.y.min(-2.);
        [self.upper, self.lower].map(|view| {
            view.project(p).map(|q| {
                Vec3::new(
                    (q.x * 16.).trunc() / 16.,
                    (q.y * 16.).trunc() / 16.,
                    q.z.trunc(),
                )
            })
        })
    }

    fn side(&mut self, position: &[Edge], a: usize, b: usize, op: Operation) {
        let [Some(x), Some(z)] = position[a] else {
            return;
        };
        let [Some(y), Some(w)] = position[b] else {
            return;
        };
        let area = winding([x, y, z]);
        if (op == Operation::Add && area > 0) || (op == Operation::Subtract && area < 0) {
            (self.emit)(op, [x, y, z]);
            (self.emit)(op, [z, y, w]);
        }
    }

    fn model(&mut self, model: &Model, shadow: &Shadow) {
        let mut current = None;
        let mut matrix = Mat4::IDENTITY;
        let mut points = Vec::with_capacity(shadow.vertices.len());
        for v in &shadow.vertices {
            // A high bone number deliberately retains the preceding matrix.
            if current != Some(v.bone) && v.bone < 30 {
                matrix = model.bone(v.bone as usize);
                current = Some(v.bone);
            }
            let pos = transform(matrix, Vec3::from(v.position).extend(1.));
            points.push(self.edge(pos.truncate()));
        }
        for indices in &shadow.faces {
            let face = indices.map(usize::from);
            let Some(lower) = cap(&points, face, 1) else {
                continue;
            };
            if winding(lower) <= 0 {
                continue;
            }
            (self.emit)(Operation::Add, lower);
            let Some(upper) = cap(&points, face, 0) else {
                continue;
            };
            let [a, b, c] = face;
            for op in [Operation::Add, Operation::Subtract] {
                for (first, second) in [(b, a), (c, b), (a, c)] {
                    self.side(&points, first, second, op);
                }
            }
            if winding(upper) <= 0 {
                (self.emit)(Operation::Subtract, upper);
            }
        }
    }

    fn circle(&mut self, model: &Model) {
        let center = model.bone_position(1).with_y(model.position.y - 25.);
        let mut points = [[None; 2]; 19];
        for (i, edge) in points[..18].iter_mut().enumerate() {
            let (sin, cos) = sin_cos_degrees(20 * i as i32);
            *edge = self.edge(center + Vec3::new(sin * 35., 0., cos * 35.));
        }
        points[18] = self.edge(center);
        // There are 18 rim samples, but the source wraps at 17.
        let fan = |i, end| cap(&points, [18, i, (i + 1) % 17], end);
        let Some(top) = fan(0, 0) else { return };
        let Some(bottom) = fan(0, 1) else { return };
        let signs = [winding(top), winding(bottom)];
        let caps = |volume: &mut Self, op| {
            for (end, sign) in signs.into_iter().enumerate() {
                if (op == Operation::Add && sign > 0) || (op == Operation::Subtract && sign < 0) {
                    for i in 0..17 {
                        let Some(triangle) = fan(i, end) else {
                            return false;
                        };
                        (volume.emit)(op, triangle);
                    }
                }
            }
            true
        };
        if !caps(self, Operation::Add) {
            return;
        }
        for op in [Operation::Add, Operation::Subtract] {
            for i in 0..17 {
                if fan(i, 1).is_some() && fan(i, 0).is_some() {
                    self.side(&points, (i + 1) % 17, i, op);
                }
            }
        }
        caps(self, Operation::Subtract);
    }
}

#[derive(Default)]
pub struct Requests {
    count: u8,
}

impl Requests {
    pub fn draw(
        &mut self,
        skin: &Skin,
        model: &Model,
        view: Projection,
        cutscene: bool,
        mut emit: impl FnMut(Operation, Triangle),
    ) {
        let Geometry::Character(character) = &skin.geometry else {
            return;
        };
        if self.count == 3
            || model.render_flags & 0x80 != 0
            || view.eye.y >= model.position.y + 100.
            || transform(view.matrix, model.position.extend(1.)).z < 0.
            || !(40_000. ..=1_000_000.).contains(&view.eye.distance_squared(model.position))
        {
            return;
        }
        self.count += 1;
        let height = model.world_bounds[0].y + if cutscene { 1500. } else { 450. };
        // Group 3 submits shadowdefault (0, 1, -0.005) to the directional
        // form of k2DropShadowMatrix, replacing translation Y afterwards.
        let drop = Mat4::from_cols(
            Vec4::X,
            Vec4::Z * 0.005,
            Vec4::Z,
            Vec4::new(0., height, 0.005, 1.),
        );
        let mut volume = Volume {
            upper: view,
            lower: Projection {
                matrix: product(view.matrix, drop),
                ..view
            },
            emit: &mut emit,
        };
        if let Some(shadow) = &character.shadow {
            volume.model(model, shadow);
        } else {
            volume.circle(model);
        }
    }
}

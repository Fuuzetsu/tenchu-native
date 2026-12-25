//! Character draws share the palette installed by the most recent model pass.
use crate::{
    Device, Draw,
    host::Memory,
    math::{self, Matrix},
};
use bytemuck::bytes_of;
use glam::{Mat4, Vec3, Vec4};
use tenchu_assets::Result;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Palette {
    pub(crate) model: usize,
    pub(crate) world: Matrix,
    pub(crate) arm: u8,
    #[cfg(feature = "gpu")]
    pub(crate) joints: [u8; 2],
    pub(super) material: [u8; 16],
    pub(super) texture: [u8; 32],
    pub(crate) neutral_eyes: u32,
}

pub(super) fn transpose(matrix: Matrix) -> Matrix {
    std::array::from_fn(|i| matrix.map(|row| row[i]))
}

impl Palette {
    pub fn upload(
        ram: &mut Memory<'_>,
        mesh: u32,
        state: &mut Device,
        scratch: u32,
    ) -> Result<Self> {
        let world: Matrix = ram.read(mesh + 16)?;
        let [view, projection, ..] = state.transforms;
        let clip = math::multiply(math::multiply(world, view), projection);
        state.constants[..4].copy_from_slice(&transpose(clip));
        let [count, base] = ram.read::<[u8; 2]>(mesh + 0x32a)?.map(usize::from);
        if count > 24 || base + count * 3 > state.constants.len() {
            return Err("Invalid RFD joint palette".into());
        }
        let mut last = None;
        for i in 0..count {
            let matrix = transpose(ram.read(mesh + 0x330 + i as u32 * 64)?);
            let at = base + i * 3;
            state.constants[at..at + 3].copy_from_slice(&matrix[..3]);
            last = Some(matrix);
        }
        if let Some(matrix) = last {
            ram.write(scratch, bytes_of(&matrix))?;
        }
        Ok(Self {
            model: mesh as usize,
            arm: ram.read(mesh + 0x5e)?,
            #[cfg(feature = "gpu")]
            joints: [base as u8, count as u8],
            world,
            ..Default::default()
        })
    }
}

/// Blend weights of a bind vertex for a pair of shader palette rows.
#[derive(Clone, Copy)]
pub struct JointWeights {
    rows: [i16; 2],
    weights: [f32; 2],
}

impl JointWeights {
    pub(crate) fn read(data: &[u8]) -> Self {
        Self {
            rows: bytemuck::pod_read_unaligned(&data[..4]),
            weights: bytemuck::pod_read_unaligned(&data[8..16]),
        }
    }
    pub fn weight(self, row: usize) -> f32 {
        self.rows
            .into_iter()
            .zip(self.weights)
            .filter_map(|(i, w)| (i as usize == row).then_some(w))
            .sum::<f32>()
            .clamp(0., 1.)
    }
}

/// A displacement in the mesh's bind space, shared by the GPU upload
/// and the triangles that carry attached marks.
pub trait Deformation: Send + Sync {
    fn vertex(&self, position: Vec3, normal: Vec3, joints: JointWeights) -> (Vec3, Vec3);
}

pub type Deformations = std::collections::HashMap<(usize, usize), Box<dyn Deformation>>;

/// One submitted material. A face keeps its identity across animations and
/// between views even when its draw order changes.
pub struct Skin<'a> {
    pub model: usize,
    palette: &'a Palette,
    draw: &'a Draw,
    first: usize,
    step: usize,
}

impl Draw {
    /// The Xbox neck shader handles the head seam. For a forearm, keep
    /// the normal weights everywhere except across the cut at the elbow.
    pub(crate) fn cut_arm(&mut self, joint: u8) {
        let first = 18 + 3 * i16::from(joint - 8);
        let moving = |row: i16| (first..first + 6).contains(&row);
        let mut detached = Vec::new();
        for weights in self.streams[1].chunks_exact_mut(20) {
            let JointWeights {
                rows: [x, y],
                weights: [a, b],
            } = JointWeights::read(weights);
            if moving(x) != moving(y) {
                let row = if b > a { y } else { x };
                weights[..4].copy_from_slice(bytes_of(&[row, row]));
                weights[8..16].copy_from_slice(bytes_of(&[1f32, 0.]));
                detached.push(moving(row));
            } else {
                detached.push(moving(x));
            }
        }
        let mut faces = Vec::new();
        for face in self.triangle_indices() {
            let [x, y, z] = face.map(|i| detached[usize::from(i)]);
            if x == y && x == z {
                faces.extend_from_slice(&face);
            }
        }
        if faces.is_empty() {
            faces.extend_from_slice(&[0; 3]);
        }
        self.primitive = 5;
        self.indices = faces;
    }
    pub fn skin(&self) -> Option<Skin<'_>> {
        // Shadow volumes and depth-only passes share the pose but have
        // no visible surface for attached marks or material overrides.
        if self.layer.original_body() || self.device.shader == 0x1002 || self.device.render[67] == 0
        {
            return None;
        }
        let (palette, first) = self.skin.as_ref()?;
        Some(Skin {
            model: palette.model,
            palette,
            draw: self,
            first: *first as usize,
            step: if self.primitive == 5 { 3 } else { 1 },
        })
    }
}

impl Skin<'_> {
    pub fn key(&self) -> (usize, usize) {
        (self.model, self.first)
    }

    pub fn material(&self) -> &str {
        std::str::from_utf8(super::material::label(&self.palette.material)).unwrap_or_default()
    }
    pub fn texture(&self) -> &str {
        std::str::from_utf8(super::material::label(&self.palette.texture)).unwrap_or_default()
    }

    /// Bind space to the displayed Y-up world via one shader palette entry.
    pub fn transform(&self, row: usize) -> Option<Mat4> {
        let c = self.draw.device.constants.get(row..)?.get(..3)?;
        let local = Mat4::from_cols_array_2d(&[c[0], c[1], c[2], [0., 0., 0., 1.]]).transpose();
        Some(Mat4::from_cols_array_2d(&self.palette.world) * local)
    }

    pub fn faces(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.draw.indices.len().saturating_sub(2))
            .step_by(self.step)
            .map(|i| self.first + i * 2)
    }

    /// World positions in the game's Y-down basis. Strip winding alternates.
    pub fn triangle(&self, face: usize) -> Option<[Vec3; 3]> {
        self.deformed_triangle(face, None)
    }

    pub fn deformed_triangle(
        &self,
        face: usize,
        motion: Option<&Deformations>,
    ) -> Option<[Vec3; 3]> {
        let [a, b, c] = self.triangle_indices(face)?;
        let motion = motion.and_then(|m| m.get(&self.key())).map(Box::as_ref);
        Some([
            self.point(a, motion)?,
            self.point(b, motion)?,
            self.point(c, motion)?,
        ])
    }

    pub(crate) fn triangle_indices(&self, face: usize) -> Option<[u16; 3]> {
        let offset = face.checked_sub(self.first)?;
        if !offset.is_multiple_of(self.step * 2) {
            return None;
        }
        let index = offset / 2;
        let &[mut a, mut b, c] = self.draw.indices.get(index..index + 3)? else {
            return None;
        };
        if self.step == 1 && !index.is_multiple_of(2) {
            std::mem::swap(&mut a, &mut b);
        }
        if a == b || b == c || a == c {
            return None;
        }
        Some([a, b, c])
    }

    /// Whole-surface queries at impact share the deformation and joint blend
    /// of every vertex across all incident faces.
    pub fn deformed_triangles<'a>(
        &'a self,
        motion: Option<&'a Deformations>,
    ) -> impl Iterator<Item = (usize, [Vec3; 3])> + 'a {
        let motion = motion.and_then(|m| m.get(&self.key())).map(Box::as_ref);
        let mut points = Vec::new();
        let mut point = move |index: u16| {
            let i = usize::from(index);
            if i >= points.len() {
                points.resize(i + 1, None);
            }
            if points[i].is_none() {
                points[i] = self.point(index, motion);
            }
            points[i]
        };
        self.faces().filter_map(move |face| {
            let [a, b, c] = self.triangle_indices(face)?;
            Some((face, [point(a)?, point(b)?, point(c)?]))
        })
    }

    // Match the position half of actor, distant, pose, key_blend and camouflage.
    fn point(&self, index: u16, motion: Option<&dyn Deformation>) -> Option<Vec3> {
        let d = self.draw;
        let c = &d.device.constants;
        let streams = &d.streams;
        let world = &self.palette.world;
        let data = |stream: usize, bytes: usize| {
            let start = usize::from(index) * d.strides[stream] as usize;
            streams[stream].get(start..start + bytes)
        };
        let joints = data(1, 20)?;
        let position = |stream| -> Option<Vec4> {
            let p = Vec3::from_array(bytemuck::pod_read_unaligned(data(stream, 12)?));
            let normal = if motion.is_some() && d.strides[stream] >= 24 {
                Vec3::from_array(bytemuck::pod_read_unaligned(&data(stream, 24)?[12..24]))
            } else {
                Vec3::ZERO
            };
            Some(
                motion
                    .map_or(p, |m| m.vertex(p, normal, JointWeights::read(joints)).0)
                    .extend(1.),
            )
        };
        let [mut x, mut y, _, w] = bytemuck::pod_read_unaligned::<[i16; 4]>(&joints[..8]);
        let [mut a, mut b, _] = bytemuck::pod_read_unaligned::<[f32; 3]>(&joints[8..]);
        let mut p = position(0)?;
        if d.device.shader == 0x1003 {
            p = p * c[17][0] + position(2)? * c[17][1];
            y = x;
            a = 1.;
            b = 0.;
        } else if d.device.shader == 0x1004
            && [x, y, w]
                .iter()
                .any(|&i| (c[16][0]..c[16][1]).contains(&f32::from(i)))
        {
            x = w;
            a = 1.;
            b = 0.;
        }
        let rows = |i: i16| c.get(i as usize..)?.get(..3);
        let first = rows(x)?;
        let second = rows(y)?;
        let xyz: [f32; 3] = std::array::from_fn(|i| {
            let row = Vec4::from_array(first[i]) * a + Vec4::from_array(second[i]) * b;
            p.dot(row)
        });
        let [x, y, z, _] = math::transform(world, [xyz[0], xyz[1], xyz[2], 1.]);
        Some(Vec3::new(x, -y, z))
    }
}

#[test]
fn pose_interval_and_keyframe_blend_use_different_joints() {
    use bytemuck::{Zeroable, cast_slice};
    let mut device = Device::zeroed();
    device.constants[16] = [27., 30., 0., 0.];
    device.constants[17] = [0.25, 0.75, 0., 0.];
    for (base, offset) in [(18, 2.), (27, 10.), (30, 26.)] {
        device.constants[base..base + 3].copy_from_slice(&[
            [1., 0., 0., offset],
            [0., 1., 0., 0.],
            [0., 0., 1., 0.],
        ]);
    }
    let mut weights = bytes_of(&[18_i16, 27, 0, 30]).to_vec();
    weights.extend_from_slice(bytes_of(&[0.75_f32, 0.25, 0.]));
    let mut draw = Draw {
        device,
        primitive: 6,
        indices: vec![0, 1, 2, 3],
        strides: [12, 20, 12],
        streams: [
            cast_slice(&[
                Vec3::ZERO.to_array(),
                Vec3::X.to_array(),
                Vec3::Y.to_array(),
                Vec3::ONE.to_array(),
            ])
            .to_vec(),
            weights.repeat(4),
            cast_slice(&[[0_f32, 0., 4.]; 4]).to_vec(),
        ],
        queue_slot: None,
        letterbox: false,
        background: false,
        culled: false,
        layer: Default::default(),
        resting_eyes: Vec::new(),
        skin: Some((
            Palette {
                model: 7,
                world: math::IDENTITY,
                ..Default::default()
            },
            32,
        )),
    };
    draw.device.render[67] = 1;
    draw.device.shader = 0x1001;
    let skin = draw.skin().unwrap();
    assert_eq!(
        skin.triangle(34),
        Some([
            Vec3::new(4., -1., 0.),
            Vec3::new(5., 0., 0.),
            Vec3::new(5., -1., 1.)
        ])
    );
    draw.device.shader = 0x1004;
    assert_eq!(
        draw.skin().unwrap().triangle(32).map(|v| v[0]),
        Some(Vec3::X * 26.)
    );
    draw.device.constants[16][0] = 28.;
    assert_eq!(
        draw.skin().unwrap().triangle(32).map(|v| v[0]),
        Some(Vec3::X * 4.)
    );
    draw.device.shader = 0x1003;
    assert_eq!(
        draw.skin().unwrap().triangle(32).map(|v| v[0]),
        Some(Vec3::new(2., 0., 3.))
    );

    // A strip restart skips degenerate triangles but keeps their offsets.
    draw.indices = vec![0, 1, 2, 2, 3, 1, 0];
    for shader in [0x1001, 0x1003, 0x1004] {
        draw.device.shader = shader;
        let skin = draw.skin().unwrap();
        let hits: Vec<_> = skin.deformed_triangles(None).collect();
        assert_eq!(
            hits.iter().map(|(face, _)| *face).collect::<Vec<_>>(),
            [32, 38, 40]
        );
        for (face, triangle) in hits {
            assert_eq!(Some(triangle), skin.triangle(face));
        }
    }
}

#[test]
fn elbow_cut_keeps_each_side_of_a_triangle_strip_and_drops_only_the_span() {
    use bytemuck::Zeroable;
    let mut weights = vec![];
    for a in [1f32, 1., 0.75, 0.25, 0., 0.] {
        weights.extend_from_slice(bytes_of(&[33i16, 36, 0, 33]));
        weights.extend_from_slice(bytes_of(&[a, 1. - a, 0.]));
    }
    let mut draw = Draw {
        device: Device::zeroed(),
        primitive: 6,
        indices: (0..6).collect(),
        strides: [32, 20, 0],
        streams: [vec![], weights, vec![]],
        queue_slot: None,
        letterbox: false,
        background: false,
        culled: false,
        layer: Default::default(),
        skin: None,
        resting_eyes: Vec::new(),
    };
    draw.cut_arm(14);
    assert_eq!(draw.indices, [0, 1, 2, 4, 3, 5]);
    assert_eq!(JointWeights::read(&draw.streams[1][40..]).weight(33), 1.);
    assert_eq!(JointWeights::read(&draw.streams[1][60..]).weight(36), 1.);
}

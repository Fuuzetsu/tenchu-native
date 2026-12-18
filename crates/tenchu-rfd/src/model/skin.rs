//! Character draws share the palette installed by the most recent model pass.
use crate::{
    Device, Draw,
    host::Memory,
    math::{self, Matrix},
};
use bytemuck::bytes_of;
use glam::{Vec3, Vec4};
use tenchu_assets::Result;

#[derive(Default, Clone, Copy)]
pub(crate) struct Palette {
    model: usize,
    world: Matrix,
}

fn transpose(matrix: Matrix) -> Matrix {
    std::array::from_fn(|i| matrix.map(|row| row[i]))
}

impl Palette {
    pub fn upload(ram: &mut Memory<'_>, mesh: u32, device: u32, scratch: u32) -> Result<Self> {
        let world: Matrix = ram.read(mesh + 16)?;
        let mut state: Device = ram.read(device)?;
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
        ram.write(device, bytes_of(&state))?;
        Ok(Self {
            model: mesh as usize,
            world,
        })
    }
}

/// One submitted material. A face keeps its identity across animations and
/// between views even when its draw order changes.
pub struct Skin<'a> {
    pub model: usize,
    world: &'a Matrix,
    draw: &'a Draw,
    first: usize,
    step: usize,
}

impl Draw {
    pub fn skin(&self) -> Option<Skin<'_>> {
        let (palette, first) = self.skin.as_ref()?;
        Some(Skin {
            model: palette.model,
            world: &palette.world,
            draw: self,
            first: *first as usize,
            step: if self.primitive == 5 { 3 } else { 1 },
        })
    }
}

impl Skin<'_> {
    pub fn faces(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.draw.indices.len().saturating_sub(2))
            .step_by(self.step)
            .map(|i| self.first + i * 2)
    }

    /// World positions in the game's Y-down basis. Strip winding alternates.
    pub fn triangle(&self, face: usize) -> Option<[Vec3; 3]> {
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
        Some([self.point(a)?, self.point(b)?, self.point(c)?])
    }

    // Match the position half of actor, distant, pose, key_blend and camouflage.
    fn point(&self, index: u16) -> Option<Vec3> {
        let d = self.draw;
        let c = &d.device.constants;
        let data = |stream: usize, bytes: usize| {
            let start = usize::from(index) * d.strides[stream] as usize;
            d.streams[stream].get(start..start + bytes)
        };
        let position = |stream| -> Option<Vec4> {
            Some(Vec3::from_array(bytemuck::pod_read_unaligned(data(stream, 12)?)).extend(1.))
        };
        let joints = data(1, 20)?;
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
        let [x, y, z, _] = math::transform(self.world, [xyz[0], xyz[1], xyz[2], 1.]);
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
        layer: Default::default(),
        skin: Some((
            Palette {
                model: 7,
                world: math::IDENTITY,
            },
            32,
        )),
    };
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
    assert_eq!(draw.skin().unwrap().point(0), Some(Vec3::X * 26.));
    draw.device.constants[16][0] = 28.;
    assert_eq!(draw.skin().unwrap().point(0), Some(Vec3::X * 4.));
    draw.device.shader = 0x1003;
    assert_eq!(draw.skin().unwrap().point(0), Some(Vec3::new(2., 0., 3.)));
}

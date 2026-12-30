//! One small dynamic uniform per painted mount. Keep item-local
//! coordinates through GS clipping without extending stage vertices.
use super::{Gpu, w};
use glam::Mat4;

pub(in crate::window::kurenai::graphics) type Coating = [[f32; 4]; 16];
const STRIDE: u32 = size_of::<Coating>() as u32;

pub(super) struct Coatings {
    pub layout: w::BindGroupLayout,
    data: w::Buffer,
    binding: w::BindGroup,
}

impl Coatings {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&w::BindGroupLayoutDescriptor {
                label: Some("Weapon coating"),
                entries: &[w::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Buffer {
                        ty: w::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let (data, binding) = Self::allocate(gpu, &layout, 1);
        Self {
            layout,
            data,
            binding,
        }
    }

    fn allocate(gpu: &Gpu, layout: &w::BindGroupLayout, count: usize) -> (w::Buffer, w::BindGroup) {
        let data = gpu.device.create_buffer(&w::BufferDescriptor {
            label: Some("Weapon films"),
            size: u64::from(STRIDE) * count as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let binding = gpu.device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Blade film"),
            layout,
            entries: &[w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::Buffer(w::BufferBinding {
                    buffer: &data,
                    offset: 0,
                    size: w::BufferSize::new(STRIDE.into()),
                }),
            }],
        });
        (data, binding)
    }

    pub fn upload(&mut self, gpu: &Gpu, data: &[Coating]) {
        // Offset zero is always left clear for an unstained blade.
        if data.is_empty() {
            return;
        }
        let size = (data.len() + 1) as u64 * u64::from(STRIDE);
        if size > self.data.size() {
            (self.data, self.binding) =
                Self::allocate(gpu, &self.layout, (data.len() + 1).next_power_of_two());
        }
        gpu.queue
            .write_buffer(&self.data, STRIDE.into(), bytemuck::cast_slice(data));
    }

    pub fn bind(&self, pass: &mut w::RenderPass<'_>, index: u32) {
        pass.set_bind_group(2, &self.binding, &[index * STRIDE]);
    }
}

pub(in crate::window::kurenai::graphics) fn coats(
    data: &mut Vec<Coating>,
    matrix: Mat4,
    film: Option<super::super::spray::Sample>,
    blood: &crate::settings::Blood,
) -> [super::super::geometry::Finish; 2] {
    use super::super::geometry::Finish;
    let plain = [Finish::Plain, Finish::Blade];
    let Some(film) = film.filter(|_| matrix.determinant().abs() > 0.0001) else {
        return plain;
    };
    let mut coat = [[0.; 4]; 16];
    coat[..4].copy_from_slice(&matrix.inverse().to_cols_array_2d());
    coat[4] = film.flow.extend(film.wet).to_array();
    coat[5] = crate::settings::blood_palette::uniform(blood, [64. / 255., 0., 0.]);
    [false, true].map(|metal| {
        if !metal && blood.weapon_metal_only {
            return Finish::Plain;
        }
        coat[6] = [film.amount, f32::from(!metal), 0., 0.];
        data.push(coat);
        Finish::Coated(data.len() as u32)
    })
}

//! weaponTexMake. Every modelled weapon except kind 13 points the second
//! VU texture register at the shared accumulation image.
use super::{Gpu, ImageTarget, Mesh, Mode, Page};

pub(super) struct Blade {
    pub index: usize,
    destination: ImageTarget,
    mesh: Mesh,
    previous: Option<(i16, [u8; 4])>,
    pub pending: bool,
}

impl Blade {
    pub fn new(gpu: &mut Gpu) -> Self {
        let (index, destination) = gpu.material_target([256; 2]);
        Self {
            index,
            destination,
            mesh: Mesh::default(),
            previous: None,
            pending: false,
        }
    }

    pub fn prepare(&mut self, gpu: &Gpu, image: usize, x: i16, highlight: [u8; 4]) {
        if self.previous == Some((x, highlight)) {
            return;
        }
        self.previous = Some((x, highlight));
        self.pending = true;
        self.mesh.clear();
        let source = Page {
            image,
            size: [256; 2],
            origin: [0; 2],
        };
        let [copy, band] = tenchu_kurenai::combat::weapon::weapon_texture(x, highlight);
        for (mut q, page, mode) in [
            (copy, source, Mode::WeaponCopy),
            (band, Page::SOLID, Mode::WeaponBrighten),
        ] {
            for [x, y] in &mut q.xy {
                *x = *x / 128. - 1.;
                *y = 1. - *y / 128.;
            }
            self.mesh.quad_mode(page, &q, mode);
        }
        self.mesh.upload(gpu);
    }

    pub fn encode(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = gpu.color_pass(encoder, &self.destination);
        self.mesh.bind(&mut pass);
        gpu.batch(&mut pass, &self.mesh, 0..self.mesh.batches.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::{Result, pixels::Image};

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn kurenai_weapon_sweep_preserves_page_outside_strip() -> Result<()> {
        let mut gpu = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        let plain = [72, 145, 98, 64];
        let bright = [144, 255, 196, 255];
        let base = gpu.upload(&[Image {
            size: [256; 2],
            rgba: plain.repeat(256 * 256),
        }]);
        let mut blade = Blade::new(&mut gpu);
        for (x, range) in [(-4, 0..8), (112, 112..124), (250, 250..256), (290, 0..0)] {
            blade.prepare(&gpu, base, x, [90, 98, 113, 127]);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            blade.encode(&gpu, &mut encoder);
            gpu.queue.submit([encoder.finish()]);
            let frame =
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &blade.destination.texture)?;
            for (pixel, rgba) in frame.chunks_exact(4).enumerate() {
                let lit = range.contains(&(pixel % 256)) && pixel / 256 < 255;
                assert_eq!(
                    rgba,
                    if lit { bright } else { plain },
                    "phase {x}, pixel {pixel}"
                );
            }
        }
        Ok(())
    }
}

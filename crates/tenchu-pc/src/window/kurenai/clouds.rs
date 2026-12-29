//! SkyDomePause writes GTEX slot zero into a 256 by 256 accumulation
//! texture. Both camera views use the same scroll and texture contents.
use super::{Gpu, ImageTarget, Mesh};
use tenchu_kurenai::scenery::SkyLayers;

pub(super) struct Clouds {
    pub index: usize,
    destination: ImageTarget,
    mesh: Mesh,
    previous: Option<(usize, SkyLayers, bool)>,
    pub pending: bool,
}

impl Clouds {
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

    pub fn prepare(&mut self, gpu: &Gpu, image: usize, layers: SkyLayers) {
        let key = (image, layers, gpu.painted(image));
        if self.previous != Some(key) {
            self.previous = Some(key);
            self.pending = true;
            self.mesh.clear();
            self.mesh.cloud_plane(image, layers);
            self.mesh.upload(gpu);
        }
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
    fn kurenai_sky_accumulation_alpha_and_repeat() -> Result<()> {
        let mut gpu = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        let mut rgba = Vec::new();
        for y in 0..256 {
            for x in 0..256 {
                let mut c = if y < 128 {
                    [180, 100, 100, 255]
                } else {
                    [40, 41, 201, 128]
                };
                if (y < 128 && x >= 128) || (y >= 128 && (64..192).contains(&x)) {
                    c[3] = 0;
                }
                rgba.extend(c);
            }
        }
        let source = gpu.upload(&[Image {
            size: [256; 2],
            rgba,
        }]);
        let mut clouds = Clouds::new(&mut gpu);
        let mut draw = |offset: f32, second: bool| -> Result<Vec<u8>> {
            let layers = SkyLayers {
                base: [1., 1., offset, 0.],
                overlay: second.then_some([1., 1., 0., 0.5]),
            };
            clouds.pending = false;
            clouds.prepare(&gpu, source, layers);
            assert!(clouds.pending);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            clouds.encode(&gpu, &mut encoder);
            gpu.queue.submit([encoder.finish()]);
            clouds.pending = false;
            clouds.prepare(&gpu, source, layers);
            assert!(!clouds.pending);
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &clouds.destination.texture)
        };
        let read = |pixels: &[u8], x: usize, y: usize| -> [u8; 4] {
            let at = (y * 256 + x) * 4;
            pixels[at..at + 4].try_into().unwrap()
        };
        let base = draw(0., false)?;
        assert_eq!(read(&base, 32, 32), [180, 100, 100, 255]);
        assert_eq!(read(&base, 32, 160), [40, 41, 201, 128]);
        assert_eq!(read(&base, 160, 32), [0, 0, 0, 2]);
        let mixed = draw(0., true)?;
        // ALPHA=4 adds half of each signed difference to the lower
        // row's incoming RGB. The negative odd green term rounds down.
        assert_eq!(read(&mixed, 32, 32), [0, 11, 251, 128]);
        assert_eq!(read(&mixed, 32, 160), [255, 159, 0, 255]);
        assert_eq!(read(&mixed, 96, 32), [180, 100, 100, 255]);
        assert_eq!(read(&mixed, 160, 32), [0, 0, 0, 2]);
        assert_eq!(read(&mixed, 224, 32), [60, 61, 255, 128]);
        let moved = draw(0.5, false)?;
        assert_eq!(read(&moved, 160, 32), [180, 100, 100, 255]);
        assert_eq!(read(&moved, 32, 32), [0, 0, 0, 2]);
        assert!(base == draw(0., false)?);
        Ok(())
    }
}

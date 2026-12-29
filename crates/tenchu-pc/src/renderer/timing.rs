use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};

pub const FEATURES: wgpu::Features =
    wgpu::Features::TIMESTAMP_QUERY.union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
const QUERIES: u32 = 5;
const WHOLE_FRAME: u32 = 4;
pub const SCENE_COUNT: usize = 8;
pub const SCENE_COLUMNS: [&str; SCENE_COUNT] = [
    "visibility",
    "sky_clear",
    "terrain_props",
    "actors",
    "blood_decals",
    "particles_effects",
    "in_scene_overlays",
    "resolve_finish",
];
pub const SCENE_NAMES: [&str; SCENE_COUNT] = [
    "Visibility + material preparation",
    "Sky + clear",
    "Terrain + static props",
    "Characters + moving objects",
    "Blood decals",
    "Particles + effects",
    "In-scene overlays",
    "MSAA resolve + finish",
];
const SCENE_QUERIES: u32 = SCENE_COUNT as u32 - 1;
const FREE: u8 = 0;
const PENDING: u8 = 1;
const READY: u8 = 2;
const FAILED: u8 = 3;

#[derive(Clone, Copy)]
pub enum SceneStage {
    Visibility,
    Sky,
    Terrain,
    Actors,
    Decals,
    Effects,
    Overlays,
}

#[derive(Clone, Copy)]
pub struct Sample {
    pub serial: u64,
    pub milliseconds: [f32; 4],
    pub scene: Option<[f32; SCENE_COUNT]>,
}

impl Sample {
    fn read(serial: u64, stamps: &[u64], period: f32) -> Option<Self> {
        let elapsed = |a: u64, b: u64| b.checked_sub(a).map(|ticks| ticks as f32 * period);
        let mut milliseconds = [0.0; 4];
        if stamps.len() == WHOLE_FRAME as usize {
            // Each viewport uses its own submission. Exclude the gap while
            // the host builds the other viewport's display list.
            milliseconds[1] = elapsed(stamps[0], stamps[1])? + elapsed(stamps[2], stamps[3])?;
        } else {
            for (i, duration) in milliseconds.iter_mut().enumerate() {
                *duration = elapsed(stamps[i], stamps[i + 1])?;
            }
        }
        let scene = if stamps.len() > QUERIES as usize {
            let mut boundaries = [0; SCENE_COUNT + 1];
            boundaries[0] = stamps[1];
            boundaries[1..SCENE_COUNT].copy_from_slice(&stamps[QUERIES as usize..]);
            boundaries[SCENE_COUNT] = stamps[2];
            let mut scene = [0.0; SCENE_COUNT];
            for (i, duration) in scene.iter_mut().enumerate() {
                *duration = elapsed(boundaries[i], boundaries[i + 1])?;
            }
            Some(scene)
        } else {
            None
        };
        Some(Self {
            serial,
            milliseconds,
            scene,
        })
    }
}

struct Readback {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    serial: u64,
}

pub struct Timer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    pending: [Readback; 3],
    active: Option<usize>,
    serial: u64,
    period: f32,
    pub latest: Option<Sample>,
    count: u32,
}

impl Timer {
    pub fn submitted_serial(&self) -> u64 {
        self.serial
    }

    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        let count = QUERIES
            + if device
                .features()
                .contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES)
            {
                SCENE_QUERIES
            } else {
                0
            };
        Self::with_count(device, queue, count)
    }

    /// A renderer with interleaved shadow and scene batches can only
    /// measure the combined workload without changing its render passes.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn whole_frame(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        Self::with_count(device, queue, WHOLE_FRAME)
    }

    fn with_count(device: &wgpu::Device, queue: &wgpu::Queue, count: u32) -> Option<Self> {
        device.features().contains(FEATURES).then(|| Self {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("Frame stage timestamps"),
                ty: wgpu::QueryType::Timestamp,
                count,
            }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Timestamp resolve"),
                size: wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            pending: std::array::from_fn(|_| Readback {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Asynchronous timestamp readback"),
                    size: u64::from(count) * 8,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
                serial: 0,
            }),
            active: None,
            serial: 0,
            period: queue.get_timestamp_period() / 1_000_000.0,
            latest: None,
            count,
        })
    }

    pub fn begin(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        device.poll(wgpu::Maintain::Poll);
        for slot in &mut self.pending {
            match slot.state.load(Ordering::Acquire) {
                READY => {
                    let data = slot.buffer.slice(..).get_mapped_range();
                    let stamps: &[u64] = bytemuck::cast_slice(&data);
                    if self.latest.is_none_or(|s| s.serial < slot.serial)
                        && let Some(sample) = Sample::read(slot.serial, stamps, self.period)
                    {
                        self.latest = Some(sample);
                    }
                    drop(data);
                    slot.buffer.unmap();
                    slot.state.store(FREE, Ordering::Release);
                }
                FAILED => slot.state.store(FREE, Ordering::Release),
                _ => (),
            }
        }
        self.active = self
            .pending
            .iter()
            .position(|s| s.state.load(Ordering::Acquire) == FREE);
        if let Some(index) = self.active {
            self.serial += 1;
            self.pending[index].serial = self.serial;
            self.pending[index].state.store(PENDING, Ordering::Release);
            self.mark(encoder, 0);
        }
    }

    pub fn mark(&self, encoder: &mut wgpu::CommandEncoder, index: u32) {
        if self.active.is_some() {
            encoder.write_timestamp(&self.queries, index);
        }
    }

    pub fn mark_scene(&self, pass: &mut wgpu::RenderPass<'_>, stage: SceneStage) {
        if self.active.is_some() && self.count > QUERIES {
            pass.write_timestamp(&self.queries, QUERIES + stage as u32);
        }
    }

    pub fn mark_scene_boundary(&self, encoder: &mut wgpu::CommandEncoder, stage: SceneStage) {
        if self.active.is_some() && self.count > QUERIES {
            encoder.write_timestamp(&self.queries, QUERIES + stage as u32);
        }
    }

    pub fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(index) = self.active {
            self.mark(encoder, self.count.min(QUERIES) - 1);
            encoder.resolve_query_set(&self.queries, 0..self.count, &self.resolve, 0);
            encoder.copy_buffer_to_buffer(
                &self.resolve,
                0,
                &self.pending[index].buffer,
                0,
                u64::from(self.count) * 8,
            );
        }
    }

    pub fn submitted(&mut self) {
        if let Some(index) = self.active.take() {
            let slot = &self.pending[index];
            let state = slot.state.clone();
            slot.buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    state.store(
                        if result.is_ok() { READY } else { FAILED },
                        Ordering::Release,
                    );
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combined_frame_reports_scene_time_without_subpass_estimates() {
        let sample = Sample::read(4, &[102, 117, 350, 355], 0.005).unwrap();
        assert!(sample.scene.is_none());
        assert!((sample.milliseconds[1] - 0.1).abs() < 1e-6);
        assert!(Sample::read(5, &[122, 102, 103, 104], 0.005).is_none());
        assert!(Sample::read(5, &[102, 122, 124, 123], 0.005).is_none());
    }

    #[test]
    fn nested_timestamps_partition_scene_time_and_reject_invalid_order() {
        let mut stamps = [10, 20, 100, 120, 130, 30, 40, 50, 60, 70, 80, 90];
        let sample = Sample::read(1, &stamps, 0.5).unwrap();
        assert_eq!(sample.milliseconds, [5.0, 40.0, 10.0, 5.0]);
        assert_eq!(sample.scene.unwrap(), [5.0; SCENE_COUNT]);
        let coarse = Sample::read(2, &stamps[..5], 0.5).unwrap();
        assert_eq!(coarse.milliseconds, sample.milliseconds);
        assert!(coarse.scene.is_none());
        stamps[11] = 101;
        assert!(Sample::read(3, &stamps, 0.5).is_none());
        stamps[11] = 79;
        assert!(Sample::read(4, &stamps, 0.5).is_none());
    }
}

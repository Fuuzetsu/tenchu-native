mod buffers;
pub(crate) mod dialog;
mod effects;
pub(crate) mod environment;
mod history;
pub(crate) mod overlay;
pub(crate) use effects::Pass as EffectPass;
pub(crate) mod hud;
pub(crate) mod packet;
pub(crate) mod queue;
pub(crate) mod subtitles;
pub(crate) mod text;
use crate::{
    host::{Memory, op},
    model::skin::Palette,
};
use bytemuck::{Pod, Zeroable};
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::{Result, darkness::texture};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Texture {
    /// Basename in T.CON for shared texture groups. Standalone images and render targets have none.
    pub name: Option<String>,
    pub width: u32,
    pub height: u32,
    pub format: u32,
    #[serde(deserialize_with = "crate::checkpoint::pixels")]
    pub pixels: Option<Arc<[u8]>>,
    pub revision: u32,
}

impl Texture {
    /// Static disc images have the same identity in the exporter and GPU.
    /// The game can rewrite capture and movie surfaces between draws.
    pub fn artwork_id(&self) -> Option<String> {
        if matches!(self.format, 0x12 | 0x24) {
            return None;
        }
        let rgba = self.pixels.as_deref()?;
        Some(tenchu_assets::pixels::image_id(
            [self.width as u16, self.height as u16],
            rgba,
        ))
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Device {
    #[serde(with = "serde_big_array::BigArray")]
    pub render: [u32; 168],
    pub stage: [[u32; 32]; 4],
    pub transforms: [[[f32; 4]; 4]; 7],
    #[serde(with = "serde_big_array::BigArray")]
    pub constants: [[f32; 4]; 256],
    pub viewport: [u32; 4],
    pub depth: [f32; 2],
    pub target: u32,
    pub textures: [u32; 4],
    pub shader: u32,
    pub pixel_shader: u32,
    streams: [[u32; 2]; 3],
    indices: u32,
    base: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Submission {
    primitive: u32,
    count: u32,
    indices: u32,
    base: u32,
    streams: [[u32; 2]; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EffectLayer {
    Outfit,
    OriginalBody,
    #[default]
    None,
    Precipitation,
    Tracks,
    BloodSpray,
    BloodMark,
    BloodPool,
    WaterContact,
    Rope,
    GrappleHook,
    OpaqueStage,
    Gunfire,
    DistantDoor(u8),
    Glyph,
    HeatHaze,
    PatrolOutfit,
    OriginalPatrolBody,
    SplitDivider,
    SplitStatus,
    AlertHud,
    CameraRelative,
    FrameHistory,
}

impl EffectLayer {
    #[cfg(feature = "gpu")]
    pub(crate) fn stage_surface(self) -> bool {
        matches!(self, Self::OpaqueStage | Self::DistantDoor(_))
    }

    pub(crate) fn original_body(self) -> bool {
        matches!(self, Self::OriginalBody | Self::OriginalPatrolBody)
    }
}

pub(crate) type Effects = Vec<(std::ops::Range<u32>, EffectLayer)>;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Draw {
    #[serde(with = "crate::checkpoint::device")]
    pub device: Device,
    pub primitive: u32,
    pub indices: Vec<u16>,
    #[serde(with = "crate::checkpoint::streams")]
    pub streams: [Vec<u8>; 3],
    pub strides: [u32; 3],
    pub queue_slot: Option<i32>,
    pub letterbox: bool,
    pub background: bool,
    /// Geometry rejected by the retail camera, retained for alternate views and shadows.
    pub culled: bool,
    pub layer: EffectLayer,
    pub(crate) skin: Option<(Palette, u32)>,
    pub(crate) resting_eyes: Vec<u8>,
}

impl Draw {
    pub fn triangle_indices(&self) -> impl Iterator<Item = [u16; 3]> + '_ {
        let step = if self.primitive == 6 { 1 } else { 3 };
        self.indices
            .windows(3)
            .step_by(step)
            .enumerate()
            .filter_map(move |(i, t)| {
                let swap = if step == 1 { i & 1 } else { 0 };
                (t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).then_some([
                    t[swap],
                    t[1 - swap],
                    t[2],
                ])
            })
    }

    pub(crate) fn rebase(indices: &mut [u16]) -> Result<(u16, u16)> {
        let first = *indices.iter().min().ok_or("Empty RFD draw")?;
        let last = *indices.iter().max().unwrap();
        for i in indices {
            *i -= first;
        }
        Ok((first, last))
    }

    fn read(
        ram: &Memory<'_>,
        device: Device,
        s: Submission,
        effects: &Effects,
        palette: Palette,
    ) -> Result<Box<Self>> {
        if s.count > 65535 {
            return Err(format!("Excessive RFD primitive count {}", s.count));
        }
        let count = match s.primitive {
            1 => s.count,
            2 => s.count * 2,
            4 => s.count + 1,
            5 => s.count * 3,
            6 | 7 => s.count + 2,
            8 => s.count * 4,
            other => return Err(format!("Unknown RFD primitive {other}")),
        };
        let mut indices: Vec<u16> = if s.indices == 0 {
            if count > 65536 {
                return Err("Too many inline RFD vertices".into());
            }
            (0..count).map(|i| i as u16).collect()
        } else {
            ram.bytes(s.indices, count as usize * 2)?
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect()
        };
        let (first, last) = Self::rebase(&mut indices)?;
        let mut streams: [Vec<u8>; 3] = Default::default();
        let active = match device.shader {
            0x1003 => 3,
            0x1000..=0x1005 => 2,
            _ => 1,
        };
        for (dst, [address, stride]) in streams.iter_mut().zip(s.streams).take(active) {
            if stride == 0 || stride > 128 || !stride.is_multiple_of(4) || address == 0 {
                return Err("Invalid RFD vertex stream".into());
            }
            let start = s
                .base
                .checked_add(first.into())
                .and_then(|i| i.checked_mul(stride))
                .and_then(|i| address.checked_add(i))
                .ok_or("Invalid RFD vertex start")?;
            *dst = ram
                .bytes(start, (usize::from(last - first) + 1) * stride as usize)?
                .into_owned();
        }
        let mut draw = Box::new(Self {
            resting_eyes: if active == 3 && palette.neutral_eyes != 0 {
                let start = s
                    .base
                    .checked_add(first.into())
                    .and_then(|i| i.checked_mul(32))
                    .and_then(|i| palette.neutral_eyes.checked_add(24)?.checked_add(i))
                    .ok_or("Invalid RFD neutral eye stream")?;
                ram.bytes(start, (usize::from(last - first) + 1) * 32)?
                    .into_owned()
            } else {
                Vec::new()
            },
            skin: (active > 1
                && device.target == 0
                && matches!(s.primitive, 5 | 6)
                && s.indices != 0)
                .then_some((palette, s.indices)),
            device,
            primitive: s.primitive,
            indices,
            streams,
            strides: s.streams.map(|s| s[1]),
            queue_slot: None,
            letterbox: false,
            background: false,
            culled: false,
            layer: effects
                .iter()
                .rev()
                .find(|(range, _)| range.contains(&s.streams[0][0]))
                .map_or(EffectLayer::None, |(_, layer)| *layer),
        });
        if matches!(palette.arm, 14 | 18)
            && active > 1
            && draw.strides[1] == 20
            && matches!(s.primitive, 5 | 6)
        {
            draw.cut_arm(palette.arm);
        }
        Ok(draw)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum Command {
    Draw(Box<Draw>),
    Clear {
        target: u32,
        flags: u32,
        color: u32,
        depth: f32,
    },
    Copy {
        source: u32,
        target: u32,
    },
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Frame {
    pub commands: Vec<Command>,
    #[serde(with = "crate::checkpoint::gamma")]
    pub gamma: Option<Box<[u8; 768]>>,
    pub(crate) sky_start: Option<usize>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Graphics {
    #[serde(skip)]
    pub(crate) resting_eyes: bool,
    heap: buffers::Heap,
    serial: u32,
    #[serde(skip)]
    pub textures: BTreeMap<u32, Texture>,
    #[serde(skip)]
    pub frame: Frame,
    #[serde(skip)]
    pub(crate) distant_doors: Vec<crate::doors::DistantPanel>,
    pub(crate) overlay: overlay::Overlay,
    pub(crate) queue: queue::Queue,
    pub(crate) prompt: Option<dialog::Prompt>,
    pub(crate) text: text::Text,
    retired: Vec<u32>,
    pub(crate) landscape: crate::model::stage::Animation,
    pub(crate) palette: Palette,
    capture: Option<(u32, [f32; 2])>,
    history: history::History,
    pub(crate) effects: Effects,
}

pub(crate) enum Layer {
    World,
    Sky,
    Movie,
    Hud(i32, bool, EffectLayer),
    Glyph(i32),
}

impl Frame {
    pub(crate) fn tag(&mut self, start: usize, layer: EffectLayer) {
        for command in &mut self.commands[start..] {
            if let Command::Draw(draw) = command {
                draw.layer = layer;
            }
        }
    }

    pub(crate) fn inline<T: Pod>(
        &mut self,
        device: &Device,
        primitive: u32,
        vertices: &[T],
        layer: Layer,
    ) {
        self.inline_indexed(device, primitive, vertices, 0..vertices.len() as u16, layer);
    }

    pub(crate) fn inline_indexed<T: Pod>(
        &mut self,
        device: &Device,
        primitive: u32,
        vertices: &[T],
        indices: impl Iterator<Item = u16>,
        layer: Layer,
    ) {
        if device.render[67] == 0 && device.render[144] == 0 {
            return;
        }
        let (queue_slot, letterbox, effect) = match layer {
            Layer::Glyph(slot) => (Some(slot), false, EffectLayer::Glyph),
            Layer::Hud(slot, bar, effect) => (Some(slot), bar, effect),
            _ => (None, false, EffectLayer::None),
        };
        self.commands.push(Command::Draw(Box::new(Draw {
            device: *device,
            primitive,
            indices: indices.collect(),
            streams: [
                bytemuck::cast_slice(vertices).to_vec(),
                Vec::new(),
                Vec::new(),
            ],
            strides: [size_of::<T>() as u32, 0, 0],
            queue_slot,
            letterbox,
            background: matches!(layer, Layer::Sky),
            culled: false,
            layer: effect,
            skin: None,
            resting_eyes: Vec::new(),
        })));
    }
}

impl Device {
    pub(crate) fn texture(ram: &Memory<'_>, address: u32) -> Result<u32> {
        if address == 0 {
            Ok(0)
        } else {
            ram.read(address + 4)
        }
    }

    // Graphics resources have a six-word header preceding the buffer.
    pub(crate) fn stream(&mut self, slot: usize, buffer: u32, stride: u32) {
        self.streams[slot] = [if buffer == 0 { 0 } else { buffer + 24 }, stride];
    }
    pub(crate) fn index_buffer(&mut self, buffer: u32, base: u32) {
        self.indices = if buffer == 0 { 0 } else { buffer + 24 };
        self.base = base;
    }
}

impl Graphics {
    pub(crate) fn indexed(
        &mut self,
        ram: &Memory<'_>,
        device: &Device,
        primitive: u32,
        first: u32,
        count: u32,
    ) -> Result<()> {
        self.submit(
            ram,
            device,
            Submission {
                primitive,
                count,
                indices: device.indices + first * 2,
                base: device.base,
                streams: device.streams,
            },
        )
    }

    pub(crate) fn triangles(
        &mut self,
        ram: &Memory<'_>,
        device: &Device,
        vertices: u32,
        stride: u32,
        indices: u32,
        index_count: u32,
    ) -> Result<()> {
        let submission = Submission {
            primitive: 5,
            count: index_count / 3,
            indices,
            base: 0,
            streams: [[vertices, stride], [0; 2], [0; 2]],
        };
        self.submit(ram, device, submission)
    }

    fn submit(&mut self, ram: &Memory<'_>, device: &Device, submission: Submission) -> Result<()> {
        if submission.count == 0 || device.render[67] == 0 && device.render[144] == 0 {
            return Ok(());
        }
        let draw = Draw::read(ram, *device, submission, &self.effects, self.palette)?;
        self.frame.commands.push(Command::Draw(draw));
        Ok(())
    }

    // A surface can be released after submission but before presentation.
    pub(crate) fn used_memory(&self) -> u32 {
        self.heap.top
    }
    pub fn begin_frame(&mut self) {
        self.frame.commands.clear();
        self.distant_doors.clear();
        self.effects.clear();
        self.frame.sky_start = None;
        for id in self.retired.drain(..) {
            self.textures.remove(&id);
        }
    }

    // The Xbox downsizes the back buffer within its 1280x480 capture
    // texture. Our copy covers the entire target at the selected resolution.
    // Only that texture needs the reduced coordinate range.
    #[cfg(feature = "gpu")]
    pub(crate) fn texel(&self, id: u32, scale: [f32; 2]) -> [f32; 2] {
        match self.capture {
            Some((texture, [x, y])) if texture == id => [scale[0] / x, scale[1] / y],
            _ => scale,
        }
    }

    pub fn movie(&mut self, id: u32, pixels: Vec<u8>) -> Result<()> {
        let texture = self
            .textures
            .get_mut(&id)
            .ok_or("Unknown RFD movie target")?;
        if pixels.len() != texture.width as usize * texture.height as usize * 4 {
            return Err("Wrong RFD movie picture size".into());
        }
        texture.pixels = Some(pixels.into());
        texture.revision = texture.revision.wrapping_add(1);
        Ok(())
    }

    pub fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::HeapInit => self.heap = buffers::Heap::new(a, b),
            op::HeapAllocate => return self.heap.allocate(a),
            op::HeapRelease => self.heap.release(a)?,
            op::CreateTexture => return self.empty_texture(ram, [a, b], c),
            op::Texture => return self.upload(ram, a, b, None),
            op::Release => return self.release(ram, a),
            op::PacketRegister..=op::PacketFlush => self.queue_request(ram, op, [a, b, c, d])?,
            op::ClearTarget => self.frame.commands.push(Command::Clear {
                target: a,
                flags: b,
                color: c,
                depth: f32::from_bits(d),
            }),
            op::InitTargets => return self.init_targets(ram),
            op::CaptureSize => self.capture_size(f32::from_bits(a), f32::from_bits(b)),
            op::CaptureScreen => self.capture_screen(a, b as i32, c != 0),
            op::BlendHistory => self.blend_history(ram, a)?,
            op::FrameSettings => self.frame_settings(ram, a, b, [c, d])?,
            op::StartFade..=op::SubmitIndicator => {
                return self.overlay.request(&mut self.queue, op, [a, b, c, d]);
            }
            _ => return Err("Invalid RFD graphics service".into()),
        }
        Ok(0)
    }
}

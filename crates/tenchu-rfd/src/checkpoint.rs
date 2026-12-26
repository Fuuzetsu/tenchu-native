//! A mission checkpoint owns the mutable simulation. Immutable tables and
//! the open disc and media devices stay with the instance that loads it.
use crate::{Game, State, files::Resources, graphics::Texture, host::Simulation};
use serde::Deserialize;
use std::collections::BTreeMap;
use tenchu_assets::{ReadAt, Result, checkpoint::Capture};

const LAYOUT: &[u8; 32] = include_bytes!(concat!(env!("OUT_DIR"), "/layout.bin"));
pub(crate) const PAGE: usize = 16384;

pub(crate) fn ordered_tasks<T: serde::Serialize, S: serde::Serializer>(
    tasks: &std::collections::HashMap<u32, T>,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut entries: Vec<_> = tasks.iter().collect();
    entries.sort_unstable_by_key(|&(id, _)| *id);
    let mut map = serializer.serialize_map(Some(entries.len()))?;
    for (id, value) in entries {
        map.serialize_entry(id, value)?;
    }
    map.end()
}

#[derive(Deserialize)]
pub struct Snapshot {
    layout: [u8; 32],
    frame: crate::graphics::Frame,
    state: Vec<u8>,
    files: Resources,
    textures: BTreeMap<u32, Texture>,
    simulation: Box<Simulation>,
    banks: crate::audio::BankData,
    terrain: crate::terrain::Grids,
    memory: Vec<Bytes>,
}

impl Snapshot {
    pub fn validate(&self) -> Result<State> {
        if self.layout != *LAYOUT {
            return Err("This RFD state uses another game build".into());
        }
        let state: State = bytemuck::try_pod_read_unaligned(&self.state)
            .map_err(|_| "Invalid RFD state header")?;
        let length = self.simulation.graphics.used_memory() as usize;
        if !matches!(state.mode, 3 | 5)
            || length == 0
            || length > 128 * 1024 * 1024
            || self.memory.len() != length.div_ceil(PAGE)
            || self
                .memory
                .iter()
                .enumerate()
                .any(|(i, b)| b.0.len() != (length - i * PAGE).min(PAGE))
        {
            return Err("Invalid RFD mission state".into());
        }
        Ok(state)
    }
}

impl<S: ReadAt> Game<S> {
    /// Release the uncompressed page copies when the rewind timeline is discarded.
    pub fn clear_capture_cache(&mut self) {
        self.runtime.clear_pages();
    }

    pub fn can_capture(&self) -> bool {
        let host = &self.host;
        !self.failed
            && !host.exit
            && matches!(self.state.mode, 3 | 5)
            && host.playback.idle()
            && host.shop.is_none()
            && host.heroes.is_none()
            && host.options.is_none()
            && host.multiplayer.is_none()
            && host.tutorial.is_none()
            && host.paper.is_none()
            && host.results.is_none()
            && host.mission_map.is_none()
            && host.preview.is_none()
            && host.loading_screen.is_none()
    }

    pub fn capture<C: Capture<Error = String>>(&mut self, out: &mut C) -> Result<()> {
        if !self.can_capture() {
            return Err("Start an RFD mission or in-engine scene before saving a state".into());
        }
        // Keep draw data at a fixed offset for the rewind delta even as the
        // number of active sounds and effects changes.
        out.value(LAYOUT)?;
        out.value(&self.host.graphics.frame)?;
        out.value(bytemuck::bytes_of(&self.state))?;
        self.host.files.capture(out)?;
        let textures = &self.host.graphics.textures;
        out.value(&textures.len())?;
        for (id, tex) in textures {
            out.value(&(
                id,
                &tex.name,
                tex.width,
                tex.height,
                tex.format,
                tex.pixels.is_some(),
            ))?;
            if let Some(pixels) = &tex.pixels {
                out.shared_arc(pixels, true)?;
            }
            out.value(&tex.revision)?;
        }
        self.host.capture(out)?;
        self.host.audio.capture_banks(out)?;
        self.host.terrain.capture_grids(out)?;
        let length = self.host.graphics.used_memory() as usize;
        out.value(&length.div_ceil(PAGE))?;
        for page in self.runtime.capture_pages(length)? {
            out.page(page)?;
        }
        Ok(())
    }

    pub fn restore(&mut self, mut snapshot: Snapshot) -> Result<()> {
        let state = snapshot.validate()?;
        let length = snapshot.simulation.graphics.used_memory() as usize;
        let mut memory = self.runtime.memory();
        let high = self.host.graphics.used_memory() as usize;
        if length < high {
            memory.fill(length as u32, high - length, |rest| {
                rest.fill(0);
                Ok(())
            })?;
        }
        memory.fill(0, length, |dst| {
            for (chunk, page) in dst.chunks_mut(PAGE).zip(&snapshot.memory) {
                chunk.copy_from_slice(&page.0);
            }
            Ok(())
        })?;
        let host = &mut self.host;
        host.playback.close(&mut host.pool);
        host.shop = None;
        host.heroes = None;
        host.options = None;
        host.multiplayer = None;
        host.tutorial = None;
        host.paper = None;
        host.results = None;
        host.mission_map = None;
        host.preview = None;
        host.loading_screen = None;
        host.exit = false;
        host.files.resume(snapshot.files);
        snapshot.simulation.graphics.frame = snapshot.frame;
        snapshot.simulation.graphics.textures = snapshot.textures;
        snapshot.simulation.audio.restore_banks(snapshot.banks);
        snapshot.simulation.terrain.restore_grids(snapshot.terrain);
        snapshot.simulation.audio.carry_library(&mut host.audio);
        snapshot.simulation.save.changed = false;
        host.resume(*snapshot.simulation);
        self.state = state;
        self.failed = false;
        Ok(())
    }
}

pub(crate) mod boxed {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_big_array::BigArray;
    pub fn serialize<T: Serialize, S: Serializer, const N: usize>(
        data: &[T; N],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        BigArray::serialize(data, s)
    }
    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>, const N: usize>(
        d: D,
    ) -> Result<Box<[T; N]>, D::Error> {
        BigArray::deserialize(d).map(Box::new)
    }
}
pub(crate) mod gamma {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
    pub fn serialize<S: Serializer>(
        data: &Option<Box<[u8; 768]>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        data.as_ref().map(|b| b.as_slice()).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Box<[u8; 768]>>, D::Error> {
        Option::<Box<[u8]>>::deserialize(d)?
            .map(|v| {
                v.try_into()
                    .map_err(|_| D::Error::custom("Invalid RFD gamma ramp"))
            })
            .transpose()
    }
}

// Postcard encodes byte vectors as a length followed by the raw bytes.
// Read large blocks at once instead of visiting every byte separately.
pub(crate) struct Bytes(pub Vec<u8>);
impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        <&[u8]>::deserialize(d).map(|data| Self(data.to_vec()))
    }
}

pub(crate) fn pixels<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<std::sync::Arc<[u8]>>, D::Error> {
    Option::<&[u8]>::deserialize(d).map(|data| data.map(Into::into))
}

pub(crate) mod device {
    use super::*;
    use crate::graphics::Device;
    pub fn serialize<S: serde::Serializer>(
        v: &Device,
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_bytes(bytemuck::bytes_of(v))
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Device, D::Error> {
        bytemuck::try_pod_read_unaligned(<&[u8]>::deserialize(d)?)
            .map_err(|_| serde::de::Error::custom("Invalid RFD draw state"))
    }
}

pub(crate) mod streams {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    struct Raw<'a>(&'a [u8]);

    impl Serialize for Raw<'_> {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_bytes(self.0)
        }
    }
    pub fn serialize<S: Serializer>(v: &[Vec<u8>; 3], s: S) -> Result<S::Ok, S::Error> {
        v.each_ref().map(|b| Raw(b)).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[Vec<u8>; 3], D::Error> {
        <[super::Bytes; 3]>::deserialize(d).map(|v| v.map(|b| b.0))
    }
}

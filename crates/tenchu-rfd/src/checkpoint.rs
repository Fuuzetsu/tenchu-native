//! A mission checkpoint owns the mutable simulation. Immutable tables and
//! the open disc and media devices stay with the instance that loads it.
use crate::{Game, State, files::Resources, graphics::Texture, host::Simulation};
use serde::Deserialize;
use std::collections::BTreeMap;
use tenchu_assets::{ReadAt, Result, checkpoint::Capture};

const LAYOUT: &[u8; 32] = include_bytes!(concat!(env!("OUT_DIR"), "/layout.bin"));
const PAGE: usize = 16384;

#[derive(Deserialize)]
pub struct Snapshot {
    layout: [u8; 32],
    state: Vec<u8>,
    files: Resources,
    textures: BTreeMap<u32, Texture>,
    simulation: Box<Simulation>,
    memory: Vec<Vec<u8>>,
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
                .any(|(i, b)| b.len() != (length - i * PAGE).min(PAGE))
        {
            return Err("Invalid RFD mission state".into());
        }
        Ok(state)
    }
}

impl<S: ReadAt> Game<S> {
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
        out.value(LAYOUT)?;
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
        let length = self.host.graphics.used_memory() as usize;
        let memory = self.runtime.memory();
        out.value(&length.div_ceil(PAGE))?;
        for i in (0..length).step_by(PAGE) {
            out.shared(&memory.bytes(i as u32, (length - i).min(PAGE))?.into_owned())?;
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
                chunk.copy_from_slice(page);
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
        snapshot.simulation.graphics.textures = snapshot.textures;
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

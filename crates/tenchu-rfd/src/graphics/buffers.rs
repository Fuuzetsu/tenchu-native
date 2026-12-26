//! Temporary models and render resources share the address range above
//! the game data. Keep its allocation order independent of the host ABI.
use super::*;
use std::ops::Range;

const ALIGN: u32 = 16;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Heap {
    pub(super) top: u32,
    limit: u32,
    free: Vec<Range<u32>>,
    used: BTreeMap<u32, u32>,
}

impl Heap {
    pub(super) fn new(top: u32, limit: u32) -> Self {
        Self {
            top,
            limit,
            ..Self::default()
        }
    }

    pub(super) fn allocate(&mut self, bytes: u32) -> Result<u32> {
        if bytes > 0x7ffffff0 {
            return Err("RFD allocation too large".into());
        }
        // Preserve the extra aligned block used by the old allocator.
        let span = bytes.max(1).next_multiple_of(ALIGN) + ALIGN;
        let (start, end) = if let Some(i) = self.free.iter().position(|r| r.end - r.start >= span) {
            let r = &mut self.free[i];
            let start = r.start;
            if r.end - r.start - span >= 2 * ALIGN {
                r.start += span;
                (start, r.start)
            } else {
                (start, self.free.remove(i).end)
            }
        } else {
            let start = self.top;
            self.top = start
                .checked_add(span)
                .filter(|end| *end <= self.limit)
                .ok_or("RFD device heap exhausted")?;
            (start, self.top)
        };
        let address = start + ALIGN;
        self.used.insert(address, end);
        Ok(address)
    }

    pub(super) fn release(&mut self, address: u32) -> Result<()> {
        if address == 0 {
            return Ok(());
        }
        let mut end = self.used.remove(&address).ok_or("Unknown RFD allocation")?;
        let start = address - ALIGN;
        let i = self.free.partition_point(|r| r.start < start);
        if self.free.get(i).is_some_and(|r| r.start == end) {
            end = self.free.remove(i).end;
        }
        if i > 0 && self.free[i - 1].end == start {
            self.free[i - 1].end = end;
        } else {
            self.free.insert(i, start..end);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Resource {
    references: u32,
    id: u32,
    width: u32,
    height: u32,
    format: u32,
    bytes: u32,
}

impl Graphics {
    fn resource(&mut self, ram: &mut Memory<'_>, resource: Resource) -> Result<u32> {
        if resource.bytes > 64 * 1024 * 1024 {
            return Err("Oversized RFD graphics resource".into());
        }
        let address = self
            .heap
            .allocate(size_of::<Resource>() as u32 + resource.bytes)?;
        ram.write(address, bytemuck::bytes_of(&resource))?;
        Ok(address)
    }

    pub(crate) fn buffer(&mut self, ram: &mut Memory<'_>, bytes: u32) -> Result<u32> {
        self.resource(
            ram,
            Resource {
                references: 1,
                bytes,
                ..Resource::zeroed()
            },
        )
    }

    pub(crate) fn upload_buffer(
        &mut self,
        ram: &mut Memory<'_>,
        source: u32,
        bytes: u32,
    ) -> Result<u32> {
        let buffer = self.buffer(ram, bytes)?;
        let data = ram.bytes(source, bytes as usize)?.into_owned();
        ram.write(buffer + size_of::<Resource>() as u32, &data)?;
        Ok(buffer)
    }

    pub(crate) fn release(&mut self, ram: &mut Memory<'_>, address: u32) -> Result<u32> {
        if address == 0 {
            return Ok(0);
        }
        let resource: Resource = ram.read(address)?;
        let count = resource
            .references
            .checked_sub(1)
            .ok_or("Released RFD graphics resource")?;
        ram.write(address, &count.to_le_bytes())?;
        if count == 0 {
            if resource.id != 0 {
                self.retired.push(resource.id);
            }
            self.heap.release(address)?;
        }
        Ok(count)
    }

    pub(super) fn target(
        &mut self,
        ram: &mut Memory<'_>,
        [width, height]: [u32; 2],
        format: u32,
        pixels: Option<Arc<[u8]>>,
        name: Option<&str>,
    ) -> Result<u32> {
        if !(1..=2048).contains(&width) || !(1..=2048).contains(&height) {
            return Err("Invalid RFD texture size".into());
        }
        self.serial = self.serial.wrapping_add(1);
        let id = self.serial;
        let address = self.resource(
            ram,
            Resource {
                references: 1,
                id,
                width,
                height,
                format,
                bytes: 0,
            },
        )?;
        self.textures.insert(
            id,
            Texture {
                name: name.map(str::to_owned),
                width,
                height,
                format,
                pixels,
                revision: 0,
            },
        );
        Ok(address)
    }

    pub(super) fn empty_texture(
        &mut self,
        ram: &mut Memory<'_>,
        size: [u32; 2],
        format: u32,
    ) -> Result<u32> {
        self.target(ram, size, format, None, None)
    }

    pub(crate) fn upload(
        &mut self,
        ram: &mut Memory<'_>,
        source: u32,
        bytes: u32,
        name: Option<&str>,
    ) -> Result<u32> {
        let raw = ram.bytes(source, bytes as usize)?;
        let image = texture::dds(&raw).map_err(|e| {
            format!(
                "RFD texture {}: {e} ({:02x?})",
                self.serial.wrapping_add(1),
                raw.get(80..108).unwrap_or_default()
            )
        })?;
        let format = u32::from_le_bytes(raw[84..88].try_into().unwrap());
        drop(raw);
        self.target(ram, image.size, format, Some(image.rgba.into()), name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_joins_both_neighbors_and_uses_the_first_suitable_span() -> Result<()> {
        let mut heap = Heap::new(64, 320);
        let first = heap.allocate(1)?;
        let second = heap.allocate(32)?;
        let third = heap.allocate(15)?;
        let fourth = heap.allocate(48)?;
        let last = heap.allocate(64)?;
        assert!(heap.allocate(0).is_err());
        heap.release(third)?;
        heap.release(first)?;
        heap.release(last)?;
        heap.release(second)?;
        assert!(heap.release(second).is_err());
        assert_eq!(heap.allocate(64)?, first);
        assert_eq!(heap.allocate(0)?, third);
        heap.release(fourth)?;
        assert_eq!(heap.allocate(128)?, fourth);
        Ok(())
    }

    #[test]
    fn last_surface_release_keeps_pixels_through_the_current_frame() -> Result<()> {
        let mut data = [0; 256];
        let mut ram = Memory(&mut data);
        let mut graphics = Graphics {
            heap: Heap::new(16, 256),
            ..Graphics::default()
        };
        let address = graphics.empty_texture(&mut ram, [1, 1], 0x12)?;
        let id = Device::texture(&ram, address)?;
        graphics.movie(id, vec![1, 2, 3, 4])?;
        ram.write(address, &2u32.to_le_bytes())?;
        assert_eq!(graphics.release(&mut ram, address)?, 1);
        graphics.begin_frame();
        assert_eq!(graphics.release(&mut ram, address)?, 0);
        assert_eq!(
            graphics.textures[&id].pixels.as_deref(),
            Some(&[1, 2, 3, 4][..])
        );
        graphics.begin_frame();
        assert!(!graphics.textures.contains_key(&id));
        Ok(())
    }
}

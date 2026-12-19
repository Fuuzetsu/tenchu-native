//! Models and the remaining stage renderers share the live layer list.
//! Traversal starts at the head and follows the previous links.
use super::*;
use crate::host::op;

const LAYERS: u32 = 8;
const LINKED: u16 = 0x8000;
const SIZE: u32 = size_of::<Node>() as u32;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Node {
    pub(super) key: u32,
    pub(super) kind: u16,
    pub(super) mode: u16,
    pub(super) next: u32,
    pub(super) previous: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct List {
    pub(super) head: u32,
    tail: u32,
    markers: u32,
    ends: u32,
    vectors: u32,
    requests: u32,
    skipped: u32,
    last: u32,
}

pub(crate) fn stage(ram: &mut Memory<'_>, address: u32, mesh: u32) -> Result<()> {
    let mut node: Node = ram.read(address)?;
    node.key = 0;
    node.kind = 11;
    node.next = 0;
    node.previous = u32::MAX;
    ram.write(address, bytes_of(&node))?;
    ram.write(address + 16, bytes_of(&math::IDENTITY))?;
    ram.write(
        address + 80,
        bytes_of(&[[0f32, 0., 0., 1.], [0.; 4], [0.; 4]]),
    )?;
    ram.write(address + 0x700, &[0; 20])?;
    ram.write(address + 0x1a514, bytes_of(&mesh))
}

fn insert(ram: &mut Memory<'_>, id: u32, mut at: u32, marker: bool) -> Result<()> {
    let mut item: Node = ram.read(id)?;
    if !marker && item.kind & LINKED != 0 {
        return Ok(());
    }
    while at != u32::MAX {
        let node: Node = ram.read(at)?;
        if (!marker && item.kind == 2) || node.key > item.key {
            item.previous = at;
            item.next = node.next;
            item.kind |= LINKED;
            ram.write(id, bytes_of(&item))?;
            ram.write(at + 8, bytes_of(&id))?;
            ram.write(node.next + 12, bytes_of(&id))?;
            break;
        }
        at = node.previous;
    }
    Ok(())
}

impl List {
    pub(super) fn reset(&self, ram: &mut Memory<'_>) -> Result<()> {
        ram.write(self.head + 12, bytes_of(&self.tail))?;
        ram.write(self.tail + 8, bytes_of(&self.head))?;
        for i in 0..LAYERS {
            insert(ram, self.markers + SIZE * i, self.head, true)?;
            insert(ram, self.ends + SIZE * i, self.head, true)?;
        }
        ram.write(self.requests, &[0; 4])?;
        ram.write(self.skipped, &[0; 4])
    }
    fn init(&self, ram: &mut Memory<'_>) -> Result<()> {
        ram.write(
            self.head,
            bytes_of(&Node {
                previous: self.tail,
                ..Node::zeroed()
            }),
        )?;
        ram.write(
            self.tail,
            bytes_of(&Node {
                key: u32::MAX,
                next: self.head,
                previous: u32::MAX,
                ..Node::zeroed()
            }),
        )?;
        for i in 0..LAYERS {
            let marker = self.markers + SIZE * i;
            let end = self.ends + SIZE * i;
            ram.write(
                marker,
                bytes_of(&Node {
                    key: i << 28,
                    kind: 5,
                    mode: i as u16,
                    ..Node::zeroed()
                }),
            )?;
            ram.write(
                end,
                bytes_of(&Node {
                    key: 10,
                    mode: i as u16,
                    ..Node::zeroed()
                }),
            )?;
            insert(ram, marker, self.head, true)?;
            insert(ram, end, self.head, true)?;
            ram.write(self.vectors + 16 * i + 12, bytes_of(&1f32))?;
        }
        ram.write(self.requests, &[0; 4])?;
        ram.write(self.skipped, &[0; 4])?;
        ram.write(self.last, bytes_of(&-1i16))
    }

    pub(super) fn count(&self, ram: &mut Memory<'_>, skipped: bool) -> Result<()> {
        let addr = if skipped { self.skipped } else { self.requests };
        let n = ram.read::<u32>(addr)?.wrapping_add(1);
        ram.write(addr, bytes_of(&n))
    }

    pub(super) fn queue(
        &self,
        ram: &mut Memory<'_>,
        id: u32,
        mode: u32,
        priority: u32,
    ) -> Result<()> {
        let key = ((mode & 0x7000) << 16) + priority * 4;
        ram.write(id, bytes_of(&key))?;
        ram.write(id + 6, bytes_of(&(mode as u16)))?;
        let layer = key >> 28;
        if layer < LAYERS {
            let kind = ram.read::<u16>(id + 4)?;
            // Stage geometry is always placed immediately before the
            // next layer, even when other keys in this layer are equal.
            let marker = layer + u32::from(kind == 2);
            insert(ram, id, self.markers + marker * SIZE, false)?;
        }
        Ok(())
    }
}

pub(super) fn request(
    ram: &mut Memory<'_>,
    service: u32,
    [list, id, mode, _]: [u32; 4],
) -> Result<u32> {
    let list: List = ram.read(list)?;
    match service {
        op::InitModelList => list.init(ram)?,
        op::SubmitModelNode => {
            list.count(ram, false)?;
            list.queue(ram, id, mode, 0)?;
            return Ok(1);
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn equal_keys_stay_in_order_and_repeated_requests_do_not_relink() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let list = List {
            head: 64,
            tail: 80,
            markers: 96,
            ends: 224,
            vectors: 352,
            requests: 480,
            skipped: 484,
            last: 488,
        };
        list.init(&mut ram)?;
        let (a, b, c, stage) = (512, 528, 544, 560);
        for (id, priority) in [(a, 10), (b, 10), (c, 3)] {
            ram.write(id + 4, bytes_of(&1u16))?;
            list.queue(&mut ram, id, 0x1001, priority)?;
        }
        ram.write(stage + 4, bytes_of(&2u16))?;
        list.queue(&mut ram, stage, 0x1002, 0)?;
        list.queue(&mut ram, b, 0x1003, 1)?;
        let mut at = list.markers + SIZE;
        for expected in [c, a, b, stage, list.markers + 2 * SIZE] {
            let entry = ram.read::<Node>(at)?;
            assert_eq!(entry.previous, expected);
            assert_eq!(ram.read::<Node>(expected)?.next, at);
            at = expected;
        }
        assert_eq!(ram.read::<Node>(b)?.mode, 0x1003);
        Ok(())
    }
}

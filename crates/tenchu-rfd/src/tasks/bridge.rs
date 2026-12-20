//! Remaining task callbacks edit their own update function and group. Read
//! those fields immediately before dispatch. Callbacks may also traverse the live links.
use super::{Entry, Spec, Tasks};
use crate::{
    host::{Memory, op},
    pool::Pool,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const ACTIVE: u16 = 0x8000;
const CHANGE_PRIORITY: u16 = 0x4000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Header {
    update: u32,
    alternate: u32,
    priority: i16,
    flags: u16,
    previous: u32,
    next: u32,
    size: u32,
    next_priority: i16,
    group: u8,
    name: [u8; 5],
}

impl Header {
    fn new(update: u32, priority: i16, size: u32, label: [u8; 4]) -> Self {
        let mut name = [0; 5];
        let n = label.iter().position(|&c| c == 0).unwrap_or(4);
        name[..n].copy_from_slice(&label[..n]);
        Self {
            update,
            priority,
            size,
            group: 2,
            flags: ACTIVE,
            name,
            ..Self::zeroed()
        }
    }
}

impl Tasks {
    fn init(&mut self, ram: &mut Memory<'_>, pool: &mut Pool, idle: u32) -> Result<u32> {
        let size = size_of::<Header>() as u32;
        let head = pool.buffer(ram, size)?;
        let tail = pool.buffer(ram, size)?;
        let mut first = Header::new(idle, i16::MIN, size, *b"HEAD");
        first.group = 0;
        first.next = tail;
        let mut last = Header::new(idle, i16::MAX, size, *b"FOOT");
        last.group = 0;
        last.previous = head;
        ram.write(head, bytes_of(&first))?;
        ram.write(tail, bytes_of(&last))?;
        self.start(head, tail);
        Ok(head)
    }

    fn create(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        [update, priority, size, name]: [u32; 4],
    ) -> Result<u32> {
        self.schedule(
            ram,
            pool,
            Spec {
                callback: update,
                priority: priority as i16,
                size,
                label: ram.read(name)?,
                alternate: 0,
                group: 2,
            },
        )
    }

    pub fn schedule(&mut self, ram: &mut Memory<'_>, pool: &mut Pool, spec: Spec) -> Result<u32> {
        let Spec {
            callback,
            priority,
            size,
            label,
            alternate,
            group,
        } = spec;
        let id = pool.buffer(ram, size)?;
        let mut header = Header::new(callback, priority, size, label);
        header.alternate = alternate;
        header.group = group;
        let i = self.insert(Entry { id, priority });
        header.previous = self.order[i - 1].id;
        header.next = self.order[i + 1].id;
        ram.write(header.previous + 16, bytes_of(&id))?;
        ram.write(header.next + 12, bytes_of(&id))?;
        ram.write(id, bytes_of(&header))?;
        Ok(id)
    }

    pub(crate) fn display<T: Pod>(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        label: [u8; 4],
        priority: i16,
        [callback, alternate]: [u32; 2],
        state: &T,
    ) -> Result<()> {
        self.panel(ram, pool, label, priority, [callback, alternate], state)
            .map(|_| ())
    }

    pub(crate) fn panel<T: Pod>(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        label: [u8; 4],
        priority: i16,
        [callback, alternate]: [u32; 2],
        state: &T,
    ) -> Result<u32> {
        let task = self.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                label,
                priority,
                group: 2,
                size: (size_of::<Header>() + size_of::<T>()) as u32,
            },
        )?;
        ram.write(task + size_of::<Header>() as u32, bytes_of(state))?;
        Ok(task)
    }

    pub(crate) fn gameplay_suspended(&self) -> bool {
        self.gameplay != 0
    }

    pub(crate) fn suspend_gameplay(&mut self, value: i16) {
        self.gameplay = value;
    }

    pub(crate) fn suspend_actors(&mut self, value: i16) {
        self.actors = value;
    }

    pub(crate) fn destroy(ram: &mut Memory<'_>, task: u32) -> Result<()> {
        let flags = ram.read::<u16>(task + 10)?;
        ram.write(task + 10, bytes_of(&(flags & !ACTIVE)))
    }

    fn priorities(&mut self, ram: &mut Memory<'_>) -> Result<()> {
        let mut i = 1;
        let mut moved = false;
        while i + 1 < self.order.len() {
            let id = self.order[i].id;
            let flags = ram.read::<u16>(id + 10)?;
            if flags & CHANGE_PRIORITY != 0 {
                let priority = ram.read(id + 24)?;
                ram.write(id + 10, bytes_of(&(flags & !CHANGE_PRIORITY)))?;
                ram.write(id + 8, bytes_of(&priority))?;
                let at = self.change_priority(i, priority);
                moved |= at != i;
                // The next check follows the moved task's new link.
                i = at;
            }
            i += 1;
        }
        if moved {
            for pair in self.order.windows(2) {
                ram.write(pair[0].id + 16, bytes_of(&pair[1].id))?;
                ram.write(pair[1].id + 12, bytes_of(&pair[0].id))?;
            }
        }
        Ok(())
    }

    pub(crate) fn start_frame(
        &mut self,
        ram: &mut Memory<'_>,
        paused: bool,
        freeze: u32,
        repeat: u32,
    ) -> Result<()> {
        self.priorities(ram)?;
        self.begin(paused, ram.read::<i32>(freeze)? != 0, ram.read(repeat)?);
        ram.write(freeze, bytes_of(&u32::from(self.frozen)))
    }

    pub(crate) fn next(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
    ) -> Result<Option<(u32, u32)>> {
        while let Some(&Entry { id, .. }) = self.order.get(self.cursor) {
            let header: Header = ram.read(id)?;
            if header.flags & ACTIVE == 0 {
                self.order.remove(self.cursor);
                ram.write(header.previous + 16, bytes_of(&header.next))?;
                ram.write(header.next + 12, bytes_of(&header.previous))?;
                pool.release(id);
                continue;
            }
            self.cursor += 1;
            let callback = if self.alternate(header.group) {
                header.alternate
            } else {
                header.update
            };
            if callback != 0 {
                return Ok(Some((callback, id)));
            }
        }
        Ok(None)
    }

    pub fn request(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        op: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let a = args[0];
        match op {
            op::InitTasks => return self.init(ram, pool, a),
            op::CreateTask => return self.create(ram, pool, args),
            op::DestroyTask => Self::destroy(ram, a)?,
            op::SuspendActors => self.suspend_actors(a as i16),
            op::SuspendGameplay => self.suspend_gameplay(a as i16),
            op::GameplaySuspended => return Ok(self.gameplay as u32),
            _ => unreachable!(),
        }
        Ok(0)
    }
}

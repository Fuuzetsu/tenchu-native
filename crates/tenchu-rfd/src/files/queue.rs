//! A queued transfer runs as soon as it reaches the head. Its caller must
//! collect the result before the next transfer starts, even for cached data.
use super::{Files, path};
use crate::{
    host::{Memory, op},
    pool::Pool,
    tasks::{Spec, Tasks},
};
use std::collections::{HashMap, VecDeque};
use tenchu_assets::{ReadAt, Result};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Queue {
    occupied: u32,
    head: Option<(u32, u32)>,
    waiting: VecDeque<(u32, Transfer)>,
    resources: [Option<(u32, Signal)>; 8],
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, FileRead>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Signal {
    Flag(u32),
    Task(u32),
}

#[derive(serde::Serialize, serde::Deserialize)]
struct FileRead {
    state: State,
    done: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum State {
    Start(Transfer),
    Loading,
    Ready,
}

pub(crate) enum MapRead {
    Area,
    Bindings,
    Height,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Transfer {
    name: String,
    offset: u32,
    data: u32,
    size: u32,
    allocated: bool,
    write: bool,
}

fn resource_name(suffix: &str) -> Result<String> {
    let suffix = suffix
        .strip_suffix(";1")
        .ok_or("Invalid RFD resource suffix")?;
    path(&format!("d:/media/k2{suffix}"))
}

impl Transfer {
    pub(super) fn read(name: String, offset: u32, data: u32, size: u32) -> Self {
        Self {
            name,
            offset,
            data,
            size,
            allocated: false,
            write: false,
        }
    }

    pub(super) fn allocated(name: String, offset: u32, data: u32, size: u32) -> Self {
        Self {
            allocated: true,
            ..Self::read(name, offset, data, size)
        }
    }

    pub(super) fn write(name: String, offset: u32, data: u32, size: u32) -> Self {
        Self {
            write: true,
            ..Self::read(name, offset, data, size)
        }
    }

    fn execute(&self, files: &mut Files<impl ReadAt>, ram: &mut Memory<'_>) -> Result<()> {
        if self.write {
            return files.write(
                &self.name,
                self.offset,
                &ram.bytes(self.data, self.size as usize)?,
            );
        }
        // ReadAt fills the entire available range or reports a disc error.
        // A partial final sector leaves the rest of the destination alone.
        files.read_into(ram, &self.name, self.offset, self.data, self.size)?;
        Ok(())
    }
}

impl Queue {
    fn shutdown(&mut self, pool: &mut Pool) {
        for (_, job) in self.waiting.drain(..) {
            if job.allocated {
                pool.release(job.data);
            }
        }
        *self = Self::default();
    }
}

impl<S: ReadAt> Files<S> {
    pub(crate) fn start_read(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        suffix: &str,
        [buffer, size, done]: [u32; 3],
        callback: u32,
    ) -> Result<u32> {
        let name = resource_name(suffix)?;
        ram.write(done, &[0])?;
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                priority: 0x1001,
                size: 96,
                label: *b"F_Re",
                alternate: 0,
                group: 2,
            },
        )?;
        self.queue.tasks.insert(
            id,
            FileRead {
                state: State::Start(Transfer::read(name, 0, buffer, size)),
                done,
            },
        );
        Ok(id)
    }

    fn prepare(&mut self, ram: &mut Memory<'_>, pool: &mut Pool, args: u32) -> Result<Transfer> {
        let [allocate, filename, handle, mut size, offset] = ram.read::<[u32; 5]>(args)?;
        let name = resource_name(&ram.string(filename)?)?;
        if size == 0 {
            size = self.length(&name)?;
        }
        if allocate != 0 {
            pool.allocate(ram, handle, size)?;
            Ok(Transfer::allocated(name, offset, ram.read(handle)?, size))
        } else {
            Ok(Transfer::read(name, offset, ram.read(handle)?, size))
        }
    }

    pub(super) fn enqueue(&mut self, ram: &mut Memory<'_>, job: Transfer) -> Result<u32> {
        let id = self.queue.occupied.trailing_ones();
        if id == 32 {
            return Err("RFD file queue full".into());
        }
        if self.queue.head.is_none() {
            job.execute(self, ram)?;
            self.queue.head = Some((id, job.size));
        } else {
            self.queue.waiting.push_back((id, job));
        }
        self.queue.occupied |= 1 << id;
        Ok(id)
    }

    pub(super) fn poll(&mut self, ram: &mut Memory<'_>, id: u32) -> Result<u32> {
        let Some((head, size)) = self.queue.head else {
            return Ok(0);
        };
        if head != id {
            return Ok(0);
        }
        self.queue.occupied &= !(1 << id);
        self.queue.head = if let Some((next, job)) = self.queue.waiting.pop_front() {
            job.execute(self, ram)?;
            Some((next, job.size))
        } else {
            None
        };
        Ok(size)
    }

    fn resource(&mut self, ram: &mut Memory<'_>, job: Transfer, signal: Signal) -> Result<()> {
        let slot = self
            .queue
            .resources
            .iter()
            .position(Option::is_none)
            .ok_or("RFD resource queue full")?;
        let id = self.enqueue(ram, job)?;
        self.queue.resources[slot] = Some((id, signal));
        if let Signal::Flag(flag) = signal {
            ram.write(flag, &[0])?;
        }
        Ok(())
    }

    pub(crate) fn read_map(
        &mut self,
        ram: &mut Memory<'_>,
        stage: u32,
        kind: MapRead,
        [offset, size]: [u32; 2],
        buffer: u32,
        ready: u32,
    ) -> Result<()> {
        let maps = &self.areas(stage)?.maps;
        let name = resource_name(match kind {
            MapRead::Height => &maps.ground_file,
            MapRead::Bindings | MapRead::Area => &maps.area_file,
        })?;
        let job = match kind {
            MapRead::Area => Transfer::allocated(name, offset, buffer, size),
            _ => Transfer::read(name, offset, buffer, size),
        };
        self.resource(ram, job, Signal::Flag(ready))
    }

    pub(crate) fn read_results(
        &mut self,
        ram: &mut Memory<'_>,
        suffix: &str,
        buffer: u32,
        [offset, size]: [u32; 2],
        ready: u32,
    ) -> Result<()> {
        let job = Transfer::read(resource_name(suffix)?, offset, buffer, size);
        self.resource(ram, job, Signal::Flag(ready))
    }

    pub(crate) fn read_camera(
        &mut self,
        ram: &mut Memory<'_>,
        offset: u32,
        buffer: u32,
        size: u32,
        ready: u32,
    ) -> Result<()> {
        let job = Transfer::read("d:/media/k2/bin/cam.bin".into(), offset, buffer, size);
        self.resource(ram, job, Signal::Flag(ready))
    }

    pub(crate) fn read_enemies(
        &mut self,
        ram: &mut Memory<'_>,
        offset: u32,
        buffer: u32,
        size: u32,
        ready: u32,
    ) -> Result<()> {
        let job = Transfer::read("d:/media/k2/arc/en_sdata.bin".into(), offset, buffer, size);
        self.resource(ram, job, Signal::Flag(ready))
    }

    fn poll_resources(&mut self, ram: &mut Memory<'_>) -> Result<()> {
        // A later slot can become ready during this sweep. Do not revisit
        // a lower slot that was blocked by the previous head.
        for (i, pending) in self.queue.resources.into_iter().enumerate() {
            if let Some((id, signal)) = pending
                && self.poll(ram, id)? > 0
            {
                self.queue.resources[i] = None;
                match signal {
                    Signal::Flag(flag) => ram.write(flag, &[1])?,
                    Signal::Task(task) => {
                        self.queue
                            .tasks
                            .get_mut(&task)
                            .ok_or("Missing RFD read task")?
                            .state = State::Ready;
                    }
                }
            }
        }
        Ok(())
    }

    fn update_read(&mut self, ram: &mut Memory<'_>, task: u32) -> Result<u32> {
        let read = self
            .queue
            .tasks
            .get_mut(&task)
            .ok_or("Unknown RFD read task")?;
        match std::mem::replace(&mut read.state, State::Loading) {
            State::Start(mut job) => {
                if job.size == 0 {
                    job.size = self.length(&job.name)?;
                }
                self.resource(ram, job, Signal::Task(task))?;
            }
            State::Loading => {}
            State::Ready => {
                ram.write(read.done, &[1])?;
                self.queue.tasks.remove(&task);
                return Ok(1);
            }
        }
        Ok(0)
    }

    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::Read => return self.read_into(ram, &path(&ram.string(a)?)?, b, c, d),
            op::InitFiles => self.queue = Queue::default(),
            op::ShutdownFiles => self.queue.shutdown(pool),
            op::ReadResource => {
                let job = self.prepare(ram, pool, a)?;
                self.resource(ram, job, Signal::Flag(b))?;
                return Ok(1);
            }
            op::InitResourceReads => self.queue.resources.fill(None),
            op::PollResourceReads => self.poll_resources(ram)?,
            op::StartFileRead => {
                let [suffix, buffer, size, done] = ram.read::<[u32; 4]>(a)?;
                return self.start_read(
                    ram,
                    pool,
                    tasks,
                    &ram.string(suffix)?,
                    [buffer, size, done],
                    b,
                );
            }
            op::UpdateFileRead => return self.update_read(ram, a),
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn completion_sweep_passes_a_reused_slot_only_once() -> Result<()> {
        let mut files = crate::tests::files_from_disc()?;
        let mut bytes = [0xff; 128];
        let mut ram = Memory(&mut bytes);
        let name = "z:/staged";
        files.write(name, 0, b"abcdefgh")?;
        let read = |address| Transfer::read(name.to_owned(), 4, address, 8);
        files.resource(&mut ram, read(16), Signal::Flag(0))?;
        let gate = files.enqueue(&mut ram, read(32))?;
        files.resource(&mut ram, read(48), Signal::Flag(1))?;
        assert_eq!(files.poll(&mut ram, gate)?, 0);
        assert_eq!(ram.read::<[u8; 8]>(16)?, *b"efgh\xff\xff\xff\xff");
        assert_eq!(ram.read::<u32>(32)?, u32::MAX);
        files.poll_resources(&mut ram)?;
        assert_eq!(ram.read::<[u8; 2]>(0)?, [1, 0]);
        assert_eq!(ram.read::<[u8; 4]>(32)?, *b"efgh");
        files.resource(&mut ram, read(64), Signal::Flag(2))?;
        files.write(name, 4, b"AB")?;
        assert_eq!(files.poll(&mut ram, gate)?, 8);
        files.poll_resources(&mut ram)?;
        assert_eq!(ram.read::<[u8; 3]>(0)?, [1, 1, 0]);
        assert_eq!(ram.read::<[u8; 4]>(64)?, *b"AB\xff\xff");
        files.poll_resources(&mut ram)?;
        assert_eq!(ram.read::<[u8; 3]>(0)?, [1, 1, 1]);
        assert!(files.write("d:/default.xbe", 0, b"").is_err());
        Ok(())
    }
}

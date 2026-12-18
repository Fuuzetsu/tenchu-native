use super::{Ambience, Audio, Command, Frame, Kind, Locations, Random};
use crate::{
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use tenchu_assets::Result;

impl Kind {
    fn spec(self, callback: u32) -> Spec {
        let (label, size, priority, group, alternate) = match self {
            Self::River(_) => (*b"SEri", 108, 1, 17, callback),
            Self::Hive => (*b"BeeH", 84, 1, 17, 0),
            Self::Waterfall => (*b"04:W", 104, 32000, 17, callback),
            Self::Camera | Self::Resumed => (*b"03:0", 104, 32000, 2, 0),
            Self::Voice => (*b"17:0", 104, 32000, 2, 0),
        };
        Spec {
            callback,
            label,
            size,
            priority,
            group,
            alternate,
        }
    }
}

impl Ambience {
    pub(crate) fn register(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        callback: u32,
    ) -> Result<()> {
        for e in &mut self.tasks {
            let id = tasks.schedule(ram, pool, e.kind.spec(callback))?;
            e.task = id;
            let (point, kind) = match e.kind {
                Kind::Hive => (e.trigger.start, 1u32),
                Kind::Camera => ([0.; 3], 2),
                _ => continue,
            };
            // The area check and camera event still take a pointer to a
            // four-component vector in the task's storage.
            let [x, y, z] = point;
            ram.write(id + 32, bytemuck::bytes_of(&[x, y, z, 1.]))?;
            ram.write(id + 48, &kind.to_le_bytes())?;
        }
        Ok(())
    }

    pub(crate) fn step(
        &mut self,
        ram: &Memory<'_>,
        places: &Locations,
        audio: &mut Audio,
        rng: &mut Random,
        task: u32,
        frame: u32,
    ) -> Result<u32> {
        let Some(e) = self.tasks.iter_mut().find(|e| e.task == task) else {
            return Ok(Command::End as u32);
        };
        let frame: Frame = ram.read(frame)?;
        let command = e.update(&frame, places, audio, rng);
        if command == Command::End {
            e.task = 0;
        }
        Ok(command as u32)
    }
}

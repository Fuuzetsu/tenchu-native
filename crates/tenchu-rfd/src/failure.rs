//! Mission failure, including the transition from the live stage to the
//! character scene and both exits from its menu.
use crate::{
    audio::Song,
    host::{Host, Memory, op},
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Process {
    frames: u32,
    substep: u32,
    phase: u32,
    resume: u32,
    choice: u32,
}

impl Process {
    fn waiting(&mut self) -> bool {
        let before = self.frames;
        self.frames = before.wrapping_sub(1);
        before != 0
    }

    fn choose(&mut self) {
        self.phase = 34;
        self.resume = match self.choice {
            1 => 100,
            2 => 200,
            _ => return,
        };
        self.phase = 35;
    }
}

// A nonzero return asks the stage adapter for an operation. Synchronous
// callbacks re-enter with that operation number before the tick ends.
pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [mission, flags, previous, result]: [u32; 4],
) -> Result<u32> {
    let mut flow: Process = ram.read(mission + 32)?;
    let mut action = 0;
    match previous {
        20 => {
            flow.phase = 22;
            action = 22;
        }
        22 => {
            flow.phase = 23;
            action = 23;
        }
        23 => flow.phase += u32::from(result != 0),
        30 => {
            let id = *host
                .files
                .game_over
                .get((flags & 255) as usize)
                .ok_or("Invalid RFD stage layout")?;
            flow.phase += host.audio.request(
                &mut host.files,
                &mut host.pool,
                ram,
                op::LoadSong,
                [u32::from(id), 0, 0, 0],
            )?;
        }
        35 | 36 => match host.audio.song() {
            Song::Idle | Song::Fading => flow.phase = 37,
            Song::Loading | Song::Playing | Song::Stopped => flow.phase = 36,
            Song::Paused => {}
        },
        100 if result != 0 => {
            flow.phase = 101;
            action = 103;
        }
        100 => action = 102,
        101 if result != 0 => action = 102,
        101 => {}
        _ => match flow.phase {
            0 if host.audio.song() == Song::Idle => flow.phase = 2,
            0 | 1 => {
                flow.phase = 1 + host.audio.request(
                    &mut host.files,
                    &mut host.pool,
                    ram,
                    op::FadeMusic,
                    [850, flags >> 16, flags & 256, 0],
                )?;
            }
            2 => {
                flow.frames = 90;
                flow.phase = 3;
                action = 2;
            }
            3 => {
                if !flow.waiting() {
                    flow.frames = 90;
                    flow.phase = 20;
                    action = 3;
                }
            }
            20 => {
                if !flow.waiting() {
                    action = 20;
                }
            }
            21 | 22 => {
                flow.phase = 22;
                action = 22;
            }
            23 | 30 | 101 | 200 => action = flow.phase,
            24 => {
                flow.frames = 0;
                flow.phase = 30;
                action = 24;
            }
            31 => {
                ram.write(mission + 80, &[0])?;
                flow.phase = 32;
                action = 31;
            }
            32 if ram.read::<i8>(mission + 80)? != 0 => {
                flow.choice = 0;
                flow.phase = 33;
                action = 32;
            }
            33 | 34 => flow.choose(),
            35 => action = if flags & 512 != 0 { 36 } else { 35 },
            36 => {
                flow.phase += host.audio.request(
                    &mut host.files,
                    &mut host.pool,
                    ram,
                    op::CloseSong,
                    [0; 4],
                )?
            }
            37 if host.audio.song() == Song::Idle => flow.phase = flow.resume,
            100 if ram.read::<i8>(mission + 93)? != 0 => action = 100,
            100 => action = 102,
            _ => {}
        },
    }
    ram.write(mission + 32, bytemuck::bytes_of(&flow))?;
    Ok(action)
}

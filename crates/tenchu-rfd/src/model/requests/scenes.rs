//! The global loader, mid-mission replacements and menu screens share
//! the same task format. The ready byte belongs to the waiting task.
mod campaign;
mod extra;
mod menus;

use super::*;
use crate::tasks::{Spec, Tasks};
use tenchu_assets::darkness::layout::resources::List;

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Sources {
    models: Scene,
    stage: u32,
    other: u32,
    mission: u32,
    ending: [u32; 2],
    flags: u32,
    ready: u32,
    message: u32,
    file_read: u32,
    layout: u32,
    enemies: u32,
    reader: u32,
    fixed: u32,
    props: u32,
    paths: u32,
    cloth: u32,
    count: u32,
    bamboo: u32,
    bells: u32,
    block_count: u32,
    blocks: u32,
    objects: [u32; 4],
}

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Load {
    ready: u32,
    buffer: u32,
    reserved: u32,
    scene: u16,
    pad: u16,
    phase: u16,
    part: u16,
    index: u16,
    loaded: u8,
    tail: u8,
}

fn scene(stage: u32) -> u32 {
    match stage {
        1..=9 => stage + 2,
        10..=15 => 12,
        17 => 13,
        18 => 14,
        20 | 22..=25 => 15,
        21 => 16,
        26 => 17,
        29 | 30 => stage - 8,
        31 => 23,
        _ => 2,
    }
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    scene: u32,
    ready: u32,
    callback: u32,
    label: [u8; 4],
) -> Result<u32> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            priority: 4096,
            size: 0x1104,
            label,
            alternate: 0,
            group: 2,
        },
    )?;
    let load = Load {
        scene: scene as u16,
        ready,
        ..Load::zeroed()
    };
    ram.write(task + 32, bytes_of(&load))?;
    Ok(task)
}

struct Loader<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    src: Sources,
    task: u32,
    load: Load,
}

impl<S: ReadAt> Loader<'_, '_, S> {
    fn flags(&mut self, clear: u32, set: u32) -> Result<()> {
        let old = self.ram.read::<u32>(self.src.flags)?;
        self.ram
            .write(self.src.flags, bytes_of(&((old & !clear) | set)))
    }

    fn group(&mut self, name: &str) -> Result<bool> {
        self.host.load_group(self.ram, name, false)
    }

    fn advance(&mut self, ready: bool) {
        self.load.phase += u16::from(ready);
    }

    fn texture(&mut self, path: &str) -> Result<()> {
        let ready = self.group(path)?;
        self.advance(ready);
        Ok(())
    }

    fn model(&mut self, source: u32, slot: u32, flags: u32) -> Result<bool> {
        self.src.models.load(
            self.host,
            self.ram,
            &mut self.load.part,
            [source, slot, flags],
        )
    }

    fn slot(&mut self, slot: u32, flags: u32) -> Result<()> {
        let ready = self.model(slot, slot, flags)?;
        self.advance(ready);
        Ok(())
    }

    fn list(&mut self, requests: Option<[u16; 2]>) -> Result<()> {
        if let Some([slot, flags]) = requests {
            let slot = u32::from(slot);
            let source = if slot == 3 && self.host.tools.waves.is_some() {
                // The stage 21 double always uses its own mesh, even in solo.
                slot
            } else {
                self.src.models.source(self.ram, slot)?
            };
            if self.model(source, slot, u32::from(flags))? {
                self.load.index += 1;
            }
        } else {
            self.load.index = 0;
            self.load.phase += 1;
        }
        Ok(())
    }

    fn drop_slots(&mut self, slots: impl IntoIterator<Item = u32>) -> Result<()> {
        for slot in slots {
            self.host
                .drop_character(self.ram, self.src.models.slots, slot)?;
        }
        Ok(())
    }

    fn drop_list(&mut self, list: List) -> Result<()> {
        self.drop_slots(list.into_iter().map(|[slot, _]| u32::from(slot)))
    }

    fn reset_list(&mut self, phase: u16) {
        self.load.phase = phase;
        self.load.part = 0;
        self.load.index = 0;
    }

    fn run(&mut self) -> Result<bool> {
        match self.load.scene {
            0 => self.startup(),
            1 => self.common(),
            2..=11 | 13 | 17 | 21 | 22 => self.story(),
            12 | 15 | 16 => self.multi(),
            14 => self.demonstration(),
            18 => self.selection(),
            19 => self.preview(),
            20 => self.model(80, 80, OMIT_MOTION),
            23 => self.extra_stage(),
            _ => Err("Unknown RFD scene".into()),
        }
    }

    fn release(&mut self, index: u32) -> Result<()> {
        match index {
            0 => Ok(()),
            1 => self.release_common(),
            2..=11 | 13 | 17 | 21 | 22 => self.release_story(index),
            12 | 15 | 16 => self.release_multi(index),
            14 => self.drop_slots([32, 33, 34, 36, 47, 2, 6, 9, 86, 85, 88, 89, 90, 87, 92, 100]),
            18 => {
                self.drop_slots([2, 6, 9, 94])?;
                self.host.release_group(self.ram, "chr_sel_effect.con")
            }
            19 => {
                if let Some(name) = self.preview_file() {
                    self.host.release_group(self.ram, &name)?;
                }
                Ok(())
            }
            20 => self.drop_slots([80]),
            23 => self.release_extra_stage(),
            _ => Err("Unknown RFD scene release".into()),
        }
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::SceneIndex => return Ok(scene(a)),
        op::StartScene => return start(host, ram, a, b, c, *b"ScRe"),
        op::StartScenePair => {
            if a >= 6 {
                ram.write(b, &[1])?;
            } else {
                start(host, ram, a, b, c, *b"B-Re")?;
                ram.write(b, &[0])?;
            }
            return Ok(0);
        }
        _ => {}
    }
    let src = ram.read(a)?;
    let load = if matches!(service, op::StartSceneSwap | op::ReleaseScene) {
        Load::zeroed()
    } else {
        ram.read(b + 32)?
    };
    let mut loader = Loader {
        ram,
        host,
        src,
        task: b,
        load,
    };
    let done = match service {
        op::StartSceneSwap => {
            loader.start_swap(b, c)?;
            return Ok(0);
        }
        op::ReleaseScene => {
            loader.release(b)?;
            return Ok(0);
        }
        op::RunScene => loader.run()?,
        op::SwapScene => loader.swap()?,
        op::SwapScenePair => loader.pair()?,
        _ => unreachable!(),
    };
    let load = loader.load;
    ram.write(b + 32, bytes_of(&load))?;
    if done {
        ram.write(load.ready, &[1])?;
        Tasks::destroy(ram, b)?;
    }
    Ok(0)
}

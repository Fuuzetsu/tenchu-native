//! Three defeat scenes share a prompt. Each keeps its own loading order,
//! music cue, and delay before it can release its child tasks.
mod camera;
mod flowers;
mod leaves;
mod load;
mod models;
mod water;

use crate::{
    Pad,
    campaign::process::bits,
    files::unpack,
    graphics::overlay::{FROM_BLACK, TO_BLACK},
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const RIKIMARU: u32 = 0;
const AYAME: u32 = 1;
const TESSHU: u32 = 2;
const NODE: u32 = 0x1a518;
const FINISHED: u32 = 35;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    language: u32,
    pressed: u32,
    confirm: u32,
    cancel: u32,
    flags: u32,
    signals: u32,
    camera: u32,
    mesh: u32,
    stride: u32,
    device: u32,
    root: u32,
    paths: [u32; 2],
    files: u32,
    cloth: u32,
    bounds: u32,
    sources: u32,
    motion: u32,
    world: u32,
    effects: u32,
    layout: u32,
    callbacks: u32,
    text: u32,
    prompt: u32,
    read: u32,
    fog: u32,
    primary: u32,
    active: u32,
    projection: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    phase: u16,
    loaded: u8,
    finished: u8,
    result: u32,
    choice: u32,
    ready: u32,
    window: u32,
    delay: u32,
}

struct Tick<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    frame: Frame,
    task: u32,
    kind: u32,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn callback(&self, kind: u32) -> Result<u32> {
        self.ram.read(self.frame.callbacks + kind * 4)
    }
    fn child(&mut self, kind: u32, label: [u8; 4], priority: i16, size: u32) -> Result<u32> {
        let callback = self.callback(kind)?;
        self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback,
                alternate: 0,
                label,
                priority,
                size,
                group: 2,
            },
        )
    }
    fn message(&mut self, delay: u32) -> Result<()> {
        self.host.request(
            self.ram,
            op::DefeatText,
            [self.frame.text, self.kind, delay, self.task + FINISHED],
        )?;
        Ok(())
    }
    fn reveal(&mut self, scene: &mut Scene, duration: i32) -> Result<()> {
        bits(self.ram, self.frame.flags, 0x1800000, 0)?;
        self.host.graphics.overlay.fade.start(duration, FROM_BLACK);
        scene.phase = 30;
        Ok(())
    }
    fn leave(&mut self, scene: &mut Scene) {
        if self.kind == RIKIMARU {
            scene.phase = 40;
        } else {
            self.host.graphics.overlay.fade.start(140, TO_BLACK);
            scene.phase = 41;
        }
    }
    fn prompt(&mut self, scene: &mut Scene) -> Result<()> {
        let b = self.frame;
        let ready = scene.ready != 0;
        let cancel = b.pressed & b.cancel != 0;
        let confirm = b.pressed & b.confirm != 0;
        match scene.phase {
            30 | 31 => {
                if scene.phase == 30 {
                    let play = if self.kind == RIKIMARU {
                        let play = scene.delay == 0;
                        scene.delay = scene.delay.saturating_sub(1);
                        play
                    } else {
                        self.host.graphics.overlay.fade.complete()
                    };
                    if play && self.host.request(self.ram, op::PlaySong, [0; 4])? != 0 {
                        scene.phase = 31;
                    }
                }
                // Input is active even during the opening fade.
                if self.kind == AYAME {
                    scene.choice = 0;
                }
                if cancel {
                    if self.kind == RIKIMARU {
                        self.host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
                        scene.choice = 1;
                    }
                    scene.ready = 0;
                    scene.window = self.host.request(
                        self.ram,
                        op::OpenPrompt,
                        [b.layout, self.task + 44, b.prompt, 1],
                    )?;
                    scene.phase = 100;
                } else if b.pressed & u32::from(Pad::START) != 0 {
                    self.host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
                    scene.choice = 2;
                    self.leave(scene);
                }
            }
            100 if ready => scene.phase = 101,
            101 if confirm || cancel => {
                if confirm {
                    self.host.audio.stereo(39, Some(2), false, [0x3fff; 2]);
                }
                scene.ready = 0;
                self.host
                    .request(self.ram, op::ClosePrompt, [scene.window, 0, 0, 0])?;
                scene.phase = if confirm { 103 } else { 102 };
            }
            102 if ready => scene.phase = 31,
            103 if ready => {
                scene.choice = 1;
                self.leave(scene);
            }
            40 => {
                self.host.graphics.overlay.fade.start(140, TO_BLACK);
                scene.phase = 41;
            }
            _ => {}
        }
        Ok(())
    }

    fn update(&mut self, scene: &mut Scene) -> Result<u32> {
        if scene.phase < 30 {
            return match self.kind {
                RIKIMARU => self.load_rikimaru(scene),
                AYAME => self.load_ayame(scene),
                _ => self.load_tesshu(scene),
            };
        }
        if self.kind == TESSHU {
            self.feather_light()?;
        }
        match scene.phase {
            41 if self.host.graphics.overlay.fade.complete() => {
                if self.kind == AYAME {
                    scene.finished = 1;
                    let water = self.ram.read(self.task + 108)?;
                    Tasks::destroy(self.ram, water)?;
                    scene.phase = 1000;
                    return Ok(0);
                }
                scene.phase = 1000;
            }
            1000 => {
                scene.finished = 1;
                if self.kind == RIKIMARU {
                    bits(self.ram, self.frame.signals, 0, 1)?;
                }
                scene.phase += 1;
                return Ok(u32::from(self.kind == TESSHU) * 2);
            }
            1001 if self.kind == TESSHU => {
                self.host.release_group(self.ram, "gameover_tetu_E.con")?;
                let data: load::Track = self.ram.read(self.task + 72)?;
                self.host.pool.release(data.motion);
                self.host.pool.release(data.camera);
                scene.phase = 1003;
            }
            1001 => scene.phase += 1,
            1002 if self.kind == RIKIMARU => {
                let buffers: [u32; 3] = self.ram.read(self.task + 64)?;
                for addr in buffers {
                    self.host.pool.release(addr);
                }
                scene.phase += 1;
                return Ok(0);
            }
            1002 => {
                self.host.release_group(self.ram, "gameover2.con")?;
                self.host.release_group(self.ram, "gameover_aya_E.con")?;
                scene.phase = 1003;
            }
            _ => self.prompt(scene)?,
        }
        if scene.phase == 1003 {
            self.ram.write(scene.result, bytes_of(&scene.choice))?;
            Tasks::destroy(self.ram, self.task)?;
        } else if self.kind == TESSHU {
            crate::areas::rooms::reset_draws(self.ram, self.frame.mesh, self.frame.stride)?;
            for node in [self.task + 96, self.task + 96 + NODE] {
                self.host.request(
                    self.ram,
                    op::SubmitModelNode,
                    [self.frame.world, node, 0, 0],
                )?;
            }
        }
        Ok(if self.kind == TESSHU { 2 } else { 0 })
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [task, kind, address, _]: [u32; 4],
) -> Result<u32> {
    if op == op::OpenDefeat {
        let (label, priority, size) = match kind {
            RIKIMARU => (*b"GamO", 5, 188),
            AYAME => (*b"over", 32, 208),
            TESSHU => (*b"Over", 16, 96 + NODE * 2),
            _ => return Err("Invalid RFD defeat character".into()),
        };
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: address,
                label,
                priority,
                size,
                group: 2,
                alternate: 0,
            },
        )?;
        ram.write(id + 36, bytes_of(&task))?;
        return Ok(id);
    }
    let frame = ram.read(address)?;
    let mut tick = Tick {
        host,
        ram,
        frame,
        task,
        kind,
    };
    match kind {
        RIKIMARU | AYAME | TESSHU => {
            let mut scene: Scene = tick.ram.read(task + 32)?;
            let action = tick.update(&mut scene)?;
            tick.ram.write(task + 32, bytes_of(&scene))?;
            return Ok(action);
        }
        3 => tick.orbit()?,
        4 => tick.flower_camera()?,
        5 | 6 => tick.backdrop()?,
        7 | 8 => tick.bird()?,
        9 | 10 => tick.emitter()?,
        11 => tick.leaf()?,
        12 => tick.flower()?,
        13 => tick.wave()?,
        14 | 15 => tick.water()?,
        _ => return Err("Invalid RFD defeat task".into()),
    }
    Ok(0)
}

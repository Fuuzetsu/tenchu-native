//! Mission control around a K2V scene. Preparation can run through a
//! completed voice load immediately. Restoring the stage bank always
//! waits a tick. A stage exit drains audio without restoring controls.
use super::score;
use crate::{
    campaign::process::{Clock, bits},
    graphics::overlay::{FROM_BLACK, TO_BLACK},
    host::{Host, Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const LOAD_MASK: u32 = 0x1800000;
const PAL: u32 = 0x8000000;
const STAGE_BANK: u32 = 3;
const SCENE_BANK: u32 = 4;
const CHAIN: u16 = 2;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Story {
    clock: Clock,
    mission: u32,
    locks: u32,
    state: u32,
    requests: u32,
    stage_flags: u32,
    status: u32,
    mask: u32,
    step: u32,
    cut: u32,
    delay: u32,
    frame: u32,
    index: u32,
    ready: u32,
    swaps: u32,
    capacity: u32,
    captions: u32,
    route: u32,
    channels: u32,
    camera: u32,
    old_camera: u32,
    enabled: u32,
    voice: u32,
    text: u32,
    progress: u32,
    stage: u32,
    layout: u32,
    language: u32,
    subtitles: u32,
    scene: u32,
    count: u32,
    resume: u32,
    busy: u32,
    pending: u32,
    health: u32,
    controls: u32,
    clear: u32,
    players: u32,
    before: u32,
    after: u32,
    models: u32,
    prepare: u32,
    play: u32,
    idle: u32,
    done: u32,
    load: u32,
}
const _: () = assert!(size_of::<Story>() == 50 * 4);

impl Story {
    fn reset(&self, ram: &mut Memory<'_>) -> Result<()> {
        for p in [
            self.state,
            self.cut,
            self.stage_flags,
            self.requests,
            self.step,
            self.mask,
            self.status,
            self.frame,
        ] {
            ram.write(p, &[0; 2])?;
        }
        for p in [self.mission, self.capacity, self.captions] {
            ram.write(p, &[0; 4])?;
        }
        for p in [self.index, self.ready, self.swaps] {
            ram.write(p, &[0])?;
        }
        for p in [self.camera, self.old_camera] {
            ram.write(p, &[0; 12])?;
        }
        ram.write(self.delay, bytes_of(&-1i16))?;
        let flags: [u8; 5] = ram.read(self.progress)?;
        ram.write(self.route, &[flags[0], flags[2], flags[4], 0])?;
        ram.write(self.enabled, bytes_of(&1u16))?;
        let (voice, text) = match self.language {
            6 => (1, 1),
            3 | 4 => (1, self.subtitles),
            0 | 1 | 2 | 5 => (self.language, self.subtitles),
            _ => return Ok(()),
        };
        ram.write(self.voice, bytes_of(&(voice as u16)))?;
        ram.write(self.text, bytes_of(&(text as u16)))
    }
}

fn ambience(host: &mut Host<impl ReadAt>, stage: u32, start: bool) {
    let sound = match stage {
        0 | 16 => 3064,
        26 => 3470,
        _ => return,
    };
    if start {
        host.audio.stereo(sound, Some(23), true, [0x3fff; 2]);
    } else {
        host.audio.stop_effect(sound);
    }
}

struct Transition<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    s: Story,
    task: u32,
    phase: u16,
    index: usize,
}
impl<S: ReadAt> Transition<'_, '_, S> {
    fn music(&mut self) -> Result<()> {
        let mode = self.ram.read::<u16>(self.s.clock.mode)?;
        let pal = self.ram.read::<u32>(self.s.clock.flags)? & PAL;
        score::advance(self.host, self.ram, mode.into(), pal)
    }
    fn prepare(&mut self) -> Result<()> {
        let s = self.s;
        self.ram.write(s.state, bytes_of(&4u16))?;
        if self.phase == 0 {
            self.ram.write(s.pending, &[0; 4])?;
            self.ram.write(s.health, &[0; 4])?;
            ambience(self.host, s.stage, false);
            bits(self.ram, s.mission, 0, 9)?;
            let requests = self.ram.read::<u16>(s.requests)?;
            self.ram.write(s.requests, bytes_of(&(requests | 2)))?;
            self.host.graphics.overlay.fade.start(1, TO_BLACK);
            self.host
                .request(self.ram, op::DisableLights, [4, 0, 0, 0])?;
            self.host.request(self.ram, op::ClearFlames, [7, 0, 0, 0])?;
            self.ram.write(s.channels, &[0; 24])?;
            if s.scene == 1 {
                self.phase = 2;
                return Ok(());
            }
            let status = self.ram.read::<u16>(s.status)?;
            if status & CHAIN != 0 {
                self.ram.write(s.status, bytes_of(&(status & !6)))?;
                if status & 4 != 0 {
                    self.phase = 2;
                    return Ok(());
                }
            }
            let route = self.ram.read(s.route + s.layout)?;
            let bank = self
                .host
                .files
                .events
                .scenes(s.stage as usize, s.layout as usize, Some(route))?
                .files
                .get(self.index)
                .and_then(|scene| scene.voice_bank)
                .ok_or("Missing RFD voice bank")?;
            self.host.request(
                self.ram,
                op::SceneBank,
                [bank.into(), s.stage, s.layout.min(2), s.language],
            )?;
            self.ram.write(s.cut, &[0; 2])?;
            self.phase = 1;
        }
        if self.phase == 1
            && self
                .host
                .request(self.ram, op::PollBank, [SCENE_BANK, 0, 0, 0])?
                == 0
        {
            return Ok(());
        }
        bits(self.ram, s.clock.flags, LOAD_MASK, 0)?;
        self.phase = 0;
        self.ram.write(s.controls, &[0; 2])?;
        self.ram.write(self.task, bytes_of(&[s.play, s.idle]))
    }
    fn stop_channels(&mut self) -> Result<()> {
        for channel in 1..=24 {
            self.host
                .request(self.ram, op::StopChannel, [channel, 0, 0, 0])?;
        }
        Ok(())
    }
    fn exit(&mut self) -> Result<bool> {
        let s = self.s;
        self.ram.write(s.state, bytes_of(&64u16))?;
        if self.phase == 0 {
            bits(self.ram, s.clock.flags, 0, 0x1000000)?;
            self.stop_channels()?;
            self.phase = 1;
        }
        if self.phase == 1 {
            if self.host.events.music.busy() {
                self.music()?;
                return Ok(false);
            }
            self.phase = 2;
        }
        if self.phase == 2 {
            bits(self.ram, s.clock.flags, LOAD_MASK, 0)?;
            let address = self.ram.read::<u32>(s.players)? + 760;
            let requests = self.ram.read::<u16>(address)?;
            self.ram.write(address, bytes_of(&(requests | 2)))?;
            self.ram.write(s.mission, &[0; 4])?;
            self.phase = 3;
        }
        Ok(self.phase == 3)
    }

    fn finish(&mut self) -> Result<()> {
        let s = self.s;
        self.ram.write(s.state, bytes_of(&16u16))?;
        self.host
            .request(self.ram, op::StoryBlackout, [self.task, 0, 0, 0])?;
        if self.phase == 0 {
            self.host.graphics.overlay.fade.start(1, TO_BLACK);
            self.phase = 1;
        }
        if self.phase == 1 {
            bits(self.ram, s.clock.flags, 0, LOAD_MASK)?;
            self.stop_channels()?;
            self.phase = 2;
        }
        let chained = self.ram.read::<u16>(s.status)? & CHAIN != 0;
        match self.phase {
            2 => {
                if !self.host.events.music.busy() {
                    self.phase = 3;
                }
                return Ok(());
            }
            3 => {
                if s.busy != 0 {
                    return Ok(());
                }
                self.phase = if s.scene == 1 {
                    5
                } else if chained {
                    100
                } else {
                    if let Some(bank) = self.host.files.events.resume_bank(
                        s.stage as usize,
                        s.layout as usize,
                        self.index,
                    ) {
                        self.host.request(
                            self.ram,
                            op::StageBank,
                            [s.stage, s.layout, bank.into(), s.language],
                        )?;
                    }
                    4
                };
                return Ok(());
            }
            4 => {
                if self
                    .host
                    .request(self.ram, op::PollBank, [STAGE_BANK, 0, 0, 0])?
                    == 0
                {
                    return Ok(());
                }
                bits(self.ram, s.clock.flags, LOAD_MASK, 0)?;
            }
            _ => {}
        }
        if (s.stage, s.layout, self.index) == (4, 0, 2) {
            self.host
                .request(self.ram, op::SwapModels, [s.models, 2, 3, 0])?;
            self.host.request(
                self.ram,
                op::RestoreHealth,
                [0, s.players, s.before, s.after],
            )?;
            let status = self.ram.read::<u32>(s.players)? + 914;
            self.ram
                .write(status, &[self.ram.read::<u8>(status)? & !1])?;
        }
        self.phase = 0;
        if chained {
            bits(self.ram, s.clock.flags, 0, LOAD_MASK)?;
        } else {
            let pal = self.ram.read::<u32>(s.clock.flags)? & PAL != 0;
            self.host
                .graphics
                .overlay
                .fade
                .start(if pal { 37 } else { 45 }, FROM_BLACK);
            ambience(self.host, s.stage, true);
            if s.clear != 0 {
                self.ram.write(s.clear, bytes_of(&1u16))?;
            }
            bits(self.ram, s.clock.timer, 1, 0)?;
            bits(self.ram, s.locks, 9, 0)?;
            self.host
                .request(self.ram, op::CloseBank, [SCENE_BANK, 0, 0, 0])?;
            s.clock
                .change(self.ram, if s.resume == 2 { 3 } else { s.resume as u16 })?;
        }
        bits(self.ram, s.mission, !2, 0)?;
        self.ram.write(s.requests, &[0; 2])?;
        let next = if self.index >= s.count as usize {
            s.done
        } else {
            s.load
        };
        self.ram.write(self.task, bytes_of(&next))
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match operation {
        op::StoryScore => score::advance(host, ram, a, b)?,
        op::RestoreScore => host.events.music.restore(host.events.stage),
        op::StoryAmbience => ambience(host, a, b != 0),
        op::StoryReleased => {
            return Ok(u32::from(!matches!(a,0..=9|16|17|26|29..) || (b | c) == 0));
        }
        op::StoryReset => {
            let story: Story = ram.read(a)?;
            story.reset(ram)?;
            host.events.music.reset();
        }
        _ => {
            let s: Story = ram.read(a)?;
            let task = b;
            let phase = ram.read(task + 32)?;
            let index = usize::from(ram.read::<u8>(s.index)?);
            let mut update = Transition {
                host,
                ram,
                s,
                task,
                phase,
                index,
            };
            let mut result = 0;
            match operation {
                op::StoryBegin => {
                    update.ram.write(s.state, bytes_of(&2u16))?;
                    if phase == 0 {
                        bits(update.ram, s.clock.flags, 0, LOAD_MASK)?;
                        update.phase = 1;
                    }
                    result = u32::from(update.phase == 1);
                }
                op::StoryReady => {
                    update.phase = 0;
                    update.ram.write(task, bytes_of(&s.prepare))?;
                }
                op::StoryPrepare => {
                    update.prepare()?;
                    update.music()?;
                }
                op::StoryFinish => {
                    update.finish()?;
                    update.music()?;
                }
                op::StoryExit => result = u32::from(update.exit()?),
                _ => unreachable!(),
            }
            update.ram.write(task + 32, bytes_of(&update.phase))?;
            return Ok(result);
        }
    }
    Ok(0)
}

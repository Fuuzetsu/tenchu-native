use crate::{
    audio::Song,
    graphics::{packet::Sprite, queue::Blend},
    host::{Host, Memory, op},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Message {
    phase: u32,
    hero: u32,
    delay: i32,
    finished: u32,
    alpha: u32,
    parts: [Sprite; 7],
}

impl Message {
    fn tick<S>(&mut self, host: &mut Host<S>, japanese: bool) -> Result<()> {
        if self.phase == 0 {
            let layouts = &host.files.hud.game_over[usize::from(!japanese)];
            let layout = layouts
                .get(self.hero as usize)
                .ok_or("Invalid RFD game-over character")?;
            self.parts = std::array::from_fn(|i| Sprite::from_layout(&layout[i]));
            self.phase = 1;
        }
        match self.phase {
            1 => {
                self.delay -= 1;
                if self.delay < 0 {
                    self.phase = 2;
                }
            }
            2 => {
                self.alpha += 1;
                if self.alpha >= 128 {
                    self.phase = 3;
                }
            }
            _ => {}
        }
        let queue = &mut host.graphics.queue;
        queue.blend = Blend::Translucent;
        queue.select(46)?;
        // The last strip always uses its own opacity.
        for part in &mut self.parts[..6] {
            part.rgba = (self.alpha << 24) | 0x808080;
            queue.sprite(part);
        }
        queue.sprite(&self.parts[6]);
        Ok(())
    }
}

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
struct Prompt {
    result: u32,
    unused: [u32; 2],
    choice: u32,
    phase: i32,
    reserved: [u32; 9],
    message: Sprite,
    spare: Sprite,
}

impl Prompt {
    fn update<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [task, player, flags, mode]: [u32; 4],
    ) -> Result<u32> {
        let faded = host.graphics.overlay.fade.complete();
        match self.phase {
            -1 => {
                host.graphics
                    .overlay
                    .fade
                    .start(30, crate::graphics::overlay::TO_HALF_BLACK);
                self.message = Sprite::from_layout(&host.files.hud.continue_message);
                self.message.rgba &= 0xffffff;
                self.phase = 0;
                return Ok(1);
            }
            0 if !faded => return Ok(0),
            0 => self.phase = 1,
            1 | 2 => {
                let ready = self.phase == 2
                    || !matches!(ram.read::<i32>(player + 808)?, 23 | 24)
                    || ram.read::<i16>(player + 764)? >= 6;
                if ready {
                    self.phase = 2;
                    self.message.rgba += 0x10000000;
                    if self.message.rgba >> 24 >= 0xf0 {
                        self.message.rgba |= 0xff000000;
                        self.phase = 3;
                    }
                }
            }
            3 if flags & 6 != 0 => {
                let accept = flags & 2 != 0;
                host.audio
                    .stereo(if accept { 39 } else { 38 }, Some(2), false, [0x3fff; 2]);
                (self.choice, self.phase) = if accept { (1, 120) } else { (2, 100) };
            }
            100 if host.audio.song() != Song::Playing => self.phase = 110,
            100 | 101 => {
                let ok = host.audio.request(
                    &mut host.files,
                    &mut host.pool,
                    ram,
                    op::FadeMusic,
                    [550, mode, flags & 8, 0],
                )?;
                self.phase = if ok != 0 { 102 } else { 101 };
            }
            102 if faded => self.phase = 103,
            103 => match host.audio.song() {
                Song::Stopped => self.phase = 104,
                Song::Idle => self.phase = 120,
                _ => {}
            },
            104 | 110 => {
                if host.audio.request(
                    &mut host.files,
                    &mut host.pool,
                    ram,
                    op::CloseSong,
                    [0; 4],
                )? != 0
                {
                    self.phase = if self.phase == 104 { 120 } else { 111 };
                }
            }
            111 if faded => self.phase = 120,
            120 => {
                ram.write(self.result, bytes_of(&self.choice))?;
                Tasks::destroy(ram, task)?;
                return Ok(2);
            }
            _ => {}
        }
        let queue = &mut host.graphics.queue;
        queue.blend = Blend::Translucent;
        queue.select(self.message.texture as u32)?;
        queue.sprite(&self.message);
        Ok(0)
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [task, value, delay, finished] = args;
    match op {
        op::ContinuePrompt => {
            let state = Prompt {
                result: value,
                phase: -1,
                ..Prompt::zeroed()
            };
            host.tasks
                .panel(ram, &mut host.pool, *b"Cont", -1, [task, 0], &state)
        }
        op::StepContinue => {
            let mut state: Prompt = ram.read(task + 32)?;
            let action = state.update(host, ram, args)?;
            ram.write(task + 32, bytes_of(&state))?;
            Ok(action)
        }
        op::DefeatText => {
            let state = Message {
                hero: value,
                delay: delay as i32,
                finished,
                ..Message::zeroed()
            };
            host.tasks
                .panel(ram, &mut host.pool, *b"GOMe", 144, [task, 0], &state)
        }
        op::StepDefeatText => {
            let mut state: Message = ram.read(task + 32)?;
            if ram.read::<u8>(state.finished)? != 0 {
                Tasks::destroy(ram, task)?;
            } else {
                state.tick(host, value != 0)?;
                ram.write(task + 32, bytes_of(&state))?;
            }
            Ok(0)
        }
        _ => unreachable!(),
    }
}

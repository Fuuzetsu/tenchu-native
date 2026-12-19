//! The campaign and the stage 9 script await the same scroll task. It can
//! run while a story scene is active, independently of its caller.
use crate::{
    Pad,
    audio::Song,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const PAGES: usize = 17;
const FRAMES: u32 = 13950;
const SPEED: f32 = (PAGES as f32 * 480.) / FRAMES as f32;
const DEPTH: f32 = 0xffffff as f32 / 150994944.;

#[derive(Default, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Textures,
    Music,
    Close,
    Wait,
    Load,
    Play,
    Scroll,
    Tail,
    Skip,
    Skipping,
    End,
    Fade,
    Release,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Roll {
    task: u32,
    finished: u32,
    phase: Phase,
    start: u32,
    edges: [f32; PAGES + 1],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    tick: u32,
    pressed: u32,
    mode: u32,
    pal: u32,
    registers: u32,
}

impl Roll {
    fn draw(&mut self, queue: &mut Queue) -> Result<()> {
        queue.blend = Blend::Translucent;
        queue.rectangle(
            [[0x6c00, 0x7880, 0xfffff0, 0], [0x9400, 0x8780, 0, 0]],
            0x80000000,
            0,
        );
        // Repeated f32 subtraction drifts from an elapsed-time calculation.
        for y in &mut self.edges {
            *y -= SPEED;
        }
        for (i, pair) in self.edges.windows(2).enumerate() {
            if pair[0] < 480. && pair[1] >= 0. {
                queue.select(i as u32 + 205)?;
                queue.screen_sprite(
                    [64., pair[0], 576., pair[1]],
                    DEPTH,
                    0x80808080,
                    [0., 0., 1., 1.],
                );
            }
        }
        Ok(())
    }

    fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        input: Input,
    ) -> Result<u32> {
        use Phase::*;
        let elapsed = input.tick.wrapping_sub(self.start);
        match self.phase {
            Textures => {
                if host.load_group(ram, "staff_E.con", false)? {
                    self.phase = Music;
                }
                return Ok(0);
            }
            Music => {
                self.phase = match host.audio.song() {
                    Song::Idle => Load,
                    Song::Fading => Wait,
                    Song::Stopped | Song::Playing => Close,
                    _ => Music,
                };
                return Ok(0);
            }
            Close => {
                if host.request(ram, op::CloseSong, [0; 4])? != 0 {
                    self.phase = Wait;
                }
                return Ok(0);
            }
            Wait => {
                if host.audio.song() == Song::Idle {
                    self.phase = Load;
                }
                return Ok(0);
            }
            Load => {
                if host.request(ram, op::LoadSong, [32, 1, 0, 0])? != 0 {
                    self.phase = Play;
                }
                return Ok(0);
            }
            Play => {
                if host.request(ram, op::PlaySong, [0; 4])? == 0 {
                    return Ok(0);
                }
                self.start = input.tick;
                host.graphics.overlay.fade.start(60, FROM_BLACK);
                self.phase = Scroll;
                return Ok(1);
            }
            Scroll | Tail => {
                if matches!(self.phase, Scroll) && elapsed > FRAMES {
                    if host.request(ram, op::CloseSong, [0; 4])? == 0 {
                        self.draw(&mut host.graphics.queue)?;
                        return Ok(0);
                    }
                    self.phase = Tail;
                }
                if elapsed > FRAMES + 480 {
                    self.phase = End;
                } else if input.pressed & u32::from(Pad::START) != 0 {
                    self.phase = if host.audio.song() == Song::Playing {
                        Skip
                    } else {
                        End
                    };
                }
            }
            Skip => {
                if host.request(ram, op::FadeMusic, [850, input.mode, input.pal, 0])? != 0 {
                    self.start = input.tick;
                    host.graphics.overlay.fade.start(180, TO_BLACK);
                    self.phase = Skipping;
                }
            }
            Skipping => {
                if elapsed > 180 {
                    self.phase = Fade;
                }
            }
            End => {
                host.graphics.overlay.fade.start(300, TO_BLACK);
                self.phase = Fade;
            }
            Fade => {
                if host.graphics.overlay.fade.complete() {
                    self.phase = Release;
                }
            }
            Release => {
                if host.audio.song() == Song::Idle {
                    // The release request deliberately omits the language suffix.
                    host.release_group(ram, "staff.con")?;
                    ram.write(self.finished, bytes_of(&1u32))?;
                    Tasks::destroy(ram, self.task)?;
                    return Ok(2);
                }
            }
        }
        self.draw(&mut host.graphics.queue)?;
        Ok(0)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    if service == op::StartRoll {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                alternate: 0,
                group: 2,
                priority: 32690,
                size: c,
                label: *b"Staf",
            },
        )?;
        host.credits = Some(Roll {
            task,
            finished: b,
            phase: Phase::Textures,
            start: 0,
            edges: std::array::from_fn(|i| (i + 1) as f32 * 480.),
        });
        return Ok(task);
    }
    let mut roll = host
        .credits
        .take()
        .filter(|r| r.task == a)
        .ok_or("Missing RFD credits")?;
    let input = ram.read(b)?;
    let action = roll.update(host, ram, input)?;
    if action != 0 {
        ram.read::<crate::graphics::environment::Registers>(input.registers)?
            .roll(ram, action == 1)?;
    }
    if action != 2 {
        host.credits = Some(roll);
    }
    Ok(0)
}

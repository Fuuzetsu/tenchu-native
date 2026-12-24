//! Controller and save warnings use a vertically expanding dialog. The
//! pause and exit prompts have their own scheduled, tiled window.
use super::{
    packet::Sprite,
    queue::{Blend, Queue},
};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    ReadAt, Result,
    darkness::hud::{Atlas, SpriteLayout},
};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Dialog {
    frame: i32,
    duration: i32,
    depth: u32,
    art: u32,
}

impl Dialog {
    pub(crate) fn open(
        ram: &mut Memory<'_>,
        at: u32,
        art: u32,
        depth: u32,
        duration: i32,
    ) -> Result<()> {
        ram.write(
            at,
            bytes_of(&Self {
                art,
                ..Self::new(depth, duration)
            }),
        )
    }
    pub(crate) fn draw(q: &mut Queue, ram: &mut Memory<'_>, at: u32) -> Result<bool> {
        let mut d = ram.read::<Self>(at)?;
        let [x, y] = ram.read::<[i32; 2]>(d.art)?;
        let [width, height] = ram.read::<[i16; 2]>(d.art + 16)?;
        let opened = d.advance(q, [x, y], [width, height])?;
        ram.write(at, bytes_of(&d))?;
        Ok(opened)
    }

    pub(crate) fn new(depth: u32, duration: i32) -> Self {
        Self {
            depth,
            duration,
            frame: 0,
            art: 0,
        }
    }

    pub(crate) fn advance(
        &mut self,
        q: &mut Queue,
        [x, y]: [i32; 2],
        [width, height]: [i16; 2],
    ) -> Result<bool> {
        let center = (y + i32::from(height) / 2) as f32;
        let half =
            (f32::from(height) * (self.frame as f32 / self.duration as f32 / 2.)) as i32 as f32;
        let band = half.min(16.);
        let left = x as f32;
        let right = left + f32::from(width);
        let xs = [left, left + 16., right - 16., right];
        q.select(264)?;
        q.blend = Blend::Translucent;
        let mut row = |top, bottom, v: f32| {
            for (i, pair) in xs.windows(2).enumerate() {
                let u = i as f32 * 16.;
                q.screen_sprite(
                    [pair[0], top, pair[1], bottom],
                    self.depth as f32 / 150994944.,
                    0x80808080,
                    [u / 512., v / 256., (u + 16.) / 512., (v + 16.) / 256.],
                );
            }
        };
        row(center - half, center - half + band, 64.);
        if half > 16. {
            row(center - half + 16., center + half - 16., 80.);
        }
        row(center + half - band, center + half, 96.);
        self.frame += 1;
        let opened = self.frame > self.duration;
        self.frame = self.frame.min(self.duration);
        Ok(opened)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Bounds {
    style: i32,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
    depth: i32,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Axis {
    low: i32,
    high: i32,
    start: i32,
    end: i32,
}

impl Axis {
    fn new(pos: i16, extent: i16) -> Self {
        let last = pos.wrapping_add(extent).wrapping_sub(16);
        let center = pos.wrapping_add(((last.wrapping_sub(pos) / 16) >> 1) << 4);
        Self {
            low: i32::from(pos),
            high: i32::from(last),
            start: i32::from(center),
            end: i32::from(center) + 16,
        }
    }
    fn expand(&mut self) {
        self.start = (self.start - 32).max(self.low);
        self.end = (self.end + 32).min(self.high);
    }
    fn parts(&self) -> [(i32, i16); 3] {
        [
            (self.start, 16),
            (self.start + 16, (self.end - self.start - 16) as i16),
            (self.end, 16),
        ]
    }
}

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
enum Phase {
    Expanding,
    Open,
    Closing,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Prompt {
    task: u32,
    ready: u32,
    exit: bool,
    closing: bool,
    phase: Phase,
    depth: i32,
    x: Axis,
    y: Axis,
}

impl Prompt {
    fn open<S: ReadAt>(
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [layout, ready, callback, exit]: [u32; 4],
    ) -> Result<u32> {
        if host.graphics.prompt.is_some() {
            return Ok(0);
        }
        let bounds = ram.read::<Bounds>(layout)?;
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate: callback,
                priority: 0x7fbb,
                size: 368,
                label: *b"PopU",
                group: 2,
            },
        )?;
        host.graphics.prompt = Some(Self {
            task,
            ready,
            exit: exit != 0,
            closing: false,
            phase: Phase::Expanding,
            depth: bounds.depth,
            x: Axis::new(bounds.x, bounds.width),
            y: Axis::new(bounds.y, bounds.height),
        });
        Ok(task)
    }

    fn tick(&mut self, ram: &mut Memory<'_>) -> Result<bool> {
        match self.phase {
            Phase::Expanding => {
                self.x.expand();
                self.y.expand();
                // The left edge alone releases the caller.
                if self.x.start == self.x.low {
                    ram.write(self.ready, bytes_of(&1i32))?;
                    self.phase = Phase::Open;
                }
            }
            Phase::Open if self.closing => self.phase = Phase::Closing,
            Phase::Closing => {
                ram.write(self.ready, bytes_of(&1i32))?;
                Tasks::destroy(ram, self.task)?;
                return Ok(true);
            }
            _ => {}
        }
        Ok(false)
    }

    fn draw(&self, q: &mut Queue, hud: &Atlas, stage: u32, selection: u32) -> Result<()> {
        let art = &hud.prompts;
        q.blend = Blend::Translucent;
        for (j, (y, height)) in self.y.parts().into_iter().enumerate() {
            for (i, (x, width)) in self.x.parts().into_iter().enumerate() {
                let tile = SpriteLayout {
                    x,
                    y,
                    width,
                    height,
                    u: i as i16 * 16,
                    v: 64 + j as i16 * 16,
                    depth: self.depth,
                    ..art[4]
                };
                let mut border = Sprite::from_layout(&tile);
                border.uv[1] = [(tile.u + 16) * 16 - 8, (tile.v + 16) * 16 - 8];
                q.select(tile.texture)?;
                q.sprite(&border);
            }
        }
        if self.phase == Phase::Open {
            let indices: &[usize] = if self.exit {
                &[5]
            } else if selection == crate::input::console::RETURN_TO_TITLE {
                q.select(art[1].texture)?;
                title_label(q, art[1], true);
                &[2]
            } else if selection == 0 {
                &[0, 2]
            } else if stage == 28 {
                &[3, 2]
            } else {
                &[1, 2]
            };
            for &i in indices {
                q.select(art[i].texture)?;
                q.sprite(&Sprite::from_layout(&art[i]));
            }
        }
        Ok(())
    }
}

pub(crate) const TITLE_INSET: i32 = 32;

// The US disc's pause sheet has matching "RETURN TO ITEM SELECT SCREEN"
// lines with and without a question. Draw TITLE from T (TO), IT (ITEM)
// and LE (SELECT) so both new lines use the same lettering and glow.
pub(crate) fn title_label(q: &mut Queue, mut row: SpriteLayout, question: bool) {
    let shift = if question { 74 } else { 0 };
    row.x += TITLE_INSET;
    for (left, right) in [
        (0, 216 + shift),
        (190 + shift, 200 + shift),
        (218 + shift, 233 + shift),
        (284 + shift, 304 + shift),
        (326 + shift, 512),
    ] {
        row.u = left;
        row.width = right - left;
        q.sprite(&Sprite::from_layout(&row));
        row.x += i32::from(row.width);
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, c, d] = args;
    match service {
        op::WarningLayouts => ram.write(a, &host.files.hud.warnings)?,
        op::OpenDialog => Dialog::open(ram, a, b, c, d as i32)?,
        op::DrawDialog => return Ok(Dialog::draw(&mut host.graphics.queue, ram, a)?.into()),
        op::OpenPrompt => return Prompt::open(host, ram, args),
        op::ClosePrompt => {
            if let Some(window) = host.graphics.prompt.as_mut().filter(|w| w.task == a) {
                window.closing = true;
            }
        }
        op::TickPrompt => {
            if b == 12 {
                // A forced title return destroys the task without decrementing the window count.
                Tasks::destroy(ram, a)?;
                return Ok(0);
            }
            let window = host
                .graphics
                .prompt
                .as_mut()
                .filter(|w| w.task == a)
                .ok_or("Missing RFD prompt")?;
            let done = window.tick(ram)?;
            // The last border is submitted even on the task’s destruction tick.
            window.draw(&mut host.graphics.queue, &host.files.hud, c, d)?;
            if done {
                host.graphics.prompt = None;
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn asymmetric_exit_prompt_finishes_on_left_cap_and_defers_close() -> Result<()> {
    let mut ram = Memory(&mut [0; 128]);
    let mut window = Prompt {
        task: 64,
        ready: 4,
        exit: true,
        closing: false,
        phase: Phase::Expanding,
        depth: 0,
        x: Axis::new(48, 544),
        y: Axis::new(112, 112),
    };
    for _ in 0..7 {
        assert!(!window.tick(&mut ram)?);
    }
    assert_eq!(ram.read::<i32>(4)?, 0);
    assert!(!window.tick(&mut ram)?);
    assert_eq!(ram.read::<i32>(4)?, 1);
    assert_eq!(window.x.parts(), [(48, 16), (64, 512), (576, 16)]);
    window.closing = true;
    ram.write(4, &[0; 4])?;
    assert!(!window.tick(&mut ram)?);
    assert_eq!(ram.read::<i32>(4)?, 0);
    assert!(window.tick(&mut ram)?);
    assert_eq!(ram.read::<i32>(4)?, 1);
    Ok(())
}

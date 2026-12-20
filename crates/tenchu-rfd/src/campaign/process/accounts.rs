//! The offline Live menu has no signed-in account or device notifications.
//! Its task outlives the music fade and releases the archive independently.
use super::*;
use crate::{
    Pad,
    graphics::{
        dialog::Dialog,
        packet::Sprite,
        queue::{Blend, Queue},
    },
    tasks::Tasks,
};
use tenchu_assets::darkness::hud::{Accounts, SpriteLayout};

const ARCHIVE: &str = "live_E.con";

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Screen {
    choice: u32,
    phase: i32,
    layout: u32,
    dialog: Dialog,
}

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn accounts(&mut self) -> Result<()> {
        match self.flow.phase {
            0 | 1 => {
                self.flow.choice = 0;
                self.flow.phase += 1;
            }
            2 => self.flow.phase = 10,
            10 => {
                self.flow.choice = 0;
                let screen = Screen {
                    choice: self.task + 32 + offset_of!(Process, choice) as u32,
                    phase: -3,
                    ..Screen::zeroed()
                };
                self.host.tasks.panel(
                    self.ram,
                    &mut self.host.pool,
                    *b"LMai",
                    30000,
                    [callback(op::AccountScreen), 0],
                    &screen,
                )?;
                self.flow.phase = 11;
            }
            11 if self.flow.choice == 1000 => self.flow.phase = 100,
            100 if self.host.audio.song() == Song::Idle => self.title()?,
            _ => {}
        }
        Ok(())
    }
}

fn sprite(q: &mut Queue, art: &SpriteLayout) -> Result<()> {
    q.select(art.texture)?;
    q.blend = Blend::Translucent;
    q.sprite(&Sprite::from_layout(art));
    Ok(())
}

impl Screen {
    fn draw(&mut self, previous: i32, q: &mut Queue, art: &Accounts) -> Result<()> {
        let help = matches!(previous, 5..=7) && {
            let box_art = art.panels[self.layout as usize];
            self.dialog
                .advance(q, [box_art.x, box_art.y], [box_art.width, box_art.height])?
        };
        for layout in &art.background {
            sprite(q, layout)?;
        }
        if self.phase >= 3 {
            sprite(q, &art.heading)?;
            sprite(q, &art.prompts[30])?;
        }
        if help {
            if previous == 7 {
                sprite(q, &art.prompts[31])?;
                for index in [30, 31] {
                    let mut arrow = art.panels[index];
                    arrow.rgba = 0x40808080;
                    sprite(q, &arrow)?;
                }
            } else {
                sprite(q, &art.panels[if previous == 5 { 10 } else { 32 }])?;
                sprite(q, &art.prompts[0])?;
                sprite(q, &art.prompts[9])?;
            }
        }
        Ok(())
    }
}

pub(super) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    w: World,
) -> Result<u32> {
    let mut s = ram.read::<Screen>(task + 32)?;
    let previous = s.phase;
    let buttons = w.pressed as u16;
    let mode = u32::from(ram.read::<u16>(w.clock.mode)?);
    let pal = ram.read::<u32>(w.clock.flags)? & 0x8000000;
    let song = host.audio.song();
    if previous >= 0 {
        host.request(ram, op::TextDepth, [0xffffff, 0, 0, 0])?;
    }
    match previous {
        -3 => {
            w.clock.change(ram, 1)?;
            host.graphics.overlay.fade.finish(TO_BLACK);
            s.phase = -2;
        }
        -2 if host.load_group(ram, ARCHIVE, false)? => s.phase = -1,
        -1 => {
            host.graphics.overlay.fade.start(15, FROM_BLACK);
            bits(ram, w.clock.flags, LOAD_MASK, 0)?;
            s.phase = 0;
        }
        0 => {
            bits(ram, w.clock.flags, LOAD_MASK, 0)?;
            s.phase = 1;
        }
        1 if host.request(ram, op::LoadSong, [10, 1, 0, 0])? != 0 => {
            host.request(ram, op::PlaySong, [0; 4])?;
            s.phase = 2;
        }
        2 => {
            bits(ram, w.clock.flags, LOAD_MASK, 0)?;
            s.phase = 3;
        }
        3 | 4 => s.phase = 5,
        5 if buttons & Pad::A != 0 => s.phase = 6,
        5 if buttons & Pad::B != 0 => s.phase = 7,
        6 => {
            if buttons & Pad::B != 0 {
                s.phase = 4;
            }
            if buttons & Pad::A != 0 {
                return Ok(DASHBOARD);
            }
        }
        7 if buttons & Pad::Y != 0 => s.phase = 6,
        7 if buttons & Pad::B != 0 => {
            ram.write(s.choice, bytes_of(&1000u32))?;
            s.phase = 1000;
        }
        1000 | 1001 => {
            s.phase = match song {
                Song::Playing => 1002,
                Song::Stopped => 1006,
                _ => 1001,
            }
        }
        1002 if host.request(ram, op::FadeMusic, [550, mode, pal, 0])? != 0 => {
            host.graphics.overlay.fade.start(30, TO_BLACK);
            s.phase = 1003;
        }
        1003 if host.graphics.overlay.fade.complete() => s.phase = 1004,
        1004 if song == Song::Stopped => s.phase = 1005,
        1004 if song == Song::Idle => s.phase = 1008,
        1005 if host.request(ram, op::CloseSong, [0; 4])? != 0 => s.phase = 1008,
        1006 if host.request(ram, op::CloseSong, [0; 4])? != 0 => {
            host.graphics.overlay.fade.start(30, TO_BLACK);
            s.phase = 1007;
        }
        1007 if host.graphics.overlay.fade.complete() => s.phase = 1008,
        1008 => s.phase = 1009,
        1009 => {
            host.release_group(ram, ARCHIVE)?;
            bits(ram, w.clock.flags, 0, LOADING)?;
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        _ => {}
    }
    if previous >= 0 && s.phase < 1003 {
        s.draw(
            previous,
            &mut host.graphics.queue,
            &host.files.hud.title.accounts,
        )?;
        if previous != s.phase {
            s.layout = if s.phase == 7 { 8 } else { 0 };
            s.dialog = Dialog::new(0xffffff, 10);
        }
    }
    ram.write(task + 32, bytes_of(&s))?;
    Ok(0)
}

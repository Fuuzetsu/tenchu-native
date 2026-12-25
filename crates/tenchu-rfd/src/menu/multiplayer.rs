//! The roster and stage selector share a background, controller ports and
//! music. Falling tiles keep their own scheduler slots below the portraits.
mod roster;
mod stage;
use super::{Keys, PAL, Pad, draw, left, show, top};
use crate::{
    audio::Song,
    campaign::process::bits,
    graphics::{
        dialog::Dialog,
        overlay::{FROM_BLACK, FROM_WHITE, TO_BLACK},
        packet::Sprite,
        queue::Blend,
    },
    host::{Host, Memory, op},
    save::Progress,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    ReadAt, Result,
    darkness::hud::{Multiplayer, SpriteLayout},
};

const GROUPS: [&str; 3] = [
    "multi_back_E.con",
    "multi_chara_E.con",
    "multi_mission_E.con",
];
const MOVE_FLAMES: u32 = 16;
const STAGE_SELECT: u32 = 32;
const CLEAR_REPEAT: u32 = 64;
const STOP_SMOKE: u32 = 128;
const STOP_WIND: u32 = 256;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    pad: [Keys; 2],
    mode: u32,
    flags: u32,
    progress: u32,
    both: u32,
    missing: u32,
    dialog: u32,
    warning: u32,
    draw: u32,
    backdrop: u32,
    panel: u32,
    camera: u32,
    stage: u32,
    time: u32,
    characters: [u32; 2],
    flames: [[f32; 4]; 2],
}

#[derive(Default, PartialEq)]
enum Screen {
    #[default]
    Open,
    Music,
    Roster,
    Stage,
}

#[derive(Default)]
pub(crate) struct Menu {
    task: u32,
    result: u32,
    versus: bool,
    initial_stage: usize,
    screen: Screen,
    phase: u8,
    timer: i32,
    offset: i32,
    cursor: [usize; 2],
    previous: [usize; 2],
    confirmed: [bool; 2],
    extra: [Option<usize>; 2],
    time: usize,
    last_time: usize,
    warning: bool,
    tiles: Vec<Sprite>,
    grid: [i8; 24],
    backdrop: u32,
    panels: Vec<Panel>,
}
struct Panel {
    id: u32,
    tile: Sprite,
    delay: i32,
    speed: i32,
}
struct Tick<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    input: Input,
    progress: Progress,
    action: u32,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn task(&mut self, priority: i16, size: u32, label: [u8; 4]) -> Result<u32> {
        self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback: self.input.draw,
                alternate: 0,
                group: 2,
                priority,
                size,
                label,
            },
        )
    }
    fn sound(&mut self, id: u16) {
        self.host
            .audio
            .stereo(id, Some(if id == 39 { 2 } else { 1 }), false, [0x3fff; 2]);
    }
    fn fade_music(&mut self) -> Result<bool> {
        let pal = self.ram.read::<u32>(self.input.flags)? & PAL;
        Ok(self.host.audio.song() != Song::Playing
            || self
                .host
                .request(self.ram, op::FadeMusic, [550, self.input.mode, pal, 0])?
                != 0)
    }
}

pub struct FighterPicker {
    pub choices: &'static [crate::arena::Fighter],
    pub cursor: [Option<usize>; 2],
    pub confirmed: [bool; 2],
}

impl<S: ReadAt> crate::Game<S> {
    pub fn fighter_picker(&self) -> Option<FighterPicker> {
        let menu = self.host.multiplayer.as_ref()?;
        (menu.screen == Screen::Roster
            && matches!(menu.phase, 10 | 11 | 100 | 101)
            && !menu.warning)
            .then(|| FighterPicker {
                choices: menu.extras(),
                cursor: menu.extra,
                confirmed: menu.confirmed,
            })
    }

    /// Start at the native two-pad roster. Both players can still change the
    /// room's suggested mission on the following stage screen.
    pub fn advance_to_coop(&mut self, stage: u8) -> Result<()> {
        let row = self.host.files.hud.multiplayer.stages[0]
            .iter()
            .position(|&id| id == i16::from(stage))
            .ok_or("Unknown RFD co-op mission")?;
        self.advance_to_multiplayer()?;
        for tick in 0..600 {
            if let Some(menu) = &mut self.host.multiplayer {
                if menu.versus {
                    return Err("RFD opened the versus roster instead of co-op".into());
                }
                menu.initial_stage = row;
                self.set_multiplayer_unlocked(true);
                return Ok(());
            }
            let mut pad = Pad::default();
            if tick % 20 == 0 && self.state.mode == 1 && self.state.title_phase == 11 {
                pad.buttons = if self.state.title_cursor == 0 {
                    Pad::DOWN
                } else {
                    Pad::A
                };
            }
            self.tick([Some(pad), Some(Pad::default()), None, None])?;
        }
        Err("RFD did not enter the co-op roster".into())
    }
}

impl Menu {
    fn step<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>) -> Result<()> {
        if self.screen == Screen::Open {
            self.backdrop = t.task(15000, t.input.backdrop, *b"Scre")?;
            super::portrait_camera(t.ram, t.input.camera)?;
            bits(t.ram, t.input.flags, 0x4000000, 0)?;
            t.ram.write(t.input.both, bytes_of(&1i32))?;
            self.screen = Screen::Music;
        }
        if let Some(arena) = t.host.tools.arena.as_ref() {
            let config = arena.config.clone();
            t.ram.write(t.host.layout.ports, bytes_of(&[0i32, 1]))?;
            for (address, &character) in t.input.characters.iter().zip(&config.fighters) {
                t.ram.write(*address, bytes_of(&u16::from(character)))?;
            }
            t.ram
                .write(t.input.stage, bytes_of(&i16::from(config.stage)))?;
            t.ram.write(t.input.time, bytes_of(&3i16))?;
            bits(t.ram, t.input.flags, 0, 0x4000000)?;
            t.ram.write(t.input.both, bytes_of(&0i32))?;
            t.action |= CLEAR_REPEAT;
            return self.close(t, 1);
        }
        match self.screen {
            Screen::Music => {
                if t.host.request(t.ram, op::PlaySong, [0; 4])? != 0 {
                    self.screen = Screen::Roster;
                    bits(t.ram, t.input.flags, 0x1800000, 0)?;
                }
            }
            Screen::Roster => self.roster(t)?,
            Screen::Stage => self.stages(t)?,
            Screen::Open => unreachable!(),
        }
        Ok(())
    }

    fn close<S: ReadAt>(&mut self, t: &mut Tick<'_, '_, S>, result: u32) -> Result<()> {
        if result == 1 {
            t.host.tools.roster = self.extra.map(|entry| entry.map(|i| self.extras()[i].id));
        }
        if result == 2 {
            // Leaving the fighter roster cancels this custom launch.
            t.host.tools.waves = None;
        }
        t.action |= STOP_SMOKE;
        for group in GROUPS {
            t.host.release_group(t.ram, group)?;
        }
        t.ram.write(self.result, bytes_of(&result))?;
        Tasks::destroy(t.ram, self.task)?;
        self.task = 0;
        Ok(())
    }

    fn part<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>, task: u32) -> Result<()> {
        let q = &mut host.graphics.queue;
        if task == self.backdrop {
            if ram.read::<u32>(self.result)? != 0 {
                Tasks::destroy(ram, task)?;
                self.backdrop = 0;
                return Ok(());
            }
            q.blend = Blend::Translucent;
            return show(
                q,
                &Sprite::from_layout(&host.files.hud.multiplayer.backdrop),
            );
        }
        let index = self
            .panels
            .iter()
            .position(|p| p.id == task)
            .ok_or("Missing RFD roster panel")?;
        let panel = &mut self.panels[index];
        let tile = &mut panel.tile;
        if panel.delay >= 0 {
            panel.delay -= 1;
        } else {
            tile.corners[0][1] += (panel.speed >> 1) << 4;
            tile.corners[1][1] = tile.corners[0][1] + tile.height;
            tile.height = (tile.height - 24).max(0);
        }
        q.blend = Blend::Translucent;
        show(q, tile)?;
        if tile.corners[0][1] > (2192 << 4) {
            Tasks::destroy(ram, task)?;
            self.panels.swap_remove(index);
        }
        Ok(())
    }
}
pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    if service == op::StartRoster {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                priority: 25000,
                group: 2,
                size: c,
                label: *b"MSel",
                alternate: 0,
            },
        )?;
        host.tools.roster = [None; 2];
        host.multiplayer = Some(Box::new(Menu {
            task,
            result: b,
            versus: ram.read::<u8>(b)? != 0,
            ..Default::default()
        }));
        ram.write(b, bytes_of(&0u32))?;
        return Ok(task);
    }
    if service == op::LoadRoster {
        host.graphics.overlay.fade.finish(TO_BLACK);
        for group in GROUPS {
            host.load_group(ram, group, true)?;
        }
        return Ok(0);
    }
    let mut menu = host
        .multiplayer
        .take()
        .ok_or("Missing RFD multiplayer menu")?;
    let action = if service == op::StepRosterPart {
        menu.part(host, ram, a)?;
        0
    } else {
        let input: Input = ram.read(a)?;
        let mut progress: Progress = ram.read(input.progress)?;
        if host.tools.unlock_multiplayer || host.tools.waves.is_some() {
            progress.unlock_stages();
        }
        let mut tick = Tick {
            host,
            ram,
            input,
            progress,
            action: 0,
        };
        menu.step(&mut tick)?;
        tick.ram.write(a, bytes_of(&tick.input))?;
        tick.action
    };
    if menu.task != 0 || menu.backdrop != 0 || !menu.panels.is_empty() {
        host.multiplayer = Some(menu);
    }
    Ok(action)
}

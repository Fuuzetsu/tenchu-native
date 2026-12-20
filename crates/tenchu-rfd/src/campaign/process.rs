//! Campaign task shared by the front end, in-game stage and results.
//! Operations that invoke other tasks resume in the same scheduler tick.
mod accounts;
mod attract;
mod exit;
mod load;
mod menus;
mod play;
mod results;
pub(crate) mod revive;
pub(crate) mod tempo;

use crate::{
    audio::Song,
    graphics::overlay::{FROM_BLACK, TO_BLACK},
    host::{Host, Memory, op},
    save::{Progress, SaveData},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::mem::offset_of;
use tenchu_assets::{ReadAt, Result};

include!(concat!(env!("OUT_DIR"), "/mission.rs"));

const PAUSED: u32 = 0x80000000;
const SPLIT: u32 = 0x4000000;
const LOADING: u32 = 0x1000000;
const LOAD_MASK: u32 = 0x1800000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Clock {
    pub(crate) mode: u32,
    previous: u32,
    pub(crate) flags: u32,
    pub(crate) timer: u32,
    pub(crate) frames: u32,
}

pub(crate) fn bits(ram: &mut Memory<'_>, address: u32, clear: u32, set: u32) -> Result<()> {
    let word = ram.read::<u32>(address)?;
    ram.write(address, bytes_of(&((word & !clear) | set)))
}

impl Clock {
    pub(crate) fn change(&self, ram: &mut Memory<'_>, next: u16) -> Result<u16> {
        let old = ram.read::<u16>(self.mode)?;
        if !matches!(old, 12 | 13) {
            ram.write(self.previous, bytes_of(&old))?;
            ram.write(self.mode, bytes_of(&next))?;
        }
        Ok(old)
    }
    fn swap(&self, ram: &mut Memory<'_>) -> Result<u16> {
        let saved = ram.read(self.previous)?;
        self.change(ram, saved)?;
        ram.read(self.mode)
    }
    fn set(&self, ram: &mut Memory<'_>, next: u16) -> Result<()> {
        if ram.read::<u16>(self.mode)? != 13 {
            ram.write(self.previous, bytes_of(&next))?;
            ram.write(self.mode, bytes_of(&next))?;
        }
        Ok(())
    }
    pub(crate) fn tick(&self, ram: &mut Memory<'_>) -> Result<()> {
        let mut frames = ram.read::<[u32; 4]>(self.frames)?;
        frames[0] = frames[0].wrapping_add(1);
        frames[1] = frames[1].wrapping_add(1);
        if ram.read::<u32>(self.flags)? & PAUSED == 0 {
            frames[3] = frames[3].wrapping_add(1);
            if ram.read::<u32>(self.timer)? & 1 == 0 {
                frames[2] = frames[2].wrapping_add(1);
            }
        }
        ram.write(self.frames, bytes_of(&frames))
    }
    fn control(&self, ram: &mut Memory<'_>, operation: u32, value: u16) -> Result<u32> {
        match operation {
            op::AdvanceTimers => self.tick(ram)?,
            op::InitTimers => {
                // The mission timer is reset later, when the opening fade ends.
                ram.write(self.frames, &[0; 8])?;
                ram.write(self.frames + 12, &[0; 4])?;
            }
            op::SetMode => self.set(ram, value)?,
            op::ChangeMode => return Ok(u32::from(self.change(ram, value)?)),
            op::SwapMode => return Ok(u32::from(self.swap(ram)?)),
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct World {
    clock: Clock,
    stage: u32,
    layout: u32,
    signals: u32,
    effects: u32,
    blend: u32,
    locks: u32,
    display: u32,
    gray: u32,
    value: u32,
    stage_step: u32,
    returning: u32,
    exiting: u32,
    interrupted: u32,
    lobby: u32,
    common: u32,
    starts: u32,
    continues: u32,
    movie: u32,
    stop_movie: u32,
    credits: u32,
    playing: u32,
    players: u32,
    progress: u32,
    retry: u32,
    items: u32,
    backup: u32,
    save: u32,
    defaults: u32,
    saving: u32,
    listener: u32,
    title: u32,
    startup: u32,
    opening: u32,
    load: u32,
    run: u32,
    failure: u32,
    finish: u32,
    exit: u32,
    selection: u32,
    ending: u32,
    roll: u32,
    results: u32,
    coop: u32,
    session: u32,
    login: u32,
    pressed: u32,
    stage_id: u32,
    number: u32,
    variant: u32,
    single: u32,
    multiplayer: u32,
    missions: u32,
    preview: u32,
    ports: u32,
    layout_id: u32,
    recovery: revive::Recovery,
    controller: u32,
    limits: u32,
    timer: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Process {
    frames: u32,
    substep: u32,
    phase: u32,
    resume: u32,
    choice: u32,
    reserved: u32,
    scene: u32,
    player: u32,
    second: u32,
    extra: u32,
    progress: f32,
    result: u32,
    ready: i8,
    padding: [u8; 3],
    loading: i32,
    idle: i16,
    limit: i16,
    skip: i8,
    retries: i8,
    next: i8,
    cycle: i8,
}

#[cfg(test)]
const _: () = assert!(size_of::<World>() == 292 && size_of::<Process>() == 64);

struct Mission<'a, 'b, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'b>,
    task: u32,
    w: World,
    flow: Process,
}

impl<S: ReadAt> Mission<'_, '_, S> {
    fn reset(&mut self) {
        self.flow.resume = 0;
        self.flow.frames = 0;
        self.flow.substep = 0;
        self.flow.phase = 0;
    }
    fn next(&mut self, callback: u32) -> Result<()> {
        self.reset();
        self.ram.write(self.task, bytes_of(&callback))
    }
    fn display(&mut self) -> Result<()> {
        self.host.graphics.overlay.fade.finish(FROM_BLACK);
        self.ram.write(self.w.effects, &[0; 4])?;
        self.ram.write(self.w.blend, bytes_of(&48u32))
    }
    fn change(&mut self, callback: u32) -> Result<()> {
        self.display()?;
        self.ram.write(self.w.signals, &[0; 4])?;
        self.next(callback)
    }
    fn title(&mut self) -> Result<()> {
        self.flow.next = 0;
        self.flow.cycle = 0;
        self.ram.write(self.w.returning, &[0; 4])?;
        self.change(self.w.title)
    }
    fn split(&self) -> Result<bool> {
        Ok(self.ram.read::<u32>(self.w.clock.flags)? & SPLIT != 0)
    }
    fn mode(&mut self, mode: u16) -> Result<()> {
        self.w.clock.change(self.ram, mode)?;
        Ok(())
    }
    fn startup(&mut self, previous: u32) -> Result<u32> {
        if self.flow.ready == 0 {
            return Ok(0);
        }
        if previous == AUTO_LOAD {
            self.flow.phase = 200;
        }
        if previous == REGIONAL {
            self.flow.phase = 1000;
            return Ok(0);
        }
        match self.flow.phase {
            0 | 100 => {
                self.mode(14)?;
                return Ok(AUTO_LOAD);
            }
            200 if self.ram.read::<u32>(self.w.saving)? == 0 => {
                let offset = offset_of!(SaveData, effects_volume) as u32;
                let volumes = self.ram.read::<[i8; 2]>(self.w.defaults + offset)?;
                self.ram.write(self.w.save + offset, bytes_of(&volumes))?;
                self.w.clock.swap(self.ram)?;
                return Ok(REGIONAL);
            }
            1000 => self.change(self.w.opening)?,
            _ => {}
        }
        Ok(0)
    }
    fn update(&mut self, service: u32, previous: u32, result: u32) -> Result<u32> {
        match service {
            op::ResetDisplay => self.display()?,
            op::ResetProcess => self.reset(),
            op::BackToTitle => self.title()?,
            op::ChangeProcess => self.change(previous)?,
            op::PostMissionSave | op::PostMissionWait => return self.post_mission(service),
            op::IntroRoute => return self.opening(previous),
            op::AccountRoute => self.accounts()?,
            op::TitleRoute => return self.attract(previous, result),
            op::ItemRoute => return self.items(previous),
            op::MultiplayerRoute => return self.multiplayer(previous, result),
            op::CharacterRoute => return self.characters(previous, result),
            op::MissionRoute => return self.missions(previous),
            op::PreviewRoute => return self.preview(previous),
            op::ResultsRoute => return self.results(previous, result),
            op::CoopRoute => return self.coop(previous),
            op::BeginStartup => {
                if previous == 0 {
                    self.display()?;
                    self.reset();
                    self.flow.cycle = 0;
                    self.flow.ready = 0;
                    self.ram.write(self.w.signals, &[0; 4])?;
                    self.ram.write(self.w.returning, &[0; 4])?;
                    return Ok(BOOT_SCENE);
                }
                self.ram.write(self.task, bytes_of(&self.w.startup))?;
            }
            op::StartupSave => return self.startup(previous),
            op::LoadMission => return self.load(previous, result),
            op::RunMission => return self.run(previous, result),
            op::FinishMission | op::PlayEnding | op::ShowCredits | op::ExitMission => {
                return self.end(service, previous);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

fn create<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    w: World,
    callback: u32,
    idle: i16,
    limit: i16,
) -> Result<u32> {
    let spec = crate::tasks::Spec {
        callback,
        priority: -32766,
        size: 32 + size_of::<Process>() as u32,
        label: *b"Proc",
        alternate: 0,
        group: 1,
    };
    let task = host.tasks.schedule(ram, &mut host.pool, spec)?;
    let flow = Process {
        idle,
        limit,
        ..Process::zeroed()
    };
    ram.write(task + 32, bytes_of(&flow))?;
    let progress = ram.read::<Progress>(w.save + offset_of!(SaveData, progress) as u32)?;
    ram.write(w.progress, bytes_of(&progress))?;
    ram.write(w.number, &[0; 2])?;
    ram.write(w.stage_id, &[0; 2])?;
    ram.write(w.display, &[0; 4])?;
    ram.write(w.signals, &[0; 4])?;
    Ok(task)
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [task, world, previous, result]: [u32; 4],
) -> Result<u32> {
    if service <= op::SwapMode {
        return ram.read::<Clock>(task)?.control(ram, service, world as u16);
    }
    let w = ram.read(world)?;
    if service == op::AccountScreen {
        return accounts::step(host, ram, task, w);
    }
    if service == op::CreateMission {
        return create(host, ram, w, task, previous as i16, result as i16);
    }
    let flow = if service == op::ResetDisplay {
        Process::zeroed()
    } else {
        ram.read(task + 32)?
    };
    let mut game = Mission {
        host,
        ram,
        task,
        w,
        flow,
    };
    let action = game.update(service, previous, result)?;
    if service != op::ResetDisplay {
        game.ram.write(task + 32, bytes_of(&game.flow))?;
    }
    Ok(action)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn exit_modes_and_independent_timer_gates() -> Result<()> {
        let mut bytes = [0; 32];
        let mut ram = Memory(&mut bytes);
        let clock = Clock {
            mode: 0,
            previous: 2,
            flags: 4,
            timer: 8,
            frames: 12,
        };
        clock.set(&mut ram, 3)?;
        clock.change(&mut ram, 12)?;
        assert_eq!(clock.change(&mut ram, 1)?, 12);
        assert_eq!(clock.swap(&mut ram)?, 12);
        clock.set(&mut ram, 13)?;
        clock.set(&mut ram, 0)?;
        assert_eq!(ram.read::<[u16; 2]>(0)?, [13, 13]);
        ram.write(12, bytes_of(&[99, 23, 8, 16u32]))?;
        clock.control(&mut ram, op::InitTimers, 0)?;
        ram.write(4, bytes_of(&PAUSED))?;
        clock.tick(&mut ram)?;
        ram.write(4, &[0; 4])?;
        ram.write(8, &[1, 0, 0, 0])?;
        clock.tick(&mut ram)?;
        ram.write(8, &[0; 4])?;
        clock.tick(&mut ram)?;
        assert_eq!(ram.read::<[u32; 4]>(12)?, [3, 3, 9, 2]);
        Ok(())
    }
}

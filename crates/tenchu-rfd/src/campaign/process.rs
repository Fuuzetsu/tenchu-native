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
    Game, Operation,
    audio::Song,
    graphics::overlay::{FROM_BLACK, TO_BLACK},
    host::{Host, Memory, op},
    save::{Progress, SaveData},
    tasks::callback,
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
pub(crate) struct Bindings {
    clock: Clock,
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
    failure: u32,
    buttons: u32,
    blocked: u32,
    stage_id: u32,
    number: u32,
    variant: u32,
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
const _: () = assert!(size_of::<Bindings>() == 216 && size_of::<Process>() == 64);

#[derive(Clone, Copy)]
struct World {
    bindings: Bindings,
    stage: u32,
    layout: u32,
    pressed: u32,
}

impl std::ops::Deref for World {
    type Target = Bindings;
    fn deref(&self) -> &Bindings {
        &self.bindings
    }
}

impl Bindings {
    // Take these three values before the first action. The actions can
    // change the stage or input lock while this task is still running.
    fn snapshot(self, ram: &Memory<'_>) -> Result<World> {
        Ok(World {
            bindings: self,
            stage: ram.read::<i16>(self.stage_id)? as u32,
            layout: u32::from(ram.read::<u16>(self.layout_id)?),
            pressed: if ram.read::<i32>(self.blocked)? != 0 {
                0
            } else {
                ram.read(self.buttons)?
            },
        })
    }
}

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
        self.change(callback(op::TitleRoute))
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
            1000 => self.change(callback(op::IntroRoute))?,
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
                self.ram
                    .write(self.task, bytes_of(&callback(op::StartupSave)))?;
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
    w: Bindings,
    idle: i16,
    limit: i16,
) -> Result<u32> {
    let spec = crate::tasks::Spec {
        callback: callback(op::BeginStartup),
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
    if service == op::CreateMission {
        let bindings = ram.read::<Bindings>(world)?;
        host.campaign = Some(bindings);
        return create(host, ram, bindings, previous as i16, result as i16);
    }
    let w = host
        .campaign
        .ok_or("Missing RFD campaign data")?
        .snapshot(ram)?;
    let mut game = Mission::resume(host, ram, task, w, service)?;
    let action = game.update(service, previous, result)?;
    game.store(service)?;
    Ok(action)
}

impl<S: ReadAt> Game<S> {
    pub(crate) fn run_campaign(&mut self, service: u32, task: u32) -> Result<()> {
        let w = self
            .host
            .campaign
            .ok_or("Missing RFD campaign data")?
            .snapshot(&self.runtime.memory())?;
        if service == op::AccountScreen {
            return accounts::step(&mut self.host, &mut self.runtime.memory(), task, w).map(|_| ());
        }
        let (mut command, mut result) = (0, 0);
        loop {
            {
                let mut ram = self.runtime.memory();
                let mut game = Mission::resume(&mut self.host, &mut ram, task, w, service)?;
                command = game.update(service, command, result)?;
                game.store(service)?;
            }
            if command == 0 {
                return Ok(());
            }
            result = self
                .runtime
                .invoke(&mut self.host, Operation::Campaign, command, task)?;
            if command == DASHBOARD {
                return Ok(());
            }
        }
    }
}

impl<'a, 'b, S: ReadAt> Mission<'a, 'b, S> {
    fn resume(
        host: &'a mut Host<S>,
        ram: &'a mut Memory<'b>,
        task: u32,
        w: World,
        service: u32,
    ) -> Result<Self> {
        let flow = if service == op::ResetDisplay {
            Process::zeroed()
        } else {
            ram.read(task + 32)?
        };
        Ok(Self {
            host,
            ram,
            task,
            w,
            flow,
        })
    }
    fn store(&mut self, service: u32) -> Result<()> {
        if service != op::ResetDisplay {
            self.ram.write(self.task + 32, bytes_of(&self.flow))?;
        }
        Ok(())
    }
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

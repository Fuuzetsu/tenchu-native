//! The original render callback owns input, game tasks, and the timer
//! increments. Run all of these once per tick even on a headless host.
mod cheats;
mod pause;
mod skills;
pub(crate) use pause::{RETURN_TO_TITLE, objective};
mod warning;

use super::{Input, combined};
use crate::{
    Game, Operation, Pad,
    campaign::process::Clock,
    host::{Host, Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

include!(concat!(env!("OUT_DIR"), "/console.rs"));

const PAUSED: u32 = 0x8000_0000;
const SPLIT: u32 = 0x0400_0000;
const SUPPRESS: u32 = 0x0200_0000;
const LOADING: u32 = 0x0100_0000;
const RESTART: u32 = 0x0080_0000;
const START: u32 = Pad::START as u32;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Console {
    pause: pause::Menu,
    blink: u32,
    owner: usize,
    reset: Option<i32>,
    paused: bool,
    indicator: bool,
    score: bool,
    warning: bool,
    cheats: u32,
    skill_cursor: [i32; 2],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Io {
    clock: Clock,
    mission: u32,
    locks: u32,
    render: u32,
    stage: u32,
    language: u32,
    controller: u32,
    force: u32,
    both: u32,
    ports: u32,
    left: u32,
    right: u32,
    held: u32,
    pressed: u32,
    released: u32,
    recent: u32,
    repeat: u32,
    menu: u32,
    directions: u32,
    edge: u32,
    history: u32,
    axes: u32,
    heading: u32,
    speed: u32,
    moved: u32,
    shared: u32,
    shared_edge: u32,
    shared_stick: u32,
    shared_stick_edge: u32,
    shared_menu: u32,
    codes: u32,
    confirm: u32,
    cancel: u32,
    selection: u32,
    window: u32,
    players: u32,
    campaign: u32,
    save_flags: u32,
    stats: u32,
    skills: u32,
    gray: u32,
    dialog: u32,
    art: u32,
    freeze: u32,
}
const _: () = assert!(size_of::<Io>() == 48 * 4);

struct Tick<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    io: Io,
}

impl Input {
    pub(crate) fn has_pair(&self) -> bool {
        self.pads.iter().flatten().count() >= 2
    }
    pub(crate) fn choose_port(&self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        // Scanning in ascending order means the last pressed A wins.
        if let Some(port) = self
            .pads
            .iter()
            .rposition(|pad| pad.is_some_and(|p| p.buttons & Pad::A != 0))
        {
            ram.write(address, bytes_of(&(port as i32)))?;
        }
        Ok(())
    }

    fn present(&self, port: i32) -> bool {
        self.pads.get(port as usize).is_some_and(Option::is_some)
    }
    fn pair(&self, ports: [i32; 2]) -> bool {
        ports.into_iter().all(|port| self.present(port))
    }

    pub(super) fn poll(&mut self, i: usize, port: i32) -> (bool, Option<u8>) {
        let pad = self.pads.get(port as usize).copied().flatten();
        let (ready, power) = self.players[i].poll(pad);
        if power.is_some() {
            self.pulses[port as usize] = self.players[i].vibration.pulse;
        }
        (ready, power)
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn mode(&self) -> Result<u16> {
        self.ram.read(self.io.clock.mode)
    }
    fn flags(&self) -> Result<u32> {
        self.ram.read(self.io.clock.flags)
    }
    fn blocked(&self) -> Result<bool> {
        Ok(self.ram.read::<u32>(self.io.mission)? & 0x8000 != 0
            || self.flags()? & SUPPRESS != 0
            || self.ram.read::<u16>(self.io.controller)? & 1 != 0)
    }
    fn sound(&mut self, id: u32, channel: u32) -> Result<()> {
        self.host
            .request(self.ram, op::StereoEffect, [id, channel, 0x3fff3fff, 0])?;
        Ok(())
    }
    fn poll(&mut self) -> Result<bool> {
        let io = self.io;
        let mut flags = self.flags()?;
        let mut warning = false;
        for (i, port) in self.ram.read::<[i32; 2]>(io.ports)?.into_iter().enumerate() {
            if !self.host.input.present(port) {
                if port != -2 {
                    warning |= self.warn(i, flags)?;
                }
                flags &= !(1 << i);
            }
            let (ready, power) = self.host.input.poll(i, port);
            if ready {
                flags |= 1 << i;
            }
            let offset = i as u32 * 4;
            if let Some(power) = power {
                let power = f32::from(power) / 255.;
                self.ram.write(io.right + offset, bytes_of(&power))?;
                self.ram.write(io.left + offset, bytes_of(&power))?;
            }
            io.store_player(self.ram, i, self.host.input.players[i].frame)?;
        }
        for slot in 2..self.host.input.arena.len() {
            let i = crate::arena::id(slot);
            let pad = self.host.input.arena[slot];
            self.host.input.players[i].poll(Some(pad));
            io.store_player(self.ram, i, self.host.input.players[i].frame)?;
        }
        self.ram.write(io.clock.flags, bytes_of(&flags))?;
        Ok(warning)
    }
    fn shared(&mut self) -> Result<()> {
        // Input codes read the previous shared sample.
        let io = self.io;
        let input = &mut self.host.input;
        input.shared.read(combined(&input.pads));
        let f = input.shared.frame;
        for (ptr, value) in [
            (io.shared, f.held),
            (io.shared_edge, f.pressed),
            (io.shared_stick, f.directions),
            (io.shared_stick_edge, f.direction_pressed),
            (io.shared_menu, f.menu),
        ] {
            self.ram.write(ptr, bytes_of(&value))?;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<u32> {
        let io = self.io;
        let flags = self.flags()?;
        let visible = flags & LOADING != 0;
        if visible && flags & RESTART != 0 {
            self.ram
                .write(io.clock.flags, bytes_of(&(flags & !RESTART)))?;
        }
        let first = visible && !self.host.input.console.indicator;
        let gray = self.ram.read(io.gray)?;
        let service = if visible {
            op::PulseIndicator
        } else {
            op::FadeIndicator
        };
        self.host
            .request(self.ram, service, [421, 135, first.into(), gray])?;
        self.host.input.console.indicator = visible;
        let next = self.ram.read::<u32>(io.render)?.wrapping_add(1);
        self.ram.write(io.render, bytes_of(&next))?;
        io.clock.tick(self.ram)?;
        Ok(OVERLAYS)
    }

    fn run(&mut self, previous: u32) -> Result<u32> {
        match previous {
            RUN_TASKS | PAUSED_TASKS => {
                let flags = self.flags()?;
                if flags & (PAUSED | SUPPRESS) == PAUSED {
                    self.label(flags)?;
                }
                return self.finish();
            }
            OVERLAYS => {
                self.warning()?;
                return Ok(PRESENT);
            }
            _ => {}
        }
        if previous == 0 && self.poll()? {
            self.open_warning()?;
        }
        if matches!(previous, 0 | OPEN_PROMPT | CLOSE_PROMPT) {
            if let Some(command) = self.menu(previous)? {
                return Ok(command);
            }
            self.read_codes()?;
        }
        if let Some(command) = self.apply_codes(previous)? {
            return Ok(command);
        }
        self.shared()?;
        self.pause()?;
        Ok(self.tasks())
    }

    fn tasks(&self) -> u32 {
        if self.host.input.console.paused {
            PAUSED_TASKS
        } else {
            RUN_TASKS
        }
    }
}

impl<S: ReadAt> Game<S> {
    pub(crate) fn run_console(&mut self) -> Result<()> {
        let address = self
            .runtime
            .invoke(&mut self.host, Operation::Prepare, 0, 0)?;
        let io: Io = self.runtime.memory().read(address)?;
        let mut command = 0;
        loop {
            command = Tick {
                host: &mut self.host,
                ram: &mut self.runtime.memory(),
                io,
            }
            .run(command)?;
            self.runtime
                .invoke(&mut self.host, Operation::Console, command, 0)?;
            match command {
                RUN_TASKS | PAUSED_TASKS => {
                    self.host.prepare_tasks(
                        &mut self.runtime.memory(),
                        command == PAUSED_TASKS,
                        io.freeze,
                        io.repeat,
                    )?;
                    // Tasks may create or retire later entries on this same tick.
                    while let Some((callback, id)) = self
                        .host
                        .tasks
                        .next(&mut self.runtime.memory(), &mut self.host.pool)?
                    {
                        self.dispatch(callback, id)?;
                    }
                    self.runtime.invoke(&mut self.host, Operation::Draw, 0, 0)?;
                }
                PRESENT => return Ok(()),
                _ => {}
            }
        }
    }
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [address, _, _, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::HasPair => Ok(host.input.has_pair().into()),
        op::Paired => Ok(host.input.pair(ram.read(address)?).into()),
        op::ChoosePort => {
            host.input.choose_port(ram, address)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

impl Io {
    fn store_player(&self, ram: &mut Memory<'_>, player: usize, f: super::Frame) -> Result<()> {
        let offset = player as u32 * 4;
        for (ptr, value) in [
            (self.held, f.held),
            (self.pressed, f.pressed),
            (self.released, f.released),
            (self.recent, f.recent),
            (self.repeat, f.repeat),
            (self.menu, f.menu),
            (self.directions, f.directions),
            (self.edge, f.direction_pressed),
            (self.history, f.direction_recent),
        ] {
            ram.write(ptr + offset, bytes_of(&value))?;
        }
        ram.write(self.axes + offset, &f.axes)?;
        ram.write(self.heading + offset, bytes_of(&f.heading))?;
        ram.write(self.speed + offset / 2, bytes_of(&f.speed))?;
        ram.write(self.moved + offset / 2, bytes_of(&f.right_moved))?;
        Ok(())
    }
}

//! Storage for the 32-bit offsets shared by the game, draw queues and snapshots.
use crate::{
    Host, Operation,
    host::{Memory, op},
};
use bytemuck::{Pod, bytes_of};
use tenchu_assets::{ReadAt, Result};

pub(crate) struct Runtime {
    bytes: Vec<u8>,
}
impl Runtime {
    pub(crate) fn new() -> Self {
        Self {
            bytes: vec![0; 128 << 20],
        }
    }
    pub(crate) fn memory(&mut self) -> Memory<'_> {
        Memory(&mut self.bytes)
    }
    pub(crate) fn invoke<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        action: Operation,
        a: u32,
        b: u32,
    ) -> Result<u32> {
        let mut game = Session {
            ram: self.memory(),
            host,
            top: data::HEAP,
        };
        match action {
            Operation::Boot => game.boot()?,
            Operation::Poll => return game.poll_application(),
            Operation::Prepare => return game.prepare_console(),
            Operation::Console => game.console_command(a)?,
            Operation::Movie => return game.movie_command(a),
            Operation::Task => game.callback(a, b)?,
            Operation::Draw => game.draw_tasks()?,
            Operation::Campaign => return game.mission_command(a, b),
        }
        Ok(0)
    }
}

struct Session<'a, S> {
    ram: Memory<'a>,
    host: &'a mut Host<S>,
    top: u32,
}
impl<S: ReadAt> Session<'_, S> {
    fn put<T: Pod>(&mut self, addr: u32, value: T) -> Result<()> {
        self.ram.write(addr, bytes_of(&value))
    }
    fn request(&mut self, service: u32, args: [u32; 4]) -> Result<u32> {
        self.host.request(&mut self.ram, service, args)
    }
    fn failure(&self, addr: u32, detail: u32) -> String {
        format!(
            "RFD: {} ({detail:#x})",
            self.ram.string(addr).unwrap_or_default()
        )
    }
    fn copy(&mut self, to: u32, from: u32, len: u32) -> Result<()> {
        let end = from as usize + len as usize;
        if end > self.ram.0.len() || to as usize + len as usize > self.ram.0.len() {
            return Err("Invalid RFD copy".into());
        }
        self.ram.0.copy_within(from as usize..end, to as usize);
        Ok(())
    }
    fn zero_memory(&mut self, at: u32, len: u32) -> Result<()> {
        self.ram.fill(at, len as usize, |d| {
            d.fill(0);
            Ok(())
        })
    }
    fn with_frame<T>(
        &mut self,
        size: u32,
        run: impl FnOnce(&mut Self, u32) -> Result<T>,
    ) -> Result<T> {
        if size > self.top - data::SCRATCH {
            return Err("RFD temporary buffers exhausted".into());
        }
        self.top -= size;
        let result = run(self, self.top);
        self.top += size;
        result
    }
    fn strcpy(&mut self, to: u32, from: u32) -> Result<u32> {
        let len = self.ram.string(from)?.len() + 1;
        self.copy(to, from, len as u32)?;
        Ok(to)
    }
    fn sprintf(&mut self, to: u32, a: i32, b: i32) -> Result<i32> {
        let text = format!("{a} / {b}\0");
        self.ram.write(to, text.as_bytes())?;
        Ok(text.len() as i32 - 1)
    }
    fn memcpy(&mut self, to: u32, from: u32, len: u32) -> Result<u32> {
        self.copy(to, from, len)?;
        Ok(to)
    }
    fn memset(&mut self, to: u32, value: i32, len: u32) -> Result<u32> {
        self.ram.fill(to, len as usize, |d| {
            d.fill(value as u8);
            Ok(())
        })?;
        Ok(to)
    }
}

mod actions;
mod actor_tasks;
mod actors;
mod air;
mod alerts;
mod animals;
mod appearance;
mod application;
mod archives;
mod areas;
mod audio;
mod banks;
mod banners;
mod blood;
mod bodies;
mod breakage;
mod breath;
mod call;
mod camera;
mod channels;
mod character_effects;
mod cloth;
mod collision;
mod console;
mod damage;
mod data;
mod dialog;
mod dispatch;
mod dust;
mod enemy;
mod enemy_tick;
mod events;
mod failure;
mod files;
mod film;
mod flames;
mod folded;
mod frame;
mod game;
mod gauge;
mod grab;
mod graphics;
mod grapple;
mod guard_effects;
mod gunfire;
mod handoff;
mod hazards;
mod heroes;
mod hive;
mod impacts;
mod initial;
mod input;
mod items;
mod joint;
mod landscape;
mod lighting;
mod menus;
mod mission;
mod model_requests;
mod movie;
mod numeric;
mod objectives;
mod performance;
mod player;
mod pool;
mod pose;
mod profiles;
mod queue;
mod results;
mod revolving;
mod rooms;
mod roster;
mod save;
mod scene_actor;
mod scene_models;
mod scenery;
mod screen;
mod seals;
mod sight;
mod skill;
mod sky;
mod spheres;
mod stage;
mod stage_player;
mod startup;
mod stealth;
mod stride;
mod strikes;
mod submit;
mod target;
mod tasks;
mod terrain;
mod text;
mod title;
mod transitions;
mod traps;
mod water_contacts;
mod weapons;
mod weather;
mod wind;
mod world_items;
mod wrath;

//! Storage for the 32-bit offsets shared by the game, draw queues and snapshots.
use crate::checkpoint::PAGE;
use crate::{
    Host, Operation,
    host::{Memory, op},
};
use bytemuck::{Pod, bytes_of};
use std::sync::Arc;
use tenchu_assets::{ReadAt, Result};

pub(crate) struct Runtime {
    bytes: Vec<u8>,
    pages: Vec<Option<Arc<[u8]>>>,
}
impl Runtime {
    pub(crate) fn new() -> Self {
        Self {
            bytes: vec![0; 128 << 20],
            pages: Vec::new(),
        }
    }
    pub(crate) fn memory(&mut self) -> Memory<'_> {
        Memory::Tracked {
            bytes: &mut self.bytes,
            pages: &mut self.pages,
        }
    }

    pub(crate) fn clear_pages(&mut self) {
        self.pages.clear();
    }

    pub(crate) fn capture_pages(
        &mut self,
        length: usize,
    ) -> Result<impl Iterator<Item = &Arc<[u8]>>> {
        let memory = self.bytes.get(..length).ok_or("Invalid RFD memory span")?;
        self.pages.resize_with(length.div_ceil(PAGE), || None);
        Ok(self
            .pages
            .iter_mut()
            .zip(memory.chunks(PAGE))
            .map(|(cached, bytes)| {
                // A change in the heap limit can resize the final page without a write.
                if cached.as_ref().is_some_and(|old| old.len() != bytes.len()) {
                    *cached = None;
                }
                &*cached.get_or_insert_with(|| Arc::from(bytes))
            }))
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
        self.ram.copy(to, from, len)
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
mod extra;
mod extra_gaisen;
mod extra_presentation;
mod extra_tenchu2;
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

pub(crate) fn arena_view_pointer(player: u32) -> u32 {
    data::EXTRA_VIEW_POINTERS + player * 4
}

pub(crate) fn arena_attackers(player: u32) -> u32 {
    data::ARENA_STORAGE + 60000 + player * 12
}

pub(crate) fn arena_presented_view(player: u32) -> u32 {
    if player == 0 {
        data::FIRST_VIEW_MATRIX
    } else {
        data::SECOND_VIEW_MATRIX
    }
}

pub(crate) fn arena_full_viewport() -> u32 {
    data::VIEWPORTS
}

pub(crate) fn arena_viewport(player: u32) -> u32 {
    if player < 2 {
        data::VIEWPORTS + (player + 1) * 164
    } else {
        data::ARENA_STORAGE + 16000 + player * 164
    }
}

#[cfg(test)]
mod page_tests {
    use super::*;

    #[test]
    fn checkpoint_pages_follow_overlapping_writes_and_heap_resizes() -> Result<()> {
        let mut runtime = Runtime {
            bytes: vec![0; 4 * PAGE],
            pages: Vec::new(),
        };
        let len = 3 * PAGE + 4;
        let initial: Vec<_> = runtime.capture_pages(len)?.cloned().collect();
        runtime.memory().write((PAGE - 1) as u32, &[1, 2])?;
        runtime
            .memory()
            .copy((2 * PAGE - 1) as u32, (PAGE - 1) as u32, 2)?;
        let updated: Vec<_> = runtime.capture_pages(len)?.cloned().collect();
        assert!(Arc::ptr_eq(&initial[3], &updated[3]));
        assert_eq!(initial[0][PAGE - 1], 0);
        assert_eq!(updated[0][PAGE - 1], 1);
        assert_eq!(updated[1][0], 2);
        assert_eq!(updated[1][PAGE - 1], 1);
        assert_eq!(updated[2][0], 2);
        runtime.memory().edit((2 * PAGE) as u32, 1, |b| {
            b[0] = 7;
            Ok(())
        })?;
        let failed = runtime.memory().fill(0, 2, |b| {
            b[1] = 9;
            Err("partial write".into())
        });
        assert!(failed.is_err());
        let shorter: Vec<_> = runtime.capture_pages(len - 2)?.cloned().collect();
        assert_eq!(shorter[0][1], 9);
        assert!(Arc::ptr_eq(&updated[1], &shorter[1]));
        assert_eq!(shorter[2][0], 7);
        assert_eq!(shorter[3].len(), 2);
        assert_eq!(runtime.capture_pages(len)?.last().unwrap().len(), 4);
        assert!(runtime.capture_pages(4 * PAGE + 1).is_err());
        Ok(())
    }
}

#[cfg(test)]
mod coop;

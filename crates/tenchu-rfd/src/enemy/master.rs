//! Once per game tick the enemy manager handles player defeat, then
//! folds the active roster into the two HUD alert levels.
mod alerts;
use super::defeat::request_action;
use crate::{
    actors::{defeat_state, flags},
    host::{Host, Memory, op},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const REVIVE: u32 = 0x400000;
const TOGGLE: u32 = 0x20000;
const PLAYER_EVENTS: u32 = 0x2ca;
const ALERT: u32 = 1224;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    actors: u32,
    stage: i32,
    players: [u32; 2],
    split: u32,
    pal: u32,
    mission: u32,
    source: u32,
    pending: u32,
    difficulty: i32,
    locks: u32,
    codes: u32,
    mode: u32,
    bank: [u32; 2],
    eye: u32,
    cloud: u32,
    distance: u32,
    alert: u32,
    playback: u32,
    record: u32,
    shutdown: u32,
    index: u32,
    sound: u32,
    response: u32,
    delay: u32,
}

impl Scene {
    fn count(&self, ram: &Memory<'_>) -> Result<u32> {
        let count = ram.read::<i16>(self.actors + 704)?;
        if count > 128 {
            return Err("Invalid RFD enemy count".into());
        }
        Ok(count.max(0) as u32)
    }
    fn ready(&self, ram: &Memory<'_>, i: u32) -> Result<Option<u32>> {
        let actor = ram.read::<u32>(self.actors + i * 4)?;
        Ok((actor != 0 && ram.read::<u32>(actor + 796)? & 1 != 0).then_some(actor))
    }
    fn cheats(&mut self, ram: &mut Memory<'_>) -> Result<Option<u32>> {
        let codes = ram.read::<u32>(self.codes)?;
        if codes & REVIVE != 0 {
            let end = self.count(ram)?;
            while self.index < end {
                self.index += 1;
                if let Some(actor) = self.ready(ram, self.index - 1)?
                    && ram.read::<u16>(actor + ALERT)? == 16
                {
                    return Ok(Some(actor));
                }
            }
            flags(ram, self.codes, REVIVE, 0)?;
        }
        if codes & TOGGLE != 0 {
            let mode = ram.read::<u32>(self.mode)?;
            ram.write(self.mode, bytes_of(&if mode == 0 { 2u32 } else { 0 }))?;
            flags(ram, self.codes, TOGGLE, 0)?;
        }
        Ok(None)
    }
    fn players_down(&self, ram: &mut Memory<'_>) -> Result<u16> {
        let mut events = ram.read::<u16>(self.actors + PLAYER_EVENTS)? & !3;
        for (i, actor) in self.players.into_iter().enumerate() {
            let absent_side = i == 1 && self.split == 0;
            if absent_side || (actor != 0 && defeat_state(ram, actor, self.source)? != 1) {
                events |= 1 << i;
            }
        }
        ram.write(self.actors + PLAYER_EVENTS, bytes_of(&events))?;
        Ok(events)
    }
}

impl<S> Host<S> {
    fn defeat_sound(&self, ram: &Memory<'_>, actor: u32, special: bool) -> Result<u32> {
        let model = ram.read::<u16>(actor + 376)?;
        if special && model == 20 {
            let profile = ram.read::<u32>(actor + 816)?;
            return Ok(if ram.read::<u8>(profile)? == 41 {
                3505
            } else {
                3506
            });
        }
        Ok(*self
            .files
            .objectives
            .defeat_sounds
            .get(model as usize)
            .ok_or("Invalid RFD defeat model")? as u16 as u32)
    }

    fn finish_source(
        &mut self,
        ram: &mut Memory<'_>,
        s: &Scene,
        mut source: u32,
        pending: u32,
    ) -> Result<u32> {
        if s.difficulty <= 0 {
            flags(ram, s.locks, 0, 8)?;
            if pending != 0 && ram.read::<f32>(pending + 72)? == 0. {
                ram.write(s.source, &[0; 4])?;
                return Ok(0);
            }
        }
        if source == 0 || ram.read::<i16>(source + 132)? <= 9000 {
            if pending == 0 {
                return Ok(0);
            }
            source = pending;
            ram.write(s.source, bytes_of(&source))?;
            self.defeat(
                ram,
                op::ResetDefeatSource,
                [source, s.bank[0], s.bank[1], 0],
            )?;
        }
        ram.write(source + 1276, &[0; 2])?;
        ram.write(source + 1280, &[0; 4])?;
        Ok(source)
    }

    fn player_defeat(&mut self, ram: &mut Memory<'_>, s: &mut Scene) -> Result<()> {
        let events = s.players_down(ram)?;
        if events & 3 != 3 {
            return Ok(());
        }
        let special = s.mission & 2 != 0;
        let pending = ram.read::<u32>(s.pending)?;
        if events & 4 != 0 {
            if special && pending != 0 && (s.difficulty > 0 || ram.read::<f32>(pending + 72)? != 0.)
            {
                s.response = pending;
                s.delay = if s.pal != 0 { 75 } else { 90 };
            }
            return Ok(());
        }
        let mut actor = 0;
        if special {
            let source = ram.read(s.source)?;
            actor = self.finish_source(ram, s, source, pending)?;
        }
        if actor != 0 {
            s.sound = self.defeat_sound(ram, actor, true)?;
            flags(ram, actor + 796, 0, 0x400)?;
        } else {
            let source = ram.read::<u32>(s.source)?;
            if source != 0 {
                s.sound = self.defeat_sound(ram, source, false)?;
            }
            request_action(ram, s.players[0], if s.split == 0 { 1 } else { 4 })?;
        }
        ram.write(s.actors + PLAYER_EVENTS, bytes_of(&(events | 4)))
    }

    pub(super) fn master(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        task: u32,
        address: u32,
    ) -> Result<u32> {
        let mut scene = ram.read::<Scene>(address)?;
        if service == op::EnemyMaster {
            if let Some(actor) = scene.cheats(ram)? {
                ram.write(address, bytes_of(&scene))?;
                return Ok(actor);
            }
            self.bodies
                .ranges(if scene.mission & 2 == 0 { 450. } else { 500. }, 0.);
            self.player_defeat(ram, &mut scene)?;
            ram.write(address, bytes_of(&scene))?;
        } else {
            self.lights.enemy_light(ram.read(scene.eye)?);
            self.alerts(ram, &scene)?;
            if scene.shutdown != 0 {
                Tasks::destroy(ram, task)?;
            }
        }
        Ok(0)
    }
}

//! Solo mission completion callbacks. The mission exposes its actors
//! before it requests their transition to an event. Those signals can
//! be separated by many frames, including a complete defeat animation.
mod extra;
mod setup;
mod special;
mod story;
mod wave;
#[repr(u32)]
enum Cue {
    None,
    TimeUp,
    Detach,
    Unregister,
    Music,
    Reinforcements,
    Begin,
    Revive,
    WatchPair,
    SpawnWave,
    WatchSpawn,
    Lesson,
}
fn remove(ram: &mut Memory<'_>, stage: u32, slots: std::ops::Range<u32>) -> Result<()> {
    retire(ram, stage, slots)?;
    ram.write(stage + 512, &[0; 12])
}

fn retire(ram: &mut Memory<'_>, stage: u32, slots: std::ops::Range<u32>) -> Result<()> {
    for i in slots {
        let actor = ram.read::<u32>(stage + 4 * i)?;
        if actor != 0 {
            ram.write(actor + 1347, &[1])?;
        }
    }
    Ok(())
}
use super::Objective;
use crate::{
    actors::{flags, set_action},
    host::{Host, Memory, op},
    items::{attachment, placements},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Event {
    zone: u32,
    actor: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    status: Objective,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Mission {
    player: u32,
    actors: u32,
    mission: u32,
    events: u32,
    requests: u32,
    update: u32,
    items: u32,
    locks: u32,
    stats: u32,
    frames: u32,
    mode: u32,
    limit: u32,
    difficulty: i32,
    index: i32,
    alternate: i32,
    placement: i32,
    frame: u32,
    area_fade: u32,
    models: [u32; 2],
    resume: u32,
    output: u32,
    camera: u32,
    event_index: u32,
    display: [u32; 4],
}

fn alive(ram: &Memory<'_>, player: u32) -> Result<bool> {
    if player == 0 || ram.read::<f32>(player + 72)? < 1.0 {
        return Ok(false);
    }
    Ok(true)
}

fn find(ram: &mut Memory<'_>, actors: u32, model: u32) -> Result<u32> {
    // The first entry is inspected even if the stage count is zero.
    let count = ram.read::<i16>(actors + 704)?.max(1);
    for i in 0..count {
        let actor = ram.read::<u32>(actors + i as u32 * 4)?;
        if actor != 0 && u32::from(ram.read::<u16>(actor + 376)?) == model {
            ram.write(actor + 1224, bytes_of(&8u16))?;
            return Ok(actor);
        }
    }
    Ok(0)
}

fn defeated(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    Ok(ram.read::<u32>(actor + 800)? & 0x8000 != 0)
}

fn add_bits(ram: &mut Memory<'_>, address: u32, bits: u16) -> Result<()> {
    let next = ram.read::<u16>(address)? | bits;
    ram.write(address, bytes_of(&next))
}

impl Mission {
    fn pal(self) -> bool {
        self.display[0] != 0
    }
    fn action(self, ram: &mut Memory<'_>, bits: u16) -> Result<()> {
        add_bits(ram, self.player + 760, bits)
    }
    fn signal(self, ram: &mut Memory<'_>, bits: u16) -> Result<()> {
        add_bits(ram, self.events, bits)
    }
    fn record(self, ram: &mut Memory<'_>) -> Result<()> {
        let index = u32::from(ram.read::<u8>(self.player + 915)?);
        ram.write(self.stats + index * 28, bytes_of(&self.frames))
    }

    fn enter(self, ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
        if self.requests & 2 == 0 {
            return Ok(false);
        }
        set_action(ram, actor, 0)?;
        ram.write(actor, bytes_of(&self.update))?;
        ram.write(actor + 1904, bytes_of(&0i16))?;
        let appearance = ram.read::<u8>(ram.read::<u32>(actor + 816)? + 1)?;
        attachment::remove_attached(ram, self.items, appearance.into(), true)?;
        flags(ram, self.mission, 2, 0)?;
        Ok(true)
    }
}

fn inside([x, y, z]: [f32; 3], [left, right, bottom, top, near, far]: [f32; 6]) -> bool {
    x > left && x < right && z > near && z < far && y > bottom && y < top
}

fn retreat(health: f32, max: f32) -> bool {
    // The literal 0.4 is a double, unlike the extra mission thresholds.
    if f64::from(health) >= f64::from(max) * 0.4 {
        return false;
    }
    true
}

impl Event {
    fn check_casualties(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Mission,
        extra: bool,
    ) -> Result<()> {
        if crate::actors::defeat_pending(ram, scene.actors, extra)? {
            scene.action(ram, 1)?;
            if scene.difficulty <= 0 {
                scene.action(ram, 0x400)?;
            }
            self.status.phase = 99;
        }
        Ok(())
    }

    fn acquire(&mut self, ram: &mut Memory<'_>, scene: Mission, model: u32) -> Result<()> {
        if ram.read::<u32>(scene.mission)? & 2 != 0 {
            self.actor = find(ram, scene.actors, model)?;
            if self.actor != 0 {
                self.status.phase += 1;
            }
        }
        Ok(())
    }

    fn enter(&mut self, ram: &mut Memory<'_>, scene: Mission) -> Result<()> {
        if scene.enter(ram, self.actor)? {
            self.status.phase += 1;
        }
        Ok(())
    }

    fn exit<S>(
        &mut self,
        host: &Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
        key: bool,
    ) -> Result<()> {
        match self.status.phase {
            0 => {
                let zone = ram.read(self.zone)?;
                for player in std::iter::once(scene.player).chain(host.story_partners(ram)?) {
                    if inside(ram.read(player + 32)?, zone)
                        && (!key || placements::carried(ram, player + crate::items::BAG, 49)? != 0)
                    {
                        self.status.phase = 1;
                        break;
                    }
                }
            }
            1 => {
                scene.record(ram)?;
                let action = if key { ram.read(self.zone + 24)? } else { 2 };
                scene.action(ram, action)?;
                self.status.phase = 2;
            }
            _ => {}
        }
        Ok(())
    }

    fn timer<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>, scene: Mission) -> Result<()> {
        let mission = ram.read::<u32>(scene.mission)?;
        if !matches!(self.status.phase, 0 | 100)
            && mission & 3 == 0
            && self.status.enabled != 0
            && scene.mode != 5
        {
            host.draw_objective(ram, self.status, 7, scene.display)?;
            let frames = self.status.time;
            self.status.time = frames.wrapping_sub(1);
            if frames <= 0 {
                flags(ram, scene.locks, 0, 7)?;
                if scene.difficulty <= 0 {
                    scene.action(ram, 0x400)?;
                }
                self.status.time = 0;
                self.status.phase = 100;
            }
        }
        match self.status.phase {
            0 if mission & 2 != 0 => {
                self.acquire(ram, scene, 19)?;
                self.status.time = if scene.pal() { 60000 } else { 72000 };
            }
            1 if defeated(ram, self.actor)? && ram.read::<u16>(scene.events)? & 2 == 0 => {
                scene.signal(ram, 2)?;
                self.status.phase = 2;
            }
            2 | 5 => self.enter(ram, scene)?,
            3 => self.acquire(ram, scene, 17)?,
            4 if ram.read::<f32>(self.actor + 72)? < 1.0
                && ram.read::<u16>(scene.events)? & 4 == 0 =>
            {
                scene.signal(ram, 4)?;
                self.status.phase = 5;
            }
            100 => {
                scene.action(ram, 1)?;
                self.status.phase = 101;
            }
            _ => {}
        }
        Ok(())
    }

    fn target(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Mission,
        stage: u32,
        layout: u32,
    ) -> Result<()> {
        if self.status.phase == 0 {
            let model = match (stage, layout) {
                (1, 0) => 7,
                (1, 1) => 30,
                (2, 1) => 25,
                (2, 2) => 3,
                (4, 1) => 21,
                (5, 1) => 27,
                (6, 1 | 2) => 18,
                (7, 0) => 19,
                (8, 0) => 17,
                (8, 1) => 15,
                (17, _) => 31,
                _ => return Ok(()),
            };
            return self.acquire(ram, scene, model);
        }
        let actor = self.actor;
        match (stage, layout, self.status.phase) {
            (1, _, 1) | (2 | 5, 1, 1) if defeated(ram, actor)? => {
                if stage != 5 {
                    self.status.first = if scene.pal() { 50 } else { 60 };
                }
                scene.record(ram)?;
                if stage != 1 {
                    scene.action(ram, 2)?;
                }
                self.status.phase = 2;
            }
            (1, 1, 2) => {
                self.status.first = self.status.first.wrapping_sub(1);
                if self.status.first < 0 {
                    scene.action(ram, 2)?;
                }
            }
            (1, 0, 2) => scene.signal(ram, 64)?,
            (7 | 17, _, 1) if defeated(ram, actor)? => {
                if stage == 7 {
                    scene.signal(ram, 2)?;
                    flags(ram, scene.mission, 2, 0)?;
                } else {
                    scene.signal(ram, 1)?;
                }
                self.status.phase = 2;
            }
            (7 | 17, _, 2) => self.enter(ram, scene)?,
            (6, 1, 1) if ram.read::<u32>(actor + 796)? & 1 != 0 => self.status.phase = 2,
            (6, 1, 2) | (6, 2, 1) | (2, 2, 1) | (4 | 8, _, 1) => {
                let done = match (stage, layout) {
                    (6, 2) => defeated(ram, actor)?,
                    (2, 2) => retreat(ram.read(actor + 72)?, ram.read(actor + 80)?),
                    _ => ram.read::<f32>(actor + 72)? < 1.0,
                };
                if done {
                    scene.signal(ram, 1)?;
                    self.enter(ram, scene)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn solo<S: tenchu_assets::ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
        stage: u32,
        layout: u32,
    ) -> Result<Cue> {
        if scene.player == 0 {
            return Ok(Cue::None);
        }
        if stage == 26 {
            match self.status.phase {
                0 if scene.limit & 0x80 != 0 => {
                    self.status.phase = 1;
                    return Ok(Cue::TimeUp);
                }
                1 if self.status.done != 0 => scene.action(ram, 0x82)?,
                _ => {}
            }
        } else if alive(ram, scene.player)? {
            match (stage, layout) {
                (0, 1 | 2) => return self.opening(ram, scene, layout),
                (2, 0) => return self.reinforcements(ram, scene),
                (3, 0 | 1) => return self.group(ram, scene, layout),
                (4, 0) => self.successive(ram, scene)?,
                (16 | 28, _) => return self.special(host, ram, scene, stage),
                (5, 0) => return self.wave(ram, scene, &mut host.rng, &host.files.objectives.wave),
                (6, 0) => return self.partners(ram, scene),
                (9, 0 | 1) => return self.finale(host, ram, scene, layout),
                (4 | 5, 2) => self.exit(host, ram, scene, stage == 4)?,
                (7, 1) => self.timer(host, ram, scene)?,
                (29 | 30, _) => self.extra(host, ram, scene, stage, layout)?,
                _ => self.target(ram, scene, stage, layout)?,
            }
        }
        Ok(Cue::None)
    }
}

pub(crate) fn request<S: tenchu_assets::ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match op {
        op::StartObjective => setup::start(host, ram, [a, b, c, d]),
        op::EndObjective => setup::end(ram, a, b, c),
        op::WaveLight => wave::light(ram, [a, b, c, d]),
        op::SoloClear => {
            let mut event = ram.read::<Event>(a + 36)?;
            let scene = ram.read(b)?;
            let [stage, layout] = host.active_objective;
            let cue = event.solo(host, ram, scene, stage, layout)?;
            ram.write(a + 36, bytes_of(&event))?;
            Ok(cue as u32)
        }
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_two_keeps_the_double_precision_retreat_threshold() {
        assert!(!retreat(4., 10.));
        assert!(retreat(4f32.next_down(), 10.));
        // 2.8f is just below 7 * 0.4 in double precision.
        assert!(retreat(2.8, 7.));
    }

    #[test]
    fn exit_boundary_excludes_all_six_faces() {
        let zone = [5355., 5855., -1695., -1195., -4100., -2200.];
        let point = [5610., -1250., -3370.];
        assert!(inside(point, zone));
        for (face, edge) in zone.into_iter().enumerate() {
            let mut p = point;
            p[face / 2] = edge;
            assert!(!inside(p, zone));
        }
    }
}

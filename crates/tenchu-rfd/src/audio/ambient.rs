//! The ambient sound tasks share the stage's session timer. Pausing a
//! river task resets its phase. Hives have no alternate callback.
use crate::{
    audio::{Audio, listener::Players},
    random::Random,
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::darkness::sounds::places::{Locations, River};

mod bridge;
mod cues;
mod region;

type Point = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SoundKind {
    River,
    Hive,
    Waterfall,
    Camera,
    Voice,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct SoundTrigger {
    pub kind: SoundKind,
    pub start: Point,
    pub end: Point,
    pub source: Point,
    pub radius: f32,
    pub sound: u16,
    pub alternate: Option<u16>,
    pub channel: u16,
    pub engaged: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Ambience {
    tasks: Vec<Emitter>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Kind {
    River(River),
    Hive,
    Waterfall,
    Camera,
    Resumed,
    Voice,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Emitter {
    task: u32,
    kind: Kind,
    trigger: SoundTrigger,
    active: bool,
    phase: i32,
    ticks: i32,
    last: i32,
    played: i32,
    playing: bool,
    level_frame: i32,
    level: u16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    players: Players,
    mode: i32,
    now: i32,
    alert: u32,
    hit: u32,
    in_area: u32,
    done: u32,
    black: u32,
    eye: Point,
    target: Point,
    point: Point,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Debug)]
enum Command {
    None,
    End,
    StartCamera,
    FadeOut,
    Resume,
}

impl Emitter {
    fn new(kind: Kind, stage: usize, index: usize, places: &Locations) -> Self {
        let (ty, start, end, source, radius, sound, channel) = match kind {
            Kind::River(r) => (
                SoundKind::River,
                r.start,
                r.end,
                r.start,
                1000.,
                r.sound,
                r.channel & 0x7fff,
            ),
            Kind::Hive => {
                let point = places.hives(stage)[index];
                (
                    SoundKind::Hive,
                    point,
                    point,
                    point,
                    1000.,
                    3829,
                    if stage == 3 { 19 } else { 22 },
                )
            }
            Kind::Waterfall => {
                let point = places.waterfalls[index];
                (
                    SoundKind::Waterfall,
                    point,
                    point,
                    point,
                    1800.,
                    3132,
                    22 - index as u16,
                )
            }
            Kind::Camera | Kind::Resumed => {
                let point = [6180., -500., -10070.];
                (
                    SoundKind::Camera,
                    point,
                    point,
                    [6180., -410., -10070.],
                    1900.,
                    3118,
                    21,
                )
            }
            Kind::Voice => {
                let point = [1860., -1100., -2660.];
                (
                    SoundKind::Voice,
                    point,
                    point,
                    [2200., -400., -2660.],
                    250.,
                    places.stage17[0],
                    21,
                )
            }
        };
        Self {
            task: 0,
            kind,
            active: true,
            phase: 0,
            ticks: 0,
            last: 0,
            played: 0,
            playing: false,
            level_frame: 0,
            level: 0,
            trigger: SoundTrigger {
                kind: ty,
                start,
                end,
                source,
                radius,
                sound,
                channel,
                alternate: matches!(kind, Kind::Voice).then_some(places.stage17[1]),
                engaged: false,
            },
        }
    }

    fn update(
        &mut self,
        frame: &Frame,
        places: &Locations,
        audio: &mut Audio,
        rng: &mut Random,
    ) -> Command {
        if !self.active {
            return Command::End;
        }
        let Some(hero) = frame.players.position(0) else {
            return Command::None;
        };
        match self.kind {
            Kind::River(_) | Kind::Hive => self.region(frame, hero, audio),
            Kind::Waterfall => self.waterfall(frame, hero, places, audio),
            Kind::Voice => self.voice(frame, hero, places, audio, rng),
            Kind::Camera => return self.camera(frame, hero, places, audio),
            Kind::Resumed => self.resumed(frame, hero, places, audio),
        }
        Command::None
    }
}

impl Ambience {
    pub fn triggers(&self) -> impl Iterator<Item = SoundTrigger> + '_ {
        self.tasks
            .iter()
            .filter(|e| e.active)
            .map(|e| SoundTrigger {
                engaged: e.phase != 0,
                ..e.trigger
            })
    }

    pub(crate) fn start(places: &Locations, stage: usize, category: i32, now: i32) -> Self {
        let mut tasks = Vec::new();
        if stage == 3 && category != 4 {
            tasks.push(Emitter::new(Kind::Camera, stage, 0, places));
        }
        let delay = if category == 2 && matches!(stage, 0 | 3) {
            10800
        } else {
            10
        };
        for mut river in places.rivers(stage).iter().copied() {
            for axis in 0..3 {
                if river.end[axis] > river.start[axis] {
                    std::mem::swap(&mut river.start[axis], &mut river.end[axis]);
                }
            }
            let mut e = Emitter::new(Kind::River(river), stage, 0, places);
            e.ticks = delay;
            e.last = now;
            tasks.push(e);
        }
        for index in 0..places.hives(stage).len() {
            let mut e = Emitter::new(Kind::Hive, stage, index, places);
            e.ticks = delay;
            e.last = now;
            tasks.push(e);
        }
        if stage == 4 {
            for i in 0..places.waterfalls.len() {
                tasks.push(Emitter::new(Kind::Waterfall, stage, i, places));
            }
        }
        if stage == 17 {
            tasks.push(Emitter::new(Kind::Voice, stage, 0, places));
        }
        Self { tasks }
    }
}

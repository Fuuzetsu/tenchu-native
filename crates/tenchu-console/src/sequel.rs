// GAME.EXE's Japanese single-player path. Use the same area setup and
// event ordering as tenchu-pc/src/tenchu2/native.rs.
use crate::{
    audio::{Audio, Command},
    render::sequel::Map,
};
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::{
    ReadAt, Result,
    audio::stream::Track,
    disc::Disc,
    tenchu2::{audio, layout::Layout, music, tutorial::Tutorial},
};
use tenchu_core::{
    math::Position,
    random::Random,
    tenchu2::{
        audio::Listener,
        campaign::Run,
        control::{CombatCue, ItemSound},
        environment,
        inventory::Inventory,
        tutorial::Training,
        world::{
            Assets, Frame, Options, World,
            controls::{self, Event, EventSource},
        },
    },
};

pub struct Area {
    pub world: World,
    pub assets: Assets,
    pub frame: Frame,
    pub map: Map,
    tracks: BTreeMap<u16, Track>,
    playing: Option<(u32, u32)>,
}

struct Request {
    id: u8,
    listener: Listener,
    position: Option<Position>,
    volume: Option<u8>,
}
struct Events {
    listener: Listener,
    sounds: Vec<Request>,
    music: Option<u16>,
}
impl environment::Events for Events {
    fn emit(&mut self, event: environment::Event, _: &mut Random) -> Result<()> {
        if let environment::Event::Sound { id, position } = event {
            self.sounds.push(Request {
                id,
                listener: self.listener,
                position: Some(position),
                volume: None,
            });
        }
        Ok(())
    }
}
impl controls::Events for Events {
    fn emit(&mut self, source: EventSource<'_>, event: Event, _: &mut Random) -> Result<()> {
        self.listener = source.listener;
        let at = (source.index != source.listener.actor).then_some(source.actor.position);
        let mut volume = None;
        let (id, position) = match event {
            Event::BlockedStrike => (3 | (source.voice << 4), at),
            Event::Voice(id) | Event::Combat(CombatCue::Voice(id)) => (
                if id < 16 {
                    id | (source.voice << 4)
                } else {
                    id
                },
                at,
            ),
            Event::Sound(id) => (id, None),
            Event::SoundVolume { id, volume: v } => {
                volume = Some(v);
                (id, None)
            }
            Event::SoundPosition { id, position } => (id, Some(position)),
            Event::SoundAt { id, positional } => (id, if positional { at } else { None }),
            Event::ItemSound(ItemSound::EmptyInventory) => (6, at),
            Event::ItemSound(ItemSound::Unavailable) => (6, None),
            Event::DeathMusic | Event::FallDeathMusic => {
                self.music = Some(
                    14 + u16::from(event == Event::FallDeathMusic)
                        + 2 * u16::from(source.actor.kind as u8),
                );
                return Ok(());
            }
            _ => return Ok(()),
        };
        self.sounds.push(Request {
            id,
            listener: self.listener,
            position,
            volume,
        });
        Ok(())
    }
}

pub fn hero(sequence: usize) -> usize {
    if sequence >= 185 {
        2
    } else {
        usize::from(sequence >= 101)
    }
}

impl Area {
    pub fn load(
        disc: &Disc<impl ReadAt>,
        run: &Run,
        audio: &mut Audio<impl ReadAt>,
    ) -> Result<Self> {
        let layout = Layout::load(disc, run.sequence)?;
        let hero = run.hero;
        // Parsing the bank also reads the executable. Free those scratch
        // buffers before constructing the scene in the EE's small heap.
        let bank = audio::Audio::load(disc, hero, layout.map)?.bank;
        audio.command(Command::Bank(Arc::new(bank)))?;
        let tracks = music::cues(disc)?;
        let assets = Assets::equipped(disc, hero, &layout, run.carry.alternate)?;
        let options = Options {
            hero,
            difficulty: run.difficulty,
            seed: run.random.seed,
            inventory: Inventory::from_amounts(run.carry.inventory),
        };
        let mut world = World::new(&layout, options, &assets)?;
        run.restore_area(&mut world, &assets, true)?;
        if layout.map == 0 {
            world.tutorial = Some(Training::new(Tutorial::load(disc)?));
        }
        let map = Map::new(&assets);
        Ok(Self {
            world,
            assets,
            frame: Frame::default(),
            map,
            tracks,
            playing: None,
        })
    }

    pub fn step(&mut self, buttons: u16, audio: &mut Audio<impl ReadAt>) -> Result<()> {
        let world = &mut self.world;
        let tick = world.tick;
        let mut events = Events {
            listener: world.listener(),
            sounds: Vec::new(),
            music: None,
        };
        self.frame = world.step([buttons.swap_bytes(), 0], &mut self.assets, &mut events)?;
        let math = &self.assets.resources.math;
        if let Some(sound) = self.frame.ambience {
            audio.effect(sound);
        }
        for position in &self.frame.effects.blood_sounds {
            events.sounds.push(Request {
                id: 29,
                listener: world.listener(),
                position: Some(*position),
                volume: None,
            });
        }
        for request in events.sounds {
            if let Some((direction, volume)) =
                request.listener.parameters(request.position, math)?
                && let Some(sound) = world.audio.play(
                    request.id,
                    direction,
                    request.volume.unwrap_or(volume),
                    tick,
                    math,
                )
            {
                audio.effect(sound);
            }
        }
        if self.frame.effects.weather.thunder
            && let Some(sound) = world.audio.play(43, 0, 127, tick, math)
        {
            audio.effect(sound);
        }
        if let Some(training) = &world.tutorial {
            if let Some(cue) = self.frame.tutorial.cue {
                let track = training
                    .data
                    .tracks
                    .get(&cue)
                    .ok_or("Missing training narration")?;
                audio.command(Command::Track(Some(track.clone())))?;
            }
            if self.frame.tutorial.confirmation {
                let start = training.playing.map_or(world.tick, |(_, start)| start);
                if let Some(sound) = world.audio.play(2, 0, 127, start, math) {
                    audio.effect(sound);
                }
            }
        }
        let cue = events.music.or_else(|| {
            if self
                .playing
                .is_some_and(|(start, ticks)| world.tick.wrapping_sub(start) < ticks)
            {
                return None;
            }
            let target = world.mission.targets[0]?;
            world.mission.boss_music(
                world.controls.death_music,
                world.actors[world.player].actor.health,
                world.actors[target].actor.mission_kind(),
            )
        });
        if let Some(track) = cue.and_then(|id| self.tracks.get(&id)) {
            self.playing = Some((world.tick, (track.end - track.start) / 5));
            audio.command(Command::Track(Some(track.clone())))?;
        }
        if let Some(sound) = world.advance_mission(&self.assets)? {
            audio.effect(sound);
        }
        self.frame.transition_fade = world.mission.fade;
        Ok(())
    }
}

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};
use tenchu_assets::audio::voice::{CombatSound, Dialect, Sourced, VoiceSet};
use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    tenchu2::{audio::Audio, layout::Layout},
};
use tenchu_core::{
    math::Position,
    random::Random,
    tenchu2::{
        audio::{Listener, Sound},
        campaign::Run,
        control::CombatCue,
        environment,
        inventory::Inventory,
        world::{
            Assets, Frame, Options, World,
            controls::{Event, EventSource, Events},
        },
    },
};

#[cfg(test)]
mod back_special_tests;
#[cfg(test)]
mod behavior_tests;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod benchmark;
#[cfg(test)]
mod bleeding_tests;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod campaign;
mod contact;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod coop;
mod deaths;
#[cfg(not(target_arch = "wasm32"))]
mod demo;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod diagnostics;
#[cfg(test)]
mod dismemberment_tests;
#[cfg(not(target_arch = "wasm32"))]
mod equipment;
#[cfg(test)]
mod escalation_tests;
#[cfg(test)]
mod feedback_tests;
#[cfg(not(target_arch = "wasm32"))]
mod film;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod gaisen;
#[cfg(test)]
mod gaisen_tests;
mod inspection;
mod interpolation;
#[cfg(test)]
mod melee_tests;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod models;
mod music;
mod navigation;
#[cfg(not(target_arch = "wasm32"))]
mod randomizer;
#[cfg(test)]
mod sheathing_tests;
#[cfg(test)]
mod stealth_terrain_tests;
#[cfg(test)]
mod tracking_tests;
pub(crate) use navigation::Input as NavigationInput;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod preferences;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod presentation;
mod render;
#[cfg(not(target_arch = "wasm32"))]
mod results;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod rewind;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod save;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod savestate;
#[cfg(not(target_arch = "wasm32"))]
mod selection;
#[cfg(not(target_arch = "wasm32"))]
mod spawning;
#[cfg(not(target_arch = "wasm32"))]
mod state;
mod story;
#[cfg(not(target_arch = "wasm32"))]
mod styles;
#[cfg(test)]
mod tests;
#[cfg(not(target_arch = "wasm32"))]
mod title;
#[cfg(not(target_arch = "wasm32"))]
mod tools;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod transport;
mod tutorial;
#[cfg(not(target_arch = "wasm32"))]
mod unarmed;
mod walking;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod window;

pub struct Session {
    pub weather_sound: Option<Sound>,
    pub world: World,
    pub assets: Assets,
    pub frame: Frame,
    pub feedback: tenchu_core::tenchu2::feedback::Feedback,
    contact: contact::History,
    deaths: deaths::Deaths,
    pub bank: Arc<tenchu_assets::audio::bank::Bank>,
    actor_voices: BTreeMap<usize, Option<Arc<VoiceSet>>>,
    pub pending: BTreeSet<String>,
    training: Option<tutorial::Training>,
    training_captions: Option<Arc<tenchu_assets::tenchu2::tutorial::captions::Captions>>,
    music: music::Music,
    pub interpolation: Option<crate::visuals::interpolation::History>,
    pub navigation: Option<navigation::Input>,
    pub circle_action: tenchu_core::input::CircleAction,
    #[cfg(not(target_arch = "wasm32"))]
    pub gaisen: Option<gaisen::Scene>,
    #[cfg(not(target_arch = "wasm32"))]
    pub models: models::Override,
}

impl Session {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn default_lamps(&self) -> Vec<crate::lighting::Source> {
        render::lamps::defaults(&self.assets.level, &self.assets.resources.math)
    }

    pub fn presentation_tick(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(scene) = &self.gaisen {
            return scene.director.source.tick;
        }
        u64::from(self.world.tick)
    }

    pub fn load(disc: &Disc<impl ReadAt>, sequence: usize, seed: u32) -> Result<Self> {
        let hero = if sequence >= 185 {
            2
        } else {
            usize::from(sequence >= 101)
        };
        let campaign = tenchu_assets::tenchu2::campaign::Campaign::load(disc)?;
        let mut run = Run::new(&campaign, hero, sequence, 2, seed)?;
        run.prepare_area(&campaign)?;
        run.carry.inventory[0] = 255;
        Self::for_run(disc, &run)
    }

    pub fn for_run(disc: &Disc<impl ReadAt>, run: &Run) -> Result<Self> {
        let mut session = Self::with_options(
            disc,
            run.sequence,
            Options {
                hero: run.hero,
                difficulty: run.difficulty,
                seed: run.random.seed,
                inventory: Inventory::from_amounts(run.carry.inventory),
            },
            run.carry.alternate,
        )?;
        run.restore_area(&mut session.world, &session.assets, true)?;
        Ok(session)
    }

    fn with_options(
        disc: &Disc<impl ReadAt>,
        sequence: usize,
        options: Options,
        alternate: bool,
    ) -> Result<Self> {
        let layout = Layout::available(disc)?
            .into_iter()
            .find(|l| l.sequence == sequence)
            .ok_or("No Japanese Tenchu 2 layout with that sequence")?;
        let hero = options.hero;
        let assets = Assets::equipped(disc, hero, &layout, alternate)?;
        let world = World::new(&layout, options, &assets)?;
        let bank = Arc::new(Audio::load(disc, hero, layout.map)?.bank);
        let mut session = Self::from_parts(world, assets, bank);
        session.music = music::Music::load(disc)?;
        if layout.map == 0 {
            session.world.tutorial = Some(tenchu_core::tenchu2::tutorial::Training::new(
                tenchu_assets::tenchu2::tutorial::Tutorial::load(disc)?,
            ));
            session.training = Some(tutorial::Training::default());
            session.load_training_captions(disc)?;
        }
        Ok(session)
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub fn gaisen(
        disc: &Disc<impl ReadAt>,
        source: &tenchu_assets::stage::MissionAssets,
        options: Options,
        alternate: bool,
    ) -> Result<Self> {
        Self::gaisen_with_water_depth(
            disc,
            source,
            options,
            alternate,
            tenchu_assets::tenchu2::collision::Gaisen::DEFAULT_WATER_DEPTH,
        )
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub fn gaisen_with_water_depth(
        disc: &Disc<impl ReadAt>,
        source: &tenchu_assets::stage::MissionAssets,
        options: Options,
        alternate: bool,
        water_depth: i16,
    ) -> Result<Self> {
        let (mut assets, layout) = Assets::gaisen(disc, source, options.hero, alternate)?;
        assets.level.collision.set_gaisen_water_depth(water_depth)?;
        let bank = gaisen_bank(disc, &assets, options.hero)?;
        let world = World::new(&layout, options, &assets)?;
        Ok(Self::from_parts(world, assets, Arc::new(bank)))
    }

    fn from_parts(
        world: World,
        assets: Assets,
        bank: Arc<tenchu_assets::audio::bank::Bank>,
    ) -> Self {
        Self {
            weather_sound: None,
            world,
            assets,
            frame: Frame::default(),
            feedback: Default::default(),
            contact: Default::default(),
            deaths: Default::default(),
            bank,
            actor_voices: BTreeMap::new(),
            pending: BTreeSet::new(),
            training: None,
            training_captions: None,
            music: Default::default(),
            interpolation: None,
            navigation: None,
            circle_action: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            gaisen: None,
            #[cfg(not(target_arch = "wasm32"))]
            models: Default::default(),
        }
    }

    pub fn step(&mut self, buttons: u16) -> Result<Vec<Sourced<Sound>>> {
        if matches!(
            self.world.mission.phase,
            tenchu_core::tenchu2::mission::Phase::Finished { .. }
        ) {
            self.feedback.clear();
            return Ok(Vec::new());
        }
        self.step_world(buttons, false)
    }

    fn step_world(&mut self, buttons: u16, observing_death: bool) -> Result<Vec<Sourced<Sound>>> {
        self.step_pads([buttons, 0], observing_death)
    }

    fn step_pads(
        &mut self,
        [buttons, partner]: [u16; 2],
        observing_death: bool,
    ) -> Result<Vec<Sourced<Sound>>> {
        self.weather_sound = None;
        self.feedback.poll();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(scene) = &mut self.gaisen {
            let was_presenting = scene.director.presenting;
            let presenting = scene
                .director
                .update(&mut self.world, &self.assets, buttons)?;
            if presenting {
                self.feedback.clear();
                scene.audio.step(&scene.director.source, None)?;
                self.navigation = None;
                return Ok(Vec::new());
            }
            if was_presenting {
                self.contact = Default::default();
                self.reset_interpolation()?;
            }
        }
        let buttons = if self.circle_action.guards(true) {
            buttons
        } else {
            tenchu_core::input::swap_stance_buttons(buttons.swap_bytes()).swap_bytes()
        };
        let buttons = navigation::apply(self, buttons)?;
        let mut events = Output {
            player: self.world.player,
            feedback: &mut self.feedback,
            bank: Some(&self.bank),
            #[cfg(not(target_arch = "wasm32"))]
            voice: self.models.voice.as_ref(),
            #[cfg(not(target_arch = "wasm32"))]
            death_voice_hero: self.models.death_voice_hero(),
            #[cfg(target_arch = "wasm32")]
            death_voice_hero: None,
            #[cfg(not(target_arch = "wasm32"))]
            weapon_voice: self.models.weapon_voice.as_ref(),
            #[cfg(target_arch = "wasm32")]
            weapon_voice: None,
            #[cfg(target_arch = "wasm32")]
            voice: None,
            actor_voices: &self.actor_voices,
            listener: self.world.listener(),
            requests: Vec::new(),
            wounds: Vec::new(),
            melee_hits: BTreeSet::new(),
            gunshots: Vec::new(),
            music: None,
            pending: &mut self.pending,
        };
        let tick = self.world.tick;
        let actors = self.world.actors.len();
        self.frame = self
            .world
            .step([buttons, partner], &mut self.assets, &mut events)?;
        if tick.is_multiple_of(30)
            && self.world.ai.global.radar == tenchu_core::tenchu2::ai::status::Ki::Spotted
        {
            events
                .feedback
                .pulse(tenchu_core::effects::RumbleAction::Detection, 3, 1);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(scene) = &mut self.gaisen {
            scene.director.advance_ambient(&mut self.world)?;
            let listener = self.world.listener();
            scene.audio.step(
                &scene.director.source,
                Some(tenchu_core::audio::Listener {
                    position: listener.position,
                    yaw: listener.yaw,
                    direction: None,
                }),
            )?;
        }
        self.deaths.tick(&self.world, &self.assets)?;
        self.deaths
            .hide_source_pools(self.world.player, &mut self.frame.effects);
        self.contact
            .record(u64::from(self.world.tick), &self.frame.effects);
        if self.deaths.frame.is_some() {
            self.deaths.record_player(&self.world, &mut self.contact);
        } else {
            self.contact.record_player(&self.world);
        }
        self.contact.record_corpses(&self.world);
        self.contact.wounds = events.wounds;
        self.contact.melee_hits = events.melee_hits;
        self.contact
            .record_gunshots(u64::from(self.world.tick), events.gunshots);
        for &position in &self.frame.effects.blood_sounds {
            events.requests.push(SoundRequest {
                source: None,
                extra_voice: None,
                combat: None,
                fatal_voice: false,
                id: 29,
                listener: self.world.listener(),
                position: Some(position),
                volume: None,
            });
        }
        let music = events.music;
        let requests = events.requests;
        let death_voice = self.death_voice(music.filter(|_| !observing_death));
        let mut sounds: Vec<_> = self.frame.ambience.into_iter().map(Sourced::from).collect();
        for request in requests {
            if let Some((direction, volume)) = request
                .listener
                .parameters(request.position, &self.assets.resources.math)?
                && request.extra_voice.is_none_or(|kind| {
                    self.world
                        .audio
                        .extra_voice_ready(kind, request.id & 15, tick)
                })
                && let Some(sound) = self.world.audio.play(
                    request.id,
                    direction,
                    request.volume.unwrap_or(volume),
                    tick,
                    &self.assets.resources.math,
                )
            {
                sounds.push(request.resolve(sound, death_voice.as_ref()));
            }
        }
        if self.frame.effects.weather.thunder {
            self.weather_sound =
                self.world
                    .audio
                    .play(43, 0, 127, tick, &self.assets.resources.math);
        }
        for index in actors..self.world.actors.len() {
            if let Some(caller) = self.world.actors[index].behavior.profile.recruited_by
                && let Some(voice) = self.actor_voices.get(&caller).cloned()
            {
                self.world.instances[index].voice = 4;
                self.actor_voices.insert(index, voice);
            }
        }
        sounds.extend(self.training_step().into_iter().map(Sourced::from));
        if !observing_death {
            self.music.step(&self.world, music);
            self.music.set_death_voice(music, death_voice);
            sounds.extend(
                self.world
                    .advance_mission(&self.assets)?
                    .into_iter()
                    .map(Sourced::from),
            );
            self.frame.transition_fade = self.world.mission.fade;
        }
        if let Some(history) = &mut self.interpolation {
            history.record(interpolation::gameplay(&self.world, &self.assets)?);
            if let Some(frame) = &self.deaths.frame {
                history.present(u64::from(self.world.tick), frame);
            }
        }
        Ok(sounds)
    }

    fn death_voice(&self, music: Option<u16>) -> Option<music::DeathVoice> {
        if self.training_audio_pending() {
            return None;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let selected_voice = self
            .models
            .voice
            .as_ref()
            .filter(|_| self.models.death_voice_hero().is_none());
        #[cfg(target_arch = "wasm32")]
        let selected_voice: Option<&Arc<VoiceSet>> = None;
        music.zip(selected_voice).and_then(|(cue, voice)| {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some((tenchu_assets::tenchu2::Edition::Europe, hero)) =
                self.models.death_voice_source()
            {
                return self.music.european_death_voice(cue, hero);
            }
            self.music.death_voice(cue, voice)
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn observe_death(&mut self) -> Result<Vec<Sourced<Sound>>> {
        use tenchu_core::tenchu2::mission::{Outcome, Phase};
        let mission = &mut self.world.mission;
        let (Phase::Ending {
            outcome: Outcome::Dead,
            finished_at,
            ..
        }
        | Phase::Finished {
            outcome: Outcome::Dead,
            finished_at,
        }) = mission.phase
        else {
            return Err("The native player has not finished dying".into());
        };
        let (phase, fade) = (mission.phase, mission.fade);
        // Keep source actors/items/effects running before the failure fade and cleanup.
        mission.phase = Phase::Ending {
            outcome: Outcome::Dead,
            remaining: 100,
            finished_at,
        };
        mission.fade = None;
        self.navigation = None;
        let result = self.step_world(0, true);
        self.world.mission.phase = phase;
        self.world.mission.fade = fade;
        result
    }

    pub fn interpolate(&mut self, enabled: bool) -> Result<()> {
        if enabled && self.interpolation.is_none() {
            let mut history = crate::visuals::interpolation::History::default();
            history.reset_to(interpolation::gameplay(&self.world, &self.assets)?);
            self.interpolation = Some(history);
        } else if !enabled {
            self.interpolation = None;
        }
        Ok(())
    }

    pub fn reset_interpolation(&mut self) -> Result<()> {
        if let Some(history) = &mut self.interpolation {
            history.reset_to(interpolation::gameplay(&self.world, &self.assets)?);
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn gaisen_bank(
    disc: &Disc<impl ReadAt>,
    assets: &Assets,
    hero: usize,
) -> Result<tenchu_assets::audio::bank::Bank> {
    let mut bank = Audio::load(disc, hero, 8)?.bank;
    bank.programs.truncate(5);
    let voices =
        tenchu_assets::tenchu2::audio::voices_for(disc, &assets.resources.registry, &assets.cast)?;
    for &kind in &assets.cast {
        let voice = voices
            .get(&kind)
            .ok_or_else(|| format!("Missing imported guard voice {kind:#x}"))?;
        bank.import_program(&voice.bank, 0)?;
    }
    Ok(bank)
}

const UNARMED_IMPACT_PROGRAM: usize = 128;

struct Output<'a> {
    player: usize,
    feedback: &'a mut tenchu_core::tenchu2::feedback::Feedback,
    bank: Option<&'a tenchu_assets::audio::bank::Bank>,
    voice: Option<&'a Arc<VoiceSet>>,
    death_voice_hero: Option<u8>,
    weapon_voice: Option<&'a Arc<VoiceSet>>,
    actor_voices: &'a BTreeMap<usize, Option<Arc<VoiceSet>>>,
    listener: Listener,
    requests: Vec<SoundRequest>,
    wounds: Vec<contact::Wound>,
    melee_hits: BTreeSet<usize>,
    gunshots: Vec<contact::Gunshot>,
    music: Option<u16>,
    pending: &'a mut BTreeSet<String>,
}

struct SoundRequest {
    source: Option<(Arc<tenchu_assets::audio::bank::Bank>, u8)>,
    extra_voice: Option<i16>,
    combat: Option<CombatSound>,
    fatal_voice: bool,
    id: u8,
    listener: Listener,
    position: Option<Position>,
    volume: Option<u8>,
}

impl SoundRequest {
    fn resolve(self, mut sound: Sound, death: Option<&music::DeathVoice>) -> Sourced<Sound> {
        if let Some((_, id)) = &self.source {
            sound.id = *id;
        }
        if self.fatal_voice
            && death.is_some_and(|voice| {
                self.source.as_ref().zip(voice.source.as_ref()).is_some_and(
                    |((bank, cue), (other, selected))| Arc::ptr_eq(bank, other) && cue == selected,
                )
            })
        {
            sound.volume = [0; 2];
        }
        Sourced {
            sound,
            bank: self.source.map(|(bank, _)| bank),
            combat: self.combat,
            player_death: None,
            campaign_sound: None,
            context: None,
        }
    }
}

impl Output<'_> {
    fn pending(&mut self, event: impl std::fmt::Debug) {
        let description = format!("{event:?}");
        let kind = description.split([' ', '(']).next().unwrap_or(&description);
        if self.pending.insert(kind.into()) {
            eprintln!("Native JP integration pending: {description}");
        }
    }
}

impl Events for Output<'_> {
    fn gunshot(
        &mut self,
        position: Position,
        direction: Position,
        part: tenchu_core::effects::GunPart,
    ) {
        self.gunshots.push(contact::Gunshot {
            position,
            direction,
            part,
        });
    }

    fn melee_hit(&mut self, attacker: usize) {
        self.melee_hits.insert(attacker);
    }

    fn blood(&mut self, owner: usize, joint: usize, position: Position) {
        self.wounds.push(contact::Wound {
            owner,
            joint,
            position,
        });
    }

    fn emit(&mut self, source: EventSource<'_>, event: Event, _: &mut Random) -> Result<()> {
        self.listener = source.listener;
        let combat = match event {
            Event::BlockedStrike => Some(CombatSound::Block),
            Event::Combat(CombatCue::Voice(31)) => Some(CombatSound::Clash),
            _ => None,
        };
        let event = if event == Event::BlockedStrike {
            Event::Voice(3)
        } else {
            event
        };
        let position = (source.index != source.listener.actor).then_some(source.actor.position);
        let mut volume = None;
        let mut bank = None;
        let mut extra_voice = None;
        let mut fatal_voice = false;
        let (id, position) = match event {
            Event::DeathMusic | Event::FallDeathMusic => {
                let first = if event == Event::FallDeathMusic {
                    15
                } else {
                    14
                };
                let hero = (source.index == self.player)
                    .then_some(self.death_voice_hero)
                    .flatten()
                    .unwrap_or(source.actor.kind as u8);
                self.music = Some(u16::from(hero) * 2 + first);
                return Ok(());
            }
            Event::Rumble {
                action,
                kind,
                strength,
            } => {
                if source.index == self.player {
                    self.feedback.pulse(action, i16::from(kind), strength);
                }
                return Ok(());
            }
            Event::Combat(CombatCue::Rumble { kind, strength }) => {
                if source.index == self.player {
                    self.feedback.pulse(
                        tenchu_core::effects::RumbleAction::Attack,
                        i16::from(kind),
                        i16::from(strength),
                    );
                }
                return Ok(());
            }
            Event::DrowningRumble(power) => {
                if source.index == self.player {
                    self.feedback.drowning(power);
                }
                return Ok(());
            }
            Event::Voice(id) | Event::Combat(CombatCue::Voice(id)) => {
                fatal_voice = source.index == self.player
                    && source.actor.health == 0
                    && matches!(id, 13..=15);
                let voice = if id < 16 {
                    if let Some(voice) = self.actor_voices.get(&source.index) {
                        let Some(voice) = voice else { return Ok(()) };
                        extra_voice = Some(source.actor.kind);
                        Some(voice)
                    } else {
                        (source.index == self.player)
                            .then_some(if id <= 5 {
                                self.weapon_voice
                            } else {
                                self.voice
                            })
                            .flatten()
                    }
                } else {
                    None
                };
                if source.index == self.player
                    && source.actor.unarmed_attack()
                    && matches!(id, 2 | 4 | 5)
                    && let Some(source) = self.bank.filter(|bank| {
                        bank.programs
                            .get(UNARMED_IMPACT_PROGRAM)
                            .is_some_and(Option::is_some)
                    })
                {
                    bank = Some((
                        VoiceSet::extract(source, UNARMED_IMPACT_PROGRAM, Dialect::Tenchu2)?.bank,
                        id,
                    ));
                } else if let Some(voice) = voice {
                    bank = Some((
                        voice.bank.clone(),
                        voice.cue(Dialect::Tenchu2, id, source.actor.health == 0) as u8,
                    ));
                }
                (if id < 16 { id | source.voice << 4 } else { id }, position)
            }
            Event::Sound(id) => (id, None),
            Event::ItemSound(tenchu_core::tenchu2::control::ItemSound::EmptyInventory) => {
                (6, position)
            }
            Event::ItemSound(tenchu_core::tenchu2::control::ItemSound::Unavailable) => (6, None),
            Event::SoundVolume { id, volume: gain } => {
                volume = Some(gain);
                (id, None)
            }
            Event::SoundPosition { id, position } => (id, Some(position)),
            Event::SoundAt { id, positional } => (id, if positional { position } else { None }),
            Event::ShowHealth
            | Event::Pickup(_)
            | Event::StealthTint
            | Event::Landing
            | Event::WallJump => return Ok(()),
            _ => {
                self.pending(event);
                return Ok(());
            }
        };
        self.requests.push(SoundRequest {
            source: bank,
            extra_voice,
            combat,
            fatal_voice,
            id,
            listener: source.listener,
            position,
            volume,
        });
        Ok(())
    }
}

impl environment::Events for Output<'_> {
    fn emit(&mut self, event: environment::Event, _: &mut Random) -> Result<()> {
        if let environment::Event::Sound { position, id } = event {
            self.requests.push(SoundRequest {
                source: None,
                extra_voice: None,
                combat: None,
                fatal_voice: false,
                id,
                listener: self.listener,
                position: Some(position),
                volume: None,
            });
        } else if let environment::Event::Rumble {
            actor,
            action,
            kind,
            frames,
        } = event
        {
            if actor == self.player {
                self.feedback.pulse(action, kind, frames);
            }
        } else {
            self.pending(event);
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn command(args: &[std::ffi::OsString]) -> Result<()> {
    let capture = args[0] == "render-t2-jp";
    let first = if capture { 3 } else { 2 };
    if args.len() < first || args[1] == "--help" {
        println!(
            "tenchu-native play-t2-jp TENCHU2.cue [--menu | --sequence ID] [--seed N] [--loadout 4:20]\ntenchu-native render-t2-jp TENCHU2.cue OUTPUT.png [--sequence ID] [--ticks N] [--buttons HEX]\nExperimental T1 stage mode: --gaisen GAISEN.cue --stage 0 --hero 0 --layout 1\nT1 scenery, doors, pitfalls and hot floors with T2 actors, AI, movement, HUD and results. Water supports native swimming/diving with added underwater collision (default depth 4000 game units; --water-depth 0–16000 in multiples of 10, 0 disables it). Original objectives and cutscenes retain T1 dialogue and models; Tatsumaru follows Rikimaru's story. Pickups supply their T2 equivalents. Requires both discs.\nF1 shows current native JP feature availability. Normal play-t2 and F6 also use native JP by default for Japanese discs."
        );
        return Ok(());
    }
    let mut sequence = 9;
    let mut seed = 1;
    let mut ticks = 30;
    let mut buttons = 0;
    let mut loadout = Vec::new();
    let mut gaisen = None;
    let mut stage = 0;
    let mut hero = 0;
    let mut layout = 1;
    let mut water_depth = tenchu_assets::tenchu2::collision::Gaisen::DEFAULT_WATER_DEPTH;
    let menu = args[first..].iter().any(|a| a == "--menu");
    let options: Vec<_> = args[first..].iter().filter(|a| *a != "--menu").collect();
    for pair in options.chunks(2) {
        if pair.len() != 2 {
            return Err("Native JP options require a value".into());
        }
        let value = pair[1].to_str().ok_or("Invalid native JP option")?;
        match pair[0].to_str() {
            Some("--gaisen") => gaisen = Some(Path::new(value).to_owned()),
            Some("--stage") => stage = value.parse::<usize>().map_err(|e| e.to_string())?,
            Some("--hero") => hero = value.parse::<usize>().map_err(|e| e.to_string())?,
            Some("--layout") => layout = value.parse::<usize>().map_err(|e| e.to_string())?,
            Some("--water-depth") => {
                water_depth = value.parse::<i16>().map_err(|e| e.to_string())?
            }
            Some("--sequence") => {
                sequence = value
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?
            }
            Some("--seed") => {
                seed = value
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?
            }
            Some("--ticks") => {
                ticks = value
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?
            }
            Some("--buttons") => {
                buttons = u16::from_str_radix(value.trim_start_matches("0x"), 16)
                    .map_err(|e| e.to_string())?
            }
            Some("--loadout") => {
                for entry in value.split(',') {
                    let (item, count) = entry
                        .split_once(':')
                        .ok_or("Use --loadout ITEM:COUNT,ITEM:COUNT")?;
                    let item: usize = item
                        .parse()
                        .map_err(|e: std::num::ParseIntError| e.to_string())?;
                    let count: u8 = count
                        .parse()
                        .map_err(|e: std::num::ParseIntError| e.to_string())?;
                    if item > 20 {
                        return Err("Native JP inventory item must be 0–20".into());
                    }
                    loadout.push((item, count));
                }
            }
            _ => {
                return Err(format!(
                    "Unknown native JP option {}",
                    pair[0].to_string_lossy()
                ));
            }
        }
    }
    if menu && (capture || !loadout.is_empty() || options.chunks(2).any(|p| p[0] == "--sequence")) {
        return Err("Use --menu with play-t2-jp, without --sequence or --loadout".into());
    }
    let disc = crate::source::open_disc(args[1].as_ref())?;
    let settings = if !capture || std::env::var_os("TENCHU_SETTINGS").is_some() {
        crate::settings::Store::new()?.load()?
    } else {
        crate::settings::Settings::default()
    };
    if let Some(path) = gaisen {
        if menu
            || hero > 2
            || stage > 10
            || !(1..=3).contains(&layout)
            || options.chunks(2).any(|p| p[0] == "--sequence")
        {
            return Err("Use --gaisen CUE with --stage 0–10, --hero 0–2 and --layout 1–3, without --menu or --sequence".into());
        }
        let source = gaisen::Source::open(
            &path,
            stage,
            usize::from(hero == 1) as i16,
            layout,
            tenchu_assets::script::Language::English,
        )?;
        let mut items = [0; 21];
        items[0] = 255;
        for (item, count) in loadout {
            items[item] = count;
        }
        if capture {
            let alternate = items[19] != 0;
            items[19] = 0;
            let mut session = source.session(
                &disc,
                Options {
                    hero,
                    difficulty: 2,
                    seed,
                    inventory: Inventory::from_amounts(items),
                },
                alternate,
                water_depth,
            )?;
            for _ in 0..ticks {
                session.step(buttons)?;
            }
            return render::capture(&session, &settings, Path::new(&args[2]));
        }
        #[cfg(target_os = "android")]
        return Err("Use the Android launcher's F6 quick menu to start a stage".into());
        #[cfg(not(target_os = "android"))]
        return window::run(
            campaign::Playback::gaisen(disc, source, hero, 2, seed, Some(items), water_depth)?,
            settings,
        );
    } else if options.chunks(2).any(|p| {
        matches!(
            p[0].to_str(),
            Some("--stage" | "--hero" | "--layout" | "--water-depth")
        )
    }) {
        return Err("--stage, --hero, --layout and --water-depth require --gaisen CUE".into());
    }
    let campaign = tenchu_assets::tenchu2::campaign::Campaign::load(&disc)?;
    let descriptor = campaign
        .sequences
        .get(sequence)
        .ok_or("Missing Tenchu 2 sequence")?;
    if !capture {
        #[cfg(target_os = "android")]
        return Err("Use the Android launcher's F6 quick menu to start Japanese Tenchu 2".into());
        #[cfg(not(target_os = "android"))]
        {
            crate::tenchu2::menu::remember(
                &std::fs::canonicalize(&args[1]).map_err(|e| e.to_string())?,
            )?;
            let specified = !loadout.is_empty();
            let mut items = [0; 21];
            items[0] = 255;
            for (item, count) in loadout {
                items[item] = count;
            }
            return window::run(
                if menu {
                    campaign::Playback::menu(disc, 2, seed, None)?
                } else {
                    campaign::Playback::load(
                        disc,
                        sequence,
                        2,
                        seed,
                        specified.then_some(items),
                        None,
                    )?
                },
                settings,
            );
        }
    }
    if descriptor.kind == tenchu_assets::tenchu2::campaign::Kind::Event {
        return render::capture_story(
            &disc,
            sequence,
            descriptor.resource,
            ticks,
            seed,
            &settings.graphics,
            Path::new(&args[2]),
        );
    }
    let mut session = Session::load(&disc, sequence, seed)?;
    for (item, count) in loadout {
        let inventory = &mut session.world.actors[session.world.player].actor.inventory;
        if item == 20 {
            inventory.resurrections = count;
        } else {
            inventory.counts[item] = count;
        }
    }
    for _ in 0..ticks {
        session.step(buttons)?;
    }
    render::capture(&session, &settings, Path::new(&args[2]))
}

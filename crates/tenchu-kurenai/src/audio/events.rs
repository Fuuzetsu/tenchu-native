//! Game-task event delivery. World clears requests and hit events at the
//! start of the next tick, so other consumers can still observe them.
use super::{
    Audio, Event, Music, PauseState,
    ambient::Ambient,
    spatial::{Listener, Listeners},
};
use crate::{
    Assets,
    character::Character,
    cutscene::stage_sounds,
    game::{GameControl, Request},
    menu,
    mission::{HitEvent, Mission},
    results,
    world::{Phase, World},
};
use glam::{Mat4, Vec3};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{audio::Bank, stage_number},
};

/// K2SE_*DataSetCheck. A resident file finishes on its first poll,
/// but each request and each break still occupies a task dispatch.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BankRead(u8);

impl BankRead {
    fn poll(&mut self, complete: u8, start: impl FnOnce()) -> bool {
        if self.0 == 0 {
            start();
        }
        if self.0 < complete {
            self.0 += 1;
            false
        } else {
            self.0 = 0;
            true
        }
    }

    pub(crate) fn player(&mut self, start: impl FnOnce()) -> bool {
        self.poll(1, start)
    }

    pub(crate) fn cutscene(&mut self, start: impl FnOnce()) -> bool {
        // SCP_SEOff and k2se_init precede the bank transfer.
        self.poll(2, start)
    }

    pub(crate) fn stage(&mut self, start: impl FnOnce()) -> bool {
        // Stage data also needs a separate exchange-table read.
        self.poll(4, start)
    }
}

impl GameControl {
    pub(crate) fn sound(&mut self, event: impl Into<Event>) {
        self.requests.push(Request::Audio(event.into()));
    }
}

impl From<menu::Event> for Event {
    fn from(request: menu::Event) -> Self {
        use menu::Event as Menu;
        if let Menu::Music { id, repeat } = request {
            Self::Music(if repeat {
                Music::Loop(id)
            } else {
                Music::Once(id)
            })
        } else if let Menu::MaxMusicVolume = request {
            Self::MusicGain([0x3fff; 2])
        } else if let Menu::StopMusic = request {
            Self::Music(Music::Stop)
        } else if let Menu::PlayerBank(number) = request {
            Self::Player(number)
        } else if let Menu::AbilityVoice(number) = request {
            Self::Cutscene { block: 18, number }
        } else if let Menu::StopVoice = request {
            Self::StopVoice(1)
        } else if let Menu::Sound(id, voice) = request {
            Self::Voice(id, voice)
        } else if let Menu::AutoSound(id) = request {
            Self::Sound(id)
        } else {
            Self::None
        }
    }
}

impl From<results::Event> for Event {
    fn from(request: results::Event) -> Self {
        use results::Event as ResultEvent;
        match request {
            ResultEvent::PlayMusic(id) => Self::Music(Music::Loop(id)),
            ResultEvent::StopMusic => Self::Music(Music::Stop),
            ResultEvent::Sound(id, voice) => Self::Voice(id, voice),
            ResultEvent::StopVoice => Self::StopVoice(1),
            ResultEvent::LoadAbility(_) => Self::None,
            ResultEvent::AbilityVoice(number) => Self::Cutscene { block: 18, number },
        }
    }
}

// The native partner runs the same action scripts as player one.
// glbAcTbl2P uses the second thousand for the same sample numbers.
fn actor_sound(actor: usize, sound: u16) -> u16 {
    if actor == crate::coop::PARTNER && (1001..=2000).contains(&sound) {
        sound + 1000
    } else {
        sound
    }
}

impl Audio {
    pub fn begin_world(&mut self, assets: &Assets<impl ReadAt>, world: &World) -> Result<()> {
        self.end_world();
        let episode = world.stage.episode;
        self.music.episode = (episode < 18).then_some(episode);
        self.effects
            .install(assets, Bank::Player(world.data.definition.hero as u8))?;
        self.effects.install_partner(
            assets,
            world
                .partner
                .as_deref()
                .map(|p| p.data.definition.hero as u8),
        )?;
        let read = stage_sounds(world.mission.episode);
        if read && episode < 40 {
            self.effects
                .install(assets, Bank::Stage { episode, offset: 0 })?;
            // Direct launch can bypass the title's first K2SE_CommandTrans.
            // k2se_init just discarded its pending profile volume.
            self.effects.sync_master(self.effects_max);
        }
        self.ambient = Ambient::default();
        self.ambient.paused = !read;
        if let Some(stage @ (0..=7 | 19..=26 | 50)) = stage_number(episode) {
            self.ambient.sources = assets.ambient_sounds(stage)?;
            self.ambient.stage = Some(stage);
        }
        Ok(())
    }

    pub fn end_world(&mut self) {
        self.ambient.kill(&mut self.effects);
        self.spatial.kill(&mut self.effects);
    }

    pub fn position(&mut self, id: u16, point: Vec3) {
        self.spatial
            .request(&mut self.effects, id, point, None, false);
    }

    /// Issue menu cues before later tasks sample the same random stream.
    pub fn tick_menu(
        &mut self,
        assets: &Assets<impl ReadAt>,
        menu: &mut menu::Menu,
        tick: &mut menu::Tick,
        second: Option<&crate::input::Port>,
    ) -> Result<Option<menu::Action>> {
        menu.tick_with_tasks(tick, second, |tick| {
            let settings = &tick.save.settings;
            self.surround = settings.surround;
            for &event in tick.events.iter() {
                if event == menu::Event::SetSoundOption {
                    self.configure(
                        settings.effects_volume,
                        settings.music_volume,
                        settings.surround,
                    );
                } else {
                    self.event(assets, event, tick.random, tick.timer)?;
                }
            }
            Ok(())
        })
    }

    /// Run gameplay with the sound tasks in the retail dispatch order.
    /// Pass the returned pause sample to tick_after_tasks for the IOP clock.
    pub fn tick_world(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        ports: [&crate::input::Port; 2],
        controls: [crate::player::Control; 2],
        timer: &mut impl FnMut() -> u16,
    ) -> Result<PauseState> {
        let pause = PauseState::sample(world);
        world.mission.game.music_busy = self.music_busy();
        let mut tasks = Dispatch::new(self, assets, world, pause);
        world.tick_shared(ports, controls, timer, Some(&mut tasks))?;
        Ok(pause)
    }

    /// Dispatch an already assembled request list, e.g. from a scene or
    /// an isolated state fixture. For live play use tick_world instead.
    pub fn world(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        let pause = PauseState::sample(world);
        self.world_tasks(assets, world, pause, timer)
    }

    pub fn world_tasks(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        pause: PauseState,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        Dispatch::new(self, assets, world, pause).finish(world, timer)
    }
}

pub(crate) trait SoundTasks {
    fn issue(
        &mut self,
        mission: &mut Mission,
        player: &Character,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()>;
    fn item_loops(&mut self, mission: &Mission);
    fn finish(&mut self, world: &mut World, timer: &mut dyn FnMut() -> u16) -> Result<()>;
}

// Both lists remain intact for effects, input feedback and diagnostics.
// A field's cursors expire before a checkpoint can be taken.
struct Dispatch<'a, S> {
    audio: &'a mut Audio,
    assets: &'a Assets<S>,
    pause: PauseState,
    requests: usize,
    hits: usize,
    loops_ran: bool,
    partner_view: Option<Mat4>,
    resume_origin: Option<Vec3>,
}

impl<'a, S> Dispatch<'a, S> {
    fn new(audio: &'a mut Audio, assets: &'a Assets<S>, world: &World, pause: PauseState) -> Self {
        let episode = world.stage.episode;
        audio.music.episode = (episode < 18).then_some(episode);
        Self {
            audio,
            assets,
            pause,
            requests: 0,
            hits: 0,
            loops_ran: false,
            partner_view: world.split_camera(1).map(|_| world.projection_for(1).view),
            resume_origin: None,
        }
    }
}

fn item_position(
    items: &crate::items::Manager,
    combat: &crate::combat::Combat,
    id: usize,
) -> Option<Vec3> {
    items
        .item(id)
        .map(|item| item.body.position)
        .or_else(|| {
            items
                .swarms
                .iter()
                .flat_map(|swarm| &swarm.bees)
                .find(|bee| bee.id == id)
                .map(|bee| bee.position)
        })
        .or_else(|| combat.object(Some(id)).map(|o| o.position))
}

impl<S: ReadAt> SoundTasks for Dispatch<'_, S> {
    fn issue(
        &mut self,
        mission: &mut Mission,
        player: &Character,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        self.audio.events(
            self.assets,
            mission.game.requests[self.requests..].iter().copied(),
            &mut mission.random,
            timer,
        )?;
        self.requests = mission.game.requests.len();
        // ResumeSeEvent samples the lead before the cast can move the
        // actor. The other hero rejoins on the far side of a party warp.
        if self.audio.ambient.active && self.audio.ambient.reset {
            self.resume_origin = Some(Listener::origin(player));
            self.audio.ambient.reset = false;
        }
        if mission.game.players_removed() {
            return Ok(());
        }
        for (hit, &event) in mission.hit_events.iter().enumerate().skip(self.hits) {
            // An assembled request list can also arrive via Audio::world.
            // Only the bee swarm (4) precedes the loop task.
            if matches!(event, HitEvent::LoopSound { channel: 0..=3, .. }) {
                self.item_loops(mission);
            }
            let audio = &mut self.audio;
            match event {
                HitEvent::Sound(actor, sound, point)
                | HitEvent::ObjectLoop {
                    actor,
                    sound,
                    position: point,
                } => {
                    audio.spatial.request(
                        &mut audio.effects,
                        actor_sound(actor, sound),
                        point,
                        Some(actor),
                        matches!(event, HitEvent::ObjectLoop { .. }),
                    );
                }
                HitEvent::StopObjectLoop { actor, sound } => {
                    audio.spatial.stop_loop(actor, actor_sound(actor, sound))
                }
                HitEvent::PositionSound(id, point) => audio.position(id, point),
                HitEvent::StopSound(id) => audio.effects.off(id),
                HitEvent::LoopSound {
                    item,
                    channel,
                    position: point,
                } => {
                    audio.spatial.item(
                        &mut audio.effects,
                        channel as usize,
                        (item, point),
                        |old| {
                            mission.items.loop_distance(item, hit)
                                < mission.items.loop_distance(old, hit)
                        },
                    );
                }
                _ => {}
            }
        }
        self.hits = mission.hit_events.len();
        Ok(())
    }

    fn item_loops(&mut self, mission: &Mission) {
        if !self.loops_ran && !mission.game.event_active {
            self.audio
                .spatial
                .items(&|id| item_position(&mission.items, &mission.combat, id));
            self.loops_ran = true;
        }
    }

    fn finish(&mut self, world: &mut World, timer: &mut dyn FnMut() -> u16) -> Result<()> {
        self.issue(&mut world.mission, &world.player.actor, timer)?;
        // Loop_SE_Run is its own pause handler when the item manager sleeps.
        self.item_loops(&world.mission);
        let audio = &mut self.audio;
        let view = world
            .sound_view
            .take()
            .map_or_else(|| world.projection().view, |(_, view)| view);
        if world.mission.game.players_removed() {
            audio.end_world();
            return Ok(());
        }
        let running = world.phase() == Phase::Running;
        let World {
            mission,
            roster,
            player,
            partner,
            animals,
            ..
        } = world;
        let items = &mission.items;
        let combat = &mission.combat;
        let position = |id: usize| {
            if id == player.actor.id {
                return Some(player.actor.position);
            }
            if let Some(p) = partner
                .as_ref()
                .filter(|p| p.visible && p.player.actor.id == id)
            {
                return Some(p.player.actor.position);
            }
            if let Some(other) = &roster.semimaru
                && other.unit.actor.id == id
            {
                return Some(other.unit.actor.position);
            }
            if let Some(other) = id.checked_sub(0x100).and_then(|slot| roster.get(slot)) {
                return Some(other.unit.actor.position);
            }
            if let Some(point) = animals.position(id) {
                return Some(point);
            }
            item_position(items, combat, id)
        };
        let mut listeners = Listeners {
            lead: Listener {
                position: Listener::origin(&player.actor),
                view,
                surround: audio.surround,
            },
            partner: self.partner_view.and_then(|view| {
                let p = partner.as_deref().filter(|p| p.separate_view(mission))?;
                Some(Listener {
                    position: Listener::origin(&p.player.actor),
                    view,
                    surround: audio.surround,
                })
            }),
        };
        // The resume callback also resets distance delays while group 3
        // sleeps. Only the following channel test uses the updated lead.
        if let Some(origin) = self.resume_origin {
            listeners.lead.position = origin;
            audio.ambient.initialize(&listeners);
            listeners.lead.position = Listener::origin(&player.actor);
        }
        // SeEvent and ProLogic belong to task group 3.
        if mission.game.event_active {
            return Ok(());
        }
        if !self.pause.paused {
            if running {
                audio
                    .ambient
                    .tick(&listeners, &mut audio.effects, &mut mission.random, timer);
            }
            audio.spatial.tick(
                &listeners,
                &position,
                &mut audio.effects,
                &mut mission.random,
                timer,
            );
            let second = partner
                .as_deref_mut()
                .filter(|p| p.visible)
                .map(|p| &mut p.player);
            for actor in std::iter::once(&mut *player)
                .chain(second)
                .chain(roster.actors_mut())
            {
                if actor.actor.action == 0x4a {
                    audio.spatial.mark_clash(&mut audio.effects, actor.actor.id);
                }
            }
        }
        Ok(())
    }
}

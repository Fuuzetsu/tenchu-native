//! Game-task event delivery. World clears requests and hit events at the
//! start of the next tick, so other consumers can still observe them.
use super::{Audio, Event, Music, ambient::Ambient, spatial::Listener};
use crate::{
    Assets,
    cutscene::stage_sounds,
    game::{GameControl, Request},
    menu,
    mission::HitEvent,
    results,
    world::{Phase, World},
};
use glam::Vec3;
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
            if voice == 0 {
                Self::Sound(id)
            } else {
                Self::Voice(id, voice)
            }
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

    /// Call after World::tick and before Audio::tick. Scene commands,
    /// gameplay requests and positional sounds all use this mission's RNG.
    pub fn world(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        let pause = super::PauseState::sample(world);
        self.world_tasks(assets, world, pause, timer)
    }

    pub fn world_tasks(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &mut World,
        pause: super::PauseState,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        let episode = world.stage.episode;
        self.music.episode = (episode < 18).then_some(episode);
        let (eye, view) = world.sound_view.take().unwrap_or_else(|| {
            let p = world.projection();
            (p.eye, p.view)
        });
        let running = world.phase() == Phase::Running;
        let World {
            mission,
            roster,
            player,
            partner,
            animals,
            ..
        } = world;
        self.events(
            assets,
            mission.game.requests.iter().copied(),
            &mut mission.random,
            timer,
        )?;
        if mission.game.players_removed() {
            self.end_world();
            return Ok(());
        }
        let items = &mission.items;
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
                .or_else(|| mission.combat.object(Some(id)).map(|o| o.position))
        };
        for &event in &mission.hit_events {
            match event {
                HitEvent::Sound(actor, sound, point)
                | HitEvent::ObjectLoop {
                    actor,
                    sound,
                    position: point,
                } => {
                    self.spatial.request(
                        &mut self.effects,
                        actor_sound(actor, sound),
                        point,
                        Some(actor),
                        matches!(event, HitEvent::ObjectLoop { .. }),
                    );
                }
                HitEvent::StopObjectLoop { actor, sound } => {
                    self.spatial.stop_loop(actor, actor_sound(actor, sound))
                }
                HitEvent::PositionSound(id, point) => self.position(id, point),
                HitEvent::StopSound(id) => self.effects.off(id),
                HitEvent::LoopSound {
                    item,
                    channel,
                    position: point,
                } => {
                    self.spatial.item(
                        &mut self.effects,
                        channel as usize,
                        (item, point),
                        eye,
                        &position,
                    );
                }
                _ => {}
            }
        }
        // SeEvent and ProLogic belong to task group 3. Loop_SE_Run
        // has a pause handler, but none of these tasks update inside events.
        if mission.game.event_active {
            return Ok(());
        }
        self.spatial.items(&position);
        if !pause.paused {
            let listener = Listener {
                position: player.actor.position + Vec3::Y * player.actor.height,
                view,
                surround: self.surround,
            };
            if running {
                self.ambient
                    .tick(&listener, &mut self.effects, &mut mission.random, timer);
            }
            self.spatial.tick(
                &listener,
                &position,
                &mut self.effects,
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
                    self.spatial.mark_clash(&mut self.effects, actor.actor.id);
                }
            }
        }
        Ok(())
    }
}

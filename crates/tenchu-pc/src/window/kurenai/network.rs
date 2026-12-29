//! Network rooms use a fresh two-player campaign and retain the complete
//! local session. Only player one drives the source's pause and story tasks.
use super::{Campaign, Duration, Pads, PcmMode, Result, Session, Settings};
use crate::{
    netplay::{
        kurenai::Stream,
        protocol::{Configuration, Title},
    },
    rewind::Recorder,
    window::multiplayer::{Event, Multiplayer},
};
use sha2::{Digest, Sha256};
use tenchu_assets::kurenai::player::Hero;
use tenchu_core::ai::Difficulty;
use tenchu_kurenai::{menu::Request, mission::GameMode, save::mission_number};

struct Offline {
    campaign: Campaign,
    cinematic: super::cinematic::Cameras,
    pads: Pads,
    debug: crate::debug::Debug,
    paused: bool,
    keyboard_first: bool,
}

#[derive(Default)]
pub(super) struct Network {
    offline: Option<Box<Offline>>,
    stream: Stream,
    returning: bool,
}

fn request(config: &Configuration) -> Result<Request> {
    Title::Kurenai.validate(config)?;
    let episode = (config.options.mission - 1) as u8;
    let hero = config.kurenai_lead()?;
    Ok(Request {
        episode,
        layout: (config.options.layout - 1) as u8,
        hero,
        mode: if Hero::for_episode(episode) == Some(hero) {
            GameMode::Story
        } else {
            GameMode::AllMissions
        },
        difficulty: match config.options.difficulty {
            Difficulty::Easy => 0,
            Difficulty::Normal => 1,
            Difficulty::Hard => 2,
        },
    })
}

fn checksum(campaign: &Campaign, pads: &Pads) -> Result<[u8; 32]> {
    // Use the same graphics metadata on both peers so local output options
    // never affect simulation checks. Audio is part of the random stream.
    let point = campaign.checkpoint(pads, &Settings::default(), &mut Recorder::default())?;
    Ok(Sha256::digest(point.bytes()?).into())
}

impl Session {
    pub(super) fn network_view(&self) -> Option<usize> {
        let client = self.multiplayer.client.as_ref()?;
        if !client.running() {
            return None;
        }
        client
            .assignment
            .as_ref()
            .map(|(slot, _)| usize::from(*slot))
    }

    pub(super) fn open_room(&mut self) {
        self.panel.open = false;
        let mut room = Multiplayer::two_player(Title::Kurenai, &self.settings);
        room.configuration.inventory.fill(0);
        room.configuration.randomizer = self
            .campaign
            .challenge
            .as_ref()
            .map(|c| c.run.clone().into());
        room.missions = (0..18)
            .map(|episode| {
                let hero = Hero::for_episode(episode).unwrap();
                (
                    usize::from(episode) + 1,
                    format!(
                        "{episode:02} · Mission {} · {hero:?}",
                        mission_number(episode)
                    ),
                )
            })
            .collect();
        let current = self.campaign.quick_request();
        if current.episode < 18 {
            let opts = &mut room.configuration.options;
            opts.mission = usize::from(current.episode) + 1;
            if current.mode == GameMode::AllMissions
                && Hero::for_episode(current.episode) != Some(current.hero)
            {
                opts.character = current.hero as i16 + 1;
            }
            opts.layout = usize::from(current.layout.min(2)) + 1;
            opts.difficulty = match current.difficulty {
                0 => Difficulty::Easy,
                2 => Difficulty::Hard,
                _ => Difficulty::Normal,
            };
        }
        room.open = true;
        self.multiplayer = room;
        self.reset_input();
    }

    pub(super) fn room_action(&mut self, event: Event) {
        if let Err(error) = self
            .multiplayer
            .action(event, &mut self.settings, &self.store)
        {
            self.multiplayer.error = Some(error);
        }
        if self.multiplayer.client.is_none() {
            self.restore_offline();
        }
        self.reset_input();
    }

    fn restore_offline(&mut self) {
        if let Some(offline) = self.network.offline.take() {
            self.campaign = offline.campaign;
            self.cinematic = offline.cinematic;
            self.motion = Default::default();
            self.pads = offline.pads;
            self.debug = offline.debug;
            self.paused = offline.paused;
            self.controls.reserve_keyboard(offline.keyboard_first);
            self.network = Network::default();
            self.reset_input();
        }
    }

    pub(super) fn update_room(&mut self, elapsed: Duration) {
        if let Err(error) = self.network_tick(elapsed) {
            self.room_action(Event::Leave);
            self.multiplayer.error = Some(error);
        }
    }

    fn network_tick(&mut self, elapsed: Duration) -> Result<()> {
        let open = self.multiplayer.open;
        if let Some((room, slot)) = self.multiplayer.poll_pair(|config, slot| {
            let request = request(&config)?;
            let room = if let Some(run) = &config.randomizer {
                let plan = run.kurenai(&self.campaign.randomizer_catalog()?)?;
                self.campaign.challenge_with_players(plan, true)?
            } else {
                self.campaign.for_network(request, config.kurenai_bags()?)?
            };
            let digest = checksum(&room, &Pads::default())?;
            Ok(((room, slot), digest))
        })? {
            self.restore_offline();
            self.network.offline = Some(Box::new(Offline {
                campaign: std::mem::replace(&mut self.campaign, room),
                cinematic: std::mem::take(&mut self.cinematic),
                pads: std::mem::take(&mut self.pads),
                debug: std::mem::take(&mut self.debug),
                paused: std::mem::take(&mut self.paused),
                keyboard_first: self.controls.keyboard_first(),
            }));
            self.motion = Default::default();
            self.network.stream = Stream::new(slot);
            self.controls.reserve_keyboard(false);
            self.reset_input();
        }
        if open != self.multiplayer.open {
            self.reset_input();
        }
        let slot = self.network_view();
        if let Some(audio) = &mut self.audio {
            audio.configure(
                if slot.is_some() {
                    PcmMode::Game
                } else {
                    PcmMode::Paused
                },
                self.settings.volume,
            );
        }
        if self
            .multiplayer
            .client
            .as_ref()
            .is_none_or(|c| c.assignment.is_none())
        {
            self.restore_offline();
            return Ok(());
        }
        let (Some(client), Some(slot)) = (&mut self.multiplayer.client, slot) else {
            return Ok(());
        };
        let stream = &mut self.network.stream;
        stream.poll(client)?;
        let blocked = self.multiplayer.open || !self.focused;
        self.clock.elapse(elapsed.min(Duration::from_millis(100)));
        while self.clock.step_at_rate(60).is_some() {
            let pad = if blocked {
                Default::default()
            } else {
                let mut pad = self.controls.kurenai_pads()[0].unwrap_or_default();
                self.mouse.sample(
                    &mut pad,
                    self.campaign.world(),
                    slot,
                    &self.settings.navigation,
                );
                pad
            };
            if !stream.advance(client, pad)? {
                self.clock.discard_host_backlog();
                break;
            }
        }
        while let Some(samples) = stream.tick(client, |raw, mut timer, check| {
            self.campaign.read(&mut self.pads, raw.map(Some));
            self.motion.capture(&self.campaign, &self.settings);
            let pcm = self.campaign.tick(&mut self.pads.ports, &mut timer)?;
            self.cinematic.advance(&self.campaign, &self.settings);
            let done = self.campaign.world().is_none();
            let digest = (check && !done)
                .then(|| checksum(&self.campaign, &self.pads))
                .transpose()?;
            Ok((pcm, digest, done))
        })? {
            if let Some(audio) = &self.audio {
                audio.write(&samples.map(|p| p.map(|s| f32::from(s) / 32768.)));
            }
        }
        self.motion.advance(self.clock.interpolation_at_rate(60));
        if stream.return_to_lobby() && !self.network.returning {
            client.return_to_lobby()?;
            self.network.returning = true;
        }
        let mut motors = [[0; 2]; 4];
        let mut gains = [0.; 4];
        if !blocked && self.settings.frontend.rumble {
            (motors[0], gains[0]) = self
                .settings
                .vibration
                .kurenai_feedback(self.pads.ports[slot].vibration);
        }
        self.controls.xbox_feedback(motors, gains);
        Ok(())
    }
}

#[cfg(test)]
#[path = "network/tests.rs"]
mod tests;

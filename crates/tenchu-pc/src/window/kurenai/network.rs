//! Network rooms use a fresh two-player campaign and retain the complete
//! local session. Only player one drives the source's pause and story tasks.
use super::{Campaign, Duration, Pads, PcmMode, Result, Session};
use crate::{
    netplay::{
        kurenai::Stream,
        protocol::{Configuration, Title},
    },
    window::multiplayer::{Event, Multiplayer},
};
use sha2::{Digest, Sha256};
use tenchu_assets::kurenai::player::Hero;
use tenchu_core::ai::Difficulty;
use tenchu_kurenai::{
    menu::{Request, SURVIVAL_STAGES},
    mission::GameMode,
};

struct Offline {
    campaign: Campaign,
    cinematic: super::cinematic::Cameras,
    recent: crate::diagnostics::Recent<super::report::Frame>,
    rewind: crate::window::rewind::native::Rewind<Session>,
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
    config.kurenai_request()
}

fn checksum(campaign: &Campaign, pads: &Pads) -> Result<[u8; 32]> {
    let point = campaign.network_checkpoint(pads)?;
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
        let mut equipment = crate::netplay::protocol::KurenaiEquipment::default();
        if self.campaign.challenge.is_none() {
            equipment.bags = self.campaign.practice_bags();
            equipment.outfits = self
                .campaign
                .practice_costumes()
                .map(Option::unwrap_or_default);
        }
        room.configuration.set_kurenai_equipment(equipment);
        room.configuration.randomizer = self
            .campaign
            .challenge
            .as_ref()
            .map(|c| c.run.clone().into());
        room.missions = (0..18)
            .chain(21..=31)
            .chain(SURVIVAL_STAGES)
            .chain([32])
            .map(|episode| {
                let mut label = tenchu_kurenai::menu::stage_label(episode);
                if episode < 18
                    && let Some(hero) = Hero::for_episode(episode)
                {
                    label.push_str(&format!(" · {hero:?}"));
                }
                (usize::from(episode) + 1, label)
            })
            .collect();
        let current = self.campaign.quick_request();
        if Request::quick(current.episode, current.layout, None).is_ok() {
            let opts = &mut room.configuration.options;
            opts.mission = usize::from(current.episode) + 1;
            if current.episode >= 21
                || current.mode == GameMode::AllMissions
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
            self.recent = offline.recent;
            self.rewind = offline.rewind;
            self.motion = Default::default();
            self.springs = Default::default();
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
                self.campaign
                    .for_network(request, config.kurenai_equipment()?)?
            };
            let digest = checksum(&room, &Pads::default())?;
            Ok(((room, slot), digest))
        })? {
            self.restore_offline();
            self.network.offline = Some(Box::new(Offline {
                campaign: std::mem::replace(&mut self.campaign, room),
                cinematic: std::mem::take(&mut self.cinematic),
                recent: std::mem::take(&mut self.recent),
                rewind: std::mem::take(&mut self.rewind),
                pads: std::mem::take(&mut self.pads),
                debug: std::mem::take(&mut self.debug),
                paused: std::mem::take(&mut self.paused),
                keyboard_first: self.controls.keyboard_first(),
            }));
            self.motion = Default::default();
            self.springs = Default::default();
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
                self.menu_pads[0] = Default::default();
                Default::default()
            } else {
                let mut pad = self.controls.kurenai_pads()[0].unwrap_or_default();
                self.mouse.sample(
                    &mut pad,
                    self.campaign.world(),
                    slot,
                    &self.settings.navigation,
                );
                let layout = self.campaign.menu_buttons(self.settings.menu_buttons());
                pad.buttons = self.menu_pads[0].sample(layout, pad.buttons);
                pad
            };
            if !stream.advance(client, pad)? {
                self.clock.discard_host_backlog();
                break;
            }
        }
        while let Some(samples) = stream.tick(client, |raw, mut timer, check| {
            let pair = raw.map(Some);
            self.campaign.read(&mut self.pads, pair);
            super::report::record(&mut self.recent, &self.campaign, &self.pads, pair);
            self.motion.capture(&self.campaign, &self.settings);
            let pcm = self.campaign.tick(&mut self.pads.ports, &mut timer)?;
            self.cinematic.advance(&self.campaign, &self.settings);
            self.wardrobe.update(&self.campaign, &self.settings)?;
            self.campaign
                .advance_tracks(&self.settings.graphics, &self.wardrobe);
            self.springs.advance(
                &self.campaign,
                &self.settings,
                self.artwork.active(&self.settings).as_ref(),
                &self.wardrobe,
            );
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

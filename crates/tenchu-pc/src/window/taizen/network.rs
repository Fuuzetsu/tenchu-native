//! Both clients run the same linked PSP pair. Only confirmed input crosses
//! the network. Profile writes, decoders and presentation remain local.
use super::*;
use crate::{
    netplay::{
        lockstep::Pair,
        protocol::{Configuration, Title},
    },
    window::multiplayer::{Event, Multiplayer},
};
use sha2::{Digest, Sha256};

pub(super) struct Room {
    pub games: [Game; 2],
    pub slot: usize,
    pub world: effects::World,
    media: media::Media,
}

impl Room {
    fn load(assets: &Assets, config: Configuration, slot: u16) -> Result<(Self, [u8; 32])> {
        Title::Taizen.validate(&config)?;
        let language = Language::ALL[config.options.mission];
        if !assets.languages().contains(&language) {
            return Err("Connect Time of the Assassins or choose Japanese for this room.".into());
        }
        let mut first = Game::new(assets.clone(), language)?;
        let mut second = Game::new(assets.clone(), language)?;
        Game::link_local(&mut first, &mut second);
        first.quick_multiplayer()?;
        second.quick_multiplayer()?;
        let room = Self {
            games: [first, second],
            slot: usize::from(slot),
            media: Default::default(),
            world: Default::default(),
        };
        let check = room.check();
        Ok((room, check))
    }
    fn check(&self) -> [u8; 32] {
        let mut h = Sha256::new();
        for g in &self.games {
            h.update(&*g.mission_memory());
        }
        h.finalize().into()
    }
    fn step(&mut self, pair: &mut Pair, input: Input) -> Result<bool> {
        let pad = tenchu_rfd::Pad {
            buttons: input.buttons,
            left: [input.x, input.y].map(|v| i16::from(v) - 128),
            ..Default::default()
        };
        let Some(pads) = pair.advance(pad, || Ok(self.check()))? else {
            return Ok(false);
        };
        for (game, pad) in self.games.iter_mut().zip(pads) {
            let [x, y] = pad.left.map(|v| (v.clamp(-128, 127) + 128) as u8);
            game.tick(Input {
                buttons: pad.buttons,
                x,
                y,
            })?;
            game.take_movie();
            if game.save_request().is_some() {
                game.select_save(None);
            }
        }
        Ok(true)
    }
}

impl Session {
    pub(super) fn open_room(&mut self) {
        self.close_tools();
        self.media.silence_weather();
        self.multiplayer = Multiplayer::two_player(Title::Taizen, &self.settings);
        self.multiplayer.configuration.options.mission = self.game.language() as usize;
        self.multiplayer.open = true;
        self.controls.reserve_keyboard(false);
    }
    pub(super) fn room_action(&mut self, event: Event) {
        if let Err(e) = self
            .multiplayer
            .action(event, &mut self.settings, &self.store)
        {
            self.multiplayer.error = Some(e);
        }
        if self.multiplayer.client.is_none() {
            self.room = None;
            self.controls
                .reserve_keyboard(self.peer.is_some() && self.keyboard_first);
            self.update = true;
        }
        self.controls.clear();
    }
    pub(super) fn advance_room(&mut self, input: Input, ready: bool) -> Result<()> {
        let open = self.multiplayer.open;
        if let Some(mut room) = self
            .multiplayer
            .poll_pair(|config, slot| Room::load(self.game.assets(), config, slot))?
        {
            room.media = media::Media::new();
            self.room = Some(room);
            self.controls.clear();
            self.update = true;
        }
        if open != self.multiplayer.open {
            self.controls.clear();
        }
        let Some(client) = self.multiplayer.client.as_mut() else {
            return Ok(());
        };
        if client.assignment.is_none() {
            if self.room.take().is_some() {
                self.update = true;
            }
            return Ok(());
        }
        if !client.running() || !ready {
            return Ok(());
        }
        if let (Some(pair), Some(room)) = (&mut client.pair, &mut self.room)
            && room.step(pair, input)?
        {
            let local = &mut room.games[room.slot];
            room.media.mix(
                local,
                &self.settings,
                &self.mission_music,
                false,
                true,
                true,
            );
            room.world.tick(local, &self.settings.graphics);
            room.world.ambience(&mut room.media, &self.settings, true);
            self.update = true;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC"]
    fn two_rooms_reach_the_same_versus_mission() -> Result<()> {
        let disc = Destination::Taizen
            .connected()?
            .ok_or("Missing Taizen disc")?;
        let assets = Assets::open(source::open_disc(&disc)?)?;
        let (_relay, mut clients) = crate::netplay::tests::pair(
            Title::Taizen,
            Configuration {
                players: 2,
                delay: 0,
                options: crate::session::Options {
                    mission: 0,
                    ..Default::default()
                },
                ..Default::default()
            },
            Default::default(),
        )?;
        clients[0].launch(None)?;
        let mut rooms: [Option<Room>; 2] = [None, None];
        let mut ticks = [0; 2];
        let mut loaded = [false; 2];
        let mut joining = false;
        let mut stage = false;
        let mut equipped = [false; 2];
        let mut accepted = [false; 2];
        let mut next = [None; 2];
        let deadline = Instant::now() + Duration::from_secs(240);
        while ticks.iter().any(|&n| n < 750) {
            for (i, c) in clients.iter_mut().enumerate() {
                if let Some(room) = c.poll_pair(|config, slot| {
                    loaded[i] = true;
                    Room::load(&assets, config, slot)
                        .inspect_err(|e| eprintln!("Room load failed {e}"))
                })? {
                    rooms[i] = Some(room);
                }
                assert!(!loaded[i] || rooms[i].is_some());
                if ticks[i] >= 750 {
                    continue;
                }
                let (Some(room), Some(pair)) = (&mut rooms[i], &mut c.pair) else {
                    continue;
                };
                if !pair.running() {
                    continue;
                }
                let game = &room.games[room.slot];
                let button = *next[i].get_or_insert_with(|| {
                    if ticks[i] % 16 == 0
                        && let Some((page, step, connected)) = game.lobby_status()
                    {
                        equipped[i] |= page == 7;
                        match (i, page, step) {
                            (1, 2, 1001) if !joining => {
                                joining = true;
                                0x40
                            }
                            (1, 2, 1101) if !connected => 0,
                            (0, 5, 1301) if !stage => {
                                stage = true;
                                0x10
                            }
                            (0, 4, 1702) | (1, 3, 1000 | 1001) if !accepted[i] && equipped[i] => {
                                accepted[i] = true;
                                0x10
                            }
                            _ if game.briefing_ready() => 8,
                            _ => 0x2000,
                        }
                    } else {
                        0
                    }
                });
                if room.step(
                    pair,
                    Input {
                        buttons: button,
                        x: if ticks[i] > 700 && i == 0 { 255 } else { 128 },
                        ..Default::default()
                    },
                )? {
                    ticks[i] += 1;
                    next[i] = None;
                }
            }
            assert!(Instant::now() < deadline, "{ticks:?}");
            std::thread::sleep(Duration::from_millis(1));
        }
        let [Some(a), Some(b)] = rooms else { panic!() };
        assert_eq!([a.slot, b.slot], [0, 1]);
        assert_eq!(a.check(), b.check());
        assert!(
            a.games.iter().all(Game::playing),
            "{:?}",
            a.games.each_ref().map(Game::lobby_status)
        );
        Ok(())
    }
}

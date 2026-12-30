//! The game samples TIMER0 at each random draw. GGRS first confirms the
//! two pads for a tick. The lead player runs that tick and sends its timer
//! reads through the same room. Only unacknowledged ticks stay in memory.
use super::{
    Client,
    protocol::{self, ClientMessage},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tenchu_kurenai::input::Pad;

const WINDOW: usize = 120;
const RETRY: Duration = Duration::from_millis(100);

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Packet {
    Session(ggrs::Message),
    Tick(u32, Samples),
    Received(u32),
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Samples {
    // Consecutive RNG calls often see exactly the same HSync count.
    counts: Vec<(u16, u32)>,
    checksum: Option<[u8; 32]>,
    finished: bool,
}

impl Samples {
    fn read(&mut self, start: Instant) -> u16 {
        let count = (start.elapsed().as_nanos() * 15734 / 1_000_000_000) as u16;
        if let Some((last, repeat)) = self.counts.last_mut()
            && *last == count
        {
            *repeat += 1;
        } else {
            self.counts.push((count, 1));
        }
        count
    }
}

struct Sent {
    tick: u32,
    samples: Samples,
    sent: Instant,
}

#[derive(Default)]
pub(crate) struct Stream {
    guest: bool,
    next: u32,
    queued: VecDeque<[Pad; 2]>,
    sent: VecDeque<Sent>,
    received: BTreeMap<u32, Samples>,
    waiting_since: Option<Instant>,
    finished: bool,
}

fn send(client: &Client, to: u16, packet: &Packet) -> Result<()> {
    let Some(lobby) = &client.lobby else {
        return Err("Kurenai room closed".into());
    };
    client.link.borrow_mut().send(&ClientMessage::Packet {
        epoch: lobby.epoch,
        to,
        bytes: protocol::encode(packet)?,
    })
}

fn pack(pad: Pad) -> tenchu_rfd::Pad {
    // Center the byte axes on zero so GGRS's initial neutral inputs are exact.
    let axis = |v: u8| i16::from(v) - 127;
    tenchu_rfd::Pad {
        buttons: pad.buttons,
        left: pad.left.map(axis),
        right: pad.right.map(axis),
    }
}

fn unpack(pad: tenchu_rfd::Pad) -> Pad {
    let axis = |v: i16| (v.clamp(-127, 128) + 127) as u8;
    Pad {
        buttons: pad.buttons,
        left: pad.left.map(axis),
        right: pad.right.map(axis),
    }
}

impl Stream {
    pub fn new(slot: u16) -> Self {
        Self {
            guest: slot == 1,
            ..Self::default()
        }
    }

    pub fn poll(&mut self, client: &Client) -> Result<()> {
        let packets = std::mem::take(&mut client.link.borrow_mut().kurenai);
        let mut acknowledge = false;
        for (from, packet) in packets {
            match (self.guest, from, packet) {
                (false, 1, Packet::Received(next)) if next <= self.next => {
                    while self.sent.front().is_some_and(|s| s.tick < next) {
                        self.sent.pop_front();
                        self.waiting_since = None;
                    }
                }
                (true, 0, Packet::Tick(tick, samples))
                    if tick < self.next + WINDOW as u32
                        && samples.counts.iter().all(|&(_, n)| n != 0) =>
                {
                    if tick < self.next {
                        acknowledge = true;
                    } else {
                        self.received.entry(tick).or_insert(samples);
                    }
                }
                _ => return Err("Invalid Kurenai timer packet".into()),
            }
        }
        // Keep a connected but stalled timer stream from freezing a room
        // indefinitely even if GGRS heartbeats are still arriving.
        if !self.sent.is_empty()
            || !self.queued.is_empty() && !self.received.contains_key(&self.next)
        {
            if self
                .waiting_since
                .get_or_insert_with(Instant::now)
                .elapsed()
                >= Duration::from_secs(15)
            {
                return Err("Timed out waiting for Kurenai timer data.".into());
            }
        } else {
            self.waiting_since = None;
        }
        if acknowledge {
            send(client, 0, &Packet::Received(self.next))?;
        }
        for frame in self
            .sent
            .iter_mut()
            .filter(|f| f.sent.elapsed() >= RETRY)
            .take(4)
        {
            send(client, 1, &Packet::Tick(frame.tick, frame.samples.clone()))?;
            frame.sent = Instant::now();
        }
        Ok(())
    }

    pub fn advance(&mut self, client: &mut Client, pad: Pad) -> Result<bool> {
        if self.finished || self.queued.len() + self.sent.len() >= WINDOW {
            return Ok(false);
        }
        let pair = client
            .pair
            .as_mut()
            .ok_or("Kurenai controls not connected")?;
        // Peer simulation can trail confirmed inputs while awaiting TIMER0.
        // Compare the state after the same game tick in tick(), below.
        let Some(pads) = pair.advance(pack(pad), || Ok([0; 32]))? else {
            return Ok(false);
        };
        self.queued.push_back(pads.map(unpack));
        Ok(true)
    }

    pub fn tick<T>(
        &mut self,
        client: &Client,
        step: impl FnOnce(
            [Pad; 2],
            &mut dyn FnMut() -> u16,
            bool,
        ) -> Result<(T, Option<[u8; 32]>, bool)>,
    ) -> Result<Option<T>> {
        let Some(&pads) = self.queued.front().filter(|_| !self.finished) else {
            return Ok(None);
        };
        let tick = self.next;
        let check = tick.is_multiple_of(30);
        let result = if self.guest {
            let Some(samples) = self.received.remove(&tick) else {
                return Ok(None);
            };
            let mut reads = samples
                .counts
                .iter()
                .flat_map(|&(value, n)| std::iter::repeat_n(value, n as usize));
            let mut missing = false;
            let (result, checksum, finished) = step(
                pads,
                &mut || {
                    reads.next().unwrap_or_else(|| {
                        missing = true;
                        0
                    })
                },
                check,
            )?;
            if missing
                || reads.next().is_some()
                || samples.checksum != checksum
                || samples.finished != finished
            {
                return Err(format!(
                    "Kurenai sessions differ at tick {tick}. Check that both discs match."
                ));
            }
            self.finished = finished;
            self.waiting_since = None;
            send(client, 0, &Packet::Received(tick + 1))?;
            result
        } else {
            let mut samples = Samples::default();
            let start = Instant::now();
            let (result, checksum, finished) = step(pads, &mut || samples.read(start), check)?;
            samples.checksum = checksum;
            samples.finished = finished;
            self.finished = finished;
            send(client, 1, &Packet::Tick(tick, samples.clone()))?;
            self.sent.push_back(Sent {
                tick,
                samples,
                sent: Instant::now(),
            });
            result
        };
        self.queued.pop_front();
        self.next += 1;
        Ok(Some(result))
    }

    pub fn return_to_lobby(&self) -> bool {
        !self.guest && self.finished && self.sent.is_empty()
    }
}

#[cfg(test)]
impl Stream {
    pub(crate) fn frame(&self) -> u32 {
        self.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netplay::{
        protocol::{Configuration, Title},
        relay::Faults,
        tests::pair,
    };
    use std::thread;
    use tenchu_kurenai::random::Random;

    #[test]
    fn kurenai_validates_rooms_and_preserves_pad_ranges() -> Result<()> {
        let mut config = Configuration {
            players: 2,
            ..Default::default()
        };
        for episode in 1..=18 {
            config.options.mission = episode;
            for layout in 1..=3 {
                config.options.layout = layout;
                Title::Kurenai.validate(&config)?;
            }
        }
        let story = config.options;
        config.options.layout = 1;
        config.options.difficulty = tenchu_core::ai::Difficulty::Normal;
        for episode in 21..=39 {
            config.options.mission = episode + 1;
            for hero in 0..=2 {
                config.options.character = hero;
                Title::Kurenai.validate(&config)?;
                let request = config.kurenai_request()?;
                assert_eq!(usize::from(request.episode), episode);
                assert_eq!(request.hero as i16, (hero - 1).max(0));
            }
            config.options.layout = 2;
            assert!(Title::Kurenai.validate(&config).is_err());
            config.options.layout = 1;
        }
        config.options.difficulty = tenchu_core::ai::Difficulty::Hard;
        assert!(Title::Kurenai.validate(&config).is_err());
        for id in [19, 20, 21, 41, 257, usize::MAX] {
            config.options.mission = id;
            assert!(Title::Kurenai.validate(&config).is_err());
        }
        config.options = story;
        assert_eq!(config.kurenai_equipment()?, Default::default());
        for rin in 0..=2 {
            for ayame in 0..=4 {
                let mut equipment = config.kurenai_equipment()?;
                equipment.outfits = [rin, ayame];
                use tenchu_assets::kurenai::player::Hero;
                equipment.bags = Default::default();
                for _ in 0..5 {
                    equipment.bags[0].add(Hero::Rin, 3)?;
                    equipment.bags[1].add(Hero::Ayame, 8)?;
                }
                config.set_kurenai_equipment(equipment);
                Title::Kurenai.validate(&config)?;
                let encoded = crate::netplay::protocol::encode(&config)?;
                let decoded = crate::netplay::protocol::decode::<Configuration>(&encoded)?;
                assert_eq!(decoded.kurenai_equipment()?, equipment);
            }
        }
        for (id, value) in [(9, 3), (19, 5)] {
            config.inventory.fill(0);
            config.inventory[id] = value;
            assert!(Title::Kurenai.validate(&config).is_err());
        }
        config.inventory.fill(0);
        config.options.character = 3;
        assert!(Title::Kurenai.validate(&config).is_err());
        config.options.character = 0;
        for (id, count) in [(0, 1), (2, 1), (3, 6), (11, 3), (18, 6), (19, 255)] {
            config.inventory.fill(0);
            config.inventory[id] = count;
            assert!(Title::Kurenai.validate(&config).is_err());
        }
        for index in [0, 10] {
            config.inventory.fill(0);
            config.inventory[index + 4] = 5;
            config.inventory[index + 8] = 2;
            Title::Kurenai.validate(&config)?;
            config.inventory[index + 8] += 1;
            assert!(Title::Kurenai.validate(&config).is_err());
        }
        config.inventory.fill(0);
        use crate::randomizer::{Document, Run, Source};
        for (source, valid) in [
            (Source::Kurenai, true),
            (Source::Gaisen, false),
            (Source::Tenchu2, false),
        ] {
            config.randomizer = Some(Run::new(Document::for_source(source)).into());
            assert_eq!(Title::Kurenai.validate(&config).is_ok(), valid);
            let encoded = crate::netplay::protocol::encode(&config)?;
            assert_eq!(
                crate::netplay::protocol::decode::<Configuration>(&encoded)?,
                config
            );
        }
        config.randomizer = None;
        for (mission, layout, count) in [(0, 1, 2), (19, 2, 2), (1, 0, 2), (1, 4, 2), (1, 1, 3)] {
            config.options.mission = mission;
            config.options.layout = layout;
            config.players = count;
            assert!(Title::Kurenai.validate(&config).is_err());
        }
        assert_eq!(unpack(Default::default()), Pad::default());
        for byte in u8::MIN..=u8::MAX {
            let pad = Pad {
                buttons: 0x8108,
                left: [byte, 255 - byte],
                right: [!byte, byte],
            };
            assert_eq!(unpack(pack(pad)), pad);
        }
        Ok(())
    }

    #[test]
    fn kurenai_both_pads_and_host_timer_survive_reordering_and_loss() -> Result<()> {
        let (_relay, mut peers) = pair(
            Title::Kurenai,
            Configuration {
                players: 2,
                delay: 4,
                ..Default::default()
            },
            Faults {
                latency_ms: 3,
                jitter_ms: 3,
                loss_percent: 8,
            },
        )?;
        peers[0].launch(None)?;
        let mut streams = [Stream::new(0), Stream::new(1)];
        let mut random = [Random::default(); 2];
        let pads = [
            Pad {
                buttons: 0x1008,
                right: [0, 255],
                left: [64, 172],
            },
            Pad {
                buttons: 0x40,
                left: [11, 221],
                right: [1, 128],
            },
        ];
        let deadline = Instant::now() + Duration::from_secs(15);
        while !streams[0].return_to_lobby() {
            for (slot, (client, stream)) in peers.iter_mut().zip(&mut streams).enumerate() {
                client.poll_pair(|_, _| Ok(((), [0; 32])))?;
                if !client.running() {
                    continue;
                }
                stream.poll(client)?;
                stream.advance(client, pads[slot])?;
                loop {
                    let tick = stream.frame();
                    let advanced = stream.tick(client, |input, read, check| {
                        if tick < 4 {
                            assert_eq!(input, [Pad::default(); 2]);
                        } else {
                            assert_eq!(input, pads);
                        }
                        let mut value = 0;
                        for _ in 0..1 + tick * 3 {
                            value = random[slot].draw(read());
                        }
                        let digest =
                            check.then(|| std::array::from_fn(|i| value.to_le_bytes()[i % 4]));
                        Ok(((), digest, tick == 89))
                    })?;
                    if advanced.is_none() {
                        break;
                    }
                }
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(random[0], random[1]);
        assert_eq!(streams.each_ref().map(|s| s.frame()), [90, 90]);
        assert!(streams[0].sent.is_empty() && streams[1].received.is_empty());
        Ok(())
    }
    #[test]
    fn kurenai_detects_stalled_clocks_and_divergent_gameplay() -> Result<()> {
        let (_relay, peers) = pair(
            Title::Kurenai,
            Configuration {
                players: 2,
                ..Default::default()
            },
            Faults::default(),
        )?;
        let guest = &peers[1];
        let mut stream = Stream::new(1);
        stream.queued.push_back([Pad::default(); 2]);
        stream.waiting_since = Some(Instant::now() - Duration::from_secs(16));
        assert!(stream.poll(guest).unwrap_err().contains("Timed out"));
        for (draws, hash) in [(2, 1), (4, 1), (3, 2)] {
            stream.received.insert(
                0,
                Samples {
                    counts: vec![(3, 1), (4, 2)],
                    checksum: Some([1; 32]),
                    finished: false,
                },
            );
            let result = stream.tick(guest, |_, read, _| {
                for _ in 0..draws {
                    read();
                }
                Ok(((), Some([hash; 32]), false))
            });
            assert!(result.unwrap_err().contains("differ at tick 0"));
        }
        Ok(())
    }
}

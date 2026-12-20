//! Standalone network mission areas. The offline campaign never supplies a
//! save, loadout, randomizer state or simulation settings to either peer.
use super::{
    campaign::{Content, Playback, Update},
    *,
};
use crate::{netplay::protocol::Configuration, source::DiscSource};
use sha2::{Digest, Sha256};
use tenchu_assets::tenchu2::campaign::Campaign;
use tenchu_core::{ai::Difficulty, tenchu2::mission::Phase};

pub struct Match {
    pub playback: Playback<DiscSource>,
    local: u16,
}

pub fn areas(path: &Path) -> Result<Vec<(usize, String)>> {
    let disc = crate::source::open_disc(path)?;
    let campaign = Campaign::load(&disc)?;
    let mut areas = Vec::new();
    for layout in Layout::available(&disc)? {
        if layout.map == 0 {
            continue;
        }
        let id = layout.sequence;
        for (index, name) in ["Rikimaru", "Ayame", "Tatsumaru"].iter().enumerate() {
            if let Some(mission) = campaign.mission(index, id) {
                let mission = match (index, mission) {
                    (2, n) => format!("Mission {}", n + 1),
                    (_, 0) => "Prologue".into(),
                    (_, n) => format!("Mission {n}"),
                };
                areas.push((id, format!("{name} · {mission} · Area {id}")));
                break;
            }
        }
    }
    Ok(areas)
}

fn digest(data: &impl serde::Serialize) -> Result<[u8; 32]> {
    Ok(Sha256::digest(postcard::to_allocvec(data).map_err(|e| e.to_string())?).into())
}

impl Match {
    pub fn load(path: &Path, config: Configuration, local: u16) -> Result<(Self, [u8; 32])> {
        let disc = crate::source::open_disc(path)?;
        let sequence = config.options.mission;
        if Layout::load(&disc, sequence)?.map == 0 {
            return Err("Training uses single-player scripts. Select a mission area.".into());
        }
        let difficulty = match config.options.difficulty {
            Difficulty::Easy => 1,
            Difficulty::Normal => 2,
            Difficulty::Hard => 3,
        };
        let mut items = [0; 21];
        items[0] = 1;
        items[1] = 1;
        items[4] = 5;
        let mut playback =
            Playback::load(disc, sequence, difficulty, config.seed, Some(items), None)?;
        let Content::Gameplay(session) = &mut playback.content else {
            return Err("Select a Tenchu 2 mission area".into());
        };
        session.world.enable_coop(&session.assets)?;
        let checksum = digest(&(&session.world, &session.world.partner, &playback.campaign))?;
        if local == 1 {
            session.world.swap_hero();
        }
        Ok((Self { playback, local }, checksum))
    }

    pub fn session(&self) -> &Session {
        let Content::Gameplay(session) = &self.playback.content else {
            unreachable!()
        };
        session
    }

    pub fn checksum(&self) -> Result<[u8; 32]> {
        let world = &self.session().world;
        digest(&(
            world.tick,
            &world.random,
            &world.actors,
            &world.ai,
            &world.mission,
            &world.items.entries,
            &world.statistics,
        ))
    }

    pub fn step(&mut self, buttons: [u16; 2]) -> Result<Update> {
        let Content::Gameplay(session) = &mut self.playback.content else {
            unreachable!()
        };
        if matches!(session.world.mission.phase, Phase::Finished { .. }) {
            return Ok(Update::default());
        }
        // Always simulate in pad order. Only the renderer sees a local focus.
        if self.local == 1 {
            session.world.swap_hero();
        }
        let sounds = session.step_pads(buttons, false)?;
        if self.local == 1 {
            session.world.swap_hero();
        }
        Ok(Update {
            sounds,
            weather_sound: session.weather_sound,
            music: session.music.audio(&self.playback.disc)?,
            music_cue: session.music.cue(),
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netplay::{protocol::Title, tests::pair};
    use tenchu_core::tenchu2::input::{ATTACK, JUMP, LEFT, UP};

    #[test]
    #[ignore = "requires Japanese TENCHU2_DISC"]
    fn partner_controls_and_objectives_in_all_coop_areas() -> Result<()> {
        use tenchu_assets::tenchu2::campaign::Objective;
        use tenchu_core::tenchu2::mission::Outcome;
        let path = std::env::var_os("TENCHU2_DISC").unwrap();
        let mut heroes = [false; 3];
        let mut arrivals = 0;
        let areas = areas(path.as_ref())?;
        for (sequence, label) in &areas {
            let mut config = Configuration {
                players: 2,
                ..Default::default()
            };
            config.options.mission = *sequence;
            let (mut game, _) = Match::load(path.as_ref(), config, 0)
                .map_err(|e| format!("{label} failed to load. {e}"))?;
            heroes[game.playback.run.hero] = true;
            let mut inputs = 0;
            for _ in 0..32 {
                game.step([0, UP]).map_err(|e| format!("{label} · {e}"))?;
                let w = &game.session().world;
                inputs +=
                    usize::from(w.actors[w.partner.as_ref().unwrap().index].actor.pad.held == UP);
            }
            let Content::Gameplay(session) = &mut game.playback.content else {
                unreachable!()
            };
            let world = &mut session.world;
            let partner = world.partner.as_ref().unwrap().index;
            assert!(inputs > 0, "{label}");
            assert_eq!(world.actors[0].actor.pad.held, 0);
            assert_ne!(
                world.actors[0].actor.position, world.actors[partner].actor.position,
                "{label}"
            );
            assert!(
                matches!(world.mission.phase, Phase::Playing { .. }),
                "{label}"
            );
            let other = &mut world.actors[partner].actor;
            if let Objective::Reach { region, .. } = world.mission.objective {
                other.position = Position::from(region.center.map(|x| i32::from(x) * 1000));
                world.advance_mission(&session.assets)?;
                assert!(
                    matches!(
                        world.mission.phase,
                        Phase::Ending {
                            outcome: Outcome::Arrived,
                            ..
                        }
                    ),
                    "{label} {:?}",
                    world.mission.phase
                );
                arrivals += 1;
            } else {
                other.health = 0;
                other.motion.loops = 1;
                world.advance_mission(&session.assets)?;
                assert!(
                    matches!(
                        world.mission.phase,
                        Phase::Ending {
                            outcome: Outcome::Dead,
                            ..
                        }
                    ),
                    "{label} {:?}",
                    world.mission.phase
                );
            }
        }
        assert_eq!((areas.len(), arrivals, heroes), (54, 25, [true; 3]));
        Ok(())
    }

    #[test]
    #[ignore = "requires Japanese TENCHU2_DISC"]
    fn two_devices_share_a_mission_and_keep_separate_cameras() -> Result<()> {
        use std::time::{Duration, Instant};
        let path = std::env::var_os("TENCHU2_DISC").unwrap();
        assert!(
            areas(path.as_ref())?
                .iter()
                .any(|(sequence, _)| *sequence == 9)
        );
        let mut config = Configuration {
            players: 2,
            delay: 2,
            ..Default::default()
        };
        config.options.mission = 9;
        let (_relay, mut clients) = pair(
            Title::Tenchu2,
            config,
            crate::netplay::relay::Faults {
                latency_ms: 100,
                jitter_ms: 40,
                loss_percent: 2,
            },
        )?;
        clients[0].launch(None)?;
        let mut games: [Option<Match>; 2] = [None, None];
        let deadline = Instant::now() + Duration::from_secs(60);
        let input = |slot, frame| match (slot, frame) {
            (0, 0..50) => UP,
            (1, 0..32) => LEFT,
            (1, 32..84) => UP,
            (1, 84) => JUMP,
            (0, 116) => ATTACK,
            _ => 0,
        };
        let mut frames = [0usize; 2];
        let mut trace = [Vec::new(), Vec::new()];
        while frames != [180; 2] {
            for (slot, client) in clients.iter_mut().enumerate() {
                if let Some(game) =
                    client.poll_pair(|config, slot| Match::load(path.as_ref(), config, slot))?
                {
                    games[slot] = Some(game);
                }
                assert!(Instant::now() < deadline, "{:?} {:?}", frames, client.lobby);
                let (Some(pair), Some(game)) = (&mut client.pair, &mut games[slot]) else {
                    continue;
                };
                if frames[slot] >= 180 {
                    continue;
                }
                let buttons = input(slot, frames[slot]);
                if let Some(pads) = pair.advance(
                    tenchu_rfd::Pad {
                        buttons,
                        ..Default::default()
                    },
                    || game.checksum(),
                )? {
                    let buttons = pads.map(|p| p.buttons);
                    if let Some(tick) = frames[slot].checked_sub(usize::from(config.delay)) {
                        assert_eq!(buttons, [input(0, tick), input(1, tick)], "tick {tick}");
                    }
                    game.step(buttons)?;
                    trace[slot].push(game.checksum()?);
                    frames[slot] += 1;
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        for (tick, (a, b)) in trace[0].iter().zip(&trace[1]).enumerate() {
            assert_eq!(a, b, "divergence at {tick}");
        }
        let [one, two] = games
            .each_ref()
            .map(|g| &g.as_ref().unwrap().session().world);
        assert_eq!(one.player, 0);
        assert_eq!(two.player, one.partner.as_ref().unwrap().index);
        assert_eq!(two.controls.camera_actor, two.player);
        assert_ne!(
            one.actors[one.player].actor.position,
            two.actors[two.player].actor.position
        );
        assert_ne!(one.camera.eye, two.camera.eye);
        Ok(())
    }
}

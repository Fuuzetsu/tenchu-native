//! Split-screen mission objectives. The status display runs before the
//! countdown. A timeout takes priority over a simultaneous completion.
mod rounds;
use super::{Objective, Stats};
use crate::{
    Pad,
    actors::flags,
    enemy,
    host::Memory,
    items::placements,
    math::wrap,
    model::{Rig, motion},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

fn waypoint(ram: &Memory<'_>, actor: u32, [px, pz]: [f32; 2]) -> Result<(bool, [f32; 2])> {
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 32)?;
    let (dx, dz) = (x - px, z - pz);
    Ok((dx * dx + dz * dz < 2025., [dx, dz]))
}

pub(crate) fn escort(
    ram: &mut Memory<'_>,
    rig: &Rig,
    route: &[[f32; 2]],
    [actor, resources, files, _]: [u32; 4],
) -> Result<u32> {
    if ram.read::<u32>(actor + 1228)? & 0x10000 != 0 {
        return Ok(0);
    }
    let phase = ram.read::<u16>(actor + 1276)?;
    match phase {
        0 | 1 => {
            if phase == 0 {
                ram.write(actor + 1280, bytes_of(&0i32))?;
                ram.write(actor + 1276, bytes_of(&1u16))?;
            }
            let step = ram.read::<u16>(actor + 1240)?;
            let (arrived, [x, z]) = waypoint(
                ram,
                actor,
                *route
                    .get(step as usize)
                    .ok_or("RFD escort waypoint out of range")?,
            )?;
            if arrived {
                ram.write(actor + 1240, bytes_of(&(step + 1)))?;
                if usize::from(step + 1) == route.len() {
                    ram.write(actor + 1276, bytes_of(&100u16))?;
                }
            } else {
                let delta = wrap(x.atan2(z)) - ram.read::<f32>(actor + 292)?;
                return Ok(u32::from(Pad::UP) | enemy::route_turn(delta));
            }
        }
        10 if ram.read::<u32>(actor + 796)? & 8 != 0 => {
            motion::play_action(ram, rig, [resources, files], actor, 12, 10)?;
            ram.write(actor + 1276, bytes_of(&1u16))?;
        }
        _ => {}
    }
    Ok(0)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    players: [u32; 2],
    actors: u32,
    stats: u32,
    locks: u32,
    pal: u32,
    online: u32,
    signals: u32,
    guest: u32,
    mission: u32,
    before: u32,
    after: u32,
    faded: u32,
}

#[repr(u32)]
#[derive(Clone, Copy)]
enum Cue {
    None,
    Intro,
    Win,
    Loss,
    TimeUp,
    SendWin,
    SendLoss,
    SendTimeUp,
    PeerWin,
    PeerLoss,
    GuestWin,
    GuestLoss,
    Draw,
    Record,
    Playback,
    Position,
    Load,
    SpawnFirst,
    Spawn,
    RoundIntro,
    ReadRound,
    FadeOut,
    FinalWin,
    GuestFinalWin,
}

fn sum(stats: [Stats; 2], field: impl Fn(Stats) -> u16) -> i32 {
    i32::from(field(stats[0])) + i32::from(field(stats[1]))
}

// Joint stealth kills share the field used for continues in solo play.
fn points(stats: [Stats; 2], solo: bool) -> i32 {
    // Only nine guards are available for the 240-point mission. A solo
    // stealth kill earns the same credit as a joint kill.
    if solo {
        return i32::from(stats[0].stealth_kills) * 30 - i32::from(stats[0].kills) * 10;
    }
    sum(stats, |s| s.continues) * 15 + sum(stats, |s| s.stealth_kills) * 15
        - sum(stats, |s| s.kills) * 10
}

impl Scene {
    fn ready(self, ram: &Memory<'_>) -> Result<bool> {
        let actor = if self.players[1] == 0 {
            self.players[0]
        } else {
            self.players[1]
        };
        Ok(ram.read::<u32>(actor + 796)? & 2 != 0)
    }

    fn defeated(self, ram: &Memory<'_>) -> Result<bool> {
        Ok(ram.read::<u16>(self.players[0] + 760)? & 4 != 0
            || self.players[1] != 0 && ram.read::<u16>(self.players[1] + 760)? & 4 != 0)
    }

    fn active(self, ram: &Memory<'_>) -> Result<bool> {
        Ok(ram.read::<i16>(self.actors + 706)? > 0)
    }

    fn all_down(self, ram: &Memory<'_>) -> Result<bool> {
        let count = ram.read::<i16>(self.actors + 704)?;
        for i in 0..count {
            let actor = ram.read::<u32>(self.actors + i as u32 * 4)?;
            if actor == 0 || ram.read::<u16>(actor + 1224)? & 16 == 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn escort(self, ram: &mut Memory<'_>) -> Result<u32> {
        let escort = ram.read::<u32>(self.actors)?;
        let count = ram.read::<i16>(self.actors + 704)?;
        let mut active = 0i16;
        for i in 1..count.max(2) {
            let enemy = ram.read::<u32>(self.actors + i as u32 * 4)?;
            if enemy == 0 || ram.read::<u32>(enemy + 800)? & 0x8000 != 0 {
                continue;
            }
            let targets_escort = ram.read::<u32>(enemy + 1268)? == escort;
            ram.write(enemy + 156, &[u8::from(targets_escort)])?;
            ram.write(enemy + 1362, bytes_of(&i16::from(targets_escort)))?;
            if targets_escort {
                active = 1;
            }
        }
        ram.write(self.actors + 0x2ce, bytes_of(&active))?;
        Ok(escort)
    }
}

impl Objective {
    fn adjust_time(&mut self, stats: [Stats; 2]) {
        // Each changed counter awards its bonus once, even for a double kill.
        for (last, current, bonus) in [
            (&mut self.second, sum(stats, |s| s.kills), 300),
            (&mut self.flash, sum(stats, |s| s.stealth_kills), 900),
            (&mut self.total, sum(stats, |s| s.continues), 2400),
        ] {
            if i32::from(*last) != current {
                self.time = self.time.wrapping_add(bonus).max(0);
                *last = current as i16;
            }
        }
        let spotted = sum(stats, |s| s.sightings);
        if i32::from(self.first) != spotted {
            // The comparison increments the clock after subtracting 600.
            let previous = self.time.wrapping_sub(600);
            self.time = if previous >= 359940 {
                359940
            } else {
                previous.wrapping_add(1)
            };
            self.first = spotted as i16;
        }
    }

    fn score(&mut self, points: i32) {
        if i32::from(self.second) != points {
            self.second = points as i16;
            self.flash = 64;
        }
        self.second = self.second.max(0);
    }

    fn inventory(&mut self, ram: &Memory<'_>, scene: Scene) -> Result<()> {
        let [a, b] = scene.players;
        self.first = placements::carried(ram, a + 1840, 51)?.into();
        self.second = if b == 0 {
            0
        } else {
            placements::carried(ram, b + 1840, 51)?.into()
        };
        let count = self.first + self.second;
        if self.total != count {
            self.total = count;
            self.flash = 32;
        }
        Ok(())
    }

    fn verdict(&mut self, scene: Scene, success: bool, phase: i16) -> Cue {
        if scene.online != 0 {
            if success {
                self.phase = 2000;
                Cue::SendWin
            } else {
                self.phase = 1000;
                Cue::SendLoss
            }
        } else {
            self.phase = phase;
            if success { Cue::Win } else { Cue::Loss }
        }
    }

    fn timeout(&mut self, scene: Scene) -> Option<Cue> {
        if self.time > 0 {
            self.time -= 1;
            return None;
        }
        self.done = 0;
        self.time = 0;
        self.phase = 3;
        Some(if scene.online == 0 {
            Cue::TimeUp
        } else {
            Cue::SendTimeUp
        })
    }

    fn choose(&mut self, ram: &mut Memory<'_>, scene: Scene) -> Result<()> {
        let request = match self.done {
            1 => super::REMATCH,
            2 => super::CHANGE_MATCH,
            3 => super::LEAVE_MATCH,
            _ => return Ok(()),
        };
        let address = scene.players[0] + 760;
        let pending = ram.read::<u16>(address)?;
        ram.write(address, bytes_of(&(pending | request)))?;
        self.phase += 1;
        Ok(())
    }

    fn active(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Scene,
        stage: u32,
        resume: u32,
        destination: [f32; 2],
    ) -> Result<Cue> {
        if scene.guest != 0 {
            return Ok(match resume {
                0 => Cue::Playback,
                2 => {
                    self.phase = 100;
                    Cue::GuestWin
                }
                3 => {
                    self.phase = 100;
                    Cue::GuestLoss
                }
                4 => {
                    self.done = 0;
                    self.time = 0;
                    self.phase = 3;
                    Cue::TimeUp
                }
                _ => Cue::None,
            });
        }
        if stage == 24 {
            let actor = scene.escort(ram)?;
            if scene.defeated(ram)? || ram.read::<f32>(actor + 72)? < 1. {
                return Ok(self.verdict(scene, false, 3));
            }
            if waypoint(ram, actor, destination)?.0 {
                let result = self.verdict(scene, true, 3);
                if scene.online == 0 {
                    flags(ram, actor + 796, 0, 0x2000)?;
                }
                return Ok(result);
            }
            return Ok(Cue::None);
        }
        if matches!(stage, 10..=15 | 25) {
            if scene.defeated(ram)? {
                return Ok(self.verdict(scene, false, 3));
            }
            if !scene.active(ram)? {
                return Ok(self.verdict(scene, true, 3));
            }
            if stage == 25 && ram.read::<u16>(scene.actors + 0x29a)? == 8 {
                return Ok(self.verdict(scene, false, 3));
            }
            return Ok(Cue::None);
        }
        if resume == 0 {
            if scene.defeated(ram)? {
                return Ok(self.verdict(scene, false, 100));
            }
            match stage {
                22 => {
                    self.score(points(ram.read(scene.stats)?, scene.players[1] == 0));
                }
                23 => self.inventory(ram, scene)?,
                _ => {}
            }
            return Ok(if scene.online == 0 {
                Cue::Draw
            } else {
                Cue::Record
            });
        }
        if stage == 22 {
            if scene.active(ram)? {
                return Ok(Cue::None);
            }
            let won = points(ram.read(scene.stats)?, scene.players[1] == 0) >= 240;
            return Ok(self.verdict(scene, won, if won { 100 } else { 3 }));
        }
        if let Some(timeout) = self.timeout(scene) {
            return Ok(timeout);
        }
        let complete = if stage == 20 {
            self.adjust_time(ram.read(scene.stats)?);
            !scene.active(ram)? && scene.all_down(ram)?
        } else {
            self.first + self.second >= 6
        };
        Ok(if complete {
            self.verdict(scene, true, 100)
        } else {
            Cue::None
        })
    }

    fn step(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Scene,
        stage: u32,
        resume: u32,
        destination: [f32; 2],
    ) -> Result<Cue> {
        let guest = scene.guest != 0;
        let next = if !guest && matches!(stage, 10..=15 | 24 | 25) {
            4
        } else {
            100
        };
        if stage == 22
            && resume == 0
            && (self.phase == 100 || (!guest && matches!(self.phase, 3 | 1000 | 2000)))
        {
            return Ok(Cue::Draw);
        }
        match self.phase {
            0 if scene.ready(ram)? => {
                self.done = 0;
                self.phase = 1;
                flags(ram, scene.locks, 0, 7)?;
                return Ok(Cue::Intro);
            }
            1 if self.done != 0 => {
                flags(ram, scene.locks, 7, 0)?;
                match stage {
                    _ if guest => self.time = 0,
                    20 => {
                        self.second = 0;
                        self.time = 18000;
                    }
                    22 => self.time = 0,
                    23 => self.time = if scene.pal != 0 { 30000 } else { 36000 },
                    _ => {}
                }
                self.phase = 2;
            }
            2 => return self.active(ram, scene, stage, resume, destination),
            3 if next == 4 || (!guest && stage == 22) => self.phase = next,
            3 if self.done != 0 => {
                self.phase = 100;
                return Ok(if guest {
                    Cue::GuestLoss
                } else {
                    self.verdict(scene, false, 100)
                });
            }
            1000 | 2000 if !guest && scene.signals & 4 != 0 => {
                let won = self.phase == 2000;
                self.phase = next;
                return Ok(if won { Cue::PeerWin } else { Cue::PeerLoss });
            }
            phase if phase == next => self.choose(ram, scene)?,
            _ => {}
        }
        Ok(Cue::None)
    }
}

pub(crate) fn objective(
    ram: &mut Memory<'_>,
    [event, stage, context, resume]: [u32; 4],
    solo: bool,
    rounds: &mut [u8; 2],
    custom: Option<&crate::waves::Active>,
    table: &tenchu_assets::darkness::objectives::Tables,
) -> Result<u32> {
    let scene = ram.read::<Scene>(context)?;
    if (scene.players[0] == 0 || !solo && scene.players[1] == 0)
        && (stage != 21 || ram.read::<i16>(event + 68)? == 0)
    {
        return Ok(0);
    }
    let mut objective = ram.read::<Objective>(event + 60)?;
    let action = if stage == 21 {
        let round = &mut rounds[usize::from(scene.guest != 0)];
        let plan = rounds::Plan {
            pairs: &table.rounds,
            custom,
        };
        let cue = objective.round(ram, scene, event, round, resume, plan)?;
        cue as u32 | u32::from(*round) << 8 | (if scene.pal != 0 { 25 } else { 30 }) << 16
    } else {
        objective.step(ram, scene, stage, resume, table.escort[7])? as u32
    };
    ram.write(event + 60, bytes_of(&objective))?;
    Ok(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn collection_on_the_final_tick_still_waits_for_the_timeout_banner() -> Result<()> {
        let mut ram = Memory(&mut [0; 128]);
        let scene = Scene::zeroed();
        let mut game = Objective {
            phase: 2,
            first: 4,
            second: 2,
            ..Objective::default()
        };
        assert!(matches!(
            game.step(&mut ram, scene, 23, 1, [0.; 2])?,
            Cue::TimeUp
        ));
        assert!(matches!(
            game.step(&mut ram, scene, 23, 0, [0.; 2])?,
            Cue::None
        ));
        game.done = 1;
        assert!(matches!(
            game.step(&mut ram, scene, 23, 0, [0.; 2])?,
            Cue::Loss
        ));
        assert_eq!(game.phase, 100);
        Ok(())
    }

    #[test]
    fn solo_points_use_stealth_kills_without_counting_continues_or_partner_stats() {
        let mut players = [Stats {
            stealth_kills: 8,
            continues: 1,
            ..Stats::default()
        }; 2];
        assert_eq!(points(players, true), 240);
        players[0].kills = 1;
        assert_eq!(points(players, true), 230);
    }

    #[test]
    fn joint_kills_count_once_for_time_and_twice_for_team_score() {
        let mut game = Objective::default();
        let mut players = [Stats {
            continues: 1,
            ..Stats::default()
        }; 2];
        game.adjust_time(players);
        assert_eq!(game.time, 2400);
        assert_eq!(points(players, false), 30);
        players[0].sightings = 2;
        game.adjust_time(players);
        assert_eq!(game.time, 1801);
        game.adjust_time(players);
        assert_eq!(game.time, 1801);
    }
}

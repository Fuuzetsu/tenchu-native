//! Stage 21 introduces five pairs in succession. The stage roster holds
//! the placed actors, which are located by character after each transfer.
use super::*;

const DOWN: u32 = 0x8000;

fn heal(ram: &mut Memory<'_>, scene: Scene) -> Result<()> {
    for (i, actor) in scene.players.into_iter().enumerate() {
        if actor == 0 {
            continue;
        }
        let previous = ram.read::<f32>(actor + 84)?;
        let max = ram.read::<f32>(actor + 80)?;
        let mut health = ram.read::<f32>(actor + 72)? + 20.;
        if health >= max {
            health = max;
        }
        ram.write(actor + 72, bytes_of(&health))?;
        ram.write(scene.before + i as u32 * 4, bytes_of(&previous))?;
        ram.write(scene.after + i as u32 * 4, bytes_of(&health))?;
    }
    Ok(())
}

fn find_pair(
    ram: &mut Memory<'_>,
    actors: u32,
    event: u32,
    round: u8,
    pairs: &[[u8; 2]],
) -> Result<()> {
    let pair = pairs
        .get(usize::from(round))
        .ok_or("RFD co-op round out of range")?;
    let mut found = [0; 2];
    for i in 0..ram.read::<i16>(actors + 704)? {
        let actor = ram.read::<u32>(actors + i as u32 * 4)?;
        if actor == 0 {
            continue;
        }
        let character = ram.read::<u8>(ram.read(actor + 816)?)?;
        if character == pair[0] {
            found[0] = actor;
        }
        if character == pair[1] {
            found[1] = actor;
        }
        if !found.contains(&0) {
            break;
        }
    }
    if found.contains(&0) {
        return Err("Missing RFD co-op round participant".into());
    }
    ram.write(event + 40, bytes_of(&found))?;
    for enemy in found.into_iter().rev() {
        ram.write(enemy + 1224, bytes_of(&8u16))?;
    }
    Ok(())
}

pub(super) struct Plan<'a> {
    pub pairs: &'a [[u8; 2]],
    pub custom: Option<&'a crate::waves::Active>,
}

impl Objective {
    pub(super) fn round(
        &mut self,
        ram: &mut Memory<'_>,
        scene: Scene,
        event: u32,
        round: &mut u8,
        resume: u32,
        plan: Plan<'_>,
    ) -> Result<Cue> {
        let guest = scene.guest != 0;
        if self.phase == 0 {
            if !scene.ready(ram)? {
                return Ok(Cue::None);
            }
            self.time = 0;
            *round = 0;
            ram.write(scene.mission, bytes_of(&2u32))?;
            self.phase = 1;
        }
        if self.phase == 1 {
            if !guest && resume == 0 {
                return Ok(Cue::Position);
            }
            flags(ram, scene.locks, 0, 7)?;
            self.phase = 2;
            self.done = i32::from(*round == 0);
            if *round != 0 {
                return Ok(Cue::Load);
            }
        }
        if self.phase == 2 {
            if self.done == 0 {
                return Ok(Cue::None);
            }
            return Ok(if *round == 0 {
                self.phase = 3;
                Cue::SpawnFirst
            } else {
                self.phase = 4;
                Cue::Spawn
            });
        }
        if self.phase == 3 && self.done == 0 {
            return Ok(Cue::None);
        }
        if matches!(self.phase, 3 | 4) {
            self.done = 0;
            self.phase = 5;
            return Ok(Cue::RoundIntro);
        }
        if self.phase == 5 {
            if self.done == 0 {
                return Ok(Cue::None);
            }
            flags(ram, scene.locks, 7, 0)?;
            if !guest {
                heal(ram, scene)?;
            }
            self.phase = 6;
        }
        if self.phase == 6 {
            if !guest {
                if let Some(active) = plan.custom {
                    for actor in active.participants() {
                        ram.write(actor + 1224, bytes_of(&8u16))?;
                    }
                } else {
                    find_pair(ram, scene.actors, event, *round, plan.pairs)?;
                }
            }
            self.phase = 7;
        }
        match self.phase {
            7 if guest => match resume {
                0 => return Ok(Cue::ReadRound),
                2 => {
                    flags(ram, scene.locks, 0, 7)?;
                    self.phase = 8;
                }
                3 => {
                    self.phase = 100;
                    return Ok(Cue::GuestLoss);
                }
                _ => {}
            },
            7 => {
                let down =
                    |actor: u32| -> Result<bool> { Ok(ram.read::<u32>(actor + 800)? & DOWN != 0) };
                if down(scene.players[0])? || scene.players[1] != 0 && down(scene.players[1])? {
                    return Ok(self.verdict(scene, false, 100));
                }
                let clear = if let Some(active) = plan.custom {
                    let mut all = true;
                    for actor in active.participants() {
                        all &= down(actor)?;
                    }
                    all
                } else {
                    let [first, second] = ram.read::<[u32; 2]>(event + 40)?;
                    down(first)? && down(second)?
                };
                if clear {
                    flags(ram, scene.locks, 0, 7)?;
                    self.phase = 8;
                    return Ok(Cue::SendWin);
                }
            }
            8 => {
                *round = round.wrapping_add(1);
                let count = plan
                    .custom
                    .map_or(plan.pairs.len(), |a| a.mission.waves.len());
                if usize::from(*round) < count {
                    self.phase = 9;
                    return Ok(Cue::FadeOut);
                }
                if !guest && scene.online != 0 {
                    self.phase = 2000;
                } else {
                    self.phase = 100;
                    return Ok(if guest {
                        Cue::GuestFinalWin
                    } else {
                        Cue::FinalWin
                    });
                }
            }
            9 if resume != 0 => {
                if let Some(active) = plan.custom {
                    for actor in active.participants() {
                        ram.write(actor + 1347, &[1])?;
                    }
                } else {
                    let first = scene.actors + u32::from(*round - 1) * 8;
                    for actor in ram.read::<[u32; 2]>(first)? {
                        ram.write(actor + 1347, &[1])?;
                    }
                }
            }
            9 if scene.faded != 0 => self.phase = 1,
            100 => self.choose(ram, scene)?,
            1000 | 2000 if !guest && scene.signals & 4 != 0 => {
                let won = self.phase == 2000;
                self.phase = 100;
                return Ok(if won { Cue::PeerWin } else { Cue::PeerLoss });
            }
            _ => {}
        }
        Ok(Cue::None)
    }
}

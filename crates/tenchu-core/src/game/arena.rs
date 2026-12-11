//! Optional multiplayer match rules over the original movement and combat.
#[cfg(test)]
mod tests;
mod world;

use crate::math::Position;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Coop,
    Deathmatch,
    TeamDeathmatch,
    CaptureTheFlag,
    Tag,
    KingOfTheHill,
    TeamKingOfTheHill,
}
impl Mode {
    pub const ALL: [Self; 7] = [
        Self::Coop,
        Self::Deathmatch,
        Self::TeamDeathmatch,
        Self::CaptureTheFlag,
        Self::Tag,
        Self::KingOfTheHill,
        Self::TeamKingOfTheHill,
    ];
    pub fn parse(key: &str) -> crate::Result<Self> {
        match key {
            "coop" => Ok(Self::Coop),
            "deathmatch" => Ok(Self::Deathmatch),
            "team-deathmatch" => Ok(Self::TeamDeathmatch),
            "ctf" => Ok(Self::CaptureTheFlag),
            "tag" => Ok(Self::Tag),
            "hill" => Ok(Self::KingOfTheHill),
            "team-hill" => Ok(Self::TeamKingOfTheHill),
            _ => Err(
                "Unknown mode: use coop, deathmatch, team-deathmatch, ctf, tag, hill or team-hill"
                    .into(),
            ),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Coop => "Co-op missions",
            Self::Deathmatch => "Deathmatch",
            Self::TeamDeathmatch => "Team deathmatch",
            Self::CaptureTheFlag => "Capture the flag",
            Self::Tag => "Tag",
            Self::KingOfTheHill => "King of the hill",
            Self::TeamKingOfTheHill => "Team king of the hill",
        }
    }
    pub fn teams(self) -> bool {
        matches!(
            self,
            Self::TeamDeathmatch | Self::CaptureTheFlag | Self::TeamKingOfTheHill
        )
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Coop => {
                "Complete the mission together. Retry or advance to restore fallen players."
            }
            Self::Deathmatch => "One point per opponent defeated. Suicides cost a point.",
            Self::TeamDeathmatch => {
                "Red versus blue. Opponent kills score; team kills and suicides cost a point."
            }
            Self::CaptureTheFlag => {
                "Take the enemy flag to your base while your flag is home. Touch your dropped flag to return it; dropped flags also return after 20 seconds."
            }
            Self::Tag => {
                "Touch another player to pass It. Everyone who is not It earns a point per second. Weapons do no damage; tags have a two-second cooldown."
            }
            Self::KingOfTheHill | Self::TeamKingOfTheHill => {
                "Hold the marked hill to earn a point per second. Opposing occupants contest it and stop scoring."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub mode: Mode,
    pub respawn: bool,
    pub respawn_seconds: u16,
    pub protection_seconds: u16,
    pub score_limit: u16,
    pub time_limit: u16,
    pub spectate: bool,
    /// Blue team bits indexed by dense mission slot; the relay maps lobby teams.
    pub blue_team: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Coop,
            respawn: true,
            respawn_seconds: 5,
            protection_seconds: 2,
            score_limit: 10,
            time_limit: 600,
            spectate: true,
            blue_team: 0xaaaa_aaaa_aaaa_aaaa,
        }
    }
}
impl Settings {
    pub fn validate(self) -> crate::Result<()> {
        if self.respawn_seconds > 60
            || self.protection_seconds > 10
            || !(1..=999).contains(&self.score_limit)
            || self.time_limit > 3600
        {
            return Err("Invalid multiplayer match rules".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Winner {
    Player(usize),
    Team(u8),
    Draw,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub team: u8,
    pub score: i32,
    pub kills: u32,
    pub deaths: u32,
    pub alive: bool,
    pub connected: bool,
    pub respawn_in: u16,
    pub protected: u16,
    last_hit: Option<(usize, u32)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flag {
    pub base: Position,
    pub position: Position,
    pub carrier: Option<usize>,
    pub dropped: u16,
}
impl Flag {
    pub fn home(&self) -> bool {
        self.carrier.is_none() && self.dropped == 0
    }
    fn reset(&mut self) {
        self.position = self.base;
        self.carrier = None;
        self.dropped = 0;
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summary {
    pub settings: Settings,
    pub players: Vec<Player>,
    pub team_scores: [i32; 2],
    pub elapsed: u32,
    pub winner: Option<Winner>,
    pub flags: [Flag; 2],
    pub hill: Position,
    pub hill_owner: Option<Winner>,
    pub it: Option<usize>,
    tag_cooldown: u16,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    pub summary: Summary,
    spawns: Vec<Position>,
    originals: Vec<world::Original>,
}

pub(super) fn distance(a: Position, b: Position) -> i64 {
    let x = i64::from(a.x) - i64::from(b.x);
    let z = i64::from(a.z) - i64::from(b.z);
    x * x + z * z
}
fn near(a: Position, b: Position, radius: i64) -> bool {
    (i64::from(a.y) - i64::from(b.y)).abs() <= 1200 && distance(a, b) <= radius * radius
}

impl Summary {
    fn new(settings: Settings, count: usize, bases: [Position; 2], hill: Position) -> Self {
        Self {
            settings,
            players: (0..count)
                .map(|slot| Player {
                    team: ((settings.blue_team >> slot) & 1) as u8,
                    score: 0,
                    kills: 0,
                    deaths: 0,
                    alive: true,
                    connected: true,
                    respawn_in: 0,
                    protected: settings.protection_seconds * 30,
                    last_hit: None,
                })
                .collect(),
            team_scores: [0; 2],
            elapsed: 0,
            winner: None,
            flags: bases.map(|base| Flag {
                base,
                position: base,
                carrier: None,
                dropped: 0,
            }),
            hill,
            hill_owner: None,
            it: (count > 0).then_some(0),
            tag_cooldown: 60,
        }
    }
    pub fn teammates(&self, a: usize, b: usize) -> bool {
        a == b || self.settings.mode.teams() && self.players[a].team == self.players[b].team
    }
    pub fn contender(&self, slot: usize) -> Winner {
        if self.settings.mode.teams() {
            Winner::Team(self.players[slot].team)
        } else {
            Winner::Player(slot)
        }
    }
    fn point(&mut self, slot: usize, amount: i32) {
        self.players[slot].score += amount;
        self.team_scores[usize::from(self.players[slot].team)] += amount;
    }
    fn dead(&mut self, slot: usize) {
        self.players[slot].deaths += 1;
        let killer = self.players[slot]
            .last_hit
            .filter(|(_, tick)| self.elapsed.saturating_sub(*tick) <= 300)
            .map(|(killer, _)| killer);
        let deathmatch = matches!(self.settings.mode, Mode::Deathmatch | Mode::TeamDeathmatch);
        match killer {
            Some(killer) if killer != slot => {
                self.players[killer].kills += 1;
                if deathmatch {
                    self.point(killer, if self.teammates(killer, slot) { -1 } else { 1 });
                }
            }
            _ if deathmatch => self.point(slot, -1),
            _ => {}
        }
        let player = &mut self.players[slot];
        player.alive = false;
        player.protected = 0;
        player.last_hit = None;
        player.respawn_in = self.settings.respawn_seconds * 30 + 1;
    }
    fn update(&mut self, positions: &[Position], alive: &[bool], connected: &[bool]) -> Vec<usize> {
        if self.winner.is_some() {
            return Vec::new();
        }
        self.elapsed += 1;
        let mut respawns = Vec::new();
        for slot in 0..self.players.len() {
            self.players[slot].connected = connected[slot];
            if self.players[slot].alive && !alive[slot] && connected[slot] {
                self.dead(slot);
            }
            let player = &mut self.players[slot];
            player.protected = player.protected.saturating_sub(1);
            if !connected[slot] {
                player.alive = false;
                player.protected = 0;
                continue;
            }
            if !player.alive && self.settings.respawn {
                player.respawn_in = player.respawn_in.saturating_sub(1);
                if player.respawn_in == 0 {
                    respawns.push(slot);
                }
            }
        }
        let active: Vec<_> = self
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.alive && p.connected && p.protected == 0)
            .map(|(slot, _)| slot)
            .collect();
        match self.settings.mode {
            Mode::CaptureTheFlag => self.capture_flags(positions, &active),
            Mode::Tag => {
                self.tag_cooldown = self.tag_cooldown.saturating_sub(1);
                if self
                    .it
                    .is_none_or(|slot| !self.players[slot].alive || !self.players[slot].connected)
                {
                    self.it = active.first().copied();
                    self.tag_cooldown = 60;
                }
                if let Some(it) = self.it {
                    if self.tag_cooldown == 0
                        && let Some(&next) = active
                            .iter()
                            .find(|&&slot| slot != it && near(positions[it], positions[slot], 1200))
                    {
                        self.it = Some(next);
                        self.tag_cooldown = 60;
                    }
                    if self.elapsed.is_multiple_of(30) && active.len() > 1 {
                        for &slot in &active {
                            if Some(slot) != self.it {
                                self.point(slot, 1);
                            }
                        }
                    }
                }
            }
            Mode::KingOfTheHill | Mode::TeamKingOfTheHill => {
                let on_hill: Vec<_> = active
                    .iter()
                    .copied()
                    .filter(|&slot| near(positions[slot], self.hill, 3000))
                    .collect();
                self.hill_owner = on_hill
                    .first()
                    .map(|&slot| self.contender(slot))
                    .filter(|owner| on_hill.iter().all(|&slot| self.contender(slot) == *owner));
                if self.hill_owner.is_some() && self.elapsed.is_multiple_of(30) {
                    self.point(on_hill[0], 1);
                }
            }
            _ => {}
        }
        self.finish();
        respawns
    }
    fn capture_flags(&mut self, positions: &[Position], active: &[usize]) {
        for flag in &mut self.flags {
            if let Some(carrier) = flag.carrier {
                flag.position = positions[carrier];
                if !self.players[carrier].alive || !self.players[carrier].connected {
                    flag.carrier = None;
                    flag.dropped = 600;
                }
            } else if flag.dropped > 0 {
                flag.dropped -= 1;
                if flag.dropped == 0 {
                    flag.reset();
                }
            }
        }
        // Returns are processed before pickups and captures, independent of slot ordering.
        for &slot in active {
            let own = usize::from(self.players[slot].team);
            if self.flags[own].dropped > 0 && near(positions[slot], self.flags[own].position, 1500)
            {
                self.flags[own].reset();
            }
        }
        for &slot in active {
            let own = usize::from(self.players[slot].team);
            let enemy = 1 - own;
            if self.flags[enemy].carrier.is_none()
                && near(positions[slot], self.flags[enemy].position, 1500)
            {
                self.flags[enemy].carrier = Some(slot);
                self.flags[enemy].dropped = 0;
            }
        }
        for &slot in active {
            let own = usize::from(self.players[slot].team);
            let enemy = 1 - own;
            if self.flags[enemy].carrier == Some(slot)
                && self.flags[own].home()
                && near(positions[slot], self.flags[own].base, 1500)
            {
                self.flags[enemy].reset();
                self.point(slot, 1);
            }
        }
    }
    fn finish(&mut self) {
        let contenders: Vec<_> = if self.settings.mode.teams() {
            (0..2)
                .filter(|&team| self.players.iter().any(|p| usize::from(p.team) == team))
                .map(|team| (Winner::Team(team as u8), self.team_scores[team]))
                .collect()
        } else {
            self.players
                .iter()
                .enumerate()
                .map(|(slot, p)| (Winner::Player(slot), p.score))
                .collect()
        };
        if !self.settings.respawn {
            let mut living = Vec::new();
            for (slot, player) in self.players.iter().enumerate() {
                let contender = self.contender(slot);
                if player.alive && player.connected && !living.contains(&contender) {
                    living.push(contender);
                }
            }
            if living.is_empty() || contenders.len() > 1 && living.len() == 1 {
                self.winner = Some(living.first().copied().unwrap_or(Winner::Draw));
                return;
            }
        }
        let expired = self.settings.time_limit != 0
            && self.elapsed >= u32::from(self.settings.time_limit) * 30;
        let best = contenders
            .iter()
            .map(|(_, score)| *score)
            .max()
            .unwrap_or(0);
        if expired || best >= i32::from(self.settings.score_limit) {
            let leaders: Vec<_> = contenders
                .iter()
                .filter(|(_, score)| *score == best)
                .collect();
            self.winner = Some(if leaders.len() == 1 {
                leaders[0].0
            } else {
                Winner::Draw
            });
        }
    }
}

impl crate::roster::Roster {
    pub(crate) fn teammates(&self, a: usize, b: usize) -> bool {
        let (Some(a), Some(b)) = (
            self.players.iter().position(|&id| id == a),
            self.players.iter().position(|&id| id == b),
        ) else {
            return false;
        };
        self.arena
            .as_ref()
            .is_none_or(|state| state.summary.teammates(a, b))
    }
    pub(crate) fn protected(&self, actor: usize) -> bool {
        self.arena.as_ref().is_some_and(|state| {
            self.players
                .iter()
                .position(|&id| id == actor)
                .is_some_and(|slot| {
                    state.summary.players[slot].protected > 0
                        || state.summary.settings.mode == Mode::Tag
                })
        })
    }
    pub(crate) fn record_damage(
        &mut self,
        victim: usize,
        attacker: Option<usize>,
        previous: i16,
        health: i16,
    ) {
        if health >= previous {
            return;
        }
        let Some(state) = &mut self.arena else { return };
        let Some(victim) = self.players.iter().position(|&id| id == victim) else {
            return;
        };
        state.summary.players[victim].last_hit = attacker
            .and_then(|attacker| self.players.iter().position(|&id| id == attacker))
            .map(|slot| (slot, state.summary.elapsed));
    }
}

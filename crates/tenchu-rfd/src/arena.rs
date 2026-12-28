//! Optional versus and story rooms using source PLAY tasks.
mod story;
use crate::{Game, Pad, Player};
use tenchu_assets::{ReadAt, Result};

pub use crate::menu::multiplayer::FighterPicker;
pub use tenchu_assets::darkness::arena::{Arena, FIGHTERS, Fighter, MAX_PLAYERS};

// The source uses actor+915 == 2 for every NPC.
pub(crate) const SLOTS: usize = MAX_PLAYERS + 1;

pub(crate) const fn id(slot: usize) -> usize {
    if slot < 2 { slot } else { slot + 1 }
}

pub(crate) const fn is_player(id: u8) -> bool {
    id != 2 && (id as usize) < SLOTS
}

pub(crate) fn locked(locks: u32, player: u8) -> bool {
    if player < 2 {
        locks & (1 << player) != 0
    } else {
        locks & 3 == 3 || locks & (1 << (16 + player)) != 0
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Camera {
    pub view: [[f32; 4]; 4],
    pub focal: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Outcome {
    #[default]
    Playing,
    Winner(usize),
    Draw,
    Complete,
    Failed,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    pub config: Arena,
    pub players: Vec<Player>,
    pub cameras: Vec<Option<Camera>>,
    pub ready: bool,
    #[serde(default)]
    pub intro: bool,
    pub outcome: Outcome,
}

impl<S: ReadAt> Game<S> {
    pub fn arena_outcome(&self) -> Option<Outcome> {
        self.host.tools.arena.as_ref().map(|a| a.outcome)
    }

    pub fn arena_players(&self) -> Option<&[Player]> {
        self.host.tools.arena.as_ref().map(|a| a.players.as_slice())
    }

    pub fn arena_camera(&self, slot: usize) -> Option<Camera> {
        self.host
            .tools
            .arena
            .as_ref()?
            .cameras
            .get(slot)
            .copied()
            .flatten()
    }

    /// Prepare a shared room without consuming its story introduction.
    pub fn prepare_arena(&mut self, config: Arena) -> Result<()> {
        config.validate()?;
        let mission = config.mission;
        if mission.is_some() {
            self.advance_to_title()?;
        } else {
            self.advance_to_multiplayer()?;
        }
        self.host.input.arena = vec![Pad::default(); config.fighters.len()];
        self.host.tools.arena = Some(Active {
            players: vec![Player::default(); config.fighters.len()],
            cameras: vec![None; config.fighters.len()],
            config,
            ready: false,
            intro: mission.is_some(),
            outcome: Outcome::Playing,
        });
        if let Some(mission) = mission {
            self.start_mission(mission)?;
            for _ in 0..120 {
                self.tick([Some(Pad::default()), Some(Pad::default()), None, None])?;
                if self.state.mode != 1 {
                    return Ok(());
                }
            }
            return Err("RFD story room did not leave the title screen".into());
        }
        Ok(())
    }

    pub fn start_arena(&mut self, config: Arena) -> Result<()> {
        let mission = config.mission;
        self.prepare_arena(config)?;
        for tick in 0..6000 {
            let buttons = match (tick % 20, self.state.mode) {
                (0, 1) => Pad::A,
                (0, 5) if mission.is_some() && self.state.mission_flags & 0x20 != 0 => Pad::A,
                (0, 2 | 5 | 8 | 10) => Pad::START,
                _ => 0,
            };
            let mut pads = vec![Pad::default(); self.host.input.arena.len()];
            pads[0].buttons = buttons;
            self.tick_arena(&pads)?;
            if self.host.tools.arena.as_ref().is_some_and(|a| a.ready)
                && (mission.is_none() || self.state.mission_time >= 150)
            {
                return Ok(());
            }
        }
        Err(format!(
            "RFD arena did not finish loading: {:?}",
            self.state
        ))
    }

    fn join_story_partners(&mut self) -> Result<()> {
        let mission = self
            .host
            .tools
            .arena
            .as_ref()
            .unwrap()
            .config
            .mission
            .unwrap();
        // Opening events can place every PLAY task at the hero's mark.
        let anchor = self.state.players[0].position;
        for slot in 1..self.host.input.arena.len() {
            let player = id(slot) as u32;
            let [x, y, z, yaw] = start(&mut self.host, mission.stage.into(), player, Some(anchor))?;
            let mut ram = self.runtime.memory();
            let actor = ram.read::<u32>(self.host.layout.players + player * 4)?;
            crate::actors::position::place(&mut ram, actor, [x, y, z])?;
            ram.write(actor + 292, bytemuck::bytes_of(&yaw))?;
            ram.write(actor + 1188, bytemuck::bytes_of(&yaw))?;
        }
        Ok(())
    }

    pub fn tick_arena(&mut self, pads: &[Pad]) -> Result<()> {
        let active = self
            .host
            .tools
            .arena
            .as_ref()
            .ok_or("No RFD arena is active")?;
        if pads.len() != active.config.fighters.len() {
            return Err("RFD arena input count does not match the room.".into());
        }
        self.host.input.arena = if active.outcome == Outcome::Playing {
            pads.to_vec()
        } else {
            vec![Pad::default(); pads.len()]
        };
        self.tick([
            Some(self.host.input.arena[0]),
            Some(self.host.input.arena[1]),
            None,
            None,
        ])?;
        if self
            .host
            .tools
            .arena
            .as_ref()
            .is_some_and(|a| a.intro && a.ready)
            && self.state.mission_time >= 90
        {
            self.join_story_partners()?;
            self.host.tools.arena.as_mut().unwrap().intro = false;
        }
        let leader_request = {
            let ram = self.runtime.memory();
            let actor = ram.read::<u32>(self.host.layout.players)?;
            if actor == 0 {
                0
            } else {
                ram.read::<u16>(actor + 760)?
            }
        };
        let active = self.host.tools.arena.as_mut().unwrap();
        if active.config.mission.is_some() {
            if !active.intro && active.outcome == Outcome::Playing {
                active.outcome = if leader_request & 2 != 0 {
                    Outcome::Complete
                } else if leader_request & 1 != 0 {
                    Outcome::Failed
                } else {
                    Outcome::Playing
                };
            }
        } else if active.ready && active.outcome == Outcome::Playing {
            let mut alive = active
                .players
                .iter()
                .enumerate()
                .filter(|(_, p)| p.health >= 1.);
            active.outcome = match (alive.next(), alive.next()) {
                (None, _) => Outcome::Draw,
                (Some((slot, _)), None) => Outcome::Winner(slot),
                _ => Outcome::Playing,
            };
        }
        Ok(())
    }
}

fn floor<S>(host: &mut crate::host::Host<S>, origin: glam::Vec3) -> Option<glam::Vec3> {
    let mut point = host
        .terrain
        .triangle_at(origin)
        .map(|_| origin.with_y(host.terrain.height(origin, false).0));
    if let Some(hit) = host
        .collision
        .shot_hit(origin, glam::Vec3::Y * 50000., 0., 0x20000, 0)
        && point.is_none_or(|p| origin.distance(hit) < origin.distance(p))
    {
        point = Some(hit);
    }
    point
}

pub(crate) fn start<S>(
    host: &mut crate::host::Host<S>,
    stage: u32,
    player: u32,
    anchor: Option<[f32; 3]>,
) -> Result<[f32; 4]> {
    use glam::Vec3;
    let mission = host.tools.arena.as_ref().and_then(|a| a.config.mission);
    let hero = mission.map_or(0, |m| m.hero as u8);
    let first = host
        .files
        .objectives
        .starts
        .lookup(stage, hero, mission.is_none(), 0)?;
    let anchors = if mission.is_some() {
        vec![anchor.map_or_else(|| Vec3::new(first[0], first[1], first[2]), Vec3::from_array)]
    } else {
        let second = host.files.objectives.starts.lookup(stage, 0, true, 1)?;
        vec![
            Vec3::new(first[0], first[1], first[2]),
            Vec3::new(second[0], second[1], second[2]),
        ]
    };
    let slot = if player < 2 {
        player as usize
    } else {
        player as usize - 1
    };
    find_spot(host, stage, &anchors, slot, false)
        .ok_or_else(|| format!("No clear RFD arena start for player {player} on stage {stage}"))
}

fn find_spot<S>(
    host: &mut crate::host::Host<S>,
    stage: u32,
    anchors: &[glam::Vec3],
    slot: usize,
    regroup: bool,
) -> Option<[f32; 4]> {
    use bytemuck::Zeroable;
    use glam::Vec3;
    let story = anchors.len() == 1;
    let mut occupied = anchors.to_vec();
    let center = anchors.iter().copied().sum::<Vec3>() / anchors.len() as f32;
    let mut probe = crate::collision::Probe::zeroed();
    probe.stage = stage;
    // Extra starts must have room for a body and an unobstructed initial camera.
    // Use the source floor and camera probes; ordinary movement is unchanged.
    let spacing = if story { 160. } else { 260. };
    let separation = if story { 130. } else { 220. };
    for ring in 1i32..=if regroup {
        2
    } else if story {
        10
    } else {
        5
    } {
        for z in -ring..=ring {
            for x in -ring..=ring {
                if x.abs().max(z.abs()) != ring {
                    continue;
                }
                for &anchor in anchors {
                    let origin = anchor + Vec3::new(x as f32 * spacing, -1000., z as f32 * spacing);
                    let Some(point) = floor(host, origin) else {
                        continue;
                    };
                    if (point.y - anchor.y).abs() > 220.
                        || occupied.iter().any(|p| {
                            let d = *p - point;
                            d.x * d.x + d.z * d.z < separation * separation
                        })
                    {
                        continue;
                    }
                    let target = point - Vec3::Y * 90.;
                    let mut clear = |end: Vec3| {
                        probe.check_line(
                            &mut host.collision,
                            &host.terrain,
                            target.extend(1.).to_array(),
                            end.extend(1.).to_array(),
                        ) == 0
                    };
                    if regroup && !clear(anchor - Vec3::Y * 90.) {
                        continue;
                    }
                    if [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
                        .iter()
                        .any(|&direction| !clear(target + direction * 90.))
                    {
                        continue;
                    }
                    let delta = point - center;
                    let preferred = delta.x.atan2(delta.z);
                    let Some(yaw) = (0..4)
                        .map(|turn| preferred + turn as f32 * std::f32::consts::FRAC_PI_2)
                        .find(|&yaw| {
                            clear(target + Vec3::new(yaw.sin() * 300., -80., yaw.cos() * 300.))
                        })
                    else {
                        continue;
                    };
                    if occupied.len() == slot {
                        return Some([point.x, point.y - 2., point.z, yaw]);
                    }
                    occupied.push(point);
                }
            }
        }
    }
    None
}

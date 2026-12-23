//! Optional free-for-all on the disc's versus stages, using source PLAY tasks.
use crate::{Game, Pad, Player};
use tenchu_assets::{ReadAt, Result};

pub use tenchu_assets::darkness::arena::{Arena, FIGHTERS, MAX_PLAYERS};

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
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    pub config: Arena,
    pub players: Vec<Player>,
    pub cameras: Vec<Option<Camera>>,
    pub ready: bool,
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

    pub fn start_arena(&mut self, config: Arena) -> Result<()> {
        config.validate()?;
        self.advance_to_multiplayer()?;
        self.host.input.arena = vec![Pad::default(); config.fighters.len()];
        self.host.tools.arena = Some(Active {
            players: vec![Player::default(); config.fighters.len()],
            cameras: vec![None; config.fighters.len()],
            config,
            ready: false,
            outcome: Outcome::Playing,
        });
        for tick in 0..3000 {
            let buttons = match (tick % 20, self.state.mode) {
                (0, 1) => Pad::A,
                (0, 2 | 5 | 8 | 10) => Pad::START,
                _ => 0,
            };
            self.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                Some(Pad::default()),
                None,
                None,
            ])?;
            if self.host.tools.arena.as_ref().is_some_and(|a| a.ready) {
                return Ok(());
            }
        }
        Err(format!(
            "RFD arena did not finish loading: {:?}",
            self.state
        ))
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
        let active = self.host.tools.arena.as_mut().unwrap();
        if active.ready && active.outcome == Outcome::Playing {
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
) -> Result<[f32; 4]> {
    use bytemuck::Zeroable;
    use glam::Vec3;
    let first = host.files.objectives.starts.lookup(stage, 0, true, 0)?;
    let second = host.files.objectives.starts.lookup(stage, 0, true, 1)?;
    let anchors = [first, second].map(|a| Vec3::new(a[0], a[1], a[2]));
    let mut occupied = anchors.to_vec();
    let center = (anchors[0] + anchors[1]) * 0.5;
    let mut probe = crate::collision::Probe::zeroed();
    probe.stage = stage;
    // Extra starts must have room for a body and an unobstructed initial camera.
    // Use the source floor and camera probes; ordinary movement is unchanged.
    for ring in 1i32..=5 {
        for z in -ring..=ring {
            for x in -ring..=ring {
                if x.abs().max(z.abs()) != ring {
                    continue;
                }
                for anchor in anchors {
                    let origin = anchor + Vec3::new(x as f32 * 260., -1000., z as f32 * 260.);
                    let Some(point) = floor(host, origin) else {
                        continue;
                    };
                    if (point.y - anchor.y).abs() > 220.
                        || occupied.iter().any(|p| {
                            let d = *p - point;
                            d.x * d.x + d.z * d.z < 220. * 220.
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
                    if occupied.len() == player as usize - 1 {
                        return Ok([point.x, point.y - 2., point.z, yaw]);
                    }
                    occupied.push(point);
                }
            }
        }
    }
    Err(format!(
        "No clear RFD arena start for player {player} on stage {stage}"
    ))
}

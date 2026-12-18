//! Guard targets and spotting reactions, including the three-way stage 24 rule.
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

pub(super) const VISIBLE: u32 = 0x80000000;
const MAX_DISTANCE: f32 = 3.40282e38;

pub(super) fn acquired(state: u32, distance: f32, range: f32, combat: u32) -> bool {
    state & 0x80000000 != 0 && distance <= range && combat & VISIBLE != 0
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(super) struct Alert {
    pub level: i32,
    pub category: i32,
    pub combat: u32,
    pub reaction: u16,
    pub count: u16,
}

impl Alert {
    pub fn update(&mut self, mission: u32, stealth: bool) -> bool {
        if self.level == 8 {
            if stealth {
                return false;
            }
            if mission & 2 == 0 && self.category >= 1000 {
                self.count = self.count.wrapping_add(1);
                if self.combat & (VISIBLE | 1) == VISIBLE
                    && self.reaction != 25
                    && matches!(self.count % 10, 1 | 4 | 8)
                {
                    self.combat |= 1;
                }
            }
        }
        true
    }
}

fn horizontal(a: [f32; 3], b: [f32; 3]) -> f32 {
    let x = a[0] - b[0];
    let z = a[2] - b[2];
    x * x + z * z
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(super) struct Selection {
    pub origin: [f32; 3],
    pub players: [[f32; 3]; 2],
    pub stage_actor: [f32; 3],
    pub distances: [f32; 2],
    pub slot: u32,
    pub frame: u32,
    pub previous: u32,
    pub split: u32,
    pub stage: i32,
    pub combat: u32,
    pub alert: u32,
    pub model: i32,
    pub special: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Target {
    Keep,
    Player(usize),
    StageActor,
    Nearest,
}

impl Selection {
    pub fn select(&self) -> Target {
        use Target::*;
        let nearest = self.special != 0 || self.model == 71;
        if self.split == 0 {
            return if nearest { Nearest } else { Player(0) };
        }
        if self.combat & VISIBLE == 0 {
            let phase = self.frame.wrapping_add(self.slot);
            if self.stage != 24 {
                return Player((phase as usize >> 5) & 1);
            }
            return match phase % 3 {
                2 => StageActor,
                side => Player(side as usize),
            };
        }
        if self.alert != 8 {
            return Keep;
        }
        if self.stage == 24 {
            let other = horizontal(self.stage_actor, self.origin);
            let [a, b] = self.players.map(|p| horizontal(p, self.origin));
            // The priority threshold is 600 in squared world units.
            if other < 600. || other < a && other < b {
                return StageActor;
            }
            return Player(if a < b { 0 } else { 1 });
        }
        if nearest {
            return Nearest;
        }
        let side = self.previous as usize & 1;
        if self.distances[side] > self.distances[side ^ 1] {
            Player(side ^ 1)
        } else {
            Player(side)
        }
    }

    pub fn nearest(&self, candidates: &[Candidate]) -> Option<usize> {
        let radius = if self.model == 71 { 900. } else { 800. };
        let mut best = MAX_DISTANCE;
        let mut selected = None;
        for (slot, other) in candidates.iter().enumerate() {
            if other.flags & 1 == 0 || other.state & 0x8080 != 0 {
                continue;
            }
            let distance = (Vec3::from(self.origin) - Vec3::from(other.position)).length_squared();
            if distance <= radius * radius && distance <= best {
                best = distance;
                selected = Some(slot);
            }
        }
        selected
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(super) struct Candidate {
    pub position: [f32; 3],
    pub flags: u32,
    pub state: u32,
}

#[derive(Clone, Copy, Pod, Zeroable, Default)]
#[repr(C)]
pub(super) struct Command {
    pub action: u16,
    pub angle: u16,
    pub option: i16,
    pub frames: i16,
    pub flags: u32,
    pub x: i16,
    pub z: i16,
    pub extra: [i16; 2],
}

pub(super) fn nearest_point(
    origin: [f32; 3],
    script: impl Iterator<Item = tenchu_assets::Result<Command>>,
) -> tenchu_assets::Result<usize> {
    let mut index = 0;
    let mut best = MAX_DISTANCE;
    for (i, cmd) in script.enumerate() {
        let cmd = cmd?;
        if cmd.flags & 1 != 0 {
            let point = [f32::from(cmd.x) * 10., 0., f32::from(cmd.z) * 10.];
            let d = horizontal(origin, point);
            if d < best {
                index = i;
                best = d;
            }
        }
        if cmd.flags & 2 != 0 {
            break;
        }
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_way_ties_and_the_squared_distance_exception() {
        let mut s = Selection {
            stage: 24,
            combat: VISIBLE,
            split: 1,
            alert: 8,
            ..Default::default()
        };
        s.stage_actor[0] = 24.;
        assert_eq!(s.select(), Target::StageActor);
        s.stage_actor[0] = 25.;
        assert_eq!(s.select(), Target::Player(1));
        s.players[1][0] = 30.;
        assert_eq!(s.select(), Target::Player(0));
        s.players[0][0] = 30.;
        assert_eq!(s.select(), Target::StageActor);
    }

    #[test]
    fn waypoint_scan_honors_end_marker_and_keeps_first_on_ties() {
        let cmd = |x, flags| {
            Ok(Command {
                x,
                flags,
                ..Command::default()
            })
        };
        let route = [cmd(0, 0), cmd(2, 1), cmd(-2, 3), cmd(0, 3)];
        assert_eq!(nearest_point([0.; 3], route.into_iter()).unwrap(), 1);
    }
}

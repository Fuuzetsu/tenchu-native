use tenchu_assets::Result;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub source_slot: usize,
    pub source_kind: i16,
    pub kind: u8,
    pub response: u8,
    /// Native position and yaw, in radians.
    pub start: [f32; 4],
    pub patrol: Vec<Waypoint>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Waypoint {
    pub position: [f32; 2],
    /// -1: left, 0: forward, 1: right, 2: turn back.
    pub turn: i8,
    pub wait: u16,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Animal {
    pub source_slot: usize,
    pub source_kind: i16,
    pub kind: tenchu_assets::darkness::animals::Kind,
    pub start: [f32; 4],
}

impl Animal {
    pub(crate) fn spawn(
        &self,
        animals: &tenchu_assets::darkness::animals::Animals,
    ) -> Result<tenchu_assets::darkness::animals::Spawn> {
        use tenchu_assets::darkness::animals::Command;
        let mut spawn = animals
            .template(self.kind)
            .ok_or("Missing native animal template")?
            .clone();
        let [x, y, z, yaw] = self.start;
        spawn.route = vec![
            Command::Place([x.round() as i32, y.round() as i32, z.round() as i32]),
            Command::Rotate([0, yaw.to_degrees().round() as i32, 0]),
            Command::Pause(120),
            Command::Repeat(2),
        ];
        Ok(spawn)
    }
}

impl Actor {
    pub(crate) fn validate(&self) -> Result<()> {
        if usize::from(self.kind) >= tenchu_assets::darkness::motions::profiles::TYPES
            || !(1..=76).contains(&self.response)
            || !self
                .start
                .iter()
                .all(|v| v.is_finite() && v.abs() <= 300_000.)
            || self.patrol.len() > 8
            || self.patrol.iter().any(|p| {
                !(-1..=2).contains(&p.turn)
                    || p.wait > i16::MAX as u16
                    || !p
                        .position
                        .iter()
                        .all(|v| v.is_finite() && v.abs() <= 300_000.)
            })
        {
            return Err(format!(
                "Invalid extra-stage actor {:#x} in slot {}: native kind {}, response {}, start {:?}, {} waypoints",
                self.source_kind,
                self.source_slot,
                self.kind,
                self.response,
                self.start,
                self.patrol.len()
            ));
        }
        Ok(())
    }
}

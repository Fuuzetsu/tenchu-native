use super::Audio;
use bytemuck::{Pod, Zeroable};

type Point = [f32; 3];

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Default)]
pub(super) struct Players {
    bodies: [[f32; 4]; 2],
    present: u32,
    stage: i32,
}

impl Players {
    fn capture(
        ram: &crate::host::Memory<'_>,
        actors: u32,
        stage: i16,
    ) -> tenchu_assets::Result<Self> {
        let mut players = Players {
            stage: stage.into(),
            ..Players::default()
        };
        for i in 0..2 {
            let actor = ram.read::<u32>(actors + 4 * i)?;
            if actor != 0 {
                players.present |= 1 << i;
                let [x, y, z] = ram.read::<[f32; 3]>(actor + 32)?;
                players.bodies[i as usize] = [x, y, z, ram.read(actor + 292)?];
            }
        }
        Ok(players)
    }

    pub(super) fn position(&self, slot: usize) -> Option<Point> {
        let [x, y, z, _] = self.bodies[slot];
        (self.present & (1 << slot) != 0).then_some([x, y, z])
    }

    fn room(&self, [x, y, z]: Point) -> Room {
        match self.stage {
            0 if (x > 200. && x < 1700. && z > -11901. && z < -7854. && y > -1300.)
                || (x > 3200. && x < 6500. && z > -2050. && z < -100. && y > -1600.)
                || (x > 8400. && x < 9600. && z > -7400. && z < -4660. && y > -800.) =>
            {
                Room::Pipe
            }
            1 if x > 6600. && x < 10210. && z > -17210. && z < -13110. && y > -1500. => {
                Room::Default
            }
            4 | 10 | 12 => Room::Default,
            13 if y > -290. => Room::Default,
            _ => Room::Dry,
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
enum Room {
    #[default]
    Dry,
    Pipe,
    Default,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Listener {
    pub mode: u32,
    pub distance_only: bool,
    pub position: Point,
    pub front: Point,
    pub up: Point,
    room: Room,
    reverb: u32,
}

pub(super) fn squared([x, y, z]: Point, [a, b, c]: Point) -> f32 {
    (x - a) * (x - a) + (y - b) * (y - b) + (z - c) * (z - c)
}

fn reflect([x, y, z]: Point) -> Point {
    [-x, y, z]
}

impl Listener {
    pub fn orientation(&self) -> [Point; 3] {
        [self.position, self.front, self.up]
    }

    pub fn camera(&mut self, eye: Point, target: Point) {
        self.position = reflect(eye);
        let delta = std::array::from_fn(|i| target[i] - eye[i]);
        let length = squared(delta, [0.; 3]).sqrt();
        self.front = if length != 0. {
            reflect(delta.map(|v| v * (1. / length)))
        } else {
            [-0., 0., 0.]
        };
        self.up = [0., -1., 0.];
    }

    pub fn follow(&mut self, players: Players) {
        match self.mode {
            0 | 1 => {
                let Some(position) = players.position(self.mode as usize) else {
                    return;
                };
                if !self.distance_only {
                    let angle = players.bodies[self.mode as usize][3] + std::f32::consts::PI;
                    self.position = reflect(position);
                    self.front = [-angle.sin(), 0., angle.cos()];
                    self.up = [0., -1., 0.];
                    return;
                }
            }
            2 => {}
            _ => return,
        }
        self.position = [0.; 3];
        self.front = [1., 0., 0.];
        self.up = [0., -1., 0.];
    }

    pub fn place(&self, players: Players, source: Point) -> Point {
        if !self.distance_only {
            return source;
        }
        // Split screen compares radii from the origin even when the two
        // actors are on opposite sides of the level.
        let radius = squared(source, [0.; 3]).sqrt();
        let delta = |slot| {
            players
                .position(slot)
                .map(|point| (radius - squared(point, [0.; 3]).sqrt()).abs())
        };
        let distance = match self.mode {
            0 | 1 => delta(self.mode as usize),
            2 => delta(0)
                .zip(delta(1))
                .map(|(a, b)| if a < b { a } else { b }),
            _ => None,
        };
        [0., distance.unwrap_or_default(), 0.]
    }

    fn nearest(&mut self, players: Players, source: Point) -> Option<usize> {
        let mut best = None;
        for i in 0..2 {
            if let Some(point) = players.position(i) {
                self.room = players.room(point);
                let bit = 1 << i;
                if self.room == Room::Dry {
                    self.reverb &= !bit;
                } else {
                    self.reverb |= bit;
                }
                let distance = squared(point, source);
                if best.is_none_or(|(_, prior)| distance < prior) {
                    best = Some((i, distance));
                }
            }
        }
        if best.is_none() {
            self.reverb = 0;
        }
        best.map(|(slot, _)| slot)
    }
}

impl Audio {
    pub(crate) fn actor_sound(
        &mut self,
        ram: &crate::host::Memory<'_>,
        actors: u32,
        stage: i16,
        id: u16,
        body: u32,
    ) -> tenchu_assets::Result<()> {
        let players = Players::capture(ram, actors, stage)?;
        let other = ram.read::<i16>(body + 132)? <= 4 && ram.read::<u32>(actors)? != body;
        self.actor(players, id, ram.read(body + 32)?, other);
        Ok(())
    }

    pub(crate) fn position_sound(
        &mut self,
        ram: &crate::host::Memory<'_>,
        actors: u32,
        stage: i16,
        id: u16,
        source: Point,
    ) -> tenchu_assets::Result<()> {
        let players = Players::capture(ram, actors, stage)?;
        self.position_effect(players, id, source, false);
        Ok(())
    }

    pub(super) fn position_effect(
        &mut self,
        players: Players,
        id: u16,
        source: Point,
        looping: bool,
    ) {
        let point = self.listener.place(players, reflect(source));
        self.effects
            .at(&self.banks, id, Some(point), looping, self.milliseconds());
    }

    pub(super) fn actor(
        &mut self,
        players: Players,
        mut id: u16,
        source: Point,
        other_player: bool,
    ) {
        if self.listener.nearest(players, source).is_none() {
            return;
        }
        if other_player && (1001..2000).contains(&id) {
            id += 1000;
        }
        self.located(players, id, reflect(self.listener.position), source);
    }

    pub(super) fn located(
        &mut self,
        players: Players,
        id: u16,
        origin: Point,
        source: Point,
    ) -> f32 {
        let distance = squared(origin, source).sqrt();
        let stereo = if matches!(self.listener.mode, 0 | 1 | 3) {
            if distance > 1500. {
                return distance;
            }
            distance < 180.
        } else {
            origin[0] == source[0]
        };
        let point = (!stereo).then(|| self.listener.place(players, reflect(source)));
        self.effects
            .at(&self.banks, id, point, false, self.milliseconds());
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_screen_uses_the_closest_radius_and_needs_both_players() {
        let listener = Listener {
            mode: 2,
            distance_only: true,
            ..Default::default()
        };
        let mut players = Players {
            bodies: [[300., 0., 0., 0.], [0., 0., 80., 0.]],
            present: 3,
            stage: 0,
        };
        assert_eq!(listener.place(players, [-295., 0., 0.]), [0., 5., 0.]);
        players.present = 1;
        assert_eq!(listener.place(players, [-295., 0., 0.]), [0.; 3]);
    }

    #[test]
    fn two_players_tie_for_nearest_but_second_sets_room() {
        let mut listener = Listener::default();
        let players = Players {
            bodies: [[0., -290., 0., 0.], [0., -288., 0., 0.]],
            present: 3,
            stage: 13,
        };
        assert_eq!(listener.nearest(players, [0., -289., 0.]), Some(0));
        assert_eq!(listener.reverb, 2);
        assert_eq!(listener.room, Room::Default);
    }
}

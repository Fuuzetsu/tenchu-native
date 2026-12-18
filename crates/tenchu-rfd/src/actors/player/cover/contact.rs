//! Contact order matters. Distance checks sample terrain before the stage
//! triangles. When measuring a shoulder the triangles take priority.
use super::*;
use crate::{
    collision::Stage,
    terrain::{Terrain, normalize},
};
use glam::Vec3;

const MODEL: u32 = 272;
const PREVIOUS: u32 = 616;
const MOVEMENT: u32 = 632;
const NO_COVER: u32 = 0x100000;
const MAX_TURN: f32 = 0.83775806;

#[derive(Clone, Copy, PartialEq)]
enum Surface {
    Terrain,
    Triangle(u32),
}
impl Surface {
    fn blocked(self) -> bool {
        matches!(self,Self::Triangle(flags) if flags & NO_COVER != 0)
    }
}

struct Contact {
    surface: Surface,
    point: Vec3,
    normal: Vec3,
}

struct Probe<'a> {
    terrain: &'a Terrain,
    stage: &'a mut Stage,
    spacing: f32,
    origin: Vec3,
    radius: f32,
    width: f32,
    index: Option<u32>,
}

fn heading(p: Vec3) -> f32 {
    wrap(p.x.atan2(p.z))
}

fn axis(angle: f32) -> Vec3 {
    Vec3::new(angle.sin(), 0., angle.cos())
}

fn perpendicular(edge: Vec3, towards: f32) -> f32 {
    let angle = heading(edge);
    if wrap(towards - angle) < 0. {
        wrap(angle - FRAC_PI_2)
    } else {
        wrap(angle + FRAC_PI_2)
    }
}

impl Probe<'_> {
    fn distance(&mut self, dir: Vec3, reach: f32) -> Option<(Surface, f32)> {
        if let Some(travel) = self
            .terrain
            .wall_distance(self.origin, dir, reach, self.spacing)
        {
            return Some((Surface::Terrain, travel));
        }
        self.stage
            .wall_hit(self.origin, dir * reach, None)
            .map(|hit| (Surface::Triangle(hit.flags), hit.distance))
    }

    fn normal(&mut self, dir: Vec3, reach: f32) -> Option<Contact> {
        let delta = dir * reach;
        if let Some(hit) = self.stage.wall_hit(self.origin, delta, None) {
            return Some(Contact {
                surface: Surface::Triangle(hit.flags),
                point: hit.point,
                normal: hit.normal,
            });
        }
        let (point, normal) = self.terrain.diagonal_wall(self.origin, delta)?;
        Some(Contact {
            surface: Surface::Terrain,
            point,
            normal,
        })
    }

    fn head(&mut self, angle: f32, moving: bool, check: bool, reach: f32) -> Option<Vec3> {
        let delta = axis(angle) * reach;
        if let Some(hit) = self.stage.wall_hit(self.origin, delta, Some(self.radius)) {
            self.index = hit.index;
            if hit.flags & NO_COVER != 0 || hit.normal.y.abs() > 0.3 {
                return None;
            }
            if moving && hit.index.is_none() {
                let d = hit.point - self.origin;
                if d.x == 0. && d.z == 0. || wrap(heading(d) - angle - PI).abs() > FRAC_PI_4 {
                    return None;
                }
            }
            if check && wrap(angle - heading(-hit.normal)).abs() < 1.3962635 {
                return None;
            }
            return Some(normalize(hit.normal.with_y(0.)));
        }
        for dir in [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z] {
            if check && (delta.x * dir.x > 0. || delta.z * dir.z > 0.) {
                continue;
            }
            if let Some((_, normal)) =
                self.terrain
                    .find_wall(self.origin, dir, reach + self.spacing, self.spacing)
            {
                return Some(normal);
            }
        }
        None
    }

    fn shoulder(&mut self, dir: Vec3, reach: f32, high: f32) -> Option<Contact> {
        let hit = self.normal(dir, reach)?;
        if hit.surface.blocked() {
            return None;
        }
        if hit.surface == Surface::Terrain
            && !self
                .terrain
                .reaches(self.origin.with_y(high), dir, reach * 2., self.spacing)
        {
            return None;
        }
        Some(hit)
    }

    fn enter(&mut self, angle: f32, moving: bool, check: bool) -> Option<(Vec3, f32)> {
        let start = self.origin;
        self.origin.y -= 170.;
        let high = self.origin.y;
        let reach = self.radius * if moving { 1.6 } else { 1.2 };
        let normal = self.head(angle, moving, check, reach)?;
        let offset = axis(wrap(heading(normal) + FRAC_PI_2)) * 0.86 * self.width;
        self.origin.x += offset.x;
        self.origin.z += offset.z;
        self.origin.y = start.y - 60.;
        let back = normalize((-normal).with_y(0.));
        let first = self.shoulder(back, reach, high)?;
        self.origin.x -= offset.x * 2.;
        self.origin.z -= offset.z * 2.;
        let second = self.shoulder(back, reach, high)?;
        if wrap(heading(first.normal) - heading(second.normal)).abs() > MAX_TURN {
            return None;
        }
        let center = (first.point + second.point) / 2.;
        let facing = perpendicular(second.point - first.point, heading(center - start));
        Some((center - axis(facing) * self.width, facing))
    }
}

fn stop(wall: &mut Wall, movement: &mut Vec3, missing: bool) -> u32 {
    movement.x = 0.;
    movement.z = 0.;
    if missing {
        wall.edge_delay = 10;
        0
    } else {
        3
    }
}

impl Probe<'_> {
    fn follow(
        &mut self,
        wall: &mut Wall,
        yaw: &mut f32,
        movement: &mut Vec3,
        increment: Vec3,
    ) -> u32 {
        let previous = self.origin;
        let distance = (movement.x * movement.x + movement.z * movement.z).sqrt() + self.width;
        self.origin.y -= 60.;
        let obstruction = self.distance(increment, distance + 40.);
        if let Some((surface, travel)) = obstruction
            && distance + 5. > travel
            && (surface != Surface::Terrain
                || self
                    .terrain
                    .crosses_wall(self.origin, increment, distance + 5., self.spacing))
        {
            return stop(wall, movement, false);
        }

        let offset = increment * distance * 0.86;
        self.origin.x += offset.x + movement.x;
        self.origin.z += offset.z + movement.z;
        self.origin.y = previous.y - 170.;
        let back = axis(*yaw);
        let Some((surface, _)) = self.distance(back, self.width + 50.) else {
            return stop(wall, movement, true);
        };
        let missing = wall.missing != 0;
        if surface.blocked() {
            return stop(wall, movement, missing);
        }

        self.origin.y = previous.y - 60.;
        let reach = self.radius * 1.2;
        let Some(first) = self.normal(back, reach) else {
            return stop(wall, movement, true);
        };
        if first.surface.blocked() {
            return stop(wall, movement, false);
        }
        self.origin.x -= offset.x * 2.;
        self.origin.z -= offset.z * 2.;
        // The trailing shoulder can cross an opening if the leading one
        // still has support. Extend the old wall to estimate that contact.
        let (other, normal) = match self.normal(back, reach) {
            Some(hit) => (hit.point, hit.normal),
            None => (self.origin - (-back) * self.radius, -back),
        };
        if wrap(heading(first.normal) - heading(normal)).abs() > MAX_TURN {
            return stop(wall, movement, missing);
        }
        let facing = perpendicular(other - first.point, *yaw);
        if wrap(facing - *yaw).abs() > std::f32::consts::FRAC_PI_3 {
            return stop(wall, movement, missing);
        }
        wall.heading = facing;
        wall.target = facing;
        *yaw = facing;
        let center = (first.point + other) / 2. - axis(facing) * self.width;
        movement.x = center.x - previous.x;
        movement.z = center.z - previous.z;
        if obstruction.is_none() {
            self.origin.x = increment.x * (distance + 40.) + previous.x;
            self.origin.z = increment.z * (distance + 40.) + previous.z;
            wall.ahead = match self.distance(back, self.width * 2.5) {
                None => 0,
                Some((Surface::Terrain, _)) => 1,
                Some((Surface::Triangle(_), _)) => 2,
            };
            if wall.ahead != 0 {
                wall.missing = 0;
            } else if wall.missing < 100 {
                wall.missing += 1;
            }
        }
        wall.edge_delay = 0;
        0
    }
}

pub(super) fn movement(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    op: u32,
    [actor, address, check, _]: [u32; 4],
) -> Result<u32> {
    let world: World = ram.read(address)?;
    let enter = op == op::EnterCover;
    if enter
        && (ram.read::<u8>(actor + 915)? > 1 || world.alert == 8 || align(ram, actor, &world)? == 2)
    {
        return Ok(0);
    }
    let mut wall: Wall = ram.read(actor + WALL)?;
    let mut yaw = ram.read::<f32>(actor + YAW)?;
    let anchor: [f32; 4] = ram.read(actor + if enter { STAGE } else { PREVIOUS })?;
    let mut probe = Probe {
        terrain,
        stage,
        spacing: world.spacing,
        origin: Vec3::from_slice(&anchor),
        radius: ram.read(actor + 64)?,
        width: ram.read(ram.read::<u32>(actor + 816)? + 36)?,
        index: None,
    };
    let result = if enter {
        let moving = ram.read::<i16>(actor + 844)? > 1;
        // The original ignores the caller's angle and samples it again here.
        let angle = if moving {
            ram.read(actor + 836)?
        } else {
            wrap(yaw)
        };
        let landing = probe.enter(angle, moving, check != 0);
        if let Some(index) = probe.index {
            ram.write(world.index, bytes_of(&index))?;
        }
        if let Some((point, facing)) = landing {
            for base in [MODEL, STAGE, PREVIOUS] {
                ram.write(actor + base, bytes_of(&point.x))?;
                ram.write(actor + base + 8, bytes_of(&point.z))?;
            }
            wall.heading = facing;
            wall.target = facing;
            wall.unknown = 0;
            super::super::actions::set(ram, actor, 63)?;
            1
        } else {
            0
        }
    } else {
        let mut movement = Vec3::from_array(ram.read(actor + MOVEMENT)?);
        let increment = normalize(movement.with_y(0.));
        if increment.x == 0. && increment.z == 0. {
            return Ok(0);
        }
        let contact = probe.follow(&mut wall, &mut yaw, &mut movement, increment);
        ram.write(actor + YAW, bytes_of(&yaw))?;
        ram.write(actor + MOVEMENT, bytes_of(&movement.to_array()))?;
        contact
    };
    ram.write(
        actor + 32,
        bytes_of(&probe.origin.extend(anchor[3]).to_array()),
    )?;
    ram.write(actor + WALL, bytes_of(&wall))?;
    Ok(result)
}

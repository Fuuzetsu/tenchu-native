//! Actor, item and weapon contacts in update order. Body IDs are shared by
//! both lists, the two players and parts of compound items.
use glam::Vec3;
use std::collections::BTreeMap;
use tenchu_assets::Result;

mod bridge;
pub(crate) use bridge::{shot, stagger};
mod contact;
mod flame;
mod pass;
mod poison;

type Id = u32;
type Bodies = BTreeMap<Id, Body>;
const COMPOUND: i16 = 10008;
const SEGMENT: i8 = 1;
const CYLINDER: i8 = 2;
const SPHERE: i8 = 3;
const ONE_WAY: u16 = 1;
const IGNORE_PLAYER: u16 = 2;
const PRIORITY: u16 = 4;

#[derive(Default, Clone, Copy, Debug)]
struct Body {
    position: Vec3,
    radius: f32,
    height: f32,
    start: Vec3,
    end: Vec3,
    category: i16,
    flags: u16,
    solid: i8,
    shape: i8,
    kind: i8,
    impact: i8,
    contact: Id,
    source: Id,
    restricted: bool,
    special: bool,
    parts: [Id; 4],
}

impl Body {
    fn overlaps(&self, other: &Body) -> bool {
        if self.position.y >= other.position.y + other.height
            && other.position.y >= self.position.y + self.height
        {
            let offset = other.position - self.position;
            let r2 = self.radius * self.radius + other.radius * other.radius;
            return offset.x * offset.x + offset.z * offset.z - r2 <= 0.;
        }
        false
    }

    fn segment(&self, other: &Body) -> bool {
        // Only the bounding box of the endpoints participates.
        let low = other.start.min(other.end);
        let high = other.start.max(other.end);
        let p = self.position;
        !(p.y < low.y
            || p.y + self.height > high.y
            || p.x + self.radius < low.x
            || p.x - self.radius > high.x
            || p.z + self.radius < low.z
            || p.z - self.radius > high.z)
    }

    fn sphere(&self, other: &Body) -> bool {
        let y = other.position.y;
        if y > self.position.y + other.radius || y < self.height - other.radius + self.position.y {
            return false;
        }
        let delta = self.position - other.position;
        let range = (delta.x * delta.x + delta.z * delta.z).sqrt();
        let separated = range > self.radius + other.radius;
        !separated
    }

    fn takes_hit(&self) -> bool {
        !(self.kind == 1 && self.source != 0
            || (10000..20000).contains(&self.category) && self.category != 10010)
    }

    fn touch(&mut self, target: Id) {
        self.contact = target;
        self.impact = 0;
    }

    fn receive(&mut self, source: Id, kind: i8) {
        self.source = source;
        self.kind = kind;
    }
}

/// Optional player melee contacts, keyed by the attack window rather than
/// by the animation. Each window of a combo has its own damage and serial.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Swing {
    player: Id,
    serial: u16,
    modified: bool,
    targets: Vec<Id>,
}
impl Swing {
    pub(crate) fn start(&mut self, player: Id, serial: u16) {
        self.player = player;
        self.serial = serial;
        self.modified = false;
        self.targets.clear();
    }
    fn matches(&self, player: Id, serial: u16) -> bool {
        self.player == player && self.serial == serial
    }
    // Equipment modifies the source's shared attack power in place.
    pub(crate) fn apply_modifier(swings: &mut [Self], player: Id, serial: u16) -> bool {
        if let Some(swing) = swings.iter_mut().find(|s| s.matches(player, serial)) {
            return !std::mem::replace(&mut swing.modified, true);
        }
        true
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Contacts {
    players: [Id; crate::arena::SLOTS],
    actors: Vec<Id>,
    secondary: Vec<Id>,
    handles: [u32; 2],
    capacity: [u32; 2],
    count_addr: u32,
    poison: BTreeMap<Id, poison::Contact>,
    flames: BTreeMap<Id, flame::Flame>,
    stage: Id,
    player_range: f32,
    actor_range: f32,
}

impl Contacts {
    pub(crate) fn roster(&self) -> ([u32; crate::arena::SLOTS], &[u32]) {
        (self.players, &self.actors)
    }
    pub(crate) fn ranges(&mut self, players: f32, actors: f32) {
        self.player_range = if players <= 50. { 300. } else { players };
        self.actor_range = if actors <= 50. { 200. } else { actors };
    }

    fn find(
        &self,
        id: Id,
        other: bool,
        mut get: impl FnMut(Id) -> Result<Body>,
    ) -> Result<Option<(Id, i16)>> {
        let test = get(id)?;
        let high = test.position.z + test.radius;
        for &key in &self.actors {
            if other && key == id {
                continue;
            }
            let body = get(key)?;
            if body.position.z - body.radius > high {
                break;
            }
            if test.overlaps(&body) {
                return Ok(Some((key, body.category)));
            }
        }
        Ok(None)
    }

    fn reset(&mut self, bodies: &mut Bodies) {
        order(&mut self.actors, |key| bodies[&key].position.z);
        for &id in self.players.iter().chain(&self.actors) {
            if id != 0 {
                let b = bodies.get_mut(&id).unwrap();
                b.source = 0;
                b.contact = 0;
            }
        }
    }
}

fn order(list: &mut [Id], z: impl Fn(Id) -> f32) {
    if list.len() <= 3 {
        // A single pass can leave the first two entries out of order.
        for i in 1..list.len() {
            if z(list[i - 1]) > z(list[i]) {
                list.swap(i - 1, i);
            }
        }
        return;
    }
    let sift = |last: usize, mut root: usize, list: &mut [Id]| {
        // Retail uses child 2*i even at the zero-based root.
        let mut child = 2 * root;
        while child <= last {
            if child < last && z(list[child + 1]) > z(list[child]) {
                child += 1;
            }
            if z(list[root]) >= z(list[child]) || root == child {
                break;
            }
            list.swap(root, child);
            root = child;
            child = 2 * root;
        }
    };
    let last = list.len() - 1;
    for root in (0..=last / 2).rev() {
        sift(last, root, list);
    }
    for tail in (1..=last).rev() {
        list.swap(0, tail);
        sift(tail - 1, 0, list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn squared_radii_and_negative_heights() {
        let a = Body {
            radius: 3.,
            height: -10.,
            ..Default::default()
        };
        let mut b = Body {
            radius: 4.,
            height: -20.,
            position: Vec3::new(3., 20., 4.),
            ..Default::default()
        };
        assert!(a.overlaps(&b));
        b.position.x = 3.25;
        assert!(!a.overlaps(&b));
        b.position = Vec3::new(0., -10., 0.);
        assert!(a.overlaps(&b));
        b.position.y = -10.125;
        assert!(!a.overlaps(&b));
    }

    #[test]
    fn third_entry_can_hide_a_contact() {
        let mut group = Contacts {
            actors: vec![1, 2, 3],
            ..Default::default()
        };
        let mut bodies = Bodies::new();
        for (id, z) in [(1, 30.), (2, 20.), (3, 0.), (4, 0.)] {
            bodies.insert(
                id,
                Body {
                    position: Vec3::Z * z,
                    radius: 5.,
                    ..Default::default()
                },
            );
        }
        group.reset(&mut bodies);
        assert_eq!(group.actors, [2, 3, 1]);
        assert!(group.find(4, false, |k| Ok(bodies[&k])).unwrap().is_none());
        group.reset(&mut bodies);
        assert_eq!(
            group.find(4, false, |k| Ok(bodies[&k])).unwrap(),
            Some((3, 0))
        );
    }
}

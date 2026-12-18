use super::{
    Bodies, COMPOUND, CYLINDER, Contacts, IGNORE_PLAYER, Id, ONE_WAY, PRIORITY, SEGMENT, SPHERE,
};
use glam::Vec3;

fn player_segment(bodies: &mut Bodies, player: Id, target: Id) {
    let body = &bodies[&target];
    if body.solid != 0 && body.flags & IGNORE_PLAYER == 0 && body.segment(&bodies[&player]) {
        bodies.get_mut(&player).unwrap().touch(target);
        bodies.get_mut(&target).unwrap().receive(player, 1);
    }
}

fn record(bodies: &mut Bodies, target: Id, origin: Id, priority: bool) -> bool {
    let flags = bodies[&origin].flags;
    let kind = if priority || flags & PRIORITY != 0 {
        1
    } else {
        2
    };
    bodies.get_mut(&target).unwrap().receive(origin, kind);
    if flags & ONE_WAY == 0 {
        bodies.get_mut(&origin).unwrap().touch(target);
        return true;
    }
    false
}

fn parts(bodies: &mut Bodies, target: Id, origin: Id) {
    if bodies[&target].overlaps(&bodies[&origin]) {
        for part in bodies[&origin].parts {
            if part != 0 && bodies[&target].overlaps(&bodies[&part]) {
                record(bodies, target, part, true);
                break;
            }
        }
    }
}

fn passive(bodies: &mut Bodies, a: Id, b: Id) {
    if bodies[&a].overlaps(&bodies[&b]) {
        bodies.get_mut(&a).unwrap().receive(b, 0);
        bodies.get_mut(&b).unwrap().receive(a, 0);
    }
}

// A reciprocal volume hit stops the scan. A segment writes the same
// contacts but the following candidate can still replace the result.
fn active(bodies: &mut Bodies, target: Id, origin: Id, segment: bool) -> bool {
    let t = &bodies[&target];
    let o = &bodies[&origin];
    match o.shape {
        CYLINDER if t.overlaps(o) => record(bodies, target, origin, false),
        SPHERE if t.sphere(o) => record(bodies, target, origin, false),
        SEGMENT if segment && t.segment(o) => {
            record(bodies, target, origin, false);
            false
        }
        _ => false,
    }
}

impl Contacts {
    pub(super) fn detect(
        &self,
        bodies: &mut Bodies,
        mut stage: impl FnMut(Id, Vec3, Vec3) -> bool,
    ) {
        let [one, two] = self.players;
        if one != 0 && two != 0 {
            for (p, q) in [(one, two), (two, one)] {
                if bodies[&p].contact == 0 && bodies[&p].shape != 0 {
                    player_segment(bodies, p, q);
                }
            }
        }
        for p in self.players {
            if p == 0 {
                continue;
            }
            let body = &bodies[&p];
            if body.contact == 0 && body.shape != 0 && stage(p, body.start, body.end - body.start) {
                bodies.get_mut(&p).unwrap().touch(self.stage);
            }
            self.player(bodies, p);
        }
        for &actor in &self.actors {
            let b = &bodies[&actor];
            let low = b.position.z - self.actor_range;
            let high = b.position.z + self.actor_range;
            let nearby = |z: f32| z >= low && z <= high;
            if b.shape != 0 {
                for &other in &self.actors {
                    let t = &bodies[&other];
                    if actor == other
                        || !nearby(t.position.z)
                        || (t.shape != 0 && t.solid == 0)
                        || !t.takes_hit()
                    {
                        continue;
                    }
                    let o = &bodies[&actor];
                    if o.category == COMPOUND {
                        parts(bodies, other, actor);
                        continue;
                    }
                    if o.restricted && !t.special {
                        continue;
                    }
                    let segment = o.restricted || o.special;
                    if active(bodies, other, actor, segment) {
                        break;
                    }
                }
                for &other in &self.secondary {
                    if nearby(bodies[&other].position.z) && active(bodies, other, actor, false) {
                        break;
                    }
                }
            }

            for &other in &self.actors {
                let o = &bodies[&other];
                if other == actor || o.source != 0 || !nearby(o.position.z) {
                    continue;
                }
                let t = &bodies[&actor];
                if o.shape != 0 {
                    if o.restricted && !t.special || !t.takes_hit() {
                        continue;
                    }
                    if o.category == COMPOUND {
                        parts(bodies, actor, other);
                        continue;
                    }
                    let restricted = o.restricted;
                    if active(bodies, actor, other, t.special) {
                        break;
                    }
                    if restricted {
                        continue;
                    }
                }
                let a = &bodies[&actor];
                let b = &bodies[&other];
                if a.source == 0
                    && b.source == 0
                    && !((10000..29999).contains(&a.category)
                        && (10000..29999).contains(&b.category))
                {
                    passive(bodies, actor, other);
                }
            }
        }
    }

    fn player(&self, bodies: &mut Bodies, player: Id) {
        let z = bodies[&player].position.z;
        let low = z - self.player_range;
        let high = z + self.player_range;
        for &id in &self.actors {
            let z = bodies[&id].position.z;
            if z < low {
                continue;
            }
            if z > high {
                break;
            }
            let p = &bodies[&player];
            if p.contact == 0 && p.shape != 0 {
                player_segment(bodies, player, id);
            }
            let p = &bodies[&player];
            let actor = &bodies[&id];
            if p.source == 0 && p.solid != 0 && p.flags & IGNORE_PLAYER == 0 && actor.shape != 0 {
                if actor.category == COMPOUND {
                    parts(bodies, player, id);
                    continue;
                }
                if !actor.special {
                    let hit = match actor.shape {
                        SEGMENT => p.segment(actor),
                        SPHERE => p.sphere(actor),
                        _ => p.overlaps(actor),
                    };
                    if hit {
                        record(bodies, player, id, actor.shape != SEGMENT);
                    }
                }
            }
            let p = &bodies[&player];
            let actor = &bodies[&id];
            if actor.category != 20000
                && p.source == 0
                && actor.source == 0
                && p.solid != 0
                && actor.solid != 0
            {
                passive(bodies, player, id);
            }
        }
        let p = &bodies[&player];
        if p.contact == 0 && p.shape != 0 {
            // No early exit after a secondary hit.
            for &id in &self.secondary {
                let z = bodies[&id].position.z;
                if z < low {
                    continue;
                }
                if z > high {
                    break;
                }
                player_segment(bodies, player, id);
            }
        }
    }
}

use super::*;
use crate::tenchu2::{
    actor::Resources,
    control::{AttackInput, AttackStart, Request},
    physics::{BLOCKED, CEILING, FALLING, IN_WATER, UNEVEN},
};

const TOLERANCE: u32 = 500;
const OBSTRUCTION: u32 = BLOCKED | CEILING | UNEVEN;

fn dry_ground(actor: &Actor) -> bool {
    actor.flags & IN_WATER == 0 && !matches!(actor.terrain.material & 0xf00, 0x200..=0x400)
}

pub(super) fn relaxed_start(
    actor: &Actor,
    target: &Actor,
    request: Request,
    held: u16,
    map: i16,
    resources: &Resources,
) -> Result<Option<AttackInput>> {
    if !dry_ground(actor)
        || !dry_ground(target)
        || actor.flags & FALLING != 0
        || target.flags & FALLING != 0
        || actor.position.y.abs_diff(target.position.y) > TOLERANCE
        || !actor
            .terrain
            .floor
            .is_some_and(|floor| floor.abs_diff(actor.position.y) <= TOLERANCE)
        || !target
            .terrain
            .floor
            .is_some_and(|floor| floor.abs_diff(target.position.y) <= TOLERANCE)
        || matches!(
            actor.state,
            State::Jumping | State::Wall | State::Ledge | State::Swimming
        )
    {
        return Ok(None);
    }
    let mut actor = actor.clone();
    let mut target = target.clone();
    actor.position.y = target.position.y;
    actor.flags &= !OBSTRUCTION;
    target.flags &= !OBSTRUCTION;
    actor.terrain.blocked = 0;
    let input = actor.attack_input(request, held, Some(&target), map, &resources.math)?;
    Ok(matches!(input.start, AttackStart::Stealth(_)).then_some(input))
}

impl World {
    pub(super) fn relax_stealth_terrain(&mut self, index: usize) {
        if !self.controls.stealth_terrain {
            return;
        }
        let Some(session) = &self.controls.stealth else {
            return;
        };
        let player = &self.actors[self.player].actor;
        let Some(victim) = player.target.and_then(|id| self.actors.get(id)) else {
            return;
        };
        if player.health <= 0
            || !(0x920..=0x926).contains(&player.motion.action)
            || player.motion.action == 0x924
            || !(0xb10..=0xb16).contains(&victim.actor.motion.action)
            || victim.actor.target.is_none()
            || index != self.player && Some(index) != player.target
        {
            return;
        }
        let anchor = session.origin;
        let actor = &mut self.actors[index].actor;
        if !dry_ground(actor)
            || actor.position.y.abs_diff(anchor.y) > TOLERANCE
            || actor
                .terrain
                .floor
                .is_some_and(|floor| floor.abs_diff(anchor.y) > TOLERANCE)
        {
            return;
        }
        if actor.flags & BLOCKED != 0 {
            if actor.position.x.abs_diff(anchor.x) > TOLERANCE
                || actor.position.z.abs_diff(anchor.z) > TOLERANCE
            {
                return;
            }
            actor.position.x = anchor.x;
            actor.position.z = anchor.z;
        }
        actor.position.y = anchor.y;
        actor.flags &= !(OBSTRUCTION | FALLING);
    }
}

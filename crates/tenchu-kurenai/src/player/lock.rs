use super::{Player, Target};
use crate::{
    character::Character,
    combat::Opponent,
    enemy::Roster,
    input::R2,
    math::{between, wrap},
    mission::Mission,
    motion::product,
    projection::Projection,
};
use glam::{Mat4, Vec4};
use std::f32::consts::FRAC_PI_3;

pub(super) fn check(actor: &Character, target: &Opponent, maximum: f32) -> Option<f32> {
    if !(1000..10000).contains(&target.category)
        || target.action_flags2 & 0x1000000 != 0
        || target.definition == 49
        || target.life < 1.
        || target.flags & 0x4000 != 0
    {
        return None;
    }
    let delta = target.stage_position - actor.stage_position;
    let square = delta.x * delta.x + delta.z * delta.z;
    (delta.y.abs() <= 300. && square <= maximum).then_some(square)
}

fn acquire<'a>(
    actor: &Character,
    targets: impl IntoIterator<Item = &'a Opponent>,
) -> Option<&'a Opponent> {
    let mut nearest = [None; 3];
    let mut ranges = [360000.; 3];
    for target in targets {
        let Some(square) = check(actor, target, 360000.) else {
            continue;
        };
        let delta = target.stage_position - actor.stage_position;
        let angle = wrap(between(delta.x, delta.z, 0.) - actor.rotation.y).abs();
        let sector = if angle <= FRAC_PI_3 {
            0
        } else if angle <= 2. * FRAC_PI_3 {
            1
        } else {
            2
        };
        if square < ranges[sector] {
            nearest[sector] = Some(target);
            ranges[sector] = square;
        }
    }
    nearest.into_iter().flatten().next()
}

impl Player {
    pub(crate) fn release_lock_button(&mut self) {
        self.actor.action_flags2 &= !0x1000000000;
        self.input.lock_on = false;
    }

    pub(super) fn lock_on(&mut self, m: &mut Mission, rooms: Option<&crate::coop::RoomHolds>) {
        let active = |id| rooms.is_none_or(|r| r.can_target(self.actor.id, id));
        let held = self.input.buttons.held & R2 != 0;
        let target = if let Some(t) = self.lock_target {
            m.lock_gauge.pending = Some(t.id);
            m.combat
                .object(Some(t.id))
                .filter(|o| held && active(o.id) && check(&self.actor, o, 810000.).is_some())
        } else if held && self.actor.action_flags & 4 == 0 && m.master.precaution == 17 {
            acquire(
                &self.actor,
                m.combat.targets.iter().filter(|o| active(o.id)),
            )
        } else {
            None
        };
        self.lock_target = target.map(|o| Target {
            id: o.id,
            position: o.stage_position,
        });
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct LockGauge {
    pub disabled: bool,
    pub target: Option<usize>,
    pub life: f32,
    pub maximum_life: f32,
    pub matrix: Mat4,
    pub alpha: u8,
    pub(crate) screen: Option<[i32; 2]>,
    pub(crate) poisoned: bool,
    pending: Option<usize>,
}

impl Mission {
    /// An editor or reinforcement task can fill a vacancy between the
    /// old target's last field and the next priority-11 HUD callback.
    pub(crate) fn clear_reused_lock(
        &mut self,
        id: usize,
        partner: Option<&mut crate::coop::Partner>,
    ) {
        for gauge in std::iter::once(&mut self.lock_gauge).chain(partner.map(|p| &mut p.lock_gauge))
        {
            if gauge.pending == Some(id) {
                gauge.pending = None;
            }
            if gauge.target == Some(id) {
                gauge.target = None;
                gauge.alpha = 0;
                gauge.screen = None;
            }
        }
    }
}

impl LockGauge {
    /// The HUD at priority 11 sees the ID written by the previous player update.
    pub(crate) fn tick(
        &mut self,
        roster: &Roster,
        paused: bool,
        point: [f32; 4],
        camera: impl FnOnce() -> Projection,
    ) {
        self.screen = None;
        let pending = if paused { None } else { self.pending.take() };
        if !paused {
            if self.disabled {
                self.target = None;
                self.alpha = 0;
                return;
            }
            if let Some(id) = pending {
                self.target = Some(id);
                self.alpha = 128;
            } else if self.alpha > 0 {
                self.alpha -= 4;
            } else {
                return;
            }
        }
        if self.target.is_none() {
            return;
        }
        let Some(enemy) = self
            .target
            .and_then(|id| roster.get(id.checked_sub(0x100)?))
        else {
            self.target = None;
            self.alpha = 0;
            return;
        };
        if pending.is_some() {
            self.life = enemy.unit.actor.life;
            self.maximum_life = enemy.unit.actor.maximum_life;
        }
        if !paused {
            self.matrix = enemy.unit.model.bone(0);
        }
        self.poisoned = enemy.unit.actor.poison_flags & 3 != 0;
        // The gauge precedes both the enemy and the priority 12000 camera.
        let mut view = camera();
        view.matrix = product(view.matrix, self.matrix);
        self.screen = view
            .project(Vec4::from(point).truncate())
            .map(|p| [(p.x * 16.) as i32 - 0x7000, (p.y * 16.) as i32 - 0x7900]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn enemy(id: usize, x: f32, z: f32) -> Opponent {
        Opponent {
            id,
            stage_position: Vec3::new(x, 0., z),
            life: 1.,
            category: 1000,
            ..Default::default()
        }
    }

    #[test]
    fn front_wins_ties_and_the_outer_range_is_only_for_retention() {
        let actor = Character::default();
        let mut targets = [
            enemy(1, 0., 5.),
            enemy(2, 20., 0.),
            enemy(3, 0., -600.),
            enemy(4, 0., -600.),
        ];
        assert_eq!(acquire(&actor, &targets).unwrap().id, 2);
        for t in &mut targets[2..] {
            t.stage_position = Vec3::new(0., 300., -599.);
        }
        assert_eq!(acquire(&actor, &targets).unwrap().id, 3);
        targets[2].definition = 49;
        targets[3].stage_position.y = 301.;
        targets[1].flags = 0x4000;
        assert_eq!(acquire(&actor, &targets).unwrap().id, 1);
        let distant = enemy(5, 0., -900.);
        assert_eq!(check(&actor, &distant, 810000.), Some(810000.));
    }
}

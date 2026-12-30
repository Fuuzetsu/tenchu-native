//! Stage-local cutscene slots enter the regular particle scheduler at
//! the character command. A track number identifies a live cast model.
use super::{Animation, Effects, Mat4, Step, Task, Vec3, orientation, screen};
use crate::{combat::Pose, cutscene::cast::Cast, motion::Model, player::Player, world::Display};
use tenchu_assets::kurenai::{
    effects::Recipe,
    stage_number,
    ui::{Blend, Quad},
};

#[derive(Clone, Copy)]
pub(crate) struct Scene<'a> {
    pub display: &'a Display,
    pub roster: &'a crate::enemy::Roster,
    pub player: &'a Player,
    pub partner: Option<&'a Player>,
    pub suspended_partner: Option<usize>,
    pub partner_view: Option<crate::projection::Projection>,
    pub cast: Option<&'a Cast>,
}

impl<'a> Scene<'a> {
    fn actor(&self, id: usize) -> Option<&'a Player> {
        self.partner
            .filter(|p| p.actor.id == id)
            .or_else(|| self.roster.actor(Some(id), self.player))
    }

    pub(super) fn model(&self, track: u8) -> Option<&Model> {
        match track {
            0 => None,
            1 => Some(&self.player.model),
            _ => Some(&self.cast?.members.get(usize::from(track) - 2)?.model),
        }
    }
}

// Room culling can unlink an actor without removing its model or tasks.
// Standalone Mission ticks only have the contact pose.
pub(super) enum Attachment<'a> {
    Actor(&'a Player),
    Contact(&'a Pose),
}

impl Attachment<'_> {
    pub(super) fn bone(&self, index: usize) -> Mat4 {
        match self {
            Self::Actor(a) => a.model.bone(index),
            // The projectile countdown shares the bone slot. Values above 29 select the root.
            Self::Contact(p) => *p.bones.get(index).unwrap_or(&p.bones[0]),
        }
    }

    pub(super) fn rotation(&self) -> Mat4 {
        let angles = match self {
            Self::Actor(a) => a.model.angles,
            Self::Contact(p) => p.angles,
        };
        orientation(angles, Vec3::ZERO)
    }
}

impl Step<'_> {
    pub(super) fn suspended(&self, owner: Option<usize>) -> bool {
        owner.is_some() && self.scene.is_some_and(|s| s.suspended_partner == owner)
    }

    pub(super) fn attachment(&self, id: usize) -> Option<Attachment<'_>> {
        if let Some(a) = self.scene.as_ref().and_then(|s| s.actor(id)) {
            return Some(Attachment::Actor(a));
        }
        self.combat.poses.get(&id).map(Attachment::Contact)
    }

    pub(super) fn lifetime(&self, owner: Option<usize>) -> (u64, Option<(i32, i32)>) {
        if let Some(a) = owner.and_then(|id| self.scene.as_ref()?.actor(id)) {
            let c = &a.actor;
            return (c.action_flags2, Some((c.action, c.motion)));
        }
        if let Some(c) = self.combat.damage_owner(owner) {
            return (c.action_flags2, Some((c.action, c.motion)));
        }
        (0, None)
    }
}

fn command(episode: i16, slot: u16) -> Option<u16> {
    let ids: &[u16] = match stage_number(episode as u8)? {
        0 => &[170, 171, 172, 173, 174, 175, 176, 177, 178],
        1 => &[179],
        2 => &[183, 179, 0, 180, 181, 182, 185, 203, 205, 206],
        3 => &[184, 185, 186, 187, 189, 188, 171, 203, 207, 209],
        4 => &[180],
        6 => &[190, 191, 192, 193, 194, 181, 182, 197],
        7 => &[
            195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 170, 185, 203, 208, 210,
        ],
        _ => return None,
    };
    ids.get(usize::from(slot)).copied()
}

impl Effects {
    pub(crate) fn scene_effect(
        &mut self,
        episode: i16,
        track: usize,
        model: &Model,
        slot: u16,
        bone: u8,
        point: Vec3,
    ) {
        let Some(id) = command(episode, slot) else {
            return;
        };
        if self.no_blood && matches!(id, 184 | 186 | 195 | 196 | 202 | 203 | 206..=208 | 210) {
            return;
        }
        let actor = track as u8;
        let at = |index| model.bone_position(index);
        let origin = at(usize::from(bone));
        let mut hit = |layers: &[u16], position, angles, track, bone| {
            for &kind in layers {
                let task = self.create(kind, None, position, angles);
                task.track = track;
                task.bone_index = bone;
            }
        };
        let zero = Vec3::ZERO;
        match id {
            170 => hit(&[274], origin, zero, 0, -1),
            171 => hit(&[224, 275], origin, zero, 0, -1),
            172 => hit(&[207, 276], origin, zero, 0, -1),
            173 | 179 => hit(&[208, 277], origin, zero, 0, -1),
            174 | 177 => hit(&[274], point, zero, 0, -1),
            175 | 176 => hit(&[244], point, zero, actor, -1),
            178 => hit(&[245], point, zero, actor, 9),
            180 => hit(&[110, 111], point, zero, 0, -1),
            183 => hit(&[347], origin, zero, 0, -1),
            184 => hit(
                &[341, 342, 345, 346, 345, 346],
                at(13),
                Vec3::new(-0.5, 3., 0.),
                actor,
                13,
            ),
            185 => hit(&[19, 19], origin, zero, actor, -1),
            186 => hit(&[341, 342, 345, 346], at(13), Vec3::NEG_Y * 2., actor, 13),
            187 => {
                for index in [18, 14, 25, 22] {
                    hit(&[248, 249], at(index), zero, actor, index as i32);
                }
            }
            188 => hit(&[233], at(11), zero, actor, -1),
            189 => hit(&[250], point, zero, actor, -1),
            190 => {
                hit(&[237], at(18), zero, actor, 18);
                self.kill_spark = false;
            }
            191 => hit(&[217], at(19), zero, actor, 19),
            192 => {
                hit(&[246], at(18), zero, actor, 18);
                for kind in [251, 247, 247, 337, 218] {
                    let emitter = self.create(kind, None, at(19), zero);
                    emitter.track = actor;
                    emitter.velocity = Vec3::new(-0.4, 0., 1.1);
                }
                self.create(219, None, Vec3::new(4060., -2101., -10194.), zero)
                    .track = actor;
            }
            193 => hit(&[246], at(18), zero, actor, 18),
            194 => hit(&[40, 41], origin + Vec3::new(0., 10., 12.), zero, 0, -1),
            195 | 196 => hit(&[id - 67], origin, zero, actor, -1),
            197 => hit(&[38, 41], origin, zero, 0, -1),
            198 => hit(&[350, 351], at(1), zero, actor, 1),
            199 => hit(&[229, 230, 231, 252], at(6), zero, actor, 6),
            200 => hit(&[243, 45, 47, 48], point, zero, 0, -1),
            201 => hit(&[252], at(6), zero, actor, 6),
            202 => hit(&[6, 20, 23, 105], origin, zero, actor, i32::from(bone)),
            203 => {
                hit(&[2, 3], origin, zero, actor, -1);
                hit(&[7, 8], origin, zero, actor, 9);
                hit(&[13, 14], origin, zero, actor, -1);
            }
            204 => hit(&[5, 5, 5, 5, 5, 5, 10, 11, 11], zero, zero, 0, -1),
            205 => hit(&[19, 19], point, zero, actor, -1),
            206 => {
                for _ in 0..4 {
                    hit(
                        &[341, 342, 352, 353, 345, 346],
                        at(8) + Vec3::new(40., 0., -15.),
                        Vec3::Y,
                        actor,
                        -1,
                    );
                }
            }
            207 => {
                for _ in 0..4 {
                    hit(
                        &[341, 342, 343, 344, 345, 346],
                        at(8),
                        Vec3::new(0., 6., 2.),
                        actor,
                        8,
                    );
                }
            }
            208 => {
                for _ in 0..2 {
                    hit(
                        &[341, 342, 345, 346],
                        at(11) - Vec3::Y * 15.,
                        Vec3::Y * 3.,
                        actor,
                        -1,
                    );
                }
            }
            209 => hit(&[275], origin, zero, 0, -1),
            210 => {
                for _ in 0..2 {
                    hit(&[341, 342, 345, 346], at(10), Vec3::Y * 4., actor, 10);
                }
            }
            _ => (),
        }
    }

    pub(crate) fn scene_quads(&self, recipes: &[Recipe], paused: bool, out: &mut Vec<Quad>) {
        for task in self.tasks.iter().rev() {
            if let Task::Animation(a) = task
                && matches!(a.kind, 5 | 10 | 11)
                && a.delay == 0
            {
                let r = &recipes[usize::from(a.kind)];
                let samples = if paused {
                    &a.particles
                } else {
                    &a.frame.samples
                };
                for p in samples.iter().filter(|p| p.life > 0 && p.delay == 0) {
                    let draw = if a.kind == 11 {
                        screen::velocity
                    } else {
                        screen::rotated
                    };
                    out.extend(draw(p, r, usize::from(r.environment), Blend::Alpha));
                }
            }
        }
    }
}

impl Animation {
    pub(super) fn phase_delay(&self, ctx: &mut Step, index: usize) -> u16 {
        let i = index as u16;
        match self.kind {
            2 | 227 | 341 | 342 => i / 2,
            5 => (i * 4 + ctx.integer(4) as u16).wrapping_sub(2),
            10 | 11 => ctx.integer(30) as u16,
            110 | 111 | 247 | 337 | 218 => i * 3,
            128 | 129 => i * 2,
            217 => i * 10,
            232 | 250 | 252 => i * 20,
            245 => i * 60,
            251 => i * 5,
            219 => i,
            _ => 0,
        }
    }
}

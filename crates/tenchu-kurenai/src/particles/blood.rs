//! Hit spray, persistent floor marks and the eight wall slots.
use super::{Effects, Mission, Particle, Step, Vec3};
use crate::{
    collision::{Query, Search},
    math::normalized,
    motion::Model,
    player::{Player, Resources},
};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Blood {
    pub(super) practice_reset: bool,
    remaining: [i32; 8],
    next: usize,
    pub(super) pool: u8,
}

impl Mission {
    pub(crate) fn hit_spray(
        &mut self,
        victim: &Player,
        data: &Resources,
        position: Vec3,
        direction: Vec3,
        timer: &mut impl FnMut() -> u16,
    ) {
        let effects = &mut self.particles;
        if effects.no_blood {
            return;
        }
        let c = &victim.actor;
        let owner = Some(c.id);
        effects.create(2, owner, position, direction);
        for kind in [7, 8] {
            effects.create(kind, owner, position, direction).bone_index = 9;
        }
        if c.control_type != 0 {
            let kind = if self.random.integer(2, timer()) != 0 {
                13
            } else {
                14
            };
            effects.create(kind, owner, position, direction);
        }
        // A strike can interrupt the other hero's paired animation.
        // Use the attacker's blades even while the victim targets that pair.
        let player = self
            .combat
            .players
            .iter()
            .flatten()
            .find(|p| Some(p.id) == c.damage.owner)
            .or(self.combat.players[0].as_ref());
        if let Some(player) = player
            && (5..=9).contains(&player.model_resource)
            && let Some(pose) = self.combat.poses.get(&player.id)
        {
            for (flag, bone) in [(2, 5), (4, 7)] {
                if pose.weapon_flags & flag != 0 {
                    let point = pose.bones[bone].w_axis.truncate();
                    effects
                        .create(294, Some(player.id), point, Vec3::ZERO)
                        .bone_index = bone as i32;
                }
            }
        }
        effects.blood.practice_reset = false;
        let wall = &mut effects.blood;
        if wall.remaining[wall.next] == 0 {
            wall.remaining[wall.next] = data.effects[126].duration[1];
            wall.next = (wall.next + 1) % 8;
            effects.create(126, None, victim.model.bone_position(0), direction);
        }
    }
}

impl Effects {
    pub fn keep_stains(&self) -> bool {
        !self.no_blood && !self.blood.practice_reset
    }

    pub fn kill_practice_blood(&mut self) {
        self.blood.practice_reset = true;
    }

    pub(crate) fn kill_blood(&mut self, owner: usize, model: &Model) {
        if !self.no_blood {
            for kind in [6, 20, 23, 105] {
                self.at_bone(kind, owner, model, 8);
            }
        }
    }

    pub(super) fn blood_pool(&mut self, position: Vec3) {
        if !self.no_blood {
            self.blood.practice_reset = false;
            let index = self.blood.pool;
            self.blood.pool = (index + 1) & 3;
            self.create(281, None, position, Vec3::ZERO).argument = index;
        }
    }

    pub(super) fn wall_clock(&mut self) {
        for frames in &mut self.blood.remaining {
            if *frames > 0 {
                *frames -= 1;
            }
        }
    }
}

impl Particle {
    pub(super) fn spray(&mut self, kind: u16, anchor: Vec3) {
        let speed = if matches!(kind, 7 | 8) { 0.1 } else { 4. };
        self.velocity += normalized(self.position - anchor) * speed;
    }

    pub(super) fn stain(&mut self, ctx: &mut Step, kind: u16) {
        let height = ctx.ground.height(self.position).y - 1.5;
        let face = if height - self.position.y < 100. {
            self.position.y = height;
            ctx.ground.quad(self.position).map(|q| {
                let [a, b, c, _] = q.vertices;
                [a, b, c]
            })
        } else {
            let groups = &ctx.stage.groups;
            let hits = Query {
                mask: 0x20000,
                exclude: 0x200000,
                player: false,
            }
            .search(groups, self.position, Vec3::Y * 1000., Search::Line);
            if let Some(hit) = hits.line {
                self.position.y = hit.position.y - 1.5;
                Some(hit.surface(groups).vertices.map(Vec3::from))
            } else {
                self.position.y = 0.;
                None
            }
        };
        if let Some([a, b, c]) = face {
            self.axis = normalized(normalized((b - a).cross(c - a)));
            #[allow(clippy::approx_constant)]
            let angle = -3.14 + 6.28 * f64::from(ctx.fraction());
            self.angle = angle as f32;
        }
        if kind == 126 {
            self.uv = match ctx.integer(3) {
                0 => [0x90, 0x20],
                1 => [0x80, 0x30],
                _ => [0x90, 0x30],
            };
        }
    }
}

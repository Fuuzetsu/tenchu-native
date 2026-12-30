use super::{Hit, HitEvent, Item, Opponent, State, Update, Vec3};
use crate::{
    Stage,
    collision::{Query, Search, enemy_eyes},
    ground::Ground,
    math::{sin_cos, wrap},
};
use std::f32::consts::{FRAC_PI_2, PI};

const HALF_ANGLE: f32 = 0.2617994;
fn facing(yaw: f32) -> Vec3 {
    let (s, c) = sin_cos(yaw);
    Vec3::new(-s, 0., -c)
}

fn placement_ground(stage: &Stage, position: Vec3, delta: Vec3) -> Option<Vec3> {
    let query = Query {
        mask: 0x40000,
        exclude: 0,
        player: false,
    };
    if query
        .search(&stage.groups, position, delta, Search::Line)
        .line
        .is_some()
    {
        return None;
    }
    let altitude = Ground::new(stage).player_altitude(position + delta);
    (altitude.height.y >= position.y && altitude.steep_normal.is_none()).then_some(delta)
}

impl Item {
    fn place_on_floor(&mut self, ctx: &Update) -> bool {
        let stage = ctx.stage;
        let c = &ctx.owner.actor;
        let direction = facing(wrap(ctx.owner.model.rotation.y));
        let distance = c.radius + 20.;
        let origin = c.position - Vec3::Y * 100.;
        let Some(mut p) = placement_ground(stage, origin, direction * (distance + 20.)) else {
            return false;
        };
        p += c.position - direction * 20.;
        p.y = origin.y;
        let down = Vec3::Y * if self.code == 0x2736 { 200. } else { 1000. };
        let mut found = false;
        let query = Query {
            mask: 0x60000,
            exclude: 0,
            player: false,
        };
        if let Some(hit) = query.search(&stage.groups, p, down, Search::Line).line {
            let flags = hit.surface(&stage.groups).flags;
            if flags & 0x20000 != 0 {
                if flags & 0x80 != 0 {
                    self.body.flags |= 0x20000;
                }
                found = true;
            }
            p.y = hit.position.y;
        } else {
            p.y += down.y;
        }
        let altitude = Ground::new(stage).player_altitude(p);
        if altitude.steep_normal.is_none() && altitude.height.y < p.y {
            if stage.attributes[altitude.height.attribute.unwrap_or(0) as u8 as usize] == 15 {
                return false;
            }
            p.y = altitude.height.y;
            found = true;
        }
        if found {
            self.body.position = p;
            self.effect_position = p;
        }
        found
    }

    pub(super) fn planting(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            if self.code == 0x271f {
                self.angles = ctx.owner.model.rotation;
            }
            self.body.flags |= 0x8000;
            self.step = 1;
            if self.code == 0x2718 {
                return;
            }
        }
        match self.step {
            1 => {
                let c = &ctx.owner.actor;
                if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 {
                    self.interrupt(ctx);
                } else if self.body.flags & 0x8000 == 0 {
                    self.frames = 0;
                    self.step = if self.place_on_floor(ctx) { 3 } else { 2 };
                }
            }
            2 => {
                self.frames += 1;
                if self.frames == 13 {
                    ctx.owner
                        .actor
                        .receive_item(self.code, 1, self.temporary, ctx.selection);
                    self.body.flags |= 8;
                }
            }
            3 => {
                self.state = State::Stay;
                self.step = 0;
            }
            _ => (),
        }
    }

    pub(super) fn ground_item(&mut self, ctx: &mut Update) {
        let mine = self.code == 0x2722;
        if self.step == 0 {
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.strike.hits[0] = Hit::None;
            if mine {
                o.strike.damage = 45.;
            } else {
                self.body.flags |= 4;
            }
            self.step = 1;
        }
        if self.step == 1 {
            self.support_broke(ctx, State::Falling);
            if self.hit_phase(ctx) {
                let o = ctx.combat.object_mut(Some(self.id)).unwrap();
                o.body = Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::ZERO,
                    radius: if mine { 10. } else { self.body.radius },
                    height: -10.,
                };
            }
            if !mine || self.object_hit(ctx.combat).is_none() {
                self.visible = true;
                return;
            }
            self.step = 2;
        }
        if self.step == 2 {
            let id = ctx.combat.next_id();
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.body = Hit::None;
            o.strike.flags = 0x10027051;
            o.collision_flags |= 4;
            o.strike.id = id;
            o.attack_filter &= !2;
            self.frames = 20;
            self.step = 3;
            self.blast(ctx, 0x72, self.body.position);
        }
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Cylinder {
                center: self.body.position,
                offset: Vec3::ZERO,
                radius: 150.,
                height: -200.,
            };
        }
        if self.frames <= 0 {
            self.body.flags |= 8;
        }
        self.frames -= 1;
    }

    fn senses(&self, ctx: &Update, target: &Opponent) -> bool {
        if self.id == target.id || !target.human() {
            return false;
        }
        let Some(bone) = ctx
            .combat
            .poses
            .get(&target.id)
            .map(|pose| pose.bones[1].w_axis.truncate())
        else {
            return false;
        };
        let p = self.body.position;
        let delta = bone - p;
        if !(-200.0..=50.).contains(&delta.y) {
            return false;
        }
        let distance = delta.x * delta.x + delta.z * delta.z;
        if distance > 250000. {
            return false;
        }
        let angle = wrap((wrap(crate::math::atan2(delta.x, delta.z)) - self.angles.y) + PI);
        if angle.abs() > FRAC_PI_2 {
            return false;
        }
        if angle.abs() > HALF_ANGLE {
            let edge = wrap(self.angles.y + HALF_ANGLE.copysign(angle));
            let diff = bone - (p + facing(edge) * distance.sqrt());
            if diff.x * diff.x + diff.z * diff.z > 2025. {
                return false;
            }
        }
        let origin = p - Vec3::Y * 25.;
        enemy_eyes(ctx.stage, origin, bone - origin, !0x4000, 0x4000)
    }

    pub(super) fn claymore(&mut self, ctx: &mut Update) {
        self.visible = true;
        match self.step {
            0 | 1 => {
                self.step = 1;
                if self.support_broke(ctx, State::Falling) || self.body.flags & 0x20 != 0 {
                    return;
                }
                *ctx.phase = ctx.phase.wrapping_add(1);
                if *ctx.phase & 3 != 0 {
                    return;
                }
                if ctx
                    .combat
                    .players
                    .iter()
                    .flatten()
                    .chain(&ctx.combat.targets)
                    .any(|o| self.senses(ctx, o))
                {
                    self.frames = 15;
                    self.step = 3;
                }
            }
            3 => {
                self.frames -= 1;
                if self.frames > 0 {
                    return;
                }
                ctx.events.push(HitEvent::Effect {
                    actor: self.id,
                    kind: 0x80,
                    position: self.body.position,
                    angles: self.angles,
                });
                ctx.events.push(self.sound_event(0x3d));
                // GetAttackID is called before and again inside NinguHitEntry.
                ctx.combat.next_id();
                self.enter(ctx.combat);
                let o = ctx.combat.object_mut(Some(self.id)).unwrap();
                o.strike.flags = 0x22100;
                o.strike.damage = 45.;
                o.collision_flags |= 4;
                self.frames = 12;
                self.blast_radius = 0.;
                self.effect_position = self.body.position;
                self.body.velocity = self.effect_position + facing(self.angles.y) * 10.;
                self.step = 4;
            }
            4 | 5 => {
                if self.step == 4 {
                    self.blast_radius += 12.5;
                    self.body.velocity += facing(self.angles.y) * 25.;
                    if self.frames <= 0 {
                        self.step = 5;
                    }
                    self.frames -= 1;
                } else {
                    self.visible = false;
                    self.step = 6;
                }
                ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Cylinder {
                    center: self.body.velocity,
                    offset: Vec3::ZERO,
                    radius: self.blast_radius,
                    height: -self.blast_radius,
                };
            }
            6 | 7 => {
                if self.step == 6 {
                    self.remove(ctx.combat);
                    self.step = 7;
                }
                self.blink();
            }
            _ => (),
        }
    }
}

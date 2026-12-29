use super::{Hit, HitEvent, Item, State, Update, Vec3};
use crate::math::{normalized, sin_cos, wrap};

impl Item {
    fn gun_shot(&mut self, ctx: &mut Update, bamboo: bool) {
        self.body.flags |= 0x200;
        self.body.radius = if bamboo { 30. } else { 20. };
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.attack_filter |= 2;
        o.collision_flags |= 4;
        o.strike.damage = if bamboo { 120. } else { 100. };
        let owner = &ctx.owner.actor;
        if bamboo {
            o.strike.flags = 0x4020012;
            self.body.position = ctx.owner.model.bone_position(self.attached_bone);
            self.direction = if owner.control_type == 0 && ctx.owner.camera_action == 0x25 {
                normalized(ctx.aim)
            } else {
                let (s, c) = sin_cos(owner.rotation.y);
                Vec3::new(-s, 0., -c)
            };
        } else {
            let direction = if let Some(target) = self.aim_point {
                normalized(target - self.body.position)
            } else {
                super::flight::direction(owner.rotation.y)
            };
            self.direction = normalized(direction);
            self.body.velocity = self.direction * if owner.status & 0x40 != 0 { 48. } else { 32. };
            self.angles = owner.rotation;
            self.arc_phase = 0.;
            self.drift = -0.8;
            self.speed_scale = 1.;
        }
        self.travel = 0.;
        ctx.events.push(HitEvent::Effect {
            actor: owner.id,
            kind: if bamboo { 0x78 } else { 0x7a },
            position: self.body.position,
            angles: self.direction,
        });
        ctx.events
            .push(HitEvent::Sound(self.id, if bamboo { 0x39 } else { 0x38 }));
        if bamboo {
            ctx.events.push(HitEvent::Noise {
                position: self.body.position,
                range_squared: 6250000.,
                kind: 2,
                difficulty: 7,
            });
        }
        self.step = 1;
    }

    pub(super) fn cannon(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.gun_shot(ctx, false);
        }
        let mut drift = 0.;
        if self.step == 1 {
            self.travel += self.body.velocity.length();
            if self.travel < 700. {
                // Only the deflection procedure advances the phase.
                self.arc_phase = wrap(self.arc_phase);
                drift += sin_cos(self.arc_phase).0 * 0.4;
            } else {
                self.step = 2;
            }
        }
        if self.step == 2 {
            self.drift += 0.1;
            self.speed_scale = (self.speed_scale - 0.001).max(0.);
            drift += self.drift;
            self.body.velocity *= self.speed_scale;
        }
        let movement = self.projectile_movement(ctx, drift);
        if self.object_hit(ctx.combat).is_some() {
            self.state = State::Bound;
            self.step = 0;
            return;
        }
        self.dart_advance(ctx, movement);
    }

    pub(super) fn bamboo_shot(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.gun_shot(ctx, true);
        }
        match self.step {
            1 => {
                self.body.velocity = self.direction * 60.;
                self.travel += 60.;
                if self.travel > 1000. {
                    self.step = 2;
                }
            }
            2 => {
                self.body.velocity = (self.direction * 60. * 0.5).with_y(60.);
                if self.body.position.y > 10. {
                    self.step = 3;
                }
            }
            _ => {
                ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::None;
                self.body.flags |= 8;
            }
        }
        self.dart_advance(ctx, self.body.velocity);
    }

    pub(super) fn bamboo_impact(&mut self, ctx: &mut Update) {
        if let Some(actor) = self.owner {
            ctx.events.push(HitEvent::Effect {
                actor,
                kind: 0x79,
                position: self.body.position,
                angles: self.direction,
            });
        }
        self.body.flags |= 8;
        self.step = 1;
    }
}

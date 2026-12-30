use super::{
    Hit, HitEvent, Item, State, Update, Vec3, attachment::END_HOST, projectile::orientation,
    spread::dart_sweep,
};
use crate::math::{normalized, sin_cos, wrap};
use std::f32::consts::{FRAC_PI_4, PI};

impl Item {
    fn arrow_arc(ctx: &mut Update, dir: Vec3, distance: f32) -> Vec3 {
        let mut v = dir
            * if ctx.owner.actor.status & 0x40 != 0 {
                30.
            } else {
                20.
            };
        v.y -= 2. * ctx.fraction() + 0.001 * distance;
        v
    }

    fn arrow_launch(&mut self, ctx: &mut Update, fire: bool) {
        let drop = self.state == State::Drop;
        if !drop || fire {
            self.body.radius = 20.;
            ctx.combat.next_id();
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.collision_flags |= 4;
            o.strike.flags = if fire { 0x1002010b } else { 0x402000b };
            o.strike.damage = if fire && !drop { 50. } else { 10. };
            o.attack_filter |= 2;
        }
        let yaw = ctx.owner.model.rotation.y;
        self.body.velocity = if drop {
            let (delta, speed, y) = if fire {
                (PI / 180. * (45. * ctx.fraction()), -20., 0.)
            } else {
                self.frames = 120;
                (FRAC_PI_4, -18., -20.)
            };
            let (s, c) = sin_cos(wrap(yaw + delta));
            Vec3::new(speed * s, y, speed * c)
        } else if let Some((target, dir)) = self.enemy_direction(ctx) {
            // Ordinary arrows always consume the zero-limit draw before computing their arc.
            let bone = if fire {
                9
            } else {
                ctx.integer(0) as usize + 26
            };
            let point = ctx.combat.poses[&target].bones[bone].w_axis.truncate();
            Self::arrow_arc(ctx, dir, (point - self.body.position).length())
        } else if ctx.owner.camera_action == 0x25 {
            let direction = normalized(ctx.camera_target - ctx.eye) * 1000.;
            Self::arrow_arc(ctx, normalized(direction), direction.length())
        } else {
            let (s, c) = sin_cos(yaw);
            Vec3::new(-20. * s, -2.5 * ctx.fraction(), -20. * c)
        };
        if fire {
            ctx.events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x77,
            });
            ctx.events.push(self.sound_event(0x33));
        }
    }

    fn arrow_contact(&mut self, ctx: &mut Update, fire: bool) -> bool {
        // A breakable may already have removed itself at priority 7000.
        // Its recorded attackHitObject still stops this arrow at priority 10000.
        let Some(id) = ctx
            .combat
            .object(Some(self.id))
            .and_then(|o| o.strike.hit_object)
        else {
            return false;
        };
        if fire {
            self.state = State::Stay;
            self.step = 0;
            return true;
        }
        if ctx.combat.partner(id).is_some_and(|target| target.human()) {
            return self.attach_bone(ctx, id, -1.);
        }
        self.state = State::Bound;
        self.step = 0;
        self.remove(ctx.combat);
        true
    }

    fn rebound_arrow(&mut self, ctx: &Update) {
        if let Some(target) = self.hit_target.take()
            && let Some(pose) = ctx.combat.poses.get(&target)
        {
            self.body.position = pose.bones[self.attached_bone].w_axis.truncate();
        }
        self.body.velocity.x *= -1.;
        self.body.velocity.z *= -1.;
        if self.state == State::Knocked {
            self.body.velocity = normalized(self.body.velocity.with_y(0.)) * 10.;
            self.body.velocity.y = 20.;
        }
    }

    pub(super) fn arrow(&mut self, ctx: &mut Update) {
        let rebound = matches!(self.state, State::Reflected | State::Knocked);
        let fire = self.code == 0x274d && !rebound;
        self.visible = true;
        if self.step == 0 {
            if rebound {
                self.rebound_arrow(ctx);
            } else {
                self.arrow_launch(ctx, fire);
            }
            self.angles = orientation(self.body.velocity);
            self.step = 1;
            return;
        }
        let drop = self.state == State::Drop && !fire;
        if drop {
            self.frames -= 1;
            if self.frames <= 0 {
                self.body.flags |= 8;
                return;
            }
        } else if self.arrow_contact(ctx, fire) {
            return;
        }
        let hit = dart_sweep(
            ctx.stage,
            &mut self.body.position,
            self.body.radius,
            self.body.velocity,
        );
        self.body.velocity *= 0.9998;
        self.body.velocity.y += 0.09;
        self.angles = orientation(self.body.velocity);
        if hit != 0 {
            self.state = if !fire {
                State::Bound
            } else if hit == 2 {
                State::Water
            } else {
                State::Stay
            };
            self.step = 0;
        } else if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
            o.strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: if fire {
                    10.
                } else if drop {
                    15.
                } else {
                    3.
                },
            };
        }
    }

    pub(super) fn arrow_stay(&mut self, ctx: &mut Update) {
        let attached = self.state == State::Stay && self.hit_target.is_some();
        if self.state == State::Stay {
            self.remove(ctx.combat);
        }
        if attached
            && (std::mem::take(ctx.clear_arrow)
                || ctx
                    .combat
                    .damage_owner(self.hit_target)
                    .is_none_or(|o| o.action_flags2 & END_HOST != 0))
        {
            self.body.flags |= 8;
            return;
        }
        if self.step == 0 {
            self.frames = if attached { 1800 } else { 10 };
            self.step = 1;
        }
        self.frames -= 1;
        if self.step == 1 {
            if self.frames < 0 {
                self.frames = 30;
                self.step = 2;
            }
        } else if self.frames < 0 {
            self.body.flags |= 8;
        } else {
            self.alpha *= if attached { 0.98 } else { 0.68 };
        }
        self.visible = true;
    }

    pub(super) fn fire_arrow_blast(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.blast(ctx, 0x76, self.body.position);
            self.allow_owner(ctx);
            self.frames = 10;
            self.step = 1;
        }
        self.frames -= 1;
        if self.frames <= 0 {
            self.body.flags |= 8;
        } else if self.hit_phase(ctx)
            && let Some(o) = ctx.combat.object_mut(Some(self.id))
        {
            o.strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 150.,
            };
        }
    }
}

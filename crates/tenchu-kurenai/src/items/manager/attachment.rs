use super::{DEEP_WATER, GROUND, Hit, HitEvent, Item, State, Update, Vec3};
use crate::math::{normalized, wrap};
use std::f32::consts::{FRAC_PI_2, PI};

const END_HOST: u64 = 0x40801000000;

impl Item {
    fn attach_contact(&mut self, ctx: &mut Update) -> bool {
        let Some(contact) = ctx.combat.object(Some(self.id)) else {
            return false;
        };
        if contact.hit_confirmed != 0 || contact.last_hit == self.owner {
            return false;
        }
        let Some(target) = ctx.combat.object(contact.last_hit).filter(|o| o.human()) else {
            return false;
        };
        let p = self.body.position;
        if target.action_flags & 0x400000000000 != 0 {
            let v = target.stage_position - p;
            let angle = wrap(v.x.atan2(v.z) - target.yaw);
            if (-FRAC_PI_2..=FRAC_PI_2).contains(&angle) {
                self.state = State::Knocked;
                self.step = 0;
                self.body.flags |= 0x200;
                return false;
            }
        }
        let Some(pose) = ctx.combat.poses.get(&target.id) else {
            return false;
        };
        let mut closest = 1000000.;
        let mut bone = None;
        for (index, &anchor) in pose.iter().enumerate().skip(8) {
            let distance = (anchor - p).length_squared();
            if distance < closest {
                bone = Some(index);
                closest = distance;
            }
        }
        let Some(index) = bone else {
            return false;
        };
        self.attached_bone = index;
        self.body.position = (p - pose[index]) * if closest <= 400. { 0.7 } else { 0.35 };
        self.hit_target = Some(target.id);
        self.body.flags |= 0x1800;
        self.state = State::Stay;
        self.step = 0;
        self.remove(ctx.combat);
        true
    }

    fn attach_sweep(&mut self, ctx: &mut Update) {
        let hit = self.body.sweep(ctx.stage);
        if hit == 0 {
            self.body.velocity.y += self.drift;
            self.speed = (self.speed - 0.06).max(0.);
            return;
        }
        self.step = 0;
        if hit & GROUND != 0 && hit & DEEP_WATER != 0 {
            self.state = State::Water;
            return;
        }
        self.state = if hit & GROUND == 0 && self.body.flags & 0x40000 != 0 {
            State::Bound
        } else {
            State::Stay
        };
        self.remove(ctx.combat);
    }

    pub(super) fn attach_flight(&mut self, ctx: &mut Update) {
        let falling = self.state == State::Bound;
        if self.step == 0 {
            self.drift = 0.;
            self.step = 1;
            if falling {
                self.body.velocity = Vec3::Y * self.body.velocity.y.max(0.);
            } else {
                self.body.flags = (self.body.flags | 0x200) & !0x40000;
                self.body.radius = 10.;
                self.hit_target = None;
                self.body.normal = Vec3::ZERO;
                self.enter(ctx.combat);
                let c = &ctx.owner.actor;
                self.speed = if c.status & 0x40 != 0 { 36. } else { 24. };
                self.direction = if let Some(target) = self.aim_point {
                    normalized(target - self.body.position)
                } else {
                    super::flight::direction(wrap(c.rotation.y + PI / 60.))
                };
                self.body.velocity = self.direction * self.speed;
                ctx.events.push(HitEvent::Sound(self.id, 0x33));
            }
        } else {
            if !falling && self.attach_contact(ctx) {
                return;
            }
            self.drift += 0.008;
        }
        if !falling {
            let mut delta = self.direction * self.speed;
            if self.body.flags & 0x100 == 0 {
                let origin = ctx.owner.actor.position;
                delta = (self.body.position + delta) - origin;
                self.body.position.x = origin.x;
                self.body.position.z = origin.z;
                self.body.flags |= 0x100;
            }
            self.body.velocity.x = delta.x;
            self.body.velocity.z = delta.z;
        }
        self.attach_sweep(ctx);
        if !falling {
            self.angles = super::projectile::orientation(self.body.velocity);
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.body = Hit::Sphere {
                    center: self.body.position,
                    radius: 5.,
                };
            }
        }
        self.visible = true;
    }

    pub(super) fn bell(&mut self, ctx: &mut Update) {
        let target = ctx.combat.object(self.hit_target);
        if self.hit_target.is_some() && target.is_none() {
            self.body.flags |= 8;
            return;
        }
        match self.step {
            0 => {
                ctx.events.push(HitEvent::Sound(self.id, 0x49));
                ctx.events.push(HitEvent::Noise {
                    position: target.map_or(self.body.position, |o| o.stage_position),
                    range_squared: 810000.,
                    kind: 1,
                    difficulty: 7,
                });
                self.frames = 1200;
                self.step = 1;
            }
            1 => {
                self.frames -= 1;
                if self.frames < 0 {
                    self.step = 2;
                }
            }
            _ if self.frames >= 40 => {
                self.body.flags |= 8;
                return;
            }
            _ => {
                self.visible = self.frames % (self.frames / 10 + 1) == 0;
                self.frames += 1;
                return;
            }
        }
        if let Some(host) = target {
            if host.action_flags2 & END_HOST != 0 {
                self.body.flags |= 8;
                return;
            }
        } else {
            self.hit_phase(ctx);
        }
        self.visible = true;
    }
}

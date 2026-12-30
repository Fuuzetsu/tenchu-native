use super::{Combat, DEEP_WATER, GROUND, Hit, HitEvent, Item, Manager, State, Update, Vec3};
use crate::math::{normalized, wrap};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) const END_HOST: u64 = 0x40801000000;

impl Manager {
    pub(crate) fn uses_model(&self, combat: &Combat, actor: usize) -> bool {
        // NinguShake can install the hand link after the enemy has gone
        // inactive. Likewise the hit task runs before the enemy callback,
        // but ArrowObjectHitCheck and HazeGurumaObjectHitCheck run later.
        self.items.iter().any(|item| match item.state {
            State::Initialize | State::Held | State::Spread => {
                item.owner == Some(actor) && !item.hidden_round()
            }
            _ => item.mount().is_some_and(|(parent, _)| parent == actor),
        }) || combat.targets.iter().any(|contact| match contact.category {
            0x2765 => contact.strike.hit_object == Some(actor),
            0x271b | 0x272f => {
                contact.hit_confirmed == 0
                    && contact.last_hit == Some(actor)
                    && contact.owner != Some(actor)
            }
            _ => false,
        })
    }
}

impl Item {
    fn attach_contact(&mut self, ctx: &mut Update) -> bool {
        let Some(contact) = ctx.combat.object(Some(self.id)) else {
            return false;
        };
        if contact.hit_confirmed != 0 || contact.last_hit == self.owner {
            return false;
        }
        let Some(target) = contact
            .last_hit
            .and_then(|id| ctx.combat.partner(id))
            .filter(|o| o.human())
        else {
            return false;
        };
        let p = self.body.position;
        if target.action_flags & 0x400000000000 != 0 {
            let v = target.stage_position - p;
            let angle = wrap(crate::math::atan2(v.x, v.z) - target.yaw);
            if (-FRAC_PI_2..=FRAC_PI_2).contains(&angle) {
                self.state = State::Knocked;
                self.step = 0;
                self.body.flags |= 0x200;
                return false;
            }
        }
        self.attach_bone(ctx, target.id, 1.)
    }

    pub(super) fn attach_bone(&mut self, ctx: &mut Update, target: usize, sign: f32) -> bool {
        let p = self.body.position;
        let Some(pose) = ctx.combat.poses.get(&target) else {
            return false;
        };
        let mut closest = 1000000.;
        let mut bone = None;
        for (index, &anchor) in pose.bones.iter().enumerate().skip(8) {
            let distance = (anchor.w_axis.truncate() - p).length_squared();
            if distance < closest {
                bone = Some(index);
                closest = distance;
            }
        }
        let Some(index) = bone else {
            return false;
        };
        self.attached_bone = index;
        self.body.position = (p - pose.bones[index].w_axis.truncate())
            * if closest <= 400. {
                sign * 0.7
            } else {
                sign * 0.35
            };
        self.local_position = self.body.position;
        self.hit_target = Some(target);
        self.body.flags |= 0x1800;
        self.state = State::Stay;
        self.step = 0;
        self.remove(ctx.combat);
        true
    }

    pub(super) fn update_attachment(&mut self, ctx: &Update) {
        if self.hit_target == Some(crate::coop::PARTNER) && ctx.visible_partner().is_none() {
            // Keep the link while the host is out of the cast. The fan
            // inherits this flag and keeps spinning until the host returns.
            self.body.flags |= 0x8000;
            self.visible = false;
            return;
        }
        let Some(pose) = self.hit_target.and_then(|id| ctx.combat.poses.get(&id)) else {
            return;
        };
        let display = super::render::display_check(
            ctx.stage,
            ctx.cutscene,
            ctx.eye,
            ctx.scene_viewer.unwrap_or(ctx.owner.actor.position),
            pose.translation,
        );
        if display.is_none() {
            self.visible = false;
        } else if display == Some(true) {
            self.body.flags &= !0x8000;
            self.body.position = crate::motion::transform(
                crate::motion::Model::mount_axes(
                    pose.bones[self.attached_bone],
                    self.attached_bone,
                ),
                self.local_position.extend(1.),
            )
            .truncate();
        } else {
            self.body.flags |= 0x8000;
            self.visible = false;
        }
        self.culled_attachment = !self.visible;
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
        let sticky = self.state == State::StickyFall || self.code == 0x272f;
        self.state = if hit & GROUND == 0 && self.body.flags & 0x40000 != 0 {
            State::Bound
        } else {
            State::Stay
        };
        if !sticky {
            self.remove(ctx.combat);
        } else {
            self.body.radius = 10.;
            if self.state == State::Stay {
                self.drop_set(ctx);
                self.enter(ctx.combat);
                if hit & GROUND != 0 {
                    self.angles.x = std::f32::consts::FRAC_PI_3;
                }
            }
        }
    }

    fn attach_start(&mut self, ctx: &mut Update) {
        let bell = self.code == 0x271b;
        self.body.flags |= 0x200;
        if bell {
            self.body.flags &= !0x40000;
        } else {
            self.draw = super::Draw::Remote;
        }
        self.body.radius = if bell || self.state == State::Drop {
            10.
        } else {
            5.
        };
        self.hit_target = None;
        self.body.normal = Vec3::ZERO;
        self.enter(ctx.combat);
        if self.state == State::Drop {
            self.drop_start(ctx);
            self.drift = self.drop_facing;
            return;
        }
        let c = &ctx.owner.actor;
        self.speed = if c.status & 0x40 != 0 { 36. } else { 24. };
        self.aim_point = ctx.launch_target();
        self.direction = if let Some(target) = self.aim_point {
            normalized(target - self.body.position)
        } else {
            super::flight::direction(wrap(ctx.owner.model.rotation.y + PI / 60.))
        };
        self.body.velocity = self.direction * self.speed;
        ctx.events.push(self.sound_event(0x33));
    }

    pub(super) fn attach_flight(&mut self, ctx: &mut Update) {
        let state = self.state;
        let traveling = matches!(state, State::Release | State::Drop);
        if self.step == 0 {
            self.step = 1;
            if state == State::Knocked {
                self.body.velocity = normalized(-self.direction.with_y(0.)) * 2.;
                self.body.velocity.y = 12.;
                self.body.flags &= !0x200;
            } else {
                self.drift = 0.;
                if traveling {
                    self.attach_start(ctx);
                } else {
                    self.body.velocity = Vec3::Y * self.body.velocity.y.max(0.);
                }
            }
        } else {
            if traveling && self.attach_contact(ctx) {
                return;
            }
            if matches!(state, State::Release | State::Bound | State::StickyFall) {
                self.drift += 0.008;
            }
        }
        if traveling {
            let mut delta = self.direction * self.speed;
            if self.body.flags & 0x100 == 0 {
                let origin = if state == State::Drop {
                    ctx.owner.actor.stage_position
                } else {
                    ctx.owner.actor.position
                };
                delta = (self.body.position + delta) - origin;
                self.body.position.x = origin.x;
                self.body.position.z = origin.z;
                self.body.flags |= 0x100;
            }
            self.body.velocity.x = delta.x;
            self.body.velocity.z = delta.z;
        }
        self.attach_sweep(ctx);
        self.moving_shadow = true;
        if state == State::Drop {
            self.drift = self.gravity;
        }
        if !matches!(state, State::Bound | State::StickyFall) {
            self.angles = super::projectile::orientation(self.body.velocity);
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.body = Hit::Sphere {
                    center: self.body.position,
                    radius: if state != State::Release {
                        20.
                    } else if self.code == 0x271b {
                        5.
                    } else {
                        10.
                    },
                };
            }
        }
        self.visible = true;
    }

    pub(super) fn bell(&mut self, ctx: &mut Update) {
        let target = ctx.combat.damage_owner(self.hit_target);
        if self.hit_target.is_some() && target.is_none() {
            self.body.flags |= 8;
            return;
        }
        match self.step {
            0 => {
                ctx.events.push(self.sound_event(0x49));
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
            // Even the bell dispatches to HazeGurumaBaund here.
            self.support_broke(ctx, State::StickyFall);
            self.attachment_body(ctx);
        }
        self.visible = true;
    }
}

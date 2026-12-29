use super::{Draw, Hit, HitEvent, Item, State, Update, Vec3, flight::direction};
use crate::math::{normalized, sin_cos, wrap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

impl Item {
    pub(super) fn light_fuse(&mut self, ctx: &mut Update) {
        self.draw = Draw::Fuse;
        self.frames = 300;
        self.body.flags |= 0x200;
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.attack_filter |= 2;
        o.strike.hits = [Hit::None; 2];
        o.strike.damage = 0.;
        o.body = Hit::Sphere {
            center: self.body.position,
            radius: 20.,
        };
        if self.body.flags & 0x80000 == 0 {
            ctx.events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x70,
            });
            self.body.flags |= 0x80000;
        }
    }

    pub(super) fn bomb_launch(&mut self, ctx: &mut Update) {
        let bomb = self.code == 0x2715;
        if bomb {
            self.light_fuse(ctx);
            self.step = 1;
        } else {
            if self.code == 0x2723 {
                self.draw = Draw::Smoke;
            }
            self.frames = 0;
            self.bounce_speed = -1.;
        }
        let c = &ctx.owner.actor;
        let yaw = c.rotation.y;
        let (speed, vertical, facing) = match self.mode {
            1 | 2 => {
                let sign = if self.mode == 1 { 1. } else { -1. };
                let (s, c) = sin_cos(wrap(yaw + FRAC_PI_2));
                self.body.position += Vec3::new(s, 0., c) * (30. * sign);
                self.body.flags |= 0x100;
                (
                    if bomb { 7. } else { 10. },
                    -2.,
                    wrap(yaw - sign * 2.792527),
                )
            }
            8 | 10 => (0., 1., yaw),
            11 => {
                self.body.position = if bomb { c.position } else { c.stage_position };
                self.body.flags |= 0x4100;
                (
                    ctx.fraction() * 2. + 10.,
                    if bomb { -2. } else { 1. },
                    wrap(yaw + PI),
                )
            }
            // KansyakuMove overwrites the computed aiming power in case 0.
            _ if bomb => (
                18.,
                if self.mode == 0 { 1. } else { -2. },
                wrap(yaw + 0.05235988),
            ),
            _ => (12., 24., yaw),
        };
        self.speed = speed;
        self.body.velocity.y = vertical;
        self.drag = 0.06;
        self.gravity = 0.5;
        self.direction = match self.aim_point {
            Some(point) => normalized(point - self.body.position),
            None => direction(facing),
        };
        self.body.normal = -self.direction;
        self.bounce_count = 0;
    }

    fn bomb_contact(&mut self, ctx: &Update) -> bool {
        let Some(o) = ctx.combat.object(Some(self.id)) else {
            return false;
        };
        let Some(target) = ctx.combat.object(o.last_hit) else {
            return false;
        };
        if self.body.flags & 0x200 != 0 && self.owner == Some(target.id) {
            return false;
        }
        if o.hit_confirmed != 0 {
            return true;
        }
        if !target.human() {
            return false;
        }
        if target.action_flags & 0x400000000000 != 0 {
            let delta = target.stage_position - self.body.position;
            if wrap(delta.x.atan2(delta.z) - target.yaw).abs() <= FRAC_PI_2 {
                self.owner = Some(target.id);
                self.state = State::Knocked;
                self.step = 0;
                self.body.flags |= 0x200;
                return false;
            }
        }
        true
    }

    pub(super) fn fuse(&mut self, ctx: &mut Update) {
        let old = self.frames;
        self.frames -= 1;
        if old < 0 {
            if ctx.integer(10) == 0 && !matches!(self.mode, 11 | 12) {
                self.body.flags = (self.body.flags | 0x200000) & !0x80000;
                self.drop_set(ctx);
                self.draw = Draw::None;
                return;
            }
        } else {
            if self.hit_phase(ctx) {
                ctx.combat.object_mut(Some(self.id)).unwrap().body = Hit::Sphere {
                    center: self.body.position,
                    radius: 20.,
                };
            }
            if !self.bomb_contact(ctx) {
                ctx.events.push(HitEvent::LoopSound {
                    item: self.id,
                    channel: 1,
                });
                return;
            }
        }
        self.state = State::Explosion;
        self.step = 0;
        self.draw = Draw::None;
    }

    pub(super) fn blast(&mut self, ctx: &mut Update, kind: u16) {
        let position = self.body.position;
        ctx.events.push(HitEvent::Blast {
            position,
            wind: [15., 100., 13.],
            quake: [6., 0.35, 1.],
            frames: 50,
        });
        if ctx.sound_delay[0] == 0 {
            ctx.sound_delay[0] = 10;
            ctx.events.push(HitEvent::Sound(self.id, 0x3d));
        }
        ctx.events.push(HitEvent::Effect {
            actor: self.id,
            kind,
            position,
            angles: self.angles,
        });
        ctx.events.push(HitEvent::Noise {
            position,
            range_squared: 6250000.,
            kind: 2,
            difficulty: 7,
        });
    }

    pub(super) fn explosion(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.flags = (self.body.flags | 0x200000) & !0x80000;
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.body = Hit::None;
            o.strike.flags = 0x10027051;
            o.collision_flags |= 4;
            o.strike.damage = 50.;
            o.attack_filter &= !2;
            self.blast(ctx, 0x71);
            self.frames = 20;
            self.step = 1;
        }
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 150.,
            };
        }
        if self.frames < 0 {
            self.body.flags |= 8;
        }
        self.frames -= 1;
    }

    pub(super) fn smoke(&mut self, ctx: &mut Update) {
        self.frames = self.frames.wrapping_add(1);
        if self.frames == 17 {
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.body = Hit::None;
            o.strike.flags = 0x22140;
            o.attack_filter |= 2;
            o.strike.damage = 0.;
            ctx.events.push(HitEvent::Sound(self.id, 0x3e));
            ctx.events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x6c,
            });
        } else if self.frames == 316 {
            self.step = 3;
            return;
        }
        if (17..316).contains(&self.frames) {
            ctx.events.push(HitEvent::LoopSound {
                item: self.id,
                channel: 2,
            });
            if self.hit_phase(ctx) {
                ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::ZERO,
                    radius: 100.,
                    height: -200.,
                };
            }
        }
    }

    fn smoke_end(&mut self, ctx: &mut Update) {
        if self.step == 3 {
            self.remove(ctx.combat);
            self.draw = Draw::None;
            self.frames = 0;
            self.step = 4;
        }
        self.frames += 1;
        if self.frames > 81 {
            self.body.flags |= 8;
        } else {
            self.visible = self.frames % (self.frames / 10 + 1) == 0;
        }
    }

    fn flash(&mut self, ctx: &mut Update) {
        self.frames -= 1;
        if self.step == 2 {
            if self.frames <= 0 {
                self.enter(ctx.combat);
                let o = ctx.combat.object_mut(Some(self.id)).unwrap();
                o.strike.flags = 0x22440;
                o.collision_flags = 5;
                o.attack_filter |= 2;
                o.strike.damage = 0.;
                self.frames = 16;
                self.drop_facing = 0.;
                self.effect_position = self.body.position;
                self.step = 3;
                ctx.events.push(HitEvent::Effect {
                    actor: self.id,
                    kind: 0x81,
                    position: self.body.position,
                    angles: Vec3::new(0., -1., 1.),
                });
                ctx.events.push(HitEvent::Sound(self.id, 0x43));
            }
            self.visible = true;
        } else if self.frames <= 0 {
            self.body.flags |= 8;
        } else {
            let (s, c) = sin_cos(self.drop_facing);
            self.body.position = Vec3::new(210. * -s, 200., 210. * -c) + self.effect_position;
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Cylinder {
                center: self.body.position,
                offset: Vec3::ZERO,
                radius: 200.,
                height: -400.,
            };
            self.drop_facing = wrap(self.drop_facing + FRAC_PI_4);
        }
    }

    pub(super) fn bomb_stay(&mut self, ctx: &mut Update) {
        let bomb = self.code == 0x2715;
        let flash = self.code == 0x2720;
        if self.step == 0 {
            if bomb {
                self.allow_owner(ctx);
                self.body.radius = 5.;
            }
            if self.bounce_count == 0 {
                self.bounce_speed = if bomb { -4. } else { -2. };
            }
            self.bounce_count += 1;
            let limit = if bomb {
                4
            } else if flash {
                1
            } else {
                3
            };
            if self.bounce_count > limit {
                self.step = 2;
                if !bomb {
                    self.speed = 0.;
                }
                if flash {
                    self.frames = 12;
                } else if !bomb && self.body.flags & 0x400 != 0 {
                    self.enter(ctx.combat);
                    self.drop_set(ctx);
                    self.step = 5;
                }
                self.visible = true;
                return;
            }
            self.speed = if bomb { 4. } else { 2. };
            self.body.velocity.y = self.bounce_speed;
            self.bounce_speed *= 0.6;
            self.step = 1;
        }
        if self.step == 1 {
            self.move_horizontal(ctx, false);
        } else if flash {
            self.flash(ctx);
        } else if !bomb && matches!(self.step, 3 | 4) {
            self.smoke_end(ctx);
        } else {
            self.visible = true;
        }
    }
}

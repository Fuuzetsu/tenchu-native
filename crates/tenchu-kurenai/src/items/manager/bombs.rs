use super::{Draw, Hit, HitEvent, Item, State, Update, Vec3};
use crate::math::{sin_cos, wrap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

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

    pub(super) fn bomb_contact(&mut self, ctx: &Update) -> bool {
        let Some(target) = ctx.combat.object(self.object_hit(ctx.combat)) else {
            return false;
        };
        if ctx.combat.object(Some(self.id)).unwrap().hit_confirmed != 0 {
            return true;
        }
        if target.action_flags & 0x400000000000 != 0 {
            let delta = target.stage_position - self.body.position;
            if wrap(crate::math::atan2(delta.x, delta.z) - target.yaw).abs() <= FRAC_PI_2 {
                self.owner = Some(target.id);
                self.state = if self.code == 0x2736 {
                    State::DropStay
                } else {
                    State::Knocked
                };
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
                    position: self.body.position,
                    channel: 1,
                });
                return;
            }
        }
        self.state = State::Explosion;
        self.step = 0;
        self.draw = Draw::None;
    }

    pub(super) fn blast(&mut self, ctx: &mut Update, kind: u16, position: Vec3) {
        if kind == 0x76 {
            ctx.particles.arrow_explosion(position);
            ctx.events.push(HitEvent::GroundEffect { kind, position });
        }
        ctx.quake.start(
            self.body.position,
            [6., 0.35, 1.],
            50,
            ctx.random,
            ctx.timer,
        );
        ctx.events.push(HitEvent::Blast {
            quake_origin: self.body.position,
            position,
            wind: [15., 100., 13.],
            quake: [6., 0.35, 1.],
            horizontal_chance: 50,
        });
        if ctx.sound_delay[0] == 0 {
            ctx.sound_delay[0] = 10;
            ctx.events.push(self.sound_event(0x3d));
        }
        if kind != 0x76 {
            ctx.events.push(HitEvent::Effect {
                actor: self.id,
                kind,
                position,
                angles: self.angles,
            });
        }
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
            let cannon = self.code == 0x2747;
            o.strike.damage = if cannon { 100. } else { 50. };
            o.attack_filter &= !2;
            self.blast(ctx, if cannon { 0x7b } else { 0x71 }, self.body.position);
            if cannon {
                ctx.events.push(self.sound_event(0x3d));
            }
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
            ctx.events.push(self.sound_event(0x3e));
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
                position: self.body.position,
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
        self.blink();
    }

    pub(super) fn blink(&mut self) {
        self.frames += 1;
        if self.frames > 81 {
            self.visible = false;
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
                ctx.events.push(self.sound_event(0x43));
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
        let flash = matches!(self.code, 0x2720 | 0x2721);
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
        } else if self.code == 0x2721 {
            self.firecracker(ctx);
        } else if flash {
            self.flash(ctx);
        } else if !bomb && matches!(self.step, 3 | 4) {
            self.smoke_end(ctx);
        } else {
            self.support_broke(ctx, State::Release);
            self.visible = true;
        }
    }
}

impl Item {
    fn firecracker(&mut self, ctx: &mut Update) {
        self.frames -= 1;
        if self.step == 2 {
            if self.frames > 0 {
                self.visible = true;
                return;
            }
            self.body.flags |= 0x200000;
            ctx.particles
                .firecracker(self.body.position, self.angles, || {
                    (ctx.random.integer(0x7ffffe, (ctx.timer)()) + 1) as u32
                });
            ctx.events.push(HitEvent::Effect {
                actor: self.id,
                kind: 0x83,
                position: self.body.position,
                angles: self.angles,
            });
            self.frames = 180;
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.strike.flags = 0x22400;
            o.strike.damage = 7.;
            self.body.flags |= 0x8000;
            self.step = 3;
        } else if self.frames <= 0 {
            self.body.flags |= 8;
        } else if self.hit_phase(ctx) {
            let id = ctx.combat.next_id();
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.strike.id = id;
            o.strike.hits[0] = Hit::Cylinder {
                center: self.body.position,
                offset: Vec3::ZERO,
                radius: 60.,
                height: -80.,
            };
        }
    }
}

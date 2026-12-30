mod collision;

use super::{Hit, HitEvent, Item, State, Update, Vec3};
use crate::math::{sin_cos, wrap};
use collision::{AIR, WALL, WATER};

impl Item {
    fn motor(&self, ctx: &mut Update, channel: u8) {
        ctx.events.push(HitEvent::LoopSound {
            item: self.id,
            position: self.body.position,
            channel,
        });
    }

    fn mouse_contact(&mut self, ctx: &mut Update) -> bool {
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().body = Hit::Sphere {
                center: self.body.position,
                radius: 10.,
            };
        }
        if self.bomb_contact(ctx) {
            self.step = 20;
            true
        } else {
            false
        }
    }

    fn mouse_start(&mut self, ctx: &mut Update) {
        self.frames = 900;
        self.body.radius = 20.;
        self.angles = ctx.owner.model.rotation;
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.strike.hits = [Hit::None; 2];
        o.body = Hit::Sphere {
            center: self.body.position,
            radius: 10.,
        };
        o.strike.damage = 0.;
        ctx.events.push(HitEvent::ItemEffect {
            item: self.id,
            kind: 0x70,
        });
        self.loop_group = 1;
        self.step = 1;
    }

    fn mouse_walk(&mut self, ctx: &Update, fall: i16) {
        let (s, c) = sin_cos(self.angles.y);
        let hit = self.mouse_sweep(ctx.stage, Vec3::new(-s * 8., 0., -c * 8.));
        if hit & WALL != 0 {
            self.step = 20;
        } else if hit & WATER != 0 {
            self.state = State::Water;
            self.step = 0;
        } else if hit & AIR != 0 {
            self.mouse_speed = 8.;
            self.bounce_velocity = 8.;
            self.step = fall;
        }
    }

    fn mouse_ground(&mut self, ctx: &mut Update) {
        let controlled = self.step == 1;
        self.motor(ctx, self.loop_group);
        if !controlled {
            self.motor(ctx, 3);
        }
        if self.mouse_contact(ctx) {
            return;
        }
        self.frames -= 1;
        if self.frames < 300 {
            if self.body.flags & 0x80000 == 0 && controlled {
                ctx.events.push(HitEvent::ItemEffect {
                    item: self.id,
                    kind: 0x70,
                });
            }
            self.body.flags |= 0x80000;
            self.loop_group = 2;
        }
        self.frames -= 1;
        if controlled {
            if self.frames < 0 {
                self.body.flags |= 0x10000;
                self.step = 10;
            } else if ctx.owner.actor.motion != 0x7b {
                self.step = 10;
            } else if ctx.owner.input.level != 0 {
                let requested = wrap(ctx.owner.move_direction - self.angles.y);
                let step = requested.clamp(-0.06981317, 0.06981317);
                self.angles.y = wrap(self.angles.y + step);
                self.mouse_walk(ctx, 5);
                self.motor(ctx, 3);
            }
        } else {
            if self.frames < 0 {
                ctx.events.push(HitEvent::Effect {
                    actor: self.id,
                    kind: 0x74,
                    position: self.body.position,
                    angles: Vec3::ZERO,
                });
                if ctx.sound_delay[0] == 0 {
                    ctx.events.push(self.sound_event(0x3e));
                    ctx.sound_delay[0] = 10;
                }
                self.step = 15;
            }
            self.mouse_walk(ctx, 12);
        }
        self.visible = true;
    }

    fn mouse_fall(&mut self, ctx: &mut Update) {
        let next = match self.step {
            5 => 1,
            12 => 10,
            _ => 16,
        };
        if next != 16 {
            self.motor(ctx, self.loop_group);
        }
        self.motor(ctx, 3);
        self.mouse_speed *= 0.9;
        self.bounce_velocity = (self.bounce_velocity + 0.2).min(20.);
        let (s, c) = sin_cos(self.angles.y);
        let movement = Vec3::new(
            -s * self.mouse_speed,
            self.bounce_velocity,
            -c * self.mouse_speed,
        );
        if self.mouse_contact(ctx) {
            return;
        }
        let hit = self.mouse_sweep(ctx.stage, movement);
        if hit & WATER != 0 {
            self.state = State::Water;
            self.step = 0;
        } else if hit & AIR == 0 {
            self.step = next;
        }
        self.visible = true;
    }

    fn mouse_attack(&mut self, ctx: &mut Update, flags: u32, radius: f32, damage: f32) {
        self.body.radius = radius;
        let id = ctx.combat.next_id();
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.body = Hit::None;
        o.strike.flags = flags;
        o.collision_flags |= 4;
        o.strike.damage = damage;
        o.strike.id = id;
    }

    fn mouse_sphere(&self, ctx: &mut Update) {
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 150.,
            };
        }
    }

    pub(super) fn mouse(&mut self, ctx: &mut Update) {
        match self.step {
            0 => {
                self.mouse_start(ctx);
                self.visible = true;
            }
            1 | 10 => self.mouse_ground(ctx),
            5 | 12 | 17 => self.mouse_fall(ctx),
            15 | 16 => {
                if self.step == 15 {
                    self.mouse_attack(ctx, 0x26051, 100., 15.);
                    self.travel = 0.;
                    self.step = 16;
                }
                self.motor(ctx, 3);
                if self.travel > 500. {
                    self.step = 20;
                } else {
                    self.travel += 8.;
                    self.mouse_walk(ctx, 17);
                    self.mouse_sphere(ctx);
                }
                self.visible = true;
            }
            20 => {
                self.body.flags |= 0x210000;
                self.blast(ctx, 0x75, self.body.position);
                self.frames = 10;
                self.body.flags |= 0x8000;
                self.mouse_attack(ctx, 0x10026051, 15., 50.);
                ctx.combat.object_mut(Some(self.id)).unwrap().attack_filter &= !2;
                self.step = 21;
            }
            21 => {
                self.frames -= 1;
                if self.frames < 0 {
                    self.body.flags |= 8;
                } else {
                    self.mouse_sphere(ctx);
                }
            }
            _ => (),
        }
    }
}

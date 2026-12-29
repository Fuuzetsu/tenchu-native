use super::{Hit, HitEvent, Item, Update, Vec3};
use crate::collision::{Query, Search};

impl Item {
    fn firework_strike(&mut self, ctx: &mut Update, flags: u32, damage: f32) {
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.body = Hit::None;
        o.strike.flags = flags;
        o.collision_flags |= 4;
        o.strike.damage = damage;
    }

    fn firework_sphere(&self, ctx: &mut Update, radius: f32) {
        // This callback tests the opposite result from smoke and mines.
        if !self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.rocket_position,
                radius,
            };
        }
    }

    pub(super) fn fireworks(&mut self, ctx: &mut Update) {
        self.visible = true;
        if self.step == 0 {
            self.effect_position = self.body.position;
            self.rocket_position = self.body.position - Vec3::Y * 60.;
            self.body.velocity = Vec3::NEG_Y * 40.;
            self.firework_distance = 0.;
            self.frames = 180;
            self.step = 1;
        }
        match self.step {
            1 => {
                self.frames -= 1;
                if self.frames < 0 {
                    ctx.particles
                        .launch(self.effect_position, ctx.random, ctx.timer);
                    ctx.events
                        .push(HitEvent::FireworkLaunch(self.effect_position));
                    ctx.combat.next_id();
                    self.firework_strike(ctx, 0x10023100, 40.);
                    ctx.events.push(HitEvent::Sound(self.id, 0x3f));
                    self.step = 2;
                }
            }
            2 => {
                let q = Query {
                    mask: 0x40000,
                    exclude: 0,
                    player: false,
                };
                if q.search(
                    &ctx.stage.groups,
                    self.rocket_position,
                    self.body.velocity,
                    Search::Line,
                )
                .line
                .is_some()
                {
                    self.step = 10;
                    self.frames = 10;
                } else {
                    self.rocket_position.y += self.body.velocity.y;
                    self.firework_distance += self.body.velocity.y.abs();
                    if self.firework_distance > 3000. {
                        self.step = 3;
                    }
                    self.firework_sphere(ctx, 60.);
                }
            }
            3 => {
                *ctx.fireworks_frames = 300;
                *ctx.fireworks_source = self.rocket_position;
                ctx.particles
                    .burst(self.rocket_position, ctx.random, ctx.timer);
                ctx.events
                    .push(HitEvent::FireworkBurst(self.rocket_position));
                self.remove(ctx.combat);
                ctx.events.push(HitEvent::Sound(self.id, 0x40));
                self.step = 20;
            }
            10 | 11 => {
                if self.step == 10 {
                    self.remove(ctx.combat);
                    self.firework_strike(ctx, 0x26111, 70.);
                    self.blast(ctx, 0x71, self.rocket_position);
                    ctx.events.push(HitEvent::Noise {
                        position: self.rocket_position,
                        range_squared: 6250000.,
                        kind: 2,
                        difficulty: 7,
                    });
                    self.step = 11;
                }
                self.firework_sphere(ctx, 100.);
                self.frames -= 1;
                if self.frames < 0 {
                    self.remove(ctx.combat);
                    self.step = 20;
                }
            }
            20 => {
                self.alpha -= 1.4;
                if self.alpha < 10. {
                    self.body.flags |= 8;
                }
                self.frames += 1;
                self.visible = self.frames % 4 != 0;
            }
            _ => (),
        }
    }
}

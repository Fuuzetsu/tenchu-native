use super::{DEEP_WATER, GROUND, Hit, HitEvent, Item, Stage, State, Update, Vec3};
use crate::{
    collision::{Query, Search},
    ground::Ground,
    items::physics::CEILING,
    math::{normalized, sin_cos, wrap},
    mission::ItemResponse,
    player::View,
};
use std::f32::consts::{FRAC_PI_4, FRAC_PI_6, PI, TAU};

impl Update<'_> {
    // Mode 3 copies the eye during NinguInit, then reads the camera again
    // when the movement procedure starts on the following field.
    pub(super) fn launch_target(&self) -> Option<Vec3> {
        if self.owner.actor.control_type != 0
            || !matches!(self.owner.camera_action, 0x22 | 0x25 | 0x26)
        {
            return None;
        }
        let view = View {
            eye: self.eye,
            target: self.camera_target,
            ..Default::default()
        };
        Some(sight_target(self.stage, view, 1000.))
    }
}

pub(crate) fn sight_target(stage: &Stage, view: View, distance: f32) -> Vec3 {
    sight_hit(stage, view, distance).0
}

pub(crate) fn sight_hit(stage: &Stage, view: View, mut distance: f32) -> (Vec3, Option<f32>) {
    let mut obstruction = None;
    let ground = Ground::new(stage);
    let step = normalized(view.target - view.eye) * ground.grid_size();
    let mut displacement = Vec3::ZERO;
    while distance > 0. {
        displacement += step;
        let p = view.target + displacement;
        distance -= ground.grid_size();
        if ground.height(p).y <= p.y {
            obstruction = Some(distance);
            break;
        }
    }
    let q = Query {
        mask: 0x60000,
        exclude: 0,
        player: false,
    };
    q.search(&stage.groups, view.target, displacement, Search::Line)
        .line
        .map_or((view.target + displacement, obstruction), |hit| {
            (hit.position, Some(hit.distance))
        })
}

pub(super) fn orientation(v: Vec3) -> Vec3 {
    Vec3::new(
        crate::math::atan2(v.y, (v.x * v.x + v.z * v.z).sqrt()),
        crate::math::atan2(-v.x, -v.z),
        0.,
    )
}

impl Item {
    pub(crate) fn respond(&mut self, response: ItemResponse) {
        match response {
            ItemResponse::ReturnSpikes => {
                self.state = State::RopeReturn;
                self.step = 0;
            }
            ItemResponse::Destroy => self.body.flags |= 8,
            ItemResponse::Burn => {
                self.state = State::Explosion;
                self.step = 0;
            }
            ItemResponse::Reflect(owner) | ItemResponse::Deflect(owner)
                if matches!(
                    self.code,
                    0x2768
                        ..=0x2772
                            | 0x2713
                            | 0x2717
                            | 0x271b
                            | 0x272f
                            | 0x2742
                            | 0x2747
                            | 0x274d
                            | 0x2765
                ) =>
            {
                self.owner = Some(owner);
                self.state = if matches!(self.code, 0x2742 | 0x2747 | 0x276e | 0x2772)
                    || matches!(response, ItemResponse::Reflect(_))
                {
                    if self.code == 0x272f {
                        State::Bound
                    } else {
                        State::Reflected
                    }
                } else {
                    State::Knocked
                };
                self.step = 0;
            }
            _ => (),
        }
    }

    pub(super) fn enemy_direction(&self, ctx: &Update) -> Option<(usize, Vec3)> {
        let c = &ctx.owner.actor;
        if c.control_type == 0 {
            return None;
        }
        self.limited_direction(ctx.owner, ctx.combat, PI / 3., PI / 90.)
    }

    pub(super) fn limited_direction(
        &self,
        owner: &super::Player,
        combat: &super::Combat,
        pitch_limit: f32,
        yaw_limit: f32,
    ) -> Option<(usize, Vec3)> {
        let target = owner.actor.target?;
        let pose = combat.poses.get(&target)?;
        let d = self.body.position - pose.bones[20].w_axis.truncate();
        let facing = owner.model.rotation.y;
        let yaw = wrap(crate::math::atan2(d.x, d.z) - facing).clamp(-yaw_limit, yaw_limit);
        let horizontal = (d.x * d.x + d.z * d.z).sqrt();
        let pitch = wrap(crate::math::atan2(-d.y, horizontal)).clamp(-pitch_limit, pitch_limit);
        // The retail matrix applies the two yaw rotations separately.
        let (pitch_sin, pitch_cos) = crate::math::trig::sin_cos(pitch);
        let (yaw_sin, yaw_cos) = crate::math::trig::sin_cos(yaw);
        let (facing_sin, facing_cos) = crate::math::trig::sin_cos(facing);
        let x = -yaw_sin * pitch_cos;
        let z = -yaw_cos * pitch_cos;
        Some((
            target,
            Vec3::new(
                facing_cos * x + facing_sin * z,
                pitch_sin,
                -facing_sin * x + facing_cos * z,
            ),
        ))
    }

    fn projectile_start(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        let star = self.code == 0x2713;
        self.body.radius = if star { 10. } else { 15. };
        if star {
            ctx.combat.next_id();
        } else {
            self.angles = ctx.owner.model.rotation;
        }
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.collision_flags |= 4;
        (o.strike.flags, o.strike.damage) = match self.code {
            0x2717 => (0x406000f, 1.),
            0x2770 => (0x406000f, 10.),
            0x2768 => (0x40204c0, 10.),
            0x2769 => (0x4020500, 0.),
            0x2713 if c.category == 3 => (0x402000c, 12.),
            _ => (0x402000c, 10.),
        };
        o.attack_filter |= 2;
        let p = self.body.position;
        self.aim_point = ctx.launch_target();
        let (target, dir) = if let Some(target) = self.aim_point {
            (target, normalized(target - p))
        } else {
            let dir = if let Some((_, dir)) = self.enemy_direction(ctx) {
                normalized(dir)
            } else if star {
                let (s, c) = sin_cos(ctx.owner.model.angles.y);
                normalized(Vec3::new(-s * 8., 1., -c * 8.))
            } else {
                normalized(super::flight::direction(ctx.owner.model.rotation.y))
            };
            (p + dir * 1000., dir)
        };
        self.body.normal = normalized(dir);
        let speed = if c.status & 0x40 != 0 { 36. } else { 24. };
        self.body.velocity = self.body.normal * speed;
        let steps = (target.y - p.y) / self.body.velocity.y;
        // The enemy variants preserve NaN from a level shot.
        self.travel = if matches!(self.code, 0x2768 | 0x2769 | 0x276b | 0x2770) && steps.is_nan() {
            steps
        } else {
            steps.min(75.)
        };
        if !matches!(self.code, 0x2768 | 0x2769) {
            ctx.events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x67,
            });
        }
        self.body.flags |= 0x200;
        self.arc_phase = 0.;
        self.drift = -0.8;
        self.speed_scale = 1.;
        self.spin = 0.;
        if star {
            ctx.events.push(self.sound_event(0x33));
        }
        self.step = 1;
    }

    fn flight_endpoint(&mut self, ctx: &Update) -> Vec3 {
        let mut drift = 0.;
        if self.step == 1 {
            self.arc_phase += TAU / self.travel;
            if self.arc_phase < PI {
                self.arc_phase = wrap(self.arc_phase);
                drift += sin_cos(self.arc_phase).0 * 0.4;
            } else {
                self.step = 2;
            }
        }
        if self.code == 0x2713 || self.step == 2 {
            self.drift += if self.code == 0x2713 { 0.06 } else { 0.1 };
            self.speed_scale = (self.speed_scale - 0.00005).max(0.);
            drift += self.drift;
            self.body.velocity *= self.speed_scale;
        }
        self.projectile_movement(ctx, drift)
    }

    pub(super) fn projectile_movement(&mut self, ctx: &Update, drift: f32) -> Vec3 {
        let mut movement = self.body.velocity;
        if self.body.flags & 0x100 != 0 || self.state == State::Reflected {
            movement.y = (movement.y + drift).min(45.);
        } else {
            let origin = ctx.owner.actor.position;
            let p = &mut self.body.position;
            movement.x = (p.x + movement.x) - origin.x;
            movement.z = (p.z + movement.z) - origin.z;
            p.x = origin.x;
            p.z = origin.z;
            self.body.flags |= 0x100;
        }
        movement
    }

    pub(super) fn projectile_hit(&mut self, stage: &Stage, movement: Vec3) {
        let velocity = self.body.velocity;
        self.body.velocity = movement;
        let hit = self.body.sweep(stage);
        self.body.velocity = velocity;
        if hit == 0 {
            return;
        }
        self.step = 0;
        if hit & GROUND != 0 {
            if hit & DEEP_WATER != 0 {
                self.state = State::Water;
            } else {
                self.state = State::Stay;
                self.body.velocity.y -= 10.;
            }
        } else {
            if hit & CEILING != 0 {
                self.body.velocity.y = 0.;
            }
            self.state = State::Bound;
        }
    }

    pub(super) fn shuriken_effect(&mut self, ctx: &mut Update, kind: u16) {
        if self.body.flags & 0x80000 == 0 {
            self.body.flags |= 0x80000;
            let position = self.body.position;
            ctx.spark(self, kind, position);
            ctx.events.push(HitEvent::Noise {
                position,
                range_squared: 1000000.,
                kind: 2,
                difficulty: 7,
            });
        }
    }

    fn shuriken_fall(&mut self, ctx: &mut Update) {
        if self.state == State::Bound {
            self.shuriken_effect(ctx, 0x68);
            self.body.velocity = self.body.normal * 2.;
            self.allow_owner(ctx);
        } else {
            self.body.velocity = normalized(-self.body.velocity.with_y(0.)) * 2.;
            self.body.flags &= !0x200;
        }
        self.body.velocity.y = 12.;
        self.angles = orientation(self.body.velocity);
        self.step = 1;
    }

    pub(super) fn dart_advance(&mut self, ctx: &mut Update, movement: Vec3) {
        let hit = super::spread::dart_sweep(
            ctx.stage,
            &mut self.body.position,
            self.body.radius,
            movement,
        );
        if hit == 0 {
            if self.code == 0x2747 && self.state == State::Release {
                if self.hit_phase(ctx) {
                    ctx.combat.object_mut(Some(self.id)).unwrap().body = Hit::Sphere {
                        center: self.body.position,
                        radius: 20.,
                    };
                }
            } else {
                ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                    center: self.body.position,
                    radius: if self.code == 0x276f && self.state == State::Release {
                        30.
                    } else {
                        15.
                    },
                };
            }
        } else {
            self.state = if hit == 2 {
                State::Water
            } else if matches!(self.code, 0x2768 | 0x2769 | 0x276b | 0x2770)
                && self.state == State::Release
            {
                State::Stay
            } else {
                State::Bound
            };
            self.step = 0;
        }
        self.visible = self.code != 0x276f;
    }

    pub(super) fn projectile(&mut self, ctx: &mut Update) {
        let flying = matches!(self.state, State::Release | State::Reflected);
        let radius = if self.state == State::Release {
            5.
        } else {
            20.
        };
        if self.step == 0 {
            match self.state {
                State::Release => self.projectile_start(ctx),
                State::Reflected => {
                    self.body.velocity.x *= -1.;
                    self.body.velocity.z *= -1.;
                    self.step = 1;
                }
                _ => self.shuriken_fall(ctx),
            }
        }
        let movement = if flying {
            self.flight_endpoint(ctx)
        } else {
            self.body.velocity
        };
        if self.code != 0x2713 {
            if matches!(self.code, 0x2768 | 0x2769) && self.state == State::Release {
                self.angles.y = wrap(self.angles.y - PI / 8.);
            }
            self.dart_advance(ctx, movement);
            return;
        }
        self.projectile_hit(ctx.stage, movement);
        self.moving_shadow = true;
        if flying {
            self.angles = orientation(self.body.velocity);
            self.angles.z = -FRAC_PI_4;
            self.spin = wrap(self.spin + FRAC_PI_6);
        }
        self.visible = true;
        ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
            center: self.body.position,
            radius,
        };
    }

    pub(super) fn shuriken_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.radius = 5.;
            self.drop_set(ctx);
            self.enter(ctx.combat);
            self.body.flags |= 0x200000;
            self.angles = Vec3::ZERO;
            self.step = 1;
        }
        self.support_broke(ctx, State::Falling);
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().body = Hit::Cylinder {
                center: self.body.position,
                offset: Vec3::ZERO,
                radius: 20.,
                height: -10.,
            };
        }
        self.visible = true;
    }
}

use super::{HitEvent, Item, Manager, State, Update, Vec3, projectile::orientation};
use crate::math::sin_cos;

fn straight(yaw: f32, speed: f32) -> Vec3 {
    let (s, c) = sin_cos(yaw);
    Vec3::new(-speed * s, 0., -speed * c)
}

impl Item {
    fn bolt_start(&mut self, ctx: &mut Update, upper: bool) {
        ctx.combat.next_id();
        self.body.radius = 20.;
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.strike.flags = if upper {
            0x402800b
        } else if ctx.bs04_alive {
            0x402000b
        } else {
            0x406000b
        };
        o.strike.damage = 5.;
        o.collision_flags |= 4;
        o.attack_filter |= 2;
        self.step = 1;
        if upper {
            if self.child_index == 0 {
                self.body.velocity = Vec3::Y * -20.;
                self.frames = 60;
            } else {
                self.body.velocity = Vec3::Y * 20.;
                self.step = 3;
            }
        } else {
            if self.code != 0x276c {
                o.strike.id = self.blade.shared_id;
            }
            let owner = &ctx.owner.actor;
            self.body.velocity = if self.mode != 6
                && let Some((_, dir)) = self.enemy_direction(ctx)
            {
                dir * if owner.status & 0x40 != 0 { 30. } else { 20. }
            } else {
                straight(ctx.owner.model.rotation.y, 20.)
            };
        }
        self.angles = orientation(self.body.velocity);
        ctx.events.push(HitEvent::ItemEffect {
            item: self.id,
            kind: 0xa9,
        });
    }

    pub(super) fn bolt(&mut self, ctx: &mut Update) {
        self.visible = true;
        let upper = self.code == 0x276d && self.state == State::Release;
        if self.step == 0 {
            if matches!(self.state, State::Reflected | State::Knocked) {
                if self.code == 0x276d && self.state == State::Reflected {
                    self.body.velocity = straight(ctx.owner.model.rotation.y, 8.);
                } else {
                    self.body.velocity.x *= -1.;
                    self.body.velocity.z *= -1.;
                }
                self.angles = orientation(self.body.velocity);
                self.step = 1;
            } else {
                self.bolt_start(ctx, upper);
            }
        } else if !upper {
            self.advance_round(ctx, 0.9998, 0.02);
        } else if self.step == 1 {
            self.frames -= 1;
            if self.frames > 0 {
                self.body.position += self.body.velocity;
            } else {
                self.body.velocity = Vec3::Y * 20.;
                // BowGunComesDown reads the current player after the ascent.
                // In co-op this is the hero the shooter is pursuing now.
                let (position, yaw, target) = if let Some(p) = &ctx.combat.players[1]
                    && ctx.owner.actor.target == Some(p.id)
                    && let Some(pose) = ctx.combat.poses.get(&p.id)
                {
                    (p.stage_position, pose.object_yaw, Some(p.id))
                } else {
                    let (position, yaw) = ctx.primary;
                    let target = ctx.combat.players[0].as_ref().map(|p| p.id);
                    (position, yaw, target)
                };
                self.body.position = position + straight(yaw, 20.);
                self.body.position.y -= 900.;
                self.child_index = 0;
                ctx.events.push(HitEvent::Communication {
                    sender: ctx.owner.actor.id,
                    target,
                    kind: 6,
                    frames: 20,
                });
                self.step = 2;
            }
        } else if self.step == 3 {
            self.advance_round(ctx, 1., 0.);
        }
    }
}

impl Manager {
    pub(super) fn add_bolt(&mut self, index: usize) {
        let parent = &self.items[index];
        let position = parent.body.position;
        let angles = parent.angles;
        let Ok(id) = self.allocate(parent.owner, 0x276d) else {
            return;
        };
        let parent = &mut self.items[index];
        parent.child_index += 1;
        let n = parent.child_index;
        if n >= 4 {
            parent.step = 3;
        }
        let offset = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X][n as usize - 1];
        let child = self.item_mut(id).unwrap();
        child.mode = 15;
        child.attached_bone = 7;
        child.child_index = n;
        child.angles = angles;
        child.body.position = position + offset * 60.;
    }
}

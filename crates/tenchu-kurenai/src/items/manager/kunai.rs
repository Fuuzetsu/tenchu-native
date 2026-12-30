use super::{Hit, Item, Result, State, Update, Vec3, projectile};
use crate::{
    math::{normalized, wrap},
    motion::{orientation, product, transform},
};
use glam::Mat4;
use std::f32::consts::FRAC_PI_3;

impl Item {
    pub(super) fn explosive_kunai(&mut self, ctx: &mut Update) -> Result<()> {
        if self.step == 0 {
            if self.state == State::Release {
                self.body.flags |= 0x200;
                self.body.radius = 15.;
                self.enter(ctx.combat);
                let o = ctx.combat.object_mut(Some(self.id)).unwrap();
                o.attack_filter |= 2;
                o.strike.flags = 0x4026051;
                o.strike.damage = 10.;
                o.strike.id = self.blade.shared_id;
                o.collision_flags |= 4;
                let owner = &ctx.owner.actor;
                // BakuretuKunaiMove reads attackTarget's model directly.
                // The death action can unlink its collision pose mid-jump.
                let target = owner
                    .target
                    .ok_or("Missing Kurenai explosive kunai target")?;
                let hip = ctx
                    .hero_hips
                    .iter()
                    .flatten()
                    .find_map(|&(id, hip)| (id == target).then_some(hip))
                    .or_else(|| {
                        ctx.combat
                            .poses
                            .get(&target)
                            .map(|p| p.bones[1].w_axis.truncate())
                    })
                    .ok_or("Missing Kurenai explosive kunai target pose")?;
                let aim = hip - self.body.position;
                let pitch = wrap(crate::math::atan2(
                    aim.y,
                    (aim.x * aim.x + aim.z * aim.z).sqrt(),
                ))
                .clamp(0.698_131_7, FRAC_PI_3);
                let rotation = product(
                    Mat4::from_rotation_y(owner.rotation.y),
                    orientation(Vec3::new(pitch, self.angles.y, 0.), Vec3::ZERO),
                );
                self.direction = transform(rotation, Vec3::NEG_Z.extend(0.)).truncate();
                self.speed = 24.;
                self.body.velocity = self.direction * self.speed;
            } else {
                let reverse = normalized(-self.body.velocity.with_y(0.));
                self.speed *= 0.6;
                self.body.velocity = (reverse * self.speed).with_y(0.2 * self.speed);
                self.body.flags &= !0x200;
            }
            self.angles = projectile::orientation(self.body.velocity);
            self.step = 1;
        }
        self.dart_advance(ctx, self.body.velocity);
        Ok(())
    }

    pub(super) fn kunai_blast(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.radius = 10.;
            self.frames = 22;
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.body = Hit::None;
            o.collision_flags |= 4;
            self.blast(ctx, 0x73, self.body.position);
            self.step = 1;
        } else {
            self.frames -= 1;
            if self.frames < 0 {
                self.body.flags |= 8;
                return;
            }
        }
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 60.,
            };
        }
    }
}

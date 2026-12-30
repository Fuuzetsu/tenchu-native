use super::{Combat, Hit, HitEvent, Item, State, Update, Vec3};
use crate::math::wrap;
use std::f32::consts::{FRAC_PI_2, PI};

impl Item {
    pub(crate) fn attach_enemy_shot(
        &mut self,
        target: usize,
        combat: &mut Combat,
        events: &mut Vec<HitEvent>,
    ) {
        self.step = 0;
        self.hit_target = Some(target);
        self.attached_bone = 11;
        self.body.flags |= 0x1800;
        if self.code == 0x2769 {
            events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x70,
            });
            self.state = State::Mask;
            self.mask_offset();
            self.frames = 240;
        } else {
            self.state = State::Top;
        }
        self.remove(combat);
    }

    fn mask_offset(&mut self) {
        self.local_position = Vec3::new(0., -7., -8.);
        self.body.position = self.local_position;
        self.angles = Vec3::new(-FRAC_PI_2, PI, 0.);
    }

    pub(crate) fn attach_grab_mask(&mut self, target: usize) {
        self.state = State::MaskGrab;
        self.step = 0;
        self.body.flags |= 0x1800;
        self.hit_target = Some(target);
        self.attached_bone = 11;
        self.mask_offset();
        self.user_action = 0x45;
    }

    pub(super) fn mask(&mut self, ctx: &mut Update) {
        if ctx.combat.damage_owner(self.hit_target).is_none_or(|t| {
            t.action_flags2 & super::attachment::END_HOST != 0
                || self.state == State::MaskGrab && t.action != self.user_action
        }) {
            self.body.flags |= 8;
            return;
        }
        if self.state == State::MaskGrab {
            self.visible = true;
            return;
        }
        self.frames -= 1;
        if self.frames < 0 {
            if let Some(pose) = self.hit_target.and_then(|id| ctx.combat.poses.get(&id)) {
                self.body.position = pose.bones[self.attached_bone].w_axis.truncate();
            }
            self.state = State::MaskFire;
            self.step = 0;
            return;
        }
        ctx.events.push(HitEvent::LoopSound {
            item: self.id,
            position: self.body.position,
            channel: 1,
        });
        self.visible = true;
    }

    pub(super) fn mask_fire(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.radius = 10.;
            let id = ctx.combat.next_id();
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.strike.id = id;
            }
            self.frames = 22;
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.radius = 10.;
            o.body = Hit::None;
            o.strike.flags = 0x10026051;
            o.collision_flags |= 4;
            o.strike.damage = 40.;
            o.attack_filter |= 2;
            self.blast(ctx, 0x73, self.body.position);
            self.step = 1;
        } else {
            let left = self.frames;
            self.frames -= 1;
            if left <= 0 {
                self.body.flags |= 8;
                return;
            }
        }
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 120.,
            };
        }
    }

    pub(super) fn top(&mut self, ctx: &mut Update) {
        let Some(t) = ctx.combat.damage_owner(self.hit_target) else {
            self.body.flags |= 8;
            return;
        };
        if t.action_flags2 & 0x200000000 != 0 || t.action != 0x6a {
            self.state = State::Drop;
            self.step = 0;
            self.drop_facing = if t.action_flags2 & 0x200000000 != 0 {
                t.yaw
            } else {
                let yaw = if self.owner == Some(ctx.owner.actor.id) {
                    ctx.owner.model.rotation.y
                } else {
                    self.drop_facing
                };
                wrap(yaw + 1.8849558 * (1. + ctx.fraction()))
            };
            self.bounce_count = 0;
            self.body.flags &= !0x1000;
            return;
        }
        if let Some(pose) = ctx.combat.poses.get(&t.id) {
            self.body.position = crate::motion::transform(
                crate::motion::Model::mount_axes(
                    pose.bones[self.attached_bone],
                    self.attached_bone,
                ),
                glam::Vec4::new(0., -17., 0., 1.),
            )
            .truncate();
        }
        self.angles.y = wrap(FRAC_PI_2 + self.angles.y);
        self.visible = true;
        self.request_loop(ctx);
        ctx.events.push(HitEvent::LoopSound {
            item: self.id,
            position: self.body.position,
            channel: 0,
        });
    }
}

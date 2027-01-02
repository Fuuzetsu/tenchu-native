use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateVolley(&self, task: i32) {
        let mut shot: i32 = 0;
        let mut i: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut jitter: f32 = 0.0f32;
        let mut rotation: i32 = 0;
        let mut count: f32 = 0.0f32;
        let launcher: i32 = task;
        let owner: i32 = self.i32(((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        if (((self.i16((launcher + field::HeldObject_volley) + field::HeldObject_action_38)
            as i32)
            != self.i32(owner + field::Actor_action))
            || ((self.u32(data::stageExitFlags) & 1) != 0))
            || (self.i8(data::stopMapTraps) != 0)
        {
            self.releaseItem(launcher);
            return;
        }
        match self.i16(launcher + field::HeldObject_step) as i32 {
            0 => {
                self.put_i32(
                    ((launcher + field::HeldObject_volley) + field::HeldObject_shots)
                        + (self.i16(
                            (launcher + field::HeldObject_volley) + field::HeldObject_loaded_36,
                        ) as i32)
                            * 4,
                    self.createHeldObject(
                        self.i32(((launcher + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                        self.i16((launcher + field::HeldObject_hit) + field::Hitbox_id) as i32,
                        0,
                        ((if (self.i16((launcher + field::HeldObject_hit) + field::Hitbox_id)
                            as i32)
                            == 0x2780
                        {
                            5
                        } else {
                            7
                        }) as i16) as i32,
                        self.i16(
                            (launcher + field::HeldObject_volley) + field::HeldObject_action_38,
                        ),
                    ),
                );
                self.put_i16(
                    self.i32(
                        ((launcher + field::HeldObject_volley) + field::HeldObject_shots)
                            + (self.i16(
                                (launcher + field::HeldObject_volley) + field::HeldObject_loaded_36,
                            ) as i32)
                                * 4,
                    ) + field::HeldObject_shotIndex,
                    self.i16((launcher + field::HeldObject_volley) + field::HeldObject_loaded_36),
                );
                if ({
                    let place = (launcher + field::HeldObject_volley) + field::HeldObject_loaded_36;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_add(1));
                    changed
                } as i32)
                    >= (self.i16((launcher + field::HeldObject_volley) + field::HeldObject_count_46)
                        as i32)
                {
                    self.put_i16(
                        launcher + field::HeldObject_step,
                        self.i16(launcher + field::HeldObject_step).wrapping_add(1),
                    );
                }
            }
            1 => {
                if (self.u32(launcher + field::HeldObject_flags) & 0x4000) != 0 {
                    i = 0;
                    'cycle2: while i
                        < (self.i16(
                            (launcher + field::HeldObject_volley) + field::HeldObject_loaded_36,
                        ) as i32)
                    {
                        shot = self.i32(
                            ((launcher + field::HeldObject_volley) + field::HeldObject_shots)
                                + i * 4,
                        );
                        self.throwHeldItem(shot);
                        rotation = (shot + field::HeldObject_hit) + field::Hitbox_rotation;
                        self.storeVector(rotation, owner + field::Actor_collisionRotation);
                        self.put_f32(
                            ((shot + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y,
                            0.0f32,
                        );
                        count = self
                            .i16((launcher + field::HeldObject_volley) + field::HeldObject_count_46)
                            as f32;
                        yaw = self.f32(
                            (launcher + field::HeldObject_volley) + field::HeldObject_spread_40,
                        ) - (((i as f32)
                            * (self.f32(
                                (launcher + field::HeldObject_volley) + field::HeldObject_spread_40,
                            ) / (count * 0.5f32)))
                            + (self.f32(
                                (launcher + field::HeldObject_volley) + field::HeldObject_spread_40,
                            ) / count));
                        jitter = (3.1415927410125732f32 * self.randomFraction()) / 90.0f32;
                        if i >= 4 {
                            jitter = -jitter;
                        }
                        yaw = yaw + jitter;
                        {
                            let place = ((shot + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + yaw);
                        };
                        self.put_f32(
                            shot + field::HeldObject_turnPerFrame,
                            -yaw / (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                ((self.i16(
                                    (launcher + field::HeldObject_volley)
                                        + field::HeldObject_frames,
                                ) as i32) as f32)
                                    * (50.0f32 / 60.0f32)
                            } else {
                                (self.i16(
                                    (launcher + field::HeldObject_volley)
                                        + field::HeldObject_frames,
                                ) as i32) as f32
                            }),
                        );
                        self.setItemRotation(
                            shot + field::HeldObject_model,
                            (shot + field::HeldObject_hit) + field::Hitbox_rotation,
                            shot,
                        );
                        self.put_i16(
                            shot + field::HeldObject_evenShot,
                            (((i % 2) == 0) as i32) as i16,
                        );
                        self.put_i16(
                            shot + field::HeldObject_volleySerial,
                            self.u16((launcher + field::HeldObject_hit) + field::Hitbox_serial)
                                as i16,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.releaseItem(launcher);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn createVolley(
        &self,
        actor: i32,
        action: i16,
        id: i32,
        spread: f32,
        frames: i32,
        count: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut launcher: i32 = 0;
        let mut i: i32 = 0;
        let origin = locals.at(0);
        self.defaultVector(origin);
        launcher = self.allocateItem(data::updateVolley, data::updateVolley, 2);
        if launcher != 0 {
            self.zeroVector(origin);
            self.initHitbox(
                launcher + field::HeldObject_hit,
                origin,
                origin,
                10.0f32,
                -10.0f32,
                (id as i16) as i32,
                actor,
            );
            self.put_i32(launcher + field::HeldObject_update, 0);
            self.put_i32(launcher + field::HeldObject_afterUpdate, 0);
            self.put_i16(launcher + field::HeldObject_step, 0);
            self.put_i8(launcher + field::HeldObject_mode, 0);
            self.put_i8(launcher + field::HeldObject_lineMode, 0);
            self.put_i16(
                (launcher + field::HeldObject_volley) + field::HeldObject_action_38,
                action,
            );
            i = 0;
            'cycle1: while i < 8 {
                self.put_i32(
                    ((launcher + field::HeldObject_volley) + field::HeldObject_shots) + i * 4,
                    0,
                );
                i = i.wrapping_add(1);
            }
            self.put_i32(
                (launcher + field::HeldObject_volley) + field::HeldObject_reserved270,
                0,
            );
            self.put_i16(
                (launcher + field::HeldObject_volley) + field::HeldObject_loaded_36,
                0,
            );
            self.put_f32(
                (launcher + field::HeldObject_volley) + field::HeldObject_spread_40,
                spread,
            );
            self.put_i16(
                (launcher + field::HeldObject_volley) + field::HeldObject_frames,
                frames as i16,
            );
            self.put_i16(
                (launcher + field::HeldObject_volley) + field::HeldObject_count_46,
                count as i16,
            );
            self.advanceHitSerial(launcher);
        }
        launcher
    }
    pub(crate) fn startVolley10050(&self, actor: i32, action: i16) -> i32 {
        self.createVolley(actor, action, 0x2742, 3.1415927410125732f32 / 3.0f32, 26, 8)
    }
    pub(crate) fn startVolley10098(&self, actor: i32, action: i16) -> i32 {
        self.createVolley(actor, action, 0x2772, 3.1415927410125732f32 / 2.0f32, 20, 8)
    }
    pub(crate) fn startVolley10112(&self, actor: i32, action: i16) -> i32 {
        self.createVolley(actor, action, 0x2780, 3.1415927410125732f32 / 6.0f32, 20, 3)
    }
}

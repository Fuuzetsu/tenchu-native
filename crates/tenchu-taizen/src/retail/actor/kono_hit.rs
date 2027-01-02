use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupKonoHit(&self, task: i32) -> i32 {
        let area: i32 = task;
        if self.i16(area + field::KonoHit_registered) != 0 {
            self.unregisterHitbox(area + field::KonoHit_hit);
        }
        self.endTask(task);
        1
    }
    pub(crate) fn updateKonoHit(&self, task: i32) {
        let area: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || (({
                let place = area + field::KonoHit_timer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                < 0)
        {
            if self.i16(area + field::KonoHit_registered) != 0 {
                self.unregisterHitbox(area + field::KonoHit_hit);
            }
            self.endTask(task);
            return;
        } else {
            self.setHitVolume(
                area + field::KonoHit_hit,
                ((area + field::KonoHit_hit) + 80) + field::Hitbox_position,
                50.0f32,
                -180.0f32,
                0,
            );
        }
    }
    pub(crate) fn spawnKonoHit(&self, actor: i32, position: i32, frames: i16) {
        let area: i32 = self.createTask(
            data::updateKonoHit,
            0x4e20,
            288,
            0,
            17,
            data::konoHitName,
            data::cleanupKonoHit,
            data::cleanupKonoHit,
            0,
        );
        if area != 0 {
            self.initHitbox(
                area + field::KonoHit_hit,
                position,
                actor + field::Actor_collisionRotation,
                50.0f32,
                -180.0f32,
                0x2789,
                actor,
            );
            self.put_u8((area + field::KonoHit_hit) + field::Hitbox_type, 2);
            self.put_u32((area + field::KonoHit_hit) + field::Hitbox_flags, 0x22540);
            self.put_f32(
                (area + field::KonoHit_hit) + field::Hitbox_attackPower,
                0.0f32,
            );
            self.put_i16((area + field::KonoHit_hit) + field::Hitbox_guardDamage, 0);
            self.put_i16(
                area + field::KonoHit_registered,
                self.registerHitbox(area + field::KonoHit_hit) as i16,
            );
            self.put_i16(area + field::KonoHit_timer, frames);
            self.put_i16(area + field::KonoHit_step, 0);
            self.advanceHitSerial(area);
        }
    }
    pub(crate) fn concealPoint(&self, actor: i32, position: i32) {
        let point: i32 = position;
        self.storeVector(point, actor + field::Actor_position);
        {
            let place = position + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (100.0f32
                        * self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        {
            let place = position + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    - (100.0f32
                        * self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
    }
    pub(crate) fn concealWithKonoHit(&self, actor: i32) {
        let locals = self.locals(32);
        let direction = locals.at(0);
        let position = locals.at(16);
        self.memset(direction, 0, 16);
        self.put_f32(direction + 0, 0.0f32);
        self.put_f32(direction + 4, -1.0f32);
        self.put_f32(direction + 8, 0.0f32);
        self.put_f32(direction + 12, 0.0f32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(actor, 230, 2);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 4) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 512);
                        };
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !4) as i8);
                        };
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        self.actorEffectCue(4, 10);
                        self.concealPoint(actor, position);
                        self.createEffect(96, position, direction, actor, 0);
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                        };
                    }
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_state;
                            self.put_u32(place, self.u32(place) | 0x20000);
                        };
                        {
                            let place = actor + field::Actor_modifiers;
                            self.put_u16(place, ((self.u16(place) as i32) | 16) as u16);
                        };
                        self.put_i16(
                            actor + field::Actor_concealTimer,
                            ((self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength)
                                as i32)
                                + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    100
                                } else {
                                    120
                                })) as i16,
                        );
                        self.concealPoint(actor, position);
                        self.spawnKonoHit(
                            actor,
                            position,
                            self.i16(actor + field::Actor_concealTimer),
                        );
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(place, ((self.i8(place) as i32) & !2) as i8);
                        };
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 231, 0);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}

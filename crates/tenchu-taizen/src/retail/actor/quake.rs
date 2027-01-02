use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn randomXYZ(&self, out: i32) {
        self.write3(out, glam::Vec3::from_array(self.random_lanes()));
    }
    pub(crate) fn shakeCameraAt(
        &self,
        mut strength: f32,
        decay: f32,
        angle: f32,
        position: i32,
        horizontalChance: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let random = locals.at(0);
        let mut distance: f32 = 0.0f32;
        let mut scaled: f32 = 0.0f32;
        self.randomXYZ(random);
        if (self.i32(data::mapView) == (data::actorViews + 3472))
            || ({
                distance =
                    self.squareRoot(self.distanceSquaredXYZ(
                        self.i32(data::mapView) + field::ActorView_eye,
                        position,
                    ));
                distance
            } > (250.0f32 * strength))
        {
            return 0;
        }
        if !(self.i32(data::quake) != 0) {
            self.put_i32(
                data::quake,
                self.createTask(
                    data::updateQuake,
                    0x2ee0,
                    100,
                    0,
                    2,
                    data::quakeName,
                    data::endQuake,
                    data::endQuake,
                    0,
                ),
            );
        }
        distance = distance - (100.0f32 * strength);
        if distance > 0.0f32 {
            scaled = ((150.0f32 - distance) / 150.0f32) * strength;
            strength = scaled;
        }
        self.put_f32(self.i32(data::quake) + field::Quake_strength, strength);
        self.put_i32(
            self.i32(data::quake) + field::Quake_axis,
            if horizontalChance > 50 {
                data::screenCenterX
            } else {
                data::screenCenterY
            },
        );
        self.put_f32(self.i32(data::quake) + field::Quake_divisor, 1.0f32);
        self.put_f32(self.i32(data::quake) + field::Quake_decay, decay);
        self.put_i32(
            self.i32(data::quake) + field::Quake_horizontalChance,
            horizontalChance,
        );
        self.put_f32(
            self.i32(data::quake) + field::Quake_angle,
            3.1415927410125732f32 * (angle / 180.0f32),
        );
        self.put_f32(
            self.i32(data::quake) + field::Quake_kick,
            if self.f32(random + field::Vec4_x) > 0.5f32 {
                -self.f32(self.i32(data::quake) + field::Quake_angle)
            } else {
                self.f32(self.i32(data::quake) + field::Quake_angle)
            },
        );
        self.put_i8(self.i32(data::quake) + field::Quake_phase, 0);
        self.put_i8(
            self.i32(data::quake) + field::Quake_kickTimer,
            (((4.0f32 * self.f32(random + field::Vec4_y)) as i32) + 4) as i8,
        );
        self.i32(data::quake) + field::Quake_task
    }
    pub(crate) fn updateQuake(&self, task: i32) {
        let locals = self.locals(16);
        let mut q: i32 = 0;
        let random = locals.at(0);
        q = task;
        self.randomXYZ(random);
        self.put_f32(
            data::screenCenterX,
            self.put_f32(data::screenCenterY, 2048.0f32),
        );
        {
            let place = self.i32(q + field::Quake_axis);
            self.put_f32(
                place,
                self.f32(place)
                    + ((if ((self.i8(q + field::Quake_phase) as i32) & 2) != 0 {
                        -self.f32(q + field::Quake_strength)
                    } else {
                        self.f32(q + field::Quake_strength)
                    }) / self.f32(q + field::Quake_divisor)),
            );
        };
        self.put_i8(
            q + field::Quake_phase,
            self.i8(q + field::Quake_phase).wrapping_add(1),
        );
        {
            let place = q + field::Quake_phase;
            self.put_i8(place, ((self.i8(place) as i32) & 3) as i8);
        };
        if (self.i8(q + field::Quake_phase) as i32) == 0 {
            if {
                let place = q + field::Quake_divisor;
                let changed =
                    self.put_f32(place, self.f32(place) + self.f32(q + field::Quake_decay));
                changed
            } > self.f32(q + field::Quake_strength)
            {
                self.endQuake(task);
                return;
            }
            self.put_i32(
                q + field::Quake_axis,
                if ((100.0f32 * self.f32(random + field::Vec4_x)) as i32)
                    < self.i32(q + field::Quake_horizontalChance)
                {
                    data::screenCenterX
                } else {
                    data::screenCenterY
                },
            );
        }
        if (self.i8(q + field::Quake_kickTimer) as i32) < 0 {
            self.put_f32(
                q + field::Quake_kick,
                (if self.f32(random + field::Vec4_y) > 0.5f32 {
                    -self.f32(q + field::Quake_angle)
                } else {
                    self.f32(q + field::Quake_angle)
                }) / self.f32(q + field::Quake_divisor),
            );
            self.put_i8(
                q + field::Quake_kickTimer,
                (((4.0f32 * self.f32(random + field::Vec4_z)) as i32) + 4) as i8,
            );
        }
        self.put_f32(
            self.i32(data::mapView) + field::ActorView_shakeAngle,
            if ((self.i8(q + field::Quake_kickTimer) as i32) & 254) != 0 {
                0.0f32
            } else {
                self.f32(q + field::Quake_kick)
            },
        );
        self.put_i8(
            q + field::Quake_kickTimer,
            self.i8(q + field::Quake_kickTimer).wrapping_sub(1),
        );
    }
    pub(crate) fn endQuake(&self, task: i32) -> i32 {
        self.put_f32(
            data::screenCenterX,
            self.put_f32(data::screenCenterY, 2048.0f32),
        );
        self.put_f32(
            self.i32(data::mapView) + field::ActorView_shakeAngle,
            0.0f32,
        );
        self.endTask(task);
        self.put_i32(data::quake, 0);
        1
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawAttachedLine(&self, item: i32) {
        let locals = self.locals(128);
        let point = locals.at(0);
        let delta = locals.at(16);
        let direction = locals.at(32);
        let step = locals.at(48);
        let axes = locals.at(64);
        let mut i: i32 = 0;
        let mut steps: i32 = 0;
        let mut reset: i32 = 0;
        let mut repeats: i32 = 0;
        let mut count: i32 = 0;
        let mut vertices: i32 = 0;
        let mut color: u32 = 0;
        let mut out: i32 = 0;
        let mut dst: i32 = 0;
        let mut speed: f32 = 0.0f32;
        let mut start: i32 = 0;
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.defaultVector(point);
        self.defaultVector(delta);
        self.defaultVector(direction);
        self.defaultVector(step);
        self.jointPosition(
            point,
            self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                + field::Actor_model,
            9,
        );
        dst = (item + 592) + field::HeldObject_hookOrigin;
        self.storeVector(dst, point);
        out = delta;
        dst = ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
        self.subtractXYZ(out, dst, point);
        self.put_f32(direction + field::Vec4_w, 0.0f32);
        dst = direction;
        self.normalizeXYZ(dst, delta);
        self.put_f32(step + field::Vec4_w, 0.0f32);
        speed = self.f32(item + field::HeldObject_speed);
        dst = step;
        self.scaleXYZ(dst, speed, direction);
        if 0.0f32 != self.f32(step + field::Vec4_y) {
            steps = ((self.f32(delta + field::Vec4_y) / self.f32(step + field::Vec4_y)) as i32) + 1;
        } else if 0.0f32 != self.f32(step + field::Vec4_x) {
            steps = ((self.f32(delta + field::Vec4_x) / self.f32(step + field::Vec4_x)) as i32) + 1;
        } else if 0.0f32 != self.f32(step + field::Vec4_z) {
            steps = ((self.f32(delta + field::Vec4_z) / self.f32(step + field::Vec4_z)) as i32) + 1;
        } else {
            steps = 0
        }
        if !(steps != 0) {
            return;
        }
        reset = 0;
        repeats = 0;
        'cycle1: loop {
            self.setDepthMode(1, 0);
            self.setBlendMode(1);
            vertices = self.colorVertices();
            count = 0;
            i = 0;
            'cycle2: while i <= steps {
                self.put_f32(point + field::Vec4_w, 1.0f32);
                if (i % 2) != 0 {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(point + field::Vec4_x),
                        self.f32(point + field::Vec4_y),
                        self.f32(point + field::Vec4_z),
                        color,
                    );
                } else {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(point + field::Vec4_x),
                        self.f32(point + field::Vec4_y),
                        self.f32(point + field::Vec4_z),
                        color,
                    );
                }
                if i == steps {
                    dst = point;
                    self.copyXYZ(
                        dst,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                } else {
                    dst = point;
                    self.addXYZ(dst, dst, step);
                }
                i = i.wrapping_add(1);
            }
            if reset != 0 {
                start = point;
                self.storeVector(start, (item + 592) + field::HeldObject_hookOrigin);
            }
            self.sceGuSetMatrix(2, axes);
            self.drawColorLineStrip(count);
            if !({
                let prior_value = repeats;
                repeats = prior_value.wrapping_sub(1);
                prior_value
            } > 0)
            {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn drawShotLine(&self, item: i32) {
        let locals = self.locals(112);
        let origin = locals.at(0);
        let point = locals.at(16);
        let delta = locals.at(32);
        let axes = locals.at(48);
        let mut p: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut vertices: i32 = 0;
        let mut color: u32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut frames: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut vertex: i32 = 0;
        let mut y2: f32 = 0.0f32;
        let mut z2: f32 = 0.0f32;
        let mut vertex2: i32 = 0;
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.defaultVector(origin);
        self.defaultVector(point);
        self.defaultVector(delta);
        count = 0;
        frames = 800.0f32
            / (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                115.19999694824219f32
            } else {
                96.0f32
            });
        p = origin;
        self.storeVector(p, (item + 592) + field::HeldObject_hookTarget);
        p = point;
        self.storeVector(p, (item + 592) + field::HeldObject_hookTarget);
        i = 0;
        side = 2.0f32;
        height = 2.0f32;
        self.setDepthMode(1, 0);
        self.setBlendMode(1);
        vertices = self.colorVertices();
        'cycle1: while self.f32(item + field::HeldObject_hookFrames) < frames {
            self.put_f32(point + field::Vec4_w, 1.0f32);
            if (i % 2) != 0 {
                count = count.wrapping_add(1);
                color = 0xff3e4f67;
                'cycle2: loop {
                    z = self.f32(point + field::Vec4_z);
                    y = self.f32(point + field::Vec4_y);
                    vertex = {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(16);
                        prior_value
                    };
                    self.put_u32(vertex + field::ColorVertex_color, color);
                    self.put_f32(
                        vertex + field::ColorVertex_x,
                        self.f32(point + field::Vec4_x),
                    );
                    self.put_f32(vertex + field::ColorVertex_y, y);
                    self.put_f32(vertex + field::ColorVertex_z, z);
                    if !(0 != 0) {
                        break 'cycle2;
                    }
                }
            } else {
                count = count.wrapping_add(1);
                color = 0xff3e4f67;
                'cycle3: loop {
                    z2 = self.f32(point + field::Vec4_z);
                    y2 = self.f32(point + field::Vec4_y);
                    vertex2 = {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(16);
                        prior_value
                    };
                    self.put_u32(vertex2 + field::ColorVertex_color, color);
                    self.put_f32(
                        vertex2 + field::ColorVertex_x,
                        self.f32(point + field::Vec4_x),
                    );
                    self.put_f32(vertex2 + field::ColorVertex_y, y2);
                    self.put_f32(vertex2 + field::ColorVertex_z, z2);
                    if !(0 != 0) {
                        break 'cycle3;
                    }
                }
            }
            speed = self.f32(item + field::HeldObject_speed);
            p = delta;
            self.scaleXYZ(p, speed, (item + 592) + field::HeldObject_direction);
            self.put_f32(delta + field::Vec4_w, 0.0f32);
            yaw = self.wrapAngle(
                1.5707963705062866f32
                    + self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ),
            );
            side = side
                - (0.10000000149011612f32
                    * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        1.2000000476837158f32
                    } else {
                        1.0f32
                    }));
            {
                let place = delta + field::Vec4_x;
                self.put_f32(place, self.f32(place) + (side * self.angleSin(yaw)));
            };
            {
                let place = delta + field::Vec4_z;
                self.put_f32(place, self.f32(place) + (side * self.angleCos(yaw)));
            };
            height = height
                - (0.10000000149011612f32
                    * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        1.2000000476837158f32
                    } else {
                        1.0f32
                    }));
            {
                let place = delta + field::Vec4_y;
                self.put_f32(place, self.f32(place) - height);
            };
            p = point;
            self.addXYZ(p, p, delta);
            self.put_f32(point + field::Vec4_w, 1.0f32);
            i = i.wrapping_add(1);
            frames = frames - 1.0f32;
        }
        self.sceGuSetMatrix(2, axes);
        self.drawColorLineStrip(count);
    }
    pub(crate) fn drawRetractingLine(&self, item: i32) {
        let locals = self.locals(128);
        let mut angleX: f32 = 0.0f32;
        let mut angleZ: f32 = 0.0f32;
        let wave = locals.at(0);
        let origin = locals.at(16);
        let point = locals.at(32);
        let step = locals.at(48);
        let axes = locals.at(64);
        let mut p: i32 = 0;
        let mut i: i32 = 0;
        let mut remaining: i32 = 0;
        let mut count: i32 = 0;
        let mut vertices: i32 = 0;
        let mut color: u32 = 0;
        let mut scale: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut vertex: i32 = 0;
        let mut y2: f32 = 0.0f32;
        let mut z2: f32 = 0.0f32;
        let mut vertex2: i32 = 0;
        angleX = 0.0f32;
        angleZ = 0.0f32;
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.defaultVector(origin);
        self.defaultVector(point);
        if self.f32(item + field::HeldObject_hookFrames) <= 0.0f32 {
            return;
        }
        scale = 1.0f32;
        remaining = (self.f32(item + field::HeldObject_hookFrames) * scale) as i32;
        speed = self.f32(item + field::HeldObject_speed) / scale;
        p = step;
        self.scaleXYZ(p, speed, (item + 592) + field::HeldObject_direction);
        self.put_f32(step + field::Vec4_w, 0.0f32);
        p = origin;
        self.storeVector(p, (item + 592) + field::HeldObject_hookTarget);
        p = point;
        self.storeVector(
            p,
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
        );
        i = 0;
        self.setDepthMode(1, 0);
        self.setBlendMode(1);
        vertices = self.colorVertices();
        count = 0;
        'cycle1: while (remaining as f32) > 0.0f32 {
            self.put_f32(point + field::Vec4_w, 1.0f32);
            if (i % 2) != 0 {
                count = count.wrapping_add(1);
                color = 0xff3e4f67;
                'cycle2: loop {
                    z = self.f32(point + field::Vec4_z);
                    y = self.f32(point + field::Vec4_y);
                    vertex = {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(16);
                        prior_value
                    };
                    self.put_u32(vertex + field::ColorVertex_color, color);
                    self.put_f32(
                        vertex + field::ColorVertex_x,
                        self.f32(point + field::Vec4_x),
                    );
                    self.put_f32(vertex + field::ColorVertex_y, y);
                    self.put_f32(vertex + field::ColorVertex_z, z);
                    if !(0 != 0) {
                        break 'cycle2;
                    }
                }
            } else {
                count = count.wrapping_add(1);
                color = 0xff3e4f67;
                'cycle3: loop {
                    z2 = self.f32(point + field::Vec4_z);
                    y2 = self.f32(point + field::Vec4_y);
                    vertex2 = {
                        let prior_value = vertices;
                        vertices = prior_value.wrapping_add(16);
                        prior_value
                    };
                    self.put_u32(vertex2 + field::ColorVertex_color, color);
                    self.put_f32(
                        vertex2 + field::ColorVertex_x,
                        self.f32(point + field::Vec4_x),
                    );
                    self.put_f32(vertex2 + field::ColorVertex_y, y2);
                    self.put_f32(vertex2 + field::ColorVertex_z, z2);
                    if !(0 != 0) {
                        break 'cycle3;
                    }
                }
            }
            self.wrapAngle(
                1.5707963705062866f32
                    + self.f32(
                        (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner)
                            + field::Actor_collisionRotation)
                            + field::Vec4_y,
                    ),
            );
            self.put_f32(wave + 4, 0.0f32);
            self.put_f32(wave + 0, 20.0f32 * self.angleSin(angleX));
            self.put_f32(wave + 8, 20.0f32 * self.angleSin(angleZ));
            angleX = angleX + (2.0f32 * 0.01745329238474369f32);
            angleZ = angleZ + (4.0f32 * 0.01745329238474369f32);
            angleX = self.wrapAngle(angleX);
            angleZ = self.wrapAngle(angleZ);
            p = point;
            self.addXYZ(p, p, wave);
            i = i.wrapping_add(1);
            remaining = ((remaining as f32) - 1.0f32) as i32;
        }
        self.sceGuSetMatrix(2, axes);
        self.drawColorLineStrip(count);
    }
}

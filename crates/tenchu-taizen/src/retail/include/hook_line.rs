use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawSlackHookLine(&self, item: i32) {
        let locals = self.locals(96);
        let base = locals.at(0);
        let point = locals.at(16);
        let axes = locals.at(32);
        let mut i: i32 = 0;
        let mut repeats: i32 = 0;
        let mut count: i32 = 0;
        let mut vertices: i32 = 0;
        let mut phase: i32 = 0;
        let mut color: u32 = 0;
        let mut dst: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut sideSpeed: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut verticalSpeed: f32 = 0.0f32;
        let mut vertical: f32 = 0.0f32;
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
        self.defaultVector(base);
        self.defaultVector(point);
        if (self.i16(item + field::HeldObject_hookFrame) as i32) <= 1 {
            return;
        }
        repeats = 0;
        'cycle1: loop {
            count = 0;
            side = 0.0f32;
            sideSpeed = self.f32(item + field::HeldObject_lineSideAccel)
                * (self.f32(item + field::HeldObject_hookFrames) / 2.0f32);
            vertical = 0.0f32;
            verticalSpeed = self.f32(item + field::HeldObject_lineVerticalAccel)
                * (self.f32(item + field::HeldObject_hookFrames) / 2.0f32);
            dst = base;
            self.storeVector(dst, (item + 592) + field::HeldObject_hookOrigin);
            dst = point;
            self.storeVector(dst, (item + 592) + field::HeldObject_hookOrigin);
            self.setDepthMode(1, 0);
            self.setBlendMode(1);
            vertices = self.colorVertices();
            i = 0;
            'cycle2: while i < (self.i16(item + field::HeldObject_hookFrame) as i32) {
                self.put_f32(point + field::Vec4_w, 1.0f32);
                if (i % 2) != 0 {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    'cycle3: loop {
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
                            break 'cycle3;
                        }
                    }
                } else {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    'cycle4: loop {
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
                            break 'cycle4;
                        }
                    }
                }
                dst = base;
                self.addXYZ(dst, dst, (item + 592) + field::HeldObject_hookStep);
                dst = point;
                self.storeVector(dst, base);
                if i != ((self.i16(item + field::HeldObject_hookFrame) as i32) - 2) {
                    phase = i + (self.i16(item + field::HeldObject_timer) as i32);
                    sideSpeed = sideSpeed - self.f32(item + field::HeldObject_lineSideAccel);
                    side = side - sideSpeed;
                    verticalSpeed =
                        verticalSpeed - self.f32(item + field::HeldObject_lineVerticalAccel);
                    vertical = vertical - verticalSpeed;
                    if (self.i8(item + field::HeldObject_lineMode) as i32) == 1 {
                        side = side
                            - (self.f32(item + field::HeldObject_drag)
                                * self.degreeSin(12 * (phase % 30)));
                        vertical = vertical
                            - (self.f32(item + field::HeldObject_gravity)
                                * self.degreeCos(
                                    12 * ((phase
                                        + (self.i16(item + field::HeldObject_evenShot) as i32))
                                        % 30),
                                ));
                    }
                    yaw = self.addYaw(
                        self.f32(
                            ((item + field::HeldObject_hit) + field::Hitbox_rotation)
                                + field::Vec4_y,
                        ),
                        1.5707963705062866f32,
                    );
                    {
                        let place = point + field::Vec4_x;
                        self.put_f32(place, self.f32(place) - (side * self.angleSin(yaw)));
                    };
                    {
                        let place = point + field::Vec4_z;
                        self.put_f32(place, self.f32(place) - (side * self.angleCos(yaw)));
                    };
                    {
                        let place = point + field::Vec4_y;
                        self.put_f32(place, self.f32(place) + vertical);
                    };
                } else {
                    dst = point;
                    self.storeVector(
                        dst,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                }
                i = i.wrapping_add(1);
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
        self.put_i16(
            item + field::HeldObject_timer,
            self.i16(item + field::HeldObject_timer).wrapping_add(1),
        );
    }
    pub(crate) fn drawStraightHookLine(&self, item: i32) {
        let locals = self.locals(96);
        let base = locals.at(0);
        let point = locals.at(16);
        let axes = locals.at(32);
        let mut i: i32 = 0;
        let mut repeats: i32 = 0;
        let mut count: i32 = 0;
        let mut vertices: i32 = 0;
        let mut phase: i32 = 0;
        let mut color: u32 = 0;
        let mut out: i32 = 0;
        let mut dst: i32 = 0;
        let mut wave: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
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
        self.defaultVector(base);
        self.defaultVector(point);
        if (self.i16(item + field::HeldObject_hookFrame) as i32) <= 1 {
            return;
        }
        repeats = 0;
        'cycle1: loop {
            dst = base;
            self.storeVector(
                dst,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            dst = point;
            self.storeVector(
                dst,
                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
            );
            count = 0;
            self.setDepthMode(1, 0);
            self.setBlendMode(1);
            vertices = self.colorVertices();
            i = 0;
            'cycle2: while self.f32(base + field::Vec4_y)
                <= self.f32(((item + 592) + field::HeldObject_hookOrigin) + field::Vec4_y)
            {
                self.put_f32(point + field::Vec4_w, 1.0f32);
                if (i % 2) != 0 {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    'cycle3: loop {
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
                            break 'cycle3;
                        }
                    }
                } else {
                    count = count.wrapping_add(1);
                    color = 0xff3e4f67;
                    'cycle4: loop {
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
                            break 'cycle4;
                        }
                    }
                }
                out = base;
                dst = base;
                self.subtractXYZ(out, dst, (item + 592) + field::HeldObject_hookStep);
                dst = point;
                self.storeVector(dst, base);
                phase = i + (self.i16(item + field::HeldObject_timer) as i32);
                wave = self.f32(item + field::HeldObject_lineSideAccel)
                    * self.degreeSin(12 * (phase % 30));
                yaw = self.addYaw(
                    self.f32(
                        ((item + field::HeldObject_hit) + field::Hitbox_rotation) + field::Vec4_y,
                    ),
                    1.5707963705062866f32,
                );
                {
                    let place = point + field::Vec4_x;
                    self.put_f32(place, self.f32(place) - (wave * self.angleSin(yaw)));
                };
                {
                    let place = point + field::Vec4_z;
                    self.put_f32(place, self.f32(place) - (wave * self.angleCos(yaw)));
                };
                wave = self.f32(item + field::HeldObject_lineVerticalAccel)
                    * self.degreeCos(12 * (phase % 30));
                {
                    let place = point + field::Vec4_y;
                    self.put_f32(place, self.f32(place) + wave);
                };
                i = i.wrapping_add(1);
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
        {
            let place = item + field::HeldObject_timer;
            self.put_i16(place, ((self.i16(place) as i32) - 3) as i16);
        };
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cylinderSphere(&self, a: i32, b: i32) -> i32 {
        self.sphereCylinder(b, a)
    }
    pub(crate) fn boxSphere(&self, a: i32, b: i32) -> i32 {
        self.sphereBox(b, a)
    }
    pub(crate) fn boxCylinder(&self, a: i32, b: i32) -> i32 {
        self.cylinderBox(b, a)
    }
    pub(crate) fn capsuleSphere(&self, a: i32, b: i32) -> i32 {
        self.sphereCapsule(b, a)
    }
    pub(crate) fn capsuleCylinder(&self, a: i32, b: i32) -> i32 {
        self.cylinderCapsule(b, a)
    }
    pub(crate) fn capsuleBox(&self, a: i32, b: i32) -> i32 {
        self.boxCapsule(b, a)
    }
    pub(crate) fn bodyCenter(&self, out: i32, volume: i32) {
        let center: i32 = out;
        self.addXYZ(
            center,
            volume + field::HitVolume_position,
            volume + field::HitVolume_direction,
        );
    }
    pub(crate) fn absoluteVector(&self, value: i32) {
        self.write4(value, self.vec4(value).abs());
    }
    pub(crate) fn expandBox(&self, out: i32, halfSize: i32, radius: f32) {
        let dst: i32 = out;
        let size: i32 = halfSize;
        self.write3(dst, self.vec3(size) + glam::Vec3::splat(radius));
    }
    pub(crate) fn sphereSphere(&self, a: i32, b: i32) -> i32 {
        let locals = self.locals(32);
        let mut hit: i32 = 0;
        let first = locals.at(0);
        let second = locals.at(16);
        let mut distance: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        hit = 0;
        self.bodyCenter(first, a);
        self.bodyCenter(second, b);
        distance = self.distanceSquaredXYZ(first, second);
        radius = self.f32((a + 16) + field::HitVolume_radius)
            + self.f32((b + 16) + field::HitVolume_radius);
        if distance < (radius * radius) {
            hit = 1;
        }
        hit
    }
    pub(crate) fn sphereCylinder(&self, sphere: i32, cylinder: i32) -> i32 {
        let locals = self.locals(32);
        let mut hit: i32 = 0;
        let center = locals.at(0);
        let base = locals.at(16);
        let mut low: f32 = 0.0f32;
        let mut high: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        hit = 1;
        self.bodyCenter(center, sphere);
        self.bodyCenter(base, cylinder);
        high = if self.f32(base + field::Vec4_y)
            > (self.f32(base + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset))
        {
            self.f32(base + field::Vec4_y)
        } else {
            self.f32(base + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset)
        };
        low = if self.f32(base + field::Vec4_y)
            < (self.f32(base + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset))
        {
            self.f32(base + field::Vec4_y)
        } else {
            self.f32(base + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset)
        };
        if low
            > (self.f32(center + field::Vec4_y) + self.f32((sphere + 16) + field::HitVolume_radius))
        {
            return 0;
        }
        if high
            < (self.f32(center + field::Vec4_y) - self.f32((sphere + 16) + field::HitVolume_radius))
        {
            return 0;
        }
        distance = self.distanceSquaredXZ(base, center);
        radius = self.f32((sphere + 16) + field::HitVolume_radius)
            + self.f32((cylinder + 16) + field::HitVolume_radius);
        if distance > (radius * radius) {
            hit = 0;
        }
        hit
    }
    pub(crate) fn sphereBox(&self, sphere: i32, box_: i32) -> i32 {
        let locals = self.locals(48);
        let mut hit: i32 = 0;
        let center = locals.at(0);
        let delta = locals.at(16);
        let extent = locals.at(32);
        hit = 1;
        self.bodyCenter(center, sphere);
        self.subtractVector(delta, box_ + field::HitVolume_position, center);
        self.absoluteVector(delta);
        self.expandBox(
            extent,
            box_ + field::HitVolume_halfSize,
            self.f32((sphere + 16) + field::HitVolume_radius),
        );
        if self.f32(delta + field::Vec4_x) > self.f32(extent + field::Vec4_x) {
            return 0;
        }
        if self.f32(delta + field::Vec4_y) > self.f32(extent + field::Vec4_y) {
            return 0;
        }
        if self.f32(delta + field::Vec4_z) > self.f32(extent + field::Vec4_z) {
            hit = 0;
        }
        hit
    }
    pub(crate) fn sphereCapsule(&self, sphere: i32, capsule: i32) -> i32 {
        let locals = self.locals(16);
        let mut hit: i32 = 0;
        let center = locals.at(0);
        let mut radius: f32 = 0.0f32;
        let mut squared: f32 = 0.0f32;
        hit = 1;
        self.bodyCenter(center, sphere);
        radius = self.f32((sphere + 16) + field::HitVolume_radius)
            + self.f32((capsule + field::HitVolume_position) + field::Vec4_w);
        squared = radius * radius;
        if ((squared > self.distanceSquaredXYZ(center, capsule + field::HitVolume_position))
            && (squared > self.distanceSquaredXYZ(center, capsule + field::HitVolume_end)))
            && (self.distanceFromLine(
                capsule + field::HitVolume_position,
                capsule + field::HitVolume_end,
                center,
            ) > radius)
        {
            hit = 0;
        }
        hit
    }
    pub(crate) fn cylinderCylinder(&self, a: i32, b: i32) -> i32 {
        let locals = self.locals(32);
        let first = locals.at(0);
        let second = locals.at(16);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut otherLow: f32 = 0.0f32;
        let mut otherHigh: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        self.bodyCenter(first, a);
        self.bodyCenter(second, b);
        distance = self.distanceSquaredXZ(second, first);
        radius = self.f32((a + 16) + field::HitVolume_radius)
            + self.f32((b + 16) + field::HitVolume_radius);
        if distance > (radius * radius) {
            return 0;
        }
        if self.f32(first + field::Vec4_y)
            > (self.f32(first + field::Vec4_y) + self.f32((a + 16) + field::HitVolume_offset))
        {
            low = self.f32(first + field::Vec4_y) + self.f32((a + 16) + field::HitVolume_offset);
            high = self.f32(first + field::Vec4_y);
        } else {
            low = self.f32(first + field::Vec4_y);
            high = self.f32(first + field::Vec4_y) + self.f32((a + 16) + field::HitVolume_offset);
        }
        if self.f32(second + field::Vec4_y)
            > (self.f32(second + field::Vec4_y) + self.f32((b + 16) + field::HitVolume_offset))
        {
            otherLow =
                self.f32(second + field::Vec4_y) + self.f32((b + 16) + field::HitVolume_offset);
            otherHigh = self.f32(second + field::Vec4_y);
        } else {
            otherLow = self.f32(second + field::Vec4_y);
            otherHigh =
                self.f32(second + field::Vec4_y) + self.f32((b + 16) + field::HitVolume_offset);
        }
        if high < otherLow {
            return 0;
        }
        if otherHigh < low {
            return 0;
        }
        1
    }
    pub(crate) fn cylinderBox(&self, cylinder: i32, box_: i32) -> i32 {
        let locals = self.locals(48);
        let mut hit: i32 = 0;
        let delta = locals.at(0);
        let extent = locals.at(16);
        let center = locals.at(32);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        hit = 1;
        self.bodyCenter(center, cylinder);
        high = if self.f32(center + field::Vec4_y)
            > (self.f32(center + field::Vec4_y)
                + self.f32((cylinder + 16) + field::HitVolume_offset))
        {
            self.f32(center + field::Vec4_y)
        } else {
            self.f32(center + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset)
        };
        low = if self.f32(center + field::Vec4_y)
            < (self.f32(center + field::Vec4_y)
                + self.f32((cylinder + 16) + field::HitVolume_offset))
        {
            self.f32(center + field::Vec4_y)
        } else {
            self.f32(center + field::Vec4_y) + self.f32((cylinder + 16) + field::HitVolume_offset)
        };
        if low
            > (self.f32((box_ + field::HitVolume_position) + field::Vec4_y)
                + self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_y))
        {
            return 0;
        }
        if high
            < (self.f32((box_ + field::HitVolume_position) + field::Vec4_y)
                - self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_y))
        {
            return 0;
        }
        self.subtractVector(delta, center, box_ + field::HitVolume_position);
        self.absoluteVector(delta);
        self.expandBox(
            extent,
            box_ + field::HitVolume_halfSize,
            self.f32((cylinder + 16) + field::HitVolume_radius),
        );
        if self.f32(delta + field::Vec4_x) > self.f32(extent + field::Vec4_x) {
            return 0;
        }
        if self.f32(delta + field::Vec4_z) > self.f32(extent + field::Vec4_z) {
            hit = 0;
        }
        hit
    }
    pub(crate) fn boxBox(&self, a: i32, b: i32) -> i32 {
        let locals = self.locals(32);
        let mut hit: i32 = 0;
        let delta = locals.at(0);
        let extent = locals.at(16);
        let mut out: i32 = 0;
        let mut size: i32 = 0;
        hit = 1;
        self.subtractVector(
            delta,
            b + field::HitVolume_position,
            a + field::HitVolume_position,
        );
        self.absoluteVector(delta);
        out = extent;
        size = b + field::HitVolume_halfSize;
        self.addXYZ(out, size, a + field::HitVolume_halfSize);
        if self.f32(delta + field::Vec4_x) > self.f32(extent + field::Vec4_x) {
            return 0;
        }
        if self.f32(delta + field::Vec4_y) > self.f32(extent + field::Vec4_y) {
            return 0;
        }
        if self.f32(delta + field::Vec4_z) > self.f32(extent + field::Vec4_z) {
            hit = 0;
        }
        hit
    }
    pub(crate) fn hitVolumesOverlap(&self, a: i32, b: i32) -> i32 {
        let test: i32 = self.i32(
            (data::overlapTests + self.i32((a + 16) + field::HitVolume_type) * 20)
                + self.i32((b + 16) + field::HitVolume_type) * 4,
        );
        if test != 0 {
            return self.dispatch(test, &[a as i32, b as i32]);
        }
        0
    }
    pub(crate) fn capsuleBounds(&self, upper: i32, lower: i32, capsule: i32) {
        let mut p: i32 = upper;
        self.maxVector(
            p,
            capsule + field::HitVolume_position,
            capsule + field::HitVolume_end,
        );
        p = lower;
        self.minVector(
            p,
            capsule + field::HitVolume_position,
            capsule + field::HitVolume_end,
        );
    }
    pub(crate) fn cylinderCapsule(&self, cylinder: i32, capsule: i32) -> i32 {
        let locals = self.locals(96);
        let mut hit: i32 = 0;
        let upper = locals.at(0);
        let lower = locals.at(16);
        let center = locals.at(32);
        let mut high: f32 = 0.0f32;
        let mut low: f32 = 0.0f32;
        let mut radius: f32 = 0.0f32;
        let mut squared: f32 = 0.0f32;
        let start = locals.at(48);
        let end = locals.at(64);
        let point = locals.at(80);
        let mut out: i32 = 0;
        hit = 1;
        self.bodyCenter(center, cylinder);
        if self.f32(center + field::Vec4_y)
            > (self.f32(center + field::Vec4_y)
                + self.f32((cylinder + 16) + field::HitVolume_offset))
        {
            low = self.f32(center + field::Vec4_y)
                + self.f32((cylinder + 16) + field::HitVolume_offset);
            high = self.f32(center + field::Vec4_y);
        } else {
            low = self.f32(center + field::Vec4_y);
            high = self.f32(center + field::Vec4_y)
                + self.f32((cylinder + 16) + field::HitVolume_offset);
        }
        self.capsuleBounds(upper, lower, capsule);
        if low
            > (self.f32(upper + field::Vec4_y)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        if high
            < (self.f32(lower + field::Vec4_y)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        if (self.f32(center + field::Vec4_x) - self.f32((cylinder + 16) + field::HitVolume_radius))
            > (self.f32(upper + field::Vec4_x)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        if (self.f32(center + field::Vec4_x) + self.f32((cylinder + 16) + field::HitVolume_radius))
            < (self.f32(lower + field::Vec4_x)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        if (self.f32(center + field::Vec4_z) - self.f32((cylinder + 16) + field::HitVolume_radius))
            > (self.f32(upper + field::Vec4_z)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        if (self.f32(center + field::Vec4_z) + self.f32((cylinder + 16) + field::HitVolume_radius))
            < (self.f32(lower + field::Vec4_z)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            return 0;
        }
        radius = self.f32((cylinder + 16) + field::HitVolume_radius)
            + self.f32((capsule + field::HitVolume_position) + field::Vec4_w);
        squared = radius * radius;
        if (squared > self.distanceSquaredXZ(capsule + field::HitVolume_position, center))
            && (squared > self.distanceSquaredXZ(capsule + field::HitVolume_end, center))
        {
            self.defaultVector(start);
            self.defaultVector(end);
            self.defaultVector(point);
            self.storeVector(start, capsule + field::HitVolume_position);
            out = end;
            self.storeVector(out, capsule + field::HitVolume_end);
            self.storeVector(point, cylinder + field::HitVolume_position);
            self.put_f32(
                start + field::Vec4_y,
                self.put_f32(
                    end + field::Vec4_y,
                    self.put_f32(point + field::Vec4_y, 0.0f32),
                ),
            );
            if self.distanceFromLine(start, end, point) > radius {
                hit = 0;
            }
        }
        hit
    }
    pub(crate) fn boxCapsule(&self, a: i32, b: i32) -> i32 {
        let locals = self.locals(64);
        let mut hit: i32 = 0;
        let mut box_: i32 = 0;
        let mut capsule: i32 = 0;
        let upper = locals.at(0);
        let lower = locals.at(16);
        let delta = locals.at(32);
        let normal = locals.at(48);
        let mut distance: f32 = 0.0f32;
        let mut out: i32 = 0;
        hit = 1;
        box_ = a;
        capsule = b;
        self.capsuleBounds(upper, lower, capsule);
        if (self.f32((box_ + field::HitVolume_position) + field::Vec4_y)
            - self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_y))
            > (self.f32(upper + field::Vec4_y)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else if (self.f32((box_ + field::HitVolume_position) + field::Vec4_y)
            + self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_y))
            < (self.f32(lower + field::Vec4_y)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else if (self.f32((box_ + field::HitVolume_position) + field::Vec4_x)
            - self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_x))
            > (self.f32(upper + field::Vec4_x)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else if (self.f32((box_ + field::HitVolume_position) + field::Vec4_x)
            + self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_x))
            < (self.f32(lower + field::Vec4_x)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else if (self.f32((box_ + field::HitVolume_position) + field::Vec4_z)
            - self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_z))
            > (self.f32(upper + field::Vec4_z)
                + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else if (self.f32((box_ + field::HitVolume_position) + field::Vec4_z)
            + self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_z))
            < (self.f32(lower + field::Vec4_z)
                - self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
        {
            hit = 0;
        } else {
            self.defaultVector(delta);
            self.defaultVector(normal);
            self.linePerpendicular(
                capsule + field::HitVolume_position,
                capsule + field::HitVolume_end,
                box_ + field::HitVolume_position,
                normal,
            );
            distance = self.distanceFromLine(
                capsule + field::HitVolume_position,
                capsule + field::HitVolume_end,
                box_ + field::HitVolume_position,
            );
            out = delta;
            self.scaleXYZ(out, distance, normal);
            self.subtractPosition(delta, box_ + field::HitVolume_position);
            self.absoluteVector(delta);
            if self.f32(delta + field::Vec4_y)
                > (self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_y)
                    + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
            {
                hit = 0;
            } else if self.f32(delta + field::Vec4_x)
                > (self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_x)
                    + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
            {
                hit = 0;
            } else if self.f32(delta + field::Vec4_z)
                > (self.f32((box_ + field::HitVolume_halfSize) + field::Vec4_z)
                    + self.f32((capsule + field::HitVolume_position) + field::Vec4_w))
            {
                hit = 0;
            }
        }
        hit
    }
    pub(crate) fn capsuleCapsule(&self, first: i32, second: i32) -> i32 {
        let locals = self.locals(80);
        let mut hit: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let upper = locals.at(0);
        let lower = locals.at(16);
        let otherUpper = locals.at(32);
        let otherLower = locals.at(48);
        let point = locals.at(64);
        let mut radius: f32 = 0.0f32;
        hit = 1;
        a = first;
        b = second;
        radius = self.f32((a + field::HitVolume_position) + field::Vec4_w)
            + self.f32((b + field::HitVolume_position) + field::Vec4_w);
        self.capsuleBounds(upper, lower, a);
        self.capsuleBounds(otherUpper, otherLower, b);
        if (self.f32(lower + field::Vec4_y) - radius) > self.f32(otherUpper + field::Vec4_y) {
            hit = 0;
        } else if (self.f32(upper + field::Vec4_y) + radius) < self.f32(otherLower + field::Vec4_y)
        {
            hit = 0;
        } else if (self.f32(lower + field::Vec4_x) - radius) > self.f32(otherUpper + field::Vec4_x)
        {
            hit = 0;
        } else if (self.f32(upper + field::Vec4_x) + radius) < self.f32(otherLower + field::Vec4_x)
        {
            hit = 0;
        } else if (self.f32(lower + field::Vec4_z) - radius) > self.f32(otherUpper + field::Vec4_z)
        {
            hit = 0;
        } else if (self.f32(upper + field::Vec4_z) + radius) < self.f32(otherLower + field::Vec4_z)
        {
            hit = 0;
        } else {
            self.defaultVector(point);
            self.offsetByLineDistance(
                a + field::HitVolume_position,
                a + field::HitVolume_end,
                b + field::HitVolume_position,
                b + field::HitVolume_end,
                point,
            );
            if (self.f32(lower + field::Vec4_y)
                - self.f32((a + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_y)
            {
                hit = 0;
            } else if (self.f32(upper + field::Vec4_y)
                + self.f32((a + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_y)
            {
                hit = 0;
            } else if (self.f32(lower + field::Vec4_x)
                - self.f32((a + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_x)
            {
                hit = 0;
            } else if (self.f32(upper + field::Vec4_x)
                + self.f32((a + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_x)
            {
                hit = 0;
            } else if (self.f32(lower + field::Vec4_z)
                - self.f32((a + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_z)
            {
                hit = 0;
            } else if (self.f32(upper + field::Vec4_z)
                + self.f32((a + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_z)
            {
                hit = 0;
            } else if (self.f32(otherLower + field::Vec4_y)
                - self.f32((b + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_y)
            {
                hit = 0;
            } else if (self.f32(otherUpper + field::Vec4_y)
                + self.f32((b + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_y)
            {
                hit = 0;
            } else if (self.f32(otherLower + field::Vec4_x)
                - self.f32((b + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_x)
            {
                hit = 0;
            } else if (self.f32(otherUpper + field::Vec4_x)
                + self.f32((b + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_x)
            {
                hit = 0;
            } else if (self.f32(otherLower + field::Vec4_z)
                - self.f32((b + field::HitVolume_position) + field::Vec4_w))
                > self.f32(point + field::Vec4_z)
            {
                hit = 0;
            } else if (self.f32(otherUpper + field::Vec4_z)
                + self.f32((b + field::HitVolume_position) + field::Vec4_w))
                < self.f32(point + field::Vec4_z)
            {
                hit = 0;
            }
        }
        hit
    }
}

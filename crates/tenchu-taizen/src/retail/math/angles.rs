use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initSineTable(&self) {
        let mut angle: f32 = 0.0f32;
        let mut i: i32 = 0;
        'cycle1: while i < (720 + 1) {
            self.put_f32(data::sineTable + i * 4, (angle as f32).sin());
            angle = angle + 0.008726646192371845f32;
            if angle > 3.1415927410125732f32 {
                angle = angle - 6.2831854820251465f32;
            }
            if i < (180 + 1) {
                self.put_f32(
                    data::sineTable + (i + 720) * 4,
                    self.f32(data::sineTable + i * 4),
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn angleSin(&self, radians: f32) -> f32 {
        self.halfDegreeSin((114.59156036376953f32 * radians) as i32)
    }
    pub(crate) fn angleCos(&self, radians: f32) -> f32 {
        self.halfDegreeSin(((114.59156036376953f32 * radians) as i32) + 180)
    }
    pub(crate) fn degreeSin(&self, mut degrees: i32) -> f32 {
        degrees = degrees + degrees;
        self.halfDegreeSin(degrees)
    }
    pub(crate) fn degreeCos(&self, mut degrees: i32) -> f32 {
        degrees = degrees + 90;
        degrees = degrees + degrees;
        self.halfDegreeSin(degrees)
    }
    pub(crate) fn halfDegreeSin(&self, mut index: i32) -> f32 {
        index = index + (if index < 0 { 720 } else { 0 });
        index = index - (if index >= 720 { 720 } else { 0 });
        self.f32(data::sineTable + index * 4)
    }
    pub(crate) fn wrapAngle(&self, mut angle: f32) -> f32 {
        if angle > 0.0f32 {
            'cycle1: while angle > 3.1415927410125732f32 {
                angle = angle - 6.2831854820251465f32;
            }
        } else {
            'cycle2: while angle < -3.1415927410125732f32 {
                angle = angle + 6.2831854820251465f32;
            }
        }
        angle
    }
    pub(crate) fn wrapDoubleAngle(&self, mut angle: f32) -> f32 {
        if angle > 0.0f32 {
            'cycle1: while angle > 6.2831854820251465f32 {
                angle = angle - (2.0f32 * 6.2831854820251465f32);
            }
        } else {
            'cycle2: while angle < -6.2831854820251465f32 {
                angle = angle + (2.0f32 * 6.2831854820251465f32);
            }
        }
        angle
    }
    pub(crate) fn relativeBearing(&self, dx: f32, dz: f32, yaw: f32) -> f32 {
        self.wrapAngle((dx as f32).atan2(dz) - yaw)
    }
    pub(crate) fn bearing(&self, dx: f32, dz: f32) -> f32 {
        self.wrapAngle((dx as f32).atan2(dz))
    }
    pub(crate) fn squareRoot(&self, value: f32) -> f32 {
        ((value as f64) as f32).sqrt()
    }
    pub(crate) fn shortestTurn(&self, distance: i32, from: f32, mut to: f32) -> i8 {
        let difference: f32 = to - from;
        let mut positive: i32 = !(difference < 0.0f32) as i32;
        if (difference as f32).abs() > 3.1415927410125732f32 {
            positive = 1 - positive;
        }
        if (from > 0.0f32) && (to < 0.0f32) {
            to = to + 6.2831854820251465f32;
        } else if (from < 0.0f32) && (to > 0.0f32) {
            to = to - 6.2831854820251465f32;
        } else {
            to = to - from;
            self.put_f32(distance, (to as f32).abs());
            return positive as i8;
        }
        to = to - from;
        to = (to as f32).abs();
        if to > 3.1415927410125732f32 {
            to = 6.2831854820251465f32 - to;
        }
        self.put_f32(distance, to);
        positive as i8
    }
    pub(crate) fn yawBetween(&self, target: i32, origin: i32) -> f32 {
        let locals = self.locals(16);
        let delta = locals.at(0);
        let mut z: f32 = 0.0f32;
        self.subtractXYZ(delta, origin, target);
        z = self.f32(delta + field::Vec4_z);
        self.wrapAngle(self.f32(delta + field::Vec4_x).atan2(z))
    }
}

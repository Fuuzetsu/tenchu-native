use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn subdivideCurve(&self, mut out: i32, mut points: i32, count: i32, divisions: i32) {
        let mut i: i32 = 0;
        let mut end: i32 = 0;
        self.splineSegment(out, points, points, points + 16, points + 32, divisions);
        out = out + divisions * 16;
        i = 3;
        'cycle1: while i < count {
            self.splineSegment(
                out,
                points,
                points + 16,
                points + 32,
                points + 48,
                divisions,
            );
            out = out + divisions * 16;
            {
                let prior_value = points;
                points = prior_value.wrapping_add(16);
            };
            i = i.wrapping_add(1);
        }
        self.splineSegment(
            out,
            points,
            points + 16,
            points + 32,
            points + 32,
            divisions,
        );
        end = out + divisions * 16;
        self.storeVector(end, points + 32);
    }
    pub(crate) fn splineSegment(&self, out: i32, a: i32, b: i32, c: i32, d: i32, divisions: i32) {
        let step: f32 = 1.0f32 / (divisions as f32);
        let mut t: f32 = 0.0f32;
        let mut i: i32 = 0;
        'cycle1: while i < divisions {
            self.splinePoint(out + i * 16, t, a, b, c, d);
            t = t + step;
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn splinePoint(&self, out: i32, t: f32, a: i32, b: i32, c: i32, d: i32) {
        let t3: f32 = (t * t) * t;
        let t2: f32 = t * t;
        let t1: f32 = t;
        let t0: f32 = 1.0f32;
        let wa: f32 = (((t3 * self.f32(data::splineBasis + 0))
            + (t2 * self.f32((data::splineBasis + 16) + 0)))
            + (t1 * self.f32((data::splineBasis + 32) + 0)))
            + (t0 * self.f32((data::splineBasis + 48) + 0));
        let wb: f32 = (((t3 * self.f32(data::splineBasis + 4))
            + (t2 * self.f32((data::splineBasis + 16) + 4)))
            + (t1 * self.f32((data::splineBasis + 32) + 4)))
            + (t0 * self.f32((data::splineBasis + 48) + 4));
        let wc: f32 = (((t3 * self.f32(data::splineBasis + 8))
            + (t2 * self.f32((data::splineBasis + 16) + 8)))
            + (t1 * self.f32((data::splineBasis + 32) + 8)))
            + (t0 * self.f32((data::splineBasis + 48) + 8));
        let wd: f32 = (((t3 * self.f32(data::splineBasis + 12))
            + (t2 * self.f32((data::splineBasis + 16) + 12)))
            + (t1 * self.f32((data::splineBasis + 32) + 12)))
            + (t0 * self.f32((data::splineBasis + 48) + 12));
        self.put_f32(
            out + field::Vec4_x,
            (((self.f32(a + field::Vec4_x) * wa) + (self.f32(b + field::Vec4_x) * wb))
                + (self.f32(c + field::Vec4_x) * wc))
                + (self.f32(d + field::Vec4_x) * wd),
        );
        self.put_f32(
            out + field::Vec4_y,
            (((self.f32(a + field::Vec4_y) * wa) + (self.f32(b + field::Vec4_y) * wb))
                + (self.f32(c + field::Vec4_y) * wc))
                + (self.f32(d + field::Vec4_y) * wd),
        );
        self.put_f32(
            out + field::Vec4_z,
            (((self.f32(a + field::Vec4_z) * wa) + (self.f32(b + field::Vec4_z) * wb))
                + (self.f32(c + field::Vec4_z) * wc))
                + (self.f32(d + field::Vec4_z) * wd),
        );
        self.put_f32(
            out + field::Vec4_w,
            (((self.f32(a + field::Vec4_w) * wa) + (self.f32(b + field::Vec4_w) * wb))
                + (self.f32(c + field::Vec4_w) * wc))
                + (self.f32(d + field::Vec4_w) * wd),
        );
    }
}

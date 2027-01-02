use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn reducedTangent(&self, mut x: f32, quadrant: i32) -> f32 {
        let mut sum: f32 = 0.0f32;
        let mut square: f32 = 0.0f32;
        let mut divisor: i32 = 0;
        x = (4.454454938240815e-06f32 * (quadrant as f32))
            + (x - (1.57080078125f32 * (quadrant as f32)));
        square = x * x;
        sum = 0.0f32;
        divisor = 19;
        'cycle1: while divisor >= 3 {
            sum = square / ((divisor as f32) - sum);
            divisor = divisor - 2;
        }
        x / (1.0f32 - sum)
    }
    pub(crate) fn preciseSin(&self, angle: f32) -> f32 {
        let half: f32 = 0.5f32 * angle;
        let quadrant: i32 = ((half / 1.5707963705062866f32)
            + (if half >= 0.0f32 { 0.5f32 } else { -0.5f32 })) as i32;
        let tangent: f32 = self.reducedTangent(half, quadrant);
        let mut value: f32 = (tangent + tangent) / ((tangent * tangent) + 1.0f32);
        if (quadrant & 1) != 0 {
            value = -value;
        }
        value
    }
    pub(crate) fn preciseCos(&self, mut angle: f32) -> f32 {
        let mut quadrant: i32 = 0;
        let mut half: f32 = 0.0f32;
        let mut tangent: f32 = 0.0f32;
        let mut value: f32 = 0.0f32;
        angle = if angle >= 0.0f32 { angle } else { -angle };
        half = 0.5f32 * (1.5707963705062866f32 - angle);
        quadrant = ((half / 1.5707963705062866f32)
            + (if half >= 0.0f32 { 0.5f32 } else { -0.5f32 })) as i32;
        tangent = self.reducedTangent(half, quadrant);
        value = (tangent + tangent) / ((tangent * tangent) + 1.0f32);
        if (quadrant & 1) != 0 {
            value = -value;
        }
        value
    }
    pub(crate) fn preciseTan(&self, angle: f32) -> f32 {
        let quadrant: i32 = ((angle / 1.5707963705062866f32)
            + (if angle >= 0.0f32 { 0.5f32 } else { -0.5f32 })) as i32;
        let mut tangent: f32 = self.reducedTangent(angle, quadrant);
        if (quadrant & 1) != 0 {
            tangent = if tangent != 0.0f32 {
                -1.0f32 / tangent
            } else {
                0.0f32
            };
        }
        tangent
    }
}

use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn requestMapView(&self, view: i32) {
        self.put_i32(data::pendingView, view);
    }
    pub(crate) fn commitMapView(&self) {
        if self.i32(data::pendingView) != 0 {
            self.put_i32(data::mapView, self.i32(data::pendingView));
        }
        self.put_i32(data::pendingView, 0);
    }
    pub(crate) fn currentMapView(&self) -> i32 {
        self.i32(data::mapView)
    }
    pub(crate) fn wrapViewAngle(&self, angle: i32) {
        'cycle1: while self.f32(angle) > 3.1415927410125732f32 {
            {
                let place = angle;
                self.put_f32(place, self.f32(place) - 6.2831854820251465f32);
            };
        }
        'cycle2: while self.f32(angle) < -3.1415927410125732f32 {
            {
                let place = angle;
                self.put_f32(place, self.f32(place) + 6.2831854820251465f32);
            };
        }
    }
    pub(crate) fn getViewRotation(&self, out: i32, matrix: i32) {
        let mut sinSum: f32 = 0.0f32;
        let mut sum: f32 = 0.0f32;
        let mut diff: f32 = 0.0f32;
        let mut sinDiff: f32 = 0.0f32;
        let mut cosDiff: f32 = 0.0f32;
        let mut cosYaw: f32 = 0.0f32;
        let xx: f32 = self.f32(((matrix + field::Matrix_column) + 0) + field::Vec4_x);
        let yx: f32 = self.f32(((matrix + field::Matrix_column) + 16) + field::Vec4_x);
        let zx: f32 = self.f32(((matrix + field::Matrix_column) + 32) + field::Vec4_x);
        let xy: f32 = self.f32(((matrix + field::Matrix_column) + 0) + field::Vec4_y);
        let yy: f32 = self.f32(((matrix + field::Matrix_column) + 16) + field::Vec4_y);
        let xz: f32 = self.f32(((matrix + field::Matrix_column) + 0) + field::Vec4_z);
        let yz: f32 = self.f32(((matrix + field::Matrix_column) + 16) + field::Vec4_z);
        let mut cosSum: f32 = 1.0f32 + zx;
        let minus: f32 = 1.0f32 - zx;
        if minus == 0.0f32 {
            sinSum = xy;
            cosSum = yy;
            sinDiff = 0.0f32;
            cosDiff = 1.0f32;
        } else if cosSum == 0.0f32 {
            sinSum = 0.0f32;
            cosSum = 1.0f32;
            sinDiff = -xy;
            cosDiff = yy;
        } else {
            sinSum = (yz + xy) / cosSum;
            cosSum = (yy - xz) / cosSum;
            sinDiff = (yz - xy) / minus;
            cosDiff = (yy + xz) / minus;
        }
        sum = (sinSum as f32).atan2(cosSum);
        diff = (sinDiff as f32).atan2(cosDiff);
        self.put_f32(out + field::Vec4_x, 0.5f32 * (sum + diff));
        self.put_f32(out + field::Vec4_z, 0.5f32 * (sum - diff));
        self.wrapViewAngle(out + field::Vec4_x);
        self.wrapViewAngle(out + field::Vec4_z);
        if ((self.f32(out + field::Vec4_z) >= (3.1415927410125732f32 / 4.0f32))
            && (self.f32(out + field::Vec4_z) <= ((3.0f32 * 3.1415927410125732f32) / 4.0f32)))
            || ((self.f32(out + field::Vec4_z) <= (-3.1415927410125732f32 / 4.0f32))
                && (self.f32(out + field::Vec4_z) >= ((-3.0f32 * 3.1415927410125732f32) / 4.0f32)))
        {
            cosYaw = -yx / self.f32(out + field::Vec4_z).sin();
        } else {
            cosYaw = xx / self.f32(out + field::Vec4_z).cos()
        }
        self.put_f32(out + field::Vec4_y, (zx as f32).atan2(cosYaw));
        self.wrapViewAngle(out + field::Vec4_y);
        self.put_f32(out + field::Vec4_w, 1.0f32);
    }
}

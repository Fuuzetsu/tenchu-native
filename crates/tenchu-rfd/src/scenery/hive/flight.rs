//! The bee's collision center follows the circling and steering paths.
//! A vertical loop only moves the mesh.
use super::*;
use crate::random::Random;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Bee {
    pub center: [f32; 4],
    pub phase: i16,
    pub path: i16,
    pub flags: u16,
    pub index: i16,
    reserved: u32,
    pub hive: u32,
    turn: f32,
    angle: f32,
    rise: f32,
    vertical: f32,
    remaining: f32,
    radius: f32,
    height: f32,
    pub flight: i16,
    pad: i16,
}

pub(super) struct Flight<'a> {
    pub rng: &'a mut Random,
    pub bee: &'a mut Bee,
    pub pos: Vec4,
    pub yaw: f32,
    pub body_yaw: f32,
    pub pal: bool,
}

impl Flight<'_> {
    fn speed(&self) -> f32 {
        if self.pal { 8.4 } else { 7. }
    }
    pub fn advance(&mut self, destination: Vec4, chase: bool) -> bool {
        match (chase, self.bee.flight) {
            (false, 1) => self.circle(destination),
            (false, 2) => self.roll(),
            _ => self.steer(destination),
        }
        self.bee.remaining -= 1.;
        let done = self.bee.remaining < 0.;
        if done {
            self.bee.path = 1;
        }
        done
    }
    fn steer(&mut self, point: Vec4) {
        let speed = self.speed();
        let turn = if self.pal { 0.12566371 } else { 0.10471976 };
        let climb = if self.pal { 4.2 } else { 3.5 };
        let b = &mut self.bee;
        if b.path == 0 {
            b.angle = 0.;
            b.vertical = 0.;
            b.height = self.rng.unit() * 30. + 8.;
            b.path = 1;
        }
        if b.path == 1 {
            b.turn = 0.10471976;
            b.remaining = TAU / b.turn;
            b.radius = self.rng.unit() * 50. + 10.;
            b.rise = 0.12217305;
            if self.rng.below(100) < 50 {
                b.rise = -b.rise;
            }
            b.path = 2;
        }
        let mut center = Vec4::from_array(b.center);
        let desired = wrap((point.x - center.x).atan2(point.z - center.z));
        let angle = wrap(desired - self.yaw - PI).clamp(-turn, turn);
        self.yaw = wrap(self.yaw + angle);
        self.body_yaw = self.yaw;
        center.x -= self.yaw.sin() * speed;
        center.z -= self.yaw.cos() * speed;
        center.y += (point.y - center.y).clamp(-climb, climb);
        b.center = center.to_array();
        let heading = wrap(self.yaw + FRAC_PI_2);
        let side = b.angle.sin() * b.radius;
        b.angle = wrap(if b.index < 3 {
            b.angle + b.turn
        } else {
            b.angle - b.turn
        });
        self.pos = Vec4::new(
            center.x + heading.sin() * side,
            center.y + b.vertical.sin() * b.height,
            center.z + heading.cos() * side,
            0.,
        );
        b.vertical = wrap(b.vertical + b.rise);
    }
    fn circle(&mut self, hive: Vec4) {
        let speed = self.speed();
        let b = &mut self.bee;
        if b.path == 0 {
            b.turn = 0.13962634;
            b.angle = if self.rng.below(100) < 50 {
                b.turn
            } else {
                -b.turn
            };
            b.radius = self.rng.unit() * 4. + speed;
            b.height = self.rng.unit() * 2.;
            if self.pos.y > hive.y {
                b.height = -b.height;
            }
            b.path = 1;
        }
        if b.path == 1 {
            b.remaining = (TAU / b.turn) * (self.rng.unit() * 2.);
            b.path = 2;
        }
        self.yaw = wrap(self.yaw + b.angle);
        self.body_yaw = self.yaw;
        self.pos.x -= self.yaw.sin() * b.radius;
        self.pos.z -= self.yaw.cos() * b.radius;
        self.pos.y += b.height;
        b.center = self.pos.to_array();
    }
    fn roll(&mut self) {
        let b = &mut self.bee;
        if b.path == 0 {
            self.body_yaw = self.yaw;
            b.turn = 0.19634955;
            b.angle = if self.rng.below(100) < 50 {
                -b.turn
            } else {
                b.turn
            };
            b.rise = b.turn * 0.5;
            b.path = 1;
        }
        if b.path == 1 {
            b.remaining = (TAU * 2.) / b.rise;
            b.radius = self.rng.unit() * 30. + 30.;
            b.height = self.rng.unit() * 50. + 30.;
            b.path = 2;
        }
        let side = b.angle.sin() * b.radius;
        b.angle = wrap(b.angle + b.turn);
        let mut x = self.body_yaw.sin() * side;
        let mut z = self.body_yaw.cos() * side;
        let lateral = b.rise.sin() * b.height;
        b.rise = wrap(b.turn * 0.5 + b.rise);
        let heading = wrap(self.body_yaw + FRAC_PI_2);
        x += heading.sin() * lateral;
        z += heading.cos() * lateral;
        let point = Vec4::new(
            b.center[0] + x,
            b.center[1] + side * 0.5,
            b.center[2] + z,
            0.,
        );
        self.yaw = wrap((self.pos.x - point.x).atan2(self.pos.z - point.z));
        self.pos = point;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looping_in_place_keeps_the_old_contact_axis_until_pursuit() {
        let mut bee = Bee::zeroed();
        bee.flight = 2;
        bee.center = [7., 10., 12., 1.];
        let mut rng = Random(123);
        let mut flight = Flight {
            rng: &mut rng,
            pos: Vec4::from_array(bee.center),
            bee: &mut bee,
            yaw: 1.,
            body_yaw: 0.,
            pal: false,
        };
        for _ in 0..32 {
            assert!(!flight.advance(Vec4::ZERO, false));
        }
        assert_ne!(flight.pos.truncate(), Vec3::new(7., 10., 12.));
        assert_eq!(flight.bee.center, [7., 10., 12., 1.]);
        assert_eq!(flight.body_yaw, 1.);
        flight.bee.path = 0;
        flight.advance(Vec4::new(14., 80., -80., 1.), true);
        assert_eq!(flight.bee.center[1], 13.5);
        assert_eq!(flight.body_yaw, flight.yaw);
    }
}

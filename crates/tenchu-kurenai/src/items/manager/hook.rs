use super::{Item, State, Update};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::Ground,
    math::{normalized, sin_cos, wrap},
};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const REACH: f32 = 1070.;

#[derive(Debug, Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Anchor {
    pub point: Vec3,
    pub kind: i16,
}

impl Anchor {
    pub(crate) fn aim(&mut self, stage: &Stage, hand: Vec3, origin: Vec3, direction: Vec3) -> bool {
        let ray = direction * REACH;
        self.point = origin + ray;
        self.probe(stage, hand, origin, ray)
    }

    fn probe(&mut self, stage: &Stage, hand: Vec3, origin: Vec3, ray: Vec3) -> bool {
        let ground = Ground::new(stage);
        let mut count = REACH / ground.grid_size();
        let step = ray / count;
        let mut p = origin;
        let mut found = false;
        while count >= 1. {
            p += step;
            if ground.height(p).y <= p.y {
                if (p - hand).length() <= REACH {
                    self.point = p;
                    if step.x != 0. && step.z != 0. {
                        self.point += normalized(step.with_y(0.)) * -ground.grid_size();
                    }
                    self.kind = 0;
                    found = true;
                }
                break;
            }
            count -= 1.;
        }
        let hits = Query {
            mask: 0x60000,
            exclude: 0,
            player: false,
        }
        .search(&stage.groups, origin, self.point - origin, Search::Line);
        if let Some(hit) = hits
            .line
            .or_else(|| hits.near.filter(|h| h.distance.abs() < 30.))
            && (hit.position - hand).length() <= REACH
        {
            self.kind = hit.surface(&stage.groups).flags as i16;
            self.point = hit.position;
            found = self.kind & 8 == 0;
        }
        found
    }
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Rope {
    pub start: Vec3,
    pub target: Vec3,
    pub origin: Vec3,
    pub segments: i16,
    pub travel: f32,
    taut: bool,
    acceleration: Vec2,
    speed: Vec2,
    offset: Vec2,
}

fn add_offset(point: &mut Vec3, offset: Vec2, yaw: f32) {
    let (s, c) = sin_cos(wrap(yaw + FRAC_PI_2));
    point.x -= offset.x * s;
    point.z -= offset.x * c;
    point.y += offset.y;
}

impl Item {
    /// World-space points of the current strip. Drawing can repeat without
    /// advancing the hook or changing the frame count.
    pub fn rope_points(&self) -> Vec<Vec3> {
        self.rope_from(None)
    }

    pub(super) fn rope_from(&self, paused_hand: Option<Vec3>) -> Vec<Vec3> {
        let Some(rope) = self
            .rope
            .as_ref()
            .filter(|_| self.visible && !self.interrupted_attachment())
        else {
            return Vec::new();
        };
        if matches!(self.code, 0x273a | 0x2748) {
            return self.tether_points(rope);
        }
        let mut point = paused_hand.unwrap_or(rope.start);
        let mut points = Vec::new();
        if rope.taut || paused_hand.is_some() {
            let delta = self.body.position - point;
            let step = normalized(delta) * self.speed;
            let Some(axis) = [1, 0, 2].into_iter().find(|&i| step[i] != 0.) else {
                return points;
            };
            let segments = (delta[axis] / step[axis]) as i32 + 1;
            // The source writes the head position after emitting the last point.
            for _ in 0..=segments {
                points.push(point);
                point += step;
            }
        } else if rope.segments > 1 {
            let mut base = rope.start;
            let mut speed = rope.acceleration * (rope.travel / 2.);
            let mut offset = Vec2::ZERO;
            for i in 0..rope.segments {
                points.push(point);
                base += self.body.velocity;
                if i == rope.segments - 2 {
                    point = self.body.position;
                } else {
                    point = base;
                    speed -= rope.acceleration;
                    offset -= speed;
                    add_offset(&mut point, offset, self.angles.y);
                }
            }
        }
        points
    }

    pub(crate) fn launch_hook(
        &mut self,
        stage: &Stage,
        hand: Vec3,
        origin: Vec3,
        anchor: &mut Anchor,
        short: bool,
        yaw: f32,
    ) {
        self.body.position = origin;
        if !short {
            anchor.probe(stage, hand, origin, anchor.point - origin);
        }
        let delta = anchor.point - origin;
        self.speed = 30.;
        self.body.velocity = normalized(delta) * self.speed;
        let v = self.body.velocity;
        let travel = if v.y != 0. {
            delta.y / v.y
        } else if v.x != 0. {
            delta.x / v.x
        } else {
            delta.z
        };
        let acceleration = Vec2::new(0.05, 0.2);
        self.rope = Some(Rope {
            start: origin,
            origin,
            target: anchor.point,
            travel,
            acceleration,
            speed: acceleration * (travel / 2.),
            ..Default::default()
        });
        self.angles = Vec3::Y * yaw;
        self.state = State::HookFlight;
        self.step = 0;
    }

    pub(crate) fn hook_failed(&self) -> bool {
        self.body.flags & 0x400 != 0 || self.state == State::Kill
    }

    pub(super) fn hook(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        if self.state == State::Held {
            if self.step == 0 {
                self.body.flags |= 0x1000;
                self.angles = Vec3::new(-PI / 10., FRAC_PI_2, 0.);
                self.step = 2;
            } else if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 {
                self.body.flags |= 8;
            }
            // KaginawaHitCheck borrows the object position for its ray.
            // The model still uses its original translation on hand bone 7.
            self.body.position = Vec3::Y * 5.;
            self.visible = true;
            return;
        }
        if self.user_action != c.action {
            self.body.flags |= 8;
            return;
        }
        let rope = self.rope.as_mut().unwrap();
        match self.state {
            State::HookFlight => {
                rope.origin += self.body.velocity;
                if rope.target.y > rope.start.y {
                    self.body.flags |= 0x408;
                    return;
                }
                // The hit test uses the previous displayed head, including its curve.
                if self.body.position.y <= rope.target.y {
                    self.state = State::HookWait;
                    let target = rope.target;
                    ctx.spark(self, 0x62, target);
                } else {
                    rope.segments = rope.segments.wrapping_add(1);
                    self.body.position = rope.origin;
                    rope.speed -= rope.acceleration;
                    rope.offset -= rope.speed;
                    add_offset(&mut self.body.position, rope.offset, self.angles.y);
                    let v = self.body.velocity;
                    self.angles = Vec3::new(
                        crate::math::atan2(-v.y, (v.x * v.x + v.z * v.z).sqrt()),
                        crate::math::atan2(v.x, v.z),
                        0.,
                    );
                }
            }
            State::HookWait => {
                if rope.acceleration.y <= 0. {
                    self.body.flags |= 0x4000;
                    self.state = State::HookPull;
                }
                rope.acceleration -= Vec2::new(0.01, 0.03);
            }
            State::HookPull => {
                if c.action_flags & 0x200000000080 == 0 {
                    self.body.flags |= 8;
                    return;
                }
                rope.taut = true;
                rope.start = ctx.owner.model.bone_position(9);
                self.visible = true;
                return;
            }
            _ => unreachable!(),
        }
        if self.rope.as_ref().unwrap().segments > 1 {
            self.frames = self.frames.wrapping_add(1);
        }
        self.visible = true;
    }
}

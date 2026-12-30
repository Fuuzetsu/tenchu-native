use super::{Hit, Item, Rope, State, Update, Vec3, projectile::orientation};
use crate::math::{normalized, sin_cos, wrap};
use std::f32::consts::FRAC_PI_2;

const SPEED: f32 = 48.;
const STEPS: f32 = 800. / SPEED;

fn curve(direction: Vec3, yaw: f32, bend: &mut f32) -> Vec3 {
    let (s, c) = sin_cos(wrap(FRAC_PI_2 + yaw));
    *bend -= 0.1;
    let mut movement = direction * SPEED;
    movement.x += *bend * s;
    movement.z += *bend * c;
    movement.y -= *bend;
    movement
}

impl Item {
    /// The pause callbacks can differ from the last running draw request.
    pub fn display_rope(&self, world: &crate::world::World) -> Vec<Vec3> {
        if !world.mission.game.paused {
            return self.rope_points();
        }
        // KaginawaRopeWait switches the pause callback to Run3 before
        // drawing a final Run2. Run3 starts at the owner's current hand.
        if self.state == State::HookPull {
            let poses = &world.mission.combat.poses;
            let hand = self
                .owner
                .and_then(|id| poses.get(&id))
                .map(|p| p.bones[9].w_axis.truncate());
            return self.rope_from(hand);
        }
        // TetubisiReturnPause starts at the head and ignores the flight step.
        if self.state != State::RopeReturn || self.step == 0 {
            return self.rope_points();
        }
        if self.interrupted_attachment() {
            return Vec::new();
        }
        let mut point = self.body.position;
        let (mut x, mut z) = (0., 0.);
        let mut points = Vec::new();
        let mut count = self.travel;
        while count > 0. && count.is_finite() {
            points.push(point);
            point.x += 20. * sin_cos(x).0;
            point.z += 20. * sin_cos(z).0;
            x = wrap(x + std::f32::consts::PI / 90.);
            z = wrap(z + std::f32::consts::PI / 45.);
            count -= 1.;
        }
        points
    }

    pub(super) fn tether_points(&self, rope: &Rope) -> Vec<Vec3> {
        let mut count = STEPS;
        let mut point = rope.target;
        let mut bend = 2.;
        let mut points = Vec::new();
        if self.state == State::RopeReturn && self.step != 0 {
            return points;
        }
        while self.travel < count {
            points.push(point);
            point += curve(self.direction, self.angles.y, &mut bend);
            count -= 1.;
        }
        if points.len() < 2 {
            points.clear();
        }
        points
    }

    fn tether_interrupted(&mut self, ctx: &Update) -> bool {
        let c = &ctx.owner.actor;
        if c.action != self.user_action || c.action_flags2 & 0x1000000 != 0 {
            self.body.flags |= 8;
            return true;
        }
        false
    }

    pub(super) fn tether(&mut self, ctx: &mut Update) {
        if self.tether_interrupted(ctx) {
            return;
        }
        let snare = self.code == 0x2748;
        if self.step == 0 {
            self.body.radius = 20.;
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.collision_flags |= 5;
            o.attack_filter |= 2;
            o.strike.flags = if snare { 0x222c0 } else { 0x22340 };
            o.strike.damage = if snare { 10. } else { 0. };
            // The stage tasks can change the ray between releasing the
            // rope and this first item update. Only mode 6 iron spikes
            // follow the owner's body instead of taking a sight reading.
            self.aim_point = (snare || self.mode != 6).then(|| ctx.sight_target(2000.));
            if snare {
                let hand = ctx.owner.model.bone_position(9);
                self.body.position.x = hand.x;
                self.body.position.z = hand.z;
            }
            self.direction = if let Some(target) = self.aim_point {
                normalized(target - self.body.position)
            } else {
                let (s, c) = sin_cos(wrap(ctx.owner.model.rotation.y));
                normalized(Vec3::new(-s, -0.1, -c))
            };
            self.angles = orientation(-self.direction);
            self.travel = STEPS;
            self.speed = SPEED;
            self.drift = 2.;
            let mut rope = Rope::default();
            rope.target = self.body.normal;
            self.rope = Some(rope);
            self.step = 1;
        } else if self.step == 1 {
            self.rope.as_mut().unwrap().target = self.body.position;
            self.step = 2;
        }
        self.body.velocity = curve(self.direction, self.angles.y, &mut self.drift);
        let hit = self.body.sweep(ctx.stage);
        self.travel -= 1.;
        if hit != 0 || self.travel <= if snare { 1. } else { 0. } {
            self.body.flags |= 0x400;
            self.state = State::RopeReturn;
            self.step = 0;
        }
        ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
            center: self.body.position,
            radius: 20.,
        };
        self.visible = true;
    }

    pub(super) fn tether_return(&mut self, ctx: &mut Update) {
        if self.tether_interrupted(ctx) {
            return;
        }
        if self.step == 0 {
            let height = self.rope.as_ref().unwrap().target.y;
            let delta = ctx.owner.model.bone_position(17).with_y(height) - self.body.position;
            self.body.velocity = normalized(delta) * self.speed;
            // Return timing compares signed components, including the zero case.
            let horizontal = if delta.x > delta.z { 0 } else { 2 };
            let axis = if delta.y > delta[horizontal] {
                1
            } else {
                horizontal
            };
            self.travel = delta[axis] / self.body.velocity[axis];
            self.remove(ctx.combat);
            self.step = 1;
        }
        self.body.position += self.body.velocity;
        self.rope.as_mut().unwrap().target = self.body.position;
        self.visible = true;
        self.travel -= 1.;
        if self.travel <= 0. {
            self.body.flags |= 0x10008;
        }
    }
}

use super::{Enemy, navigation::forward};
use crate::{
    Stage,
    collision::enemy_eyes,
    math::{normalized, wrap},
    mission::Mission,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{Result, kurenai::patrol::Placement};

impl Enemy {
    pub(crate) fn turn_toward(&mut self, heading: f32, limit: f32) {
        let c = &self.unit.actor;
        if c.target.is_some() {
            let turn = wrap(heading - c.rotation.y);
            self.unit.turn(turn.clamp(-limit, limit));
        }
    }

    fn recover_route(&mut self) {
        self.state.patrol.blocked = 0;
        self.unit.actor.flags |= 0x80000;
        self.state.patrol.wait = 360;
    }

    fn restart_route(
        &mut self,
        row: &Placement,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.state.placement_flags |= 0x400;
        self.start_command(row, m, timer)?;
        self.state.patrol.wall_step = 0;
        Ok(())
    }

    fn can_jump(&self, stage: &Stage, m: &Mission, heading: f32) -> bool {
        let c = &self.unit.actor;
        !matches!(c.category, 5100..9000 | 9300)
            && c.flags & 0x1000 == 0
            && self.jump_wall(stage, m, heading)
    }

    fn check_steps(&mut self, difficulty: i16) -> bool {
        let limit = match difficulty {
            1 => 20,
            2 => 15,
            _ => return false,
        };
        let c = &mut self.unit.actor;
        if c.footstep_count <= limit {
            return false;
        }
        self.state.escape_heading = self.unit.model.rotation.y;
        c.footstep_count = 0;
        c.behavior_step = 80;
        true
    }

    /// A true result skips the rest of the patrol's perception checks.
    pub fn walk_to_goal(
        &mut self,
        stage: &Stage,
        row: &Placement,
        turn: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        self.state.buttons = 0;
        if self.state.patrol.command == 5 && self.check_steps(m.difficulty) {
            return Ok(false);
        }
        let c = &self.unit.actor;
        let delta = self.state.goal - c.position;
        if delta.x * delta.x + delta.z * delta.z < 1600. {
            let p = &mut self.state.patrol;
            let frames = p.frames;
            p.frames = frames.wrapping_sub(1);
            if frames <= 0 {
                p.advance();
            }
            return Ok(false);
        }
        let yaw = c.rotation.y;
        match self.state.patrol.wall_step {
            0 => {
                if self.danger(stage, m, yaw, 30.) {
                    self.recover_route();
                    return Ok(false);
                }
                self.state.buttons = if self.state.patrol.command == 11 {
                    0x1002
                } else {
                    0x1000
                };
                let d = c.position - self.state.goal;
                if c.flags & 0x10000 == 0 {
                    self.turn_toward(wrap(d.x.atan2(d.z)), turn);
                }
                let c = &self.unit.actor;
                if c.action_flags2 & 0x400 != 0 {
                    if c.faces_wall() && self.can_jump(stage, m, c.rotation.y) {
                        self.state.buttons |= 0x40;
                    } else if let Some((heading, side)) = c.wall_angles(self.state.goal) {
                        let p = &mut self.state.patrol;
                        p.wall_heading = heading;
                        p.wall_turn = side;
                        p.wall_step = 10;
                        p.wall_attempts = 0;
                    } else {
                        self.recover_route();
                    }
                } else {
                    self.state.patrol.blocked = 0;
                }
            }
            10 | 11 => {
                let p = &mut self.state.patrol;
                if p.wall_step == 10 {
                    p.probe = 18;
                    p.blocked = 0;
                    p.wall_step = 11;
                }
                return self.follow_wall(stage, row, turn, m, timer);
            }
            12 | 13 => {
                let p = &mut self.state.patrol;
                p.blocked = p.blocked.wrapping_sub(1);
                p.wall_step = if p.blocked < 0 { 10 } else { 13 };
                let side = p.wall_turn;
                self.turn_toward(side, 0.66 * turn);
            }
            20 => {
                self.state.patrol.blocked = 30;
                self.state.patrol.wall_step = 21;
            }
            21 => {
                let p = &mut self.state.patrol;
                p.blocked = p.blocked.wrapping_sub(1);
                if p.blocked < 0 {
                    p.wall_step = 22;
                }
                let heading = wrap(p.wall_heading + PI);
                self.turn_toward(heading, 0.66 * turn);
            }
            22 => {
                if self.can_jump(stage, m, yaw) {
                    self.state.buttons |= 0x1040;
                }
                self.state.patrol.wall_step = 0;
            }
            _ => (),
        }
        Ok(false)
    }

    fn follow_wall(
        &mut self,
        stage: &Stage,
        row: &Placement,
        turn: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &self.unit.actor;
        if self.danger(stage, m, c.rotation.y, 30.) {
            self.recover_route();
            return Ok(false);
        }
        let p = &self.state.patrol;
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if c.wall_normal.x != 0.0 || c.wall_normal.z != 0.0 {
                if p.wall_attempts >= 4 && m.random.draw(timer()) & 1 != 0 {
                    self.recover_route();
                    return Ok(false);
                }
                let away = forward(p.wall_turn);
                if c.wall_normal.dot(away) < -0.5 {
                    let wall = p.wall_heading;
                    let attempts = p.wall_attempts;
                    if c.faces_wall() && self.can_jump(stage, m, c.rotation.y) {
                        let blocked = &mut self.state.patrol.blocked;
                        *blocked = blocked.wrapping_add(1);
                        if *blocked < 0 {
                            self.state.buttons |= 0x40;
                            return Ok(false);
                        }
                    }
                    self.state.patrol.blocked = 0;
                    let origin = c.stage_position - Vec3::Y * 60. + 150. * forward(wall);
                    if attempts >= 3 {
                        self.restart_route(row, m, timer)?;
                        return Ok(false);
                    }
                    let p = &mut self.state.patrol;
                    if enemy_eyes(stage, origin, away * 200., 0x840000, 0) {
                        p.wall_turn = -p.wall_heading;
                        p.wall_heading = c.rotation.y;
                    } else {
                        p.wall_turn = wrap(p.wall_turn + PI);
                    }
                    p.wall_step = 12;
                    p.blocked = 30;
                    p.wall_attempts += 1;
                    return Ok(false);
                }
            }
        } else {
            self.state.patrol.blocked = 0;
        }
        let p = &mut self.state.patrol;
        let probe = p.probe;
        p.probe = p.probe.wrapping_sub(1);
        if probe > 0 {
            // The source turns twice and returns before checking for evidence.
            let side = p.wall_turn;
            self.turn_toward(side, turn);
            self.turn_toward(side, 0.66 * turn);
            self.state.buttons = 0x1000;
            return Ok(true);
        }
        let heading = p.wall_heading;
        let origin = c.stage_position - Vec3::Y * 80.;
        let direction = -forward(heading);
        let angle = direction.dot(normalized(self.state.goal - c.stage_position));
        if angle < 0. {
            self.restart_route(row, m, timer)?;
        } else if angle < 0.3 && self.can_jump(stage, m, wrap(heading + PI)) {
            self.state.patrol.wall_step = 20;
        } else if !enemy_eyes(stage, origin, direction * 100., 0x840000, 0) {
            self.state.patrol.probe = 6;
            self.state.patrol.wall_step = 11;
            self.state.buttons |= 0x1000;
        } else {
            self.restart_route(row, m, timer)?;
        }
        Ok(false)
    }
}

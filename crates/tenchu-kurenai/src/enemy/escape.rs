use super::{Enemy, Roster, chase::horizontal};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;

impl Enemy {
    pub(super) fn try_escape(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        if m.game.cutscene_status & 4 != 0 || self.state.escape_state < 0 {
            return Ok(false);
        }
        let c = &self.unit.actor;
        let t = roster
            .actor(c.target, player)
            .ok_or("Missing Kurenai escape target")?;
        if self.state.escape_state == 0 {
            if c.life < 0.3 * c.maximum_life {
                if m.random.integer(100, timer()) < 20 {
                    if t.actor.life > 0.4 * t.actor.maximum_life {
                        self.state.escape_frames = 0;
                        self.state.escape_state = 1;
                        self.state.escape_step = 0;
                        return Ok(true);
                    }
                } else {
                    self.state.escape_state = -1;
                }
            }
        } else {
            self.state.escape_frames = self.state.escape_frames.wrapping_add(1);
            if self.state.escape_frames < 600 {
                self.run_away(data, stage, t, false, m, timer);
                return Ok(true);
            }
            self.state.escape_state = -1;
        }
        Ok(false)
    }

    fn escape_turn(&mut self, angle: f32, left: bool) {
        let yaw = self.unit.actor.rotation.y;
        self.state.movement_buttons = if left { 0x8000 } else { 0x2000 };
        self.state.escape_heading = wrap(if left { yaw - angle } else { angle + yaw });
        self.state.escape_step = 3;
    }

    pub(super) fn run_away(
        &mut self,
        data: &Resources,
        stage: &Stage,
        target: &Actor,
        quiet: bool,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        if self.unit.actor.flags & 0x10000 != 0 {
            return;
        }
        if self.state.escape_step == 0 {
            if !quiet {
                self.unit.voice(data, m, 16, timer);
            }
            self.state.patrol.blocked = 12;
            self.state.escape_step = 1;
        }
        let d = target.actor.position - self.unit.actor.position;
        let heading = wrap(crate::math::atan2(d.x, d.z));
        if self.state.escape_step == 1 {
            self.unit
                .turn(wrap(heading - self.unit.actor.rotation.y) * 0.1);
            let delay = &mut self.state.patrol.blocked;
            *delay = delay.wrapping_sub(1);
            if *delay > 0 {
                return;
            }
            self.state.escape_step = 2;
        }
        let speed = data.character(&self.unit.actor).turn;
        match self.state.escape_step {
            2 => {
                self.turn_toward(heading, speed);
                let c = &self.unit.actor;
                let yaw = c.rotation.y;
                self.state.buttons = 0x1000;
                if self.danger(stage, m, yaw, 20.) {
                    self.escape_turn(PI, m.random.draw(timer()) & 1 != 0);
                } else if (c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0) && c.faces_wall() {
                    if self.can_jump(stage, m, yaw) {
                        self.state.buttons |= 0x40;
                        return;
                    }
                    let frames = &mut self.state.patrol.blocked;
                    *frames = frames.wrapping_add(1);
                    if *frames > 10 {
                        let n = c.wall_normal;
                        let wall = wrap(crate::math::atan2(-n.x, -n.z));
                        self.escape_turn(FRAC_PI_2, wrap(wall - yaw) < 0.);
                    }
                }
            }
            3 => {
                if (self.state.escape_heading - self.unit.actor.rotation.y).abs() <= 0.034906585 {
                    self.state.patrol.blocked = 0;
                    self.state.escape_step = 2;
                } else {
                    self.turn_toward(self.state.escape_heading, speed);
                }
                self.state.buttons = 0x1000;
            }
            _ => (),
        }
    }

    pub(super) fn bs02_run(&mut self, data: &Resources, t: &Actor) {
        // The fourth point on the stack isn't included in the search.
        let points = [
            Vec3::new(11100., -580., -2300.),
            Vec3::new(11450., -600., -950.),
            Vec3::new(13700., -600., -1060.),
        ];
        match self.state.behavior_time {
            0 => {
                let mut best = 0;
                for i in 1..3 {
                    if horizontal(points[i] - t.actor.position)
                        > horizontal(points[best] - t.actor.position)
                    {
                        best = i;
                    }
                }
                self.state.patrol.counter = best as i16;
                self.state.behavior_time = 1;
            }
            1 => {
                let c = &self.unit.actor;
                let d = c.position - points[self.state.patrol.counter as usize];
                self.turn_toward(wrap(crate::math::atan2(d.x, d.z)), data.character(c).turn);
                if horizontal(d) < 10000. {
                    self.unit.actor.behavior_step = 10;
                }
                self.state.buttons = 0x1000;
            }
            _ => (),
        }
    }
}

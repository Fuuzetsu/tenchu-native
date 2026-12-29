use super::{Enemy, Mission, Roster, Stage};
use crate::{
    enemy::{Patrol, chase::horizontal},
    math::wrap,
};
use tenchu_assets::{Result, kurenai::patrol::Route};

impl Enemy {
    fn mission_command(
        &mut self,
        route: &Route,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let s = &mut self.state;
        let c = &self.unit.actor;
        if s.placement_flags & 0x400 != 0 {
            s.mission_index = Patrol::nearest_point(route, c.position, &m.master)?;
            s.placement_flags &= !0x400;
        }
        for _ in 0..route.commands.len() {
            let cmd = *route
                .commands
                .get(usize::from(s.mission_index))
                .ok_or("Invalid Kurenai tail route index")?;
            s.mission_command = cmd.code;
            m.random.integer(100, timer());
            match cmd.code {
                1 | 2 => s.patrol.frames = cmd.frames,
                3..=5 | 8 | 11 => s.patrol.set_destination(cmd, c.rotation.y, &mut s.goal),
                38 => {
                    s.mission_index = cmd.angle;
                    continue;
                }
                _ => (),
            }
            s.patrol.flags |= 0x80000000;
            return Ok(());
        }
        Err("Cyclic immediate Kurenai tail route branch".into())
    }

    fn advance_mission(&mut self) {
        self.state.mission_index = self.state.mission_index.wrapping_add(1);
        self.state.patrol.flags &= 0x7fffffff;
    }

    pub(super) fn tail_route(
        &mut self,
        roster: &Roster,
        stage: &Stage,
        turn: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.state.behavior_time == 0 {
            self.state.patrol.flags &= 0x7fffffff;
            self.state.behavior_time = 1;
        }
        if self.state.behavior_time == 1 {
            if self.state.patrol.flags & 0x80000000 == 0 {
                let route = roster
                    .layout
                    .tail_route
                    .as_ref()
                    .ok_or("Missing Kurenai tail route")?;
                self.mission_command(route, m, timer)?;
            }
            let s = &mut self.state;
            let p = &mut s.patrol;
            let c = &mut self.unit.actor;
            match s.mission_command {
                1 if p.expired() => self.advance_mission(),
                3 | 4 | 8 => {
                    if let Some(buttons) = p.turn_buttons(self.unit.model.rotation.y, turn) {
                        s.buttons = buttons;
                    } else if p.expired() {
                        self.unit.set_yaw(wrap(p.heading));
                        self.advance_mission();
                    }
                }
                5 | 11 => {
                    if horizontal(s.goal - c.position) < 1600. {
                        if p.expired() {
                            self.advance_mission();
                        }
                    } else {
                        s.buttons = if s.mission_command == 11 {
                            0x1002
                        } else {
                            0x1000
                        };
                        self.face_goal(turn);
                        let c = &self.unit.actor;
                        let p = &mut self.state.patrol;
                        if c.action_flags2 & 0x400 == 0 {
                            p.blocked = 0;
                        } else if !c.faces_wall() {
                            let old = p.blocked;
                            p.blocked = p.blocked.wrapping_add(1);
                            if old > 60 && self.can_jump(stage, m, c.rotation.y) {
                                self.state.buttons |= 0x40;
                            }
                        }
                    }
                }
                2 if c.flags & 0x10000 == 0 => {
                    s.buttons = 0x100000;
                    c.behavior_step = 5;
                }
                _ => (),
            }
        } else {
            // These two cases change the ordinary patrol index and phase.
            let c = &mut self.unit.actor;
            match self.state.behavior_time {
                5 if c.action_flags2 & 4 != 0 => c.behavior_step = c.behavior_step.wrapping_add(1),
                6 => (),
                _ => return Ok(()),
            }
            if self.state.patrol.expired() {
                self.state.patrol.advance();
                c.behavior_step = 1;
            }
        }
        Ok(())
    }
}

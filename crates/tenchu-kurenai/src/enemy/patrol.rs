//! Patrol script registers and immediate branches.
use super::{Enemy, Master};
use crate::{math::wrap, mission::Mission};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{
    Result,
    kurenai::patrol::{Command, Placement, Route},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Patrol {
    pub route: u16,
    pub index: u16,
    pub command: u16,
    pub frames: i16,
    pub heading: f32,
    pub flags: u32,
    pub wait: i16,
    pub look: i16,
    pub prior_turn: u16,
    /// Also the current talk action while waiting for a conversation.
    pub counter: i16,
    pub wall_step: i16,
    pub wall_heading: f32,
    pub wall_turn: f32,
    /// Also the requested participant number during a conversation.
    pub wall_attempts: i16,
    pub blocked: i16,
    pub probe: i32,
}

fn address(route: &Route, index: u16) -> u32 {
    route.address + 20 * u32::from(index)
}

impl Patrol {
    pub fn advance(&mut self) {
        self.index = self.index.wrapping_add(1);
        self.flags &= !0x80000000;
    }

    fn route<'a>(&self, row: &'a Placement) -> Result<&'a Route> {
        row.routes
            .get(usize::from(self.route))
            .ok_or_else(|| format!("Invalid Kurenai patrol route {}", self.route))
    }

    pub fn current(&self, row: &Placement) -> Result<Command> {
        self.route(row)?
            .commands
            .get(usize::from(self.index))
            .copied()
            .ok_or_else(|| {
                format!(
                    "Invalid Kurenai patrol command {} in route {}",
                    self.index, self.route
                )
            })
    }

    pub fn nearest(&self, row: &Placement, position: Vec3, master: &Master) -> Result<u16> {
        Self::nearest_point(self.route(row)?, position, master)
    }

    pub(super) fn nearest_point(route: &Route, position: Vec3, master: &Master) -> Result<u16> {
        let mut best = 3.40282e38;
        let mut nearest = 0;
        for (i, cmd) in route.commands.iter().enumerate() {
            if cmd.flags & 1 != 0 {
                let x = *master
                    .counters
                    .get(&address(route, i as u16))
                    .unwrap_or(&cmd.x);
                let dx = position.x - 10. * f32::from(x);
                let dz = position.z - 10. * f32::from(cmd.z);
                let square = dx * dx + dz * dz;
                if best > square {
                    best = square;
                    nearest = i as u16;
                }
            }
            if cmd.flags & 2 != 0 {
                return Ok(nearest);
            }
        }
        Err("Unterminated Kurenai nearest patrol search".into())
    }

    pub(super) fn set_destination(&mut self, cmd: Command, yaw: f32, goal: &mut Vec3) {
        match cmd.code {
            3 | 4 => {
                self.heading = wrap(yaw + if cmd.code == 3 { FRAC_PI_2 } else { -FRAC_PI_2 });
                self.set_turn(cmd.code == 3);
                self.frames = cmd.frames;
            }
            5 | 11 => {
                if cmd.code == 5 {
                    self.probe = 0;
                }
                goal.x = 10. * f32::from(cmd.x);
                goal.z = 10. * f32::from(cmd.z);
                self.frames = cmd.frames;
            }
            8 => {
                self.heading = wrap(f32::from(cmd.angle) * 0.017453292);
                self.set_turn(if cmd.option == 0 {
                    wrap(self.heading - yaw) > 0.0
                } else {
                    cmd.option & 1 == 0
                });
                self.frames = cmd.frames;
            }
            _ => (),
        }
    }

    fn set_turn(&mut self, positive: bool) {
        if positive {
            self.flags |= 1;
        } else {
            self.flags &= !1;
        }
    }

    pub fn branch(&mut self, row: &Placement, master: &mut Master) -> Result<()> {
        let cmd = self.current(row)?;
        let key = address(self.route(row)?, self.index);
        let counter = master.counters.entry(key).or_insert(cmd.x);
        let old = *counter;
        match self.command {
            19 | 20 => {
                let next = if self.command == 19 {
                    *counter = old.wrapping_add(1);
                    old < cmd.frames
                } else {
                    master.patrol_signal & 1u32.wrapping_shl(cmd.frames as u32) == 0
                };
                if next {
                    self.advance();
                } else {
                    self.route = cmd.angle;
                    self.index = cmd.option as u16;
                    *counter = 0;
                    self.flags &= !0x80000000;
                }
            }
            22 => {
                if old >= cmd.frames {
                    *counter = 0;
                    self.advance();
                } else {
                    *counter = old.wrapping_add(1);
                    self.index = cmd.angle;
                    self.flags &= !0x80000000;
                }
            }
            _ => return Err(format!("Not a Kurenai counter command {}", self.command)),
        }
        Ok(())
    }
}

impl Enemy {
    pub fn change_route(&mut self) {
        let s = &mut self.state;
        if s.placement_flags & 0x200 != 0 {
            return;
        }
        let condition = (s.placement_flags >> 7) & 7;
        if s.behavior_history & [0, 7, 13, 15, 17, 23, 29, 31][condition as usize] != 0 {
            s.patrol.route = 1;
            s.patrol.index = 0;
            s.behavior_history = 0;
            s.placement_flags |= 0x200;
        }
    }

    pub fn start_command(
        &mut self,
        row: &Placement,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        let p = &mut s.patrol;
        if s.placement_flags & 0x400 != 0 {
            p.index = p.nearest(row, c.position, &m.master)?;
            s.placement_flags &= !0x400;
            c.action_flags2 &= !0x80000000000;
        }
        let mut signal = false;
        let mut jumped = false;
        // These opcodes call initialization again before returning to the task.
        let mut remaining = row.routes.iter().map(|r| r.commands.len()).sum::<usize>();
        loop {
            if remaining == 0 {
                return Err("Cyclic immediate Kurenai patrol branch".into());
            }
            remaining -= 1;
            let cmd = p.current(row)?;
            let choice = m.random.integer(100, timer());
            p.command = match cmd.code {
                9 => match choice {
                    ..40 => 3,
                    40..80 => 4,
                    80..95 => 6,
                    _ => 7,
                },
                10 => {
                    if choice < 50 {
                        3
                    } else {
                        4
                    }
                }
                code => code,
            };
            match p.command {
                0 | 24 => (),
                1 | 2 | 6 | 7 | 17 => p.frames = cmd.frames,
                14 => {
                    p.frames = m.random.integer(120, timer()) as i16;
                    p.counter = 0;
                    c.step = 0;
                }
                3..=5 | 8 | 11 => {
                    p.set_destination(
                        Command {
                            code: p.command,
                            ..cmd
                        },
                        c.rotation.y,
                        &mut s.goal,
                    );
                    if matches!(p.command, 5 | 11) {
                        p.wall_step = 0;
                    }
                }
                12 | 13 | 15 | 19..=22 => p.frames = 0,
                16 | 18 | 38 | 39 => {
                    jumped = true;
                    match p.command {
                        16 => {
                            m.master.patrol_signal = 1u32.wrapping_shl(u32::from(cmd.angle));
                            p.index = p.index.wrapping_add(1);
                            signal = true;
                        }
                        18 => {
                            p.route = cmd.angle;
                            p.index = cmd.option as u16;
                            s.placement_flags &= !0x200;
                        }
                        38 => p.index = cmd.angle,
                        _ => {
                            let y = 10. * f32::from(cmd.frames);
                            let take = if cmd.angle == 0 {
                                c.position.y > y
                            } else {
                                c.position.y < y
                            };
                            p.index = if take {
                                cmd.option as u16
                            } else {
                                p.index.wrapping_add(1)
                            };
                        }
                    }
                    continue;
                }
                23 => {
                    p.frames = cmd.frames;
                    p.counter = 0;
                }
                _ if !jumped => return Ok(()),
                _ => (),
            }
            if signal {
                p.frames = 0;
            }
            p.flags |= 0x80000000;
            return Ok(());
        }
    }
}

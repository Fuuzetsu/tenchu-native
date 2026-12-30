use super::{Enemy, Patrol, Roster};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use tenchu_assets::Result;

impl Patrol {
    pub(super) fn expired(&mut self) -> bool {
        let n = self.frames;
        self.frames = n.wrapping_sub(1);
        n <= 0
    }

    fn look_expired(&mut self) -> bool {
        let n = self.look;
        self.look = n.wrapping_sub(1);
        n < 0
    }

    pub(super) fn turn_buttons(&self, yaw: f32, speed: f32) -> Option<u32> {
        let remaining = wrap(self.heading - yaw);
        if self.flags & 1 != 0 {
            if remaining < 0. || wrap(self.heading - wrap(yaw + 0.66 * speed)) >= 0. {
                return Some(0x2000);
            }
        } else if remaining > 0. || wrap(self.heading - wrap(yaw - 0.66 * speed)) <= 0. {
            return Some(0x8000);
        }
        None
    }
}

impl Enemy {
    pub(super) fn choose_item(&mut self, recover: bool) -> bool {
        let choices: &[i16] = if recover {
            &[10064, 10063, 10001]
        } else {
            &[10003, 10006, 10061, 10091]
        };
        for &item in choices {
            if self.unit.actor.inventory.count(item) != 0 {
                self.state.selected_item = item;
                return true;
            }
        }
        false
    }

    pub(crate) fn think(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        (player, technique, other): (&Actor, bool, Option<&super::OtherHero<'_>>),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.seeking_help(m) {
            self.run_away(data, stage, player, true, m, timer);
            return Ok(());
        }
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        if !matches!(c.think, 3 | 13) {
            s.think_time = 0;
        }
        if !matches!(c.think, 3 | 4) {
            s.think_step = 0;
        }
        match c.think {
            0 => {
                s.behavior_history |= match c.behavior_state {
                    7 => 7,
                    8..=16 => 0xd,
                    17 => 0x11,
                    _ => 0,
                };
                match c.behavior_state {
                    1 => {
                        if self.idle_profile(roster, data, stage, player, m)? {
                            return Ok(());
                        }
                        self.change_route();
                        let c = &mut self.unit.actor;
                        if c.flags & 0xc0000 == 0x40000 {
                            return self.patrol_script(roster, data, stage, player, m, timer);
                        }
                        let p = &mut self.state.patrol;
                        if c.flags & 0x40000 != 0 {
                            let wait = p.wait;
                            p.wait = wait.wrapping_sub(1);
                            if wait < 0 && c.flags & 0x30000 == 0 {
                                c.behavior_step = 0;
                                p.flags &= !0x80000000;
                                c.flags &= !0x80000;
                                return Ok(());
                            }
                        }
                        self.state.placement_flags |= 0x400;
                        match c.guard.mode {
                            44 => self.reset_behavior(15),
                            45 => self.tail_normal(roster, data, stage, player, m, timer)?,
                            1..=16 | 46 => self.boss_normal(roster, data, player, m)?,
                            17..=43 | 47..=54 => {
                                self.normal(roster, data, stage, player, m, timer)?
                            }
                            _ => (),
                        }
                    }
                    2 | 3 => self.lured(roster, data, stage, player, m, timer)?,
                    4 => self.watch_fireworks(data, m)?,
                    5..=14 | 17 if c.guard.mode == 45 => {
                        self.tail_reaction(roster, data, stage, player, m, timer)?
                    }
                    5..=13 if c.guard.mode == 44 => self.reset_behavior(15),
                    15 | 16 => self.follow(data, stage, &player.actor, m, timer),
                    5..=14 | 17 if c.guard.mode == 54 => c.behavior_state = 1,
                    5..=7 if matches!(c.guard.mode, 1..=13 | 46) => {
                        self.boss_normal(roster, data, player, m)?
                    }
                    5 | 6 if matches!(c.guard.mode,14..=43|47..=53) => {
                        self.investigate(roster, data, stage, player, m, timer)?
                    }
                    7 if matches!(c.guard.mode,14..=43|47..=53) => {
                        self.sighting(roster, data, stage, player, m, timer)?
                    }
                    8..=13 if matches!(c.guard.mode, 1..=43 | 46..=53) => {
                        self.precaution(roster, data, stage, (player, technique), m, timer)?
                    }
                    14 | 17 if matches!(c.guard.mode, 40..=43) => {
                        self.civilian_alarm(roster, data, stage, player, m, timer)?
                    }
                    14 | 17 if matches!(c.guard.mode,1..=39|44|46..=53) => {
                        self.engage(roster, data, stage, (player, technique, other), m, timer)?
                    }
                    _ => (),
                }
            }
            3 => {
                if c.behavior_state > 7 && s.hang_retreat != 0 {
                    s.buttons = 0x4000;
                } else {
                    if c.behavior_state > 7 {
                        s.retreat_delay = 60;
                    }
                    s.movement_buttons = 0;
                    s.buttons = 0x1000;
                }
            }
            4 | 13 => {
                s.behavior_time = 0;
                c.behavior_step = 0;
                if c.think == 4 {
                    self.combo_think(m, timer);
                }
            }
            11 => c.behavior_step = 10,
            _ => (),
        }
        Ok(())
    }

    fn patrol_script(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        if c.flags & 0x8000 != 0 {
            self.state.buttons = 0x200;
            return Ok(());
        }
        if c.action_flags2 & 0x80000000000 == 0 {
            if c.life > 0.9 * c.maximum_life || !(1000..5100).contains(&c.category) {
                c.action_flags2 |= 0x80000000000;
            }
            if c.flags & 0x30000 != 0 {
                if self.choose_item(true) {
                    self.state.buttons = 0x10;
                    return Ok(());
                }
                self.unit.actor.action_flags2 |= 0x80000000000;
            }
        }
        let c = &mut self.unit.actor;
        if c.behavior_step == 0 {
            self.state.patrol.flags &= !0x80000000;
            self.state.behavior_time = 0;
            c.behavior_step = 1;
        }
        if c.behavior_step == 1 {
            let row = &roster.layout.placements[self.state.placement];
            if self.state.patrol.flags & 0x80000000 == 0 {
                self.start_command(row, m, timer)?;
            }
            let c = &mut self.unit.actor;
            let p = &mut self.state.patrol;
            let cmd = p.current(row)?;
            let turn = data.character(c).turn;
            let ready = c.flags & 0x10000 == 0;
            match p.command {
                1 | 17 => {
                    if p.expired() {
                        p.advance();
                    }
                }
                3 | 4 | 8 => {
                    if let Some(buttons) = p.turn_buttons(c.rotation.y, turn) {
                        self.state.buttons = buttons;
                    } else if p.expired() {
                        self.unit.set_yaw(wrap(p.heading));
                        p.advance();
                    }
                }
                5 | 11 => {
                    let turn = self.patrol_turn(m, turn);
                    if self.walk_to_goal(stage, row, turn, m, timer)? {
                        return Ok(());
                    }
                }
                2 | 6 | 7 | 14 | 23 if ready => {
                    (self.state.buttons, c.behavior_step) = match p.command {
                        2 => (0x100000, 5),
                        6 => (0x80000, 5),
                        7 => (0x800000, 70),
                        14 => (0x1000000, 50),
                        _ => (0x10000000, 60),
                    };
                }
                12 | 13 | 21 if ready => {
                    self.state.buttons = match p.command {
                        12 => 0x44,
                        13 => 0x4040,
                        _ => 0x1040,
                    };
                    p.advance();
                }
                19 | 20 | 22 => p.branch(row, &mut m.master)?,
                25 => self.request_talk(data, &mut m.master.talk, usize::from(cmd.angle))?,
                28 => {
                    c.life = 0.;
                    c.previous_life = 0.;
                    self.unit.change_motion(
                        data,
                        if m.random.draw(timer()) & 1 != 0 {
                            0x3d
                        } else {
                            0x3f
                        },
                        0,
                    )?;
                    self.unit.actor.change_action(0x21);
                }
                29 => {
                    if c.guard.mode == 45 {
                        if (c.stage_position - player.actor.stage_position).length_squared()
                            < 1440000.
                        {
                            p.advance();
                            m.enemy_control &= !0x40;
                        }
                    } else if m.enemy_control & 0x40 == 0 {
                        p.advance();
                    }
                }
                _ => (),
            }
        } else if c.behavior_step == 90 {
            self.talk_action(roster, data, &mut m.master.talk, &mut m.hit_events)?;
        } else {
            self.patrol_wait(roster, player, m, timer)?;
        }
        self.patrol_perception(roster, data, stage, player, m, timer)
    }

    fn patrol_wait(
        &mut self,
        roster: &Roster,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        let p = &mut s.patrol;
        match c.behavior_step {
            5 if c.action_flags2 & 4 == 0 => (),
            5 | 6 => {
                c.behavior_step = 6;
                if p.expired() {
                    p.advance();
                    c.behavior_step = 1;
                }
            }
            10 | 20 => {
                let frames = c.item_evasion_cooldown;
                c.item_evasion_cooldown = frames.wrapping_sub(1);
                if c.behavior_step == 10 {
                    if frames > 0 {
                        s.buttons = s.movement_buttons;
                        if c.action_flags2 & 0x400 != 0 {
                            c.item_evasion_cooldown = frames;
                        }
                    } else {
                        c.behavior_step = 1;
                    }
                } else if frames <= 0 {
                    c.item_evasion_cooldown = m.random.integer(20, timer()) + 45;
                    c.behavior_step = 10;
                }
            }
            50 if c.motion == 0x98 => {
                if p.frames == 0 {
                    s.buttons = 0x100000;
                    self.unit.model.hold(true);
                    p.frames = -1;
                    c.behavior_step = 51;
                } else if p.frames < 0 {
                    p.frames = -1;
                    let previous = p.counter;
                    p.counter = p.counter.wrapping_add(1);
                    if previous > 1200 {
                        p.frames = m.random.integer(120, timer()) as i16;
                        p.counter = 0;
                    }
                }
                if c.target_distance <= 300. {
                    p.frames = p.frames.wrapping_sub(1);
                }
            }
            51 if c.motion != 0x97 => c.behavior_step = 50,
            60 if !(0xe6..0xe9).contains(&c.motion) => c.behavior_step = 5,
            70 if p.expired() => {
                s.buttons = 0x800000;
                c.behavior_step = 5;
            }
            80 | 81 => {
                if c.behavior_step == 80 {
                    p.prior_turn = 0;
                    p.look = if m.difficulty == 2 { 10 } else { 30 };
                    c.behavior_step = 81;
                }
                if p.look_expired() {
                    p.look = 90;
                    c.behavior_step = 82;
                }
            }
            82 | 85 => {
                let heading = if c.behavior_step == 82 {
                    let t = roster
                        .actor(c.target, player)
                        .ok_or("Missing Kurenai patrol look target")?;
                    let delta = c.position - t.actor.position;
                    wrap(crate::math::atan2(delta.x, delta.z))
                } else {
                    s.escape_heading
                };
                let turn = lever(heading, c.rotation.y);
                let reversed = (turn == 0x2000 && p.prior_turn & 0x8000 != 0)
                    || (turn == 0x8000 && p.prior_turn & 0x2000 != 0);
                if reversed || p.look_expired() {
                    if c.behavior_step == 82 {
                        if m.random.integer(8, timer()) == 0 {
                            s.buttons |= 0x100000;
                        }
                        p.look = 90;
                        c.behavior_step = 83;
                    } else {
                        c.behavior_step = 1;
                    }
                } else {
                    s.buttons |= turn;
                    p.prior_turn = turn as u16;
                }
            }
            83 if p.look_expired() => c.behavior_step = 84,
            84 if c.flags & 0x10000 == 0 => {
                p.look = 90;
                p.prior_turn = 0;
                c.behavior_step = 85;
            }
            _ => (),
        }
        Ok(())
    }
}

pub(super) fn lever(heading: f32, yaw: f32) -> u32 {
    let d = wrap(heading - yaw);
    if d < 0. {
        0x8000
    } else if d > 0. {
        0x2000
    } else {
        0
    }
}

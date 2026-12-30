use super::{Control, Player, Resources};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::Ground,
    input::{CROSS, L2, R1, R2, SQUARE},
    math::wrap,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{
    Result,
    kurenai::{player::Jump, sequence::Event},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Air {
    jump: Option<Jump>,
    pub speed: f32,
    pub initial_speed: f32,
    pub acceleration: f32,
    start_height: f32,
    pub(super) steer_delay: i16,
}

impl Player {
    pub(super) fn jump_end(&mut self) -> bool {
        if self.actor.action_flags2 & 0x80 == 0 {
            return false;
        }
        self.actor.action_flags2 &= !0xc0;
        self.actor.action_flags &= !4;
        true
    }

    fn airborne_movement(&mut self, gravity: f32, retain_flag: bool) {
        self.air.speed = self.air.speed.max(-45.0);
        self.actor.movement.y -= self.air.speed;
        self.air.speed -= gravity;
        if self.actor.movement.y > 0.0 {
            self.actor.action_flags2 |= 0x40;
            self.actor.action_flags2 &= if retain_flag { !0x100 } else { !0x110 };
        }
    }

    fn orbit(&mut self, params: Jump) {
        let retain = matches!(self.move_mode, 4 | 10..=12)
            || (self.move_mode == 2
                && self.actor.control_type != 0
                && self.actor.behavior_state >= 14);
        self.airborne_movement(params.gravity, retain);
        self.add_movement(self.actor.command_angle, self.actor.command_speed);
        self.actor.command_speed *= params.damping;
        let steer = if matches!(self.move_mode, 5 | 7 | 8) {
            4.5
        } else {
            3.6
        };
        if self.input.level > 0 {
            self.add_movement(self.move_direction, steer * params.damping);
        } else if self.move_mode != 0 {
            self.add_movement(self.actor.command_angle, steer * params.damping);
        }
    }

    fn fall_move(&mut self) {
        self.air.speed = (self.air.speed + 0.2).max(-45.0);
        self.actor.movement.y += self.air.speed;
        if self.actor.movement.y >= 0.0 {
            self.actor.action_flags2 |= 0x40;
        }
        if self.air.steer_delay < 0 {
            if self.input.level > 0 {
                self.add_movement(self.move_direction, 3.6);
            }
        } else {
            self.air.steer_delay -= 1;
        }
    }

    fn finish_jump(&mut self, data: &Resources) -> Result<()> {
        if !self.jump_cancel(data)? && self.motion_end() {
            self.return_neutral(data, 2)?;
        }
        Ok(())
    }

    fn jump_cancel(&mut self, data: &Resources) -> Result<bool> {
        if self.actor.control_type != 0 {
            if self.input.buttons.buffered & CROSS == 0 {
                return Ok(false);
            }
            let buttons = self.input.buttons.held;
            let next = if buttons & R1 != 0 {
                self.actor.action_flags &= !2;
                0x3e
            } else if self.matched_commands & 0x100 != 0 {
                0x16
            } else if self.matched_commands & 0x200 != 0 {
                0x15
            } else if buttons & 0x1000 != 0 {
                0x14
            } else if buttons & 0x4000 != 0 {
                0x17
            } else {
                0x13
            };
            self.actor.change_action(next);
            return Ok(true);
        }
        if self.input.buttons.held & R1 != 0 {
            self.crouch(data)?;
            return Ok(true);
        }
        if self.input.buttons.buffered & CROSS == 0 {
            return Ok(false);
        }
        let locked = self.input.buttons.held & R2 != 0;
        let moving = self.input.level > 0;
        if locked && moving {
            self.actor.action_flags &= !4;
            self.actor.change_action(0xb);
        } else if self.model.frame > 0.33 * f32::from(data.resolve(self.selected_motion)?.end) {
            if moving {
                self.set_yaw(self.move_direction);
                self.actor.change_action(0x14);
            } else {
                self.actor.action_flags &= !4;
                self.actor.change_action(if locked { 0x15 } else { 0x13 });
            }
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn check_jump_attack(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        if self.actor.action_flags2 & 0x40 == 0 {
            return false;
        }
        // A stealth kill consumes the attack but only the regular jump strike returns true.
        if !matches!(self.move_mode, 10..=12)
            && (self.input.buttons.held & SQUARE == 0 || self.start_stealth(data, stage, m, timer))
        {
            return false;
        }
        if data.character(&self.actor).actions[0x32] {
            self.actor.change_action(0x32);
            return true;
        }
        false
    }

    fn wall_jump_check(&mut self) -> bool {
        if self.actor.action_flags2 & 0x20400 != 0x400 {
            return false;
        }
        let check = match self.move_mode {
            2 | 6 => self.model.index >= 8 && self.input.buttons.buffered & CROSS != 0,
            9 => self.model.index < 9 && self.input.buttons.held & CROSS == 0,
            _ => false,
        };
        if !check {
            return false;
        }
        let normal = self.actor.wall_normal;
        self.action_facing = wrap(wrap(crate::math::atan2(normal.x, normal.z)));
        if self.move_mode != 9 && self.actor.abilities & 0x4000 != 0 {
            self.actor.change_action(0x3a);
        } else {
            self.actor.change_action(0x18);
            self.actor.action_flags2 |= 0x110;
        }
        true
    }

    pub(super) fn jump(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let player = self.actor.control_type == 0;
        if self.actor.step == 0 {
            self.move_mode = match self.actor.action {
                0x13 => 0,
                0x14 => 1,
                0x15 => 4,
                0x16 => {
                    if self.move_mode == 0 {
                        6
                    } else {
                        2
                    }
                }
                0x17 => 3,
                0x35 => 12,
                0x37 | 0x39 if self.actor.target.is_some() && self.actor.target_distance < 200. => {
                    11
                }
                0x37 | 0x39 => 10,
                0x5f => 7,
                0x60 => 8,
                0x3a => {
                    self.actor.action_flags2 &= !0x10;
                    self.set_yaw(self.action_facing);
                    9
                }
                _ => unreachable!(),
            };
            let table = if player || matches!(self.actor.action, 0x5f | 0x60) {
                &data.jumps
            } else {
                &data.enemy_jumps
            };
            let params = table[self.move_mode as usize];
            self.air.jump = Some(params);
            self.camera_action = if self.move_mode == 3 { 6 } else { 4 };
            if self.actor.behavior_state == 17 {
                self.actor.think(1);
            }
            self.actor.flags |= 0x30000;
            self.actor.action_flags2 = (self.actor.action_flags2 | 8) & !0x1d0;
            if matches!(self.move_mode, 4 | 10..=12)
                || (!player && self.actor.behavior_state >= 14 && matches!(self.move_mode, 2 | 3))
            {
                self.actor.action_flags2 |= 0x10;
            }
            self.change_motion(data, params.start.into(), 0)?;
            self.model.hold(true);
            self.actor.action_flags = 4;
            self.air.speed = params.initial_speed;
            self.actor.command_speed = params.horizontal_speed;
            self.actor.command_angle = self.actor.rotation.y;
            if self.actor.command_speed >= 3.6 {
                self.actor.command_speed -= 3.6;
            }
            self.actor.step = if matches!(self.move_mode, 0 | 7 | 10) {
                1
            } else {
                2
            };
            return Ok(());
        }
        let params = self.air.jump.ok_or("Missing Kurenai jump profile")?;
        match self.actor.step {
            1 => {
                if self.motion_end() {
                    self.change_motion(data, params.flight.into(), 0)?;
                    self.actor.step += 1;
                }
                return Ok(());
            }
            2 => {
                let id = if self.actor.action == 0x16 {
                    0x50
                } else {
                    0x4f
                };
                m.hit_events.push(self.actor.sound_event(id));
                if player {
                    self.actor.action_flags2 |= 0x100;
                } else {
                    self.voice(data, m, 26, timer);
                }
                self.actor.step += 1;
            }
            3 => {
                if self.jump_end() {
                    self.camera_action = 0;
                    self.change_motion(data, params.landing.into(), 0)?;
                    self.model.hold(true);
                    self.actor.step += 1;
                    return Ok(());
                }
                // glbPlayerDebugMight bit 1 trades wall rebounds for
                // repeated super jumps at the normal second-jump window.
                let repeat = m.practice.actions.repeat_jumps;
                if player && !repeat && self.wall_jump_check() {
                    self.actor.action_flags2 |= 0x100;
                    return Ok(());
                }
                if self.model.index >= 11 {
                    let can_jump = match self.move_mode {
                        0 | 1 => player,
                        2 | 6 => repeat,
                        _ => false,
                    };
                    if can_jump && self.input.buttons.buffered & CROSS != 0 {
                        self.actor.change_action(0x16);
                    }
                    if self.try_claws(stage) {
                        return Ok(());
                    }
                }
                self.check_jump_attack(data, stage, m, timer);
            }
            4 => return self.finish_jump(data),
            _ => (),
        }
        self.orbit(params);
        Ok(())
    }

    pub(super) fn fall(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        mission: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.step {
            0 => {
                self.actor.think(2);
                self.actor.action_flags2 = (self.actor.action_flags2 & !0x320) | 0x48;
                self.model.flags |= 0x100;
                if self.actor.motion != 0x45 {
                    self.change_motion(data, 0x45, 4)?;
                }
                self.model.hold(false);
                if self.actor.action_flags & 0x80 != 0 || self.actor.rotation.x != 0.0 {
                    self.actor.rotation.x = 0.0;
                    self.actor.action_flags2 |= 0x800;
                }
                self.actor.action_flags = 4;
                self.air.jump = None;
                self.air.speed = 7.7;
                self.actor.command_speed = 0.0;
                self.camera_action = 6;
                self.air.start_height = self.actor.stage_position.y;
                self.air.steer_delay = 10;
                self.actor.step = 1;
            }
            1 => {
                if self.jump_end() {
                    if self.actor.control_type == 0
                        && self.input.buttons.held & R1 == 0
                        && self.air.start_height - self.actor.stage_position.y < -600.0
                    {
                        self.change_motion(data, 0x46, 0)?;
                        self.actor.action_flags |= 0x800000;
                        mission.hit_events.push(crate::mission::HitEvent::Noise {
                            position: self.model.translation,
                            range_squared: 1000000.0,
                            kind: 2,
                            difficulty: 4,
                        });
                        self.vibrate(mission, crate::input::Pulse::Landing, 1, 100, 30);
                        self.events.push(Event::Noise {
                            distance: 1000,
                            kind: 2,
                            difficulty: 4,
                        });
                    } else {
                        self.change_motion(data, 0x49, 0)?;
                    }
                    self.model.hold(true);
                    self.actor.step = 2;
                    return Ok(());
                }
                if self.try_claws(stage) {
                    return Ok(());
                }
                if self.actor.control_type == 0 {
                    self.check_jump_attack(data, stage, mission, timer);
                }
            }
            2 => {
                if self.actor.control_type == 0
                    && self.actor.motion != 0x46
                    && self.input.buttons.held & R1 != 0
                {
                    self.actor.action_flags &= !4;
                    return self.crouch(data);
                }
                if self.motion_end() {
                    self.camera_action = 0;
                    self.actor.action_flags &= !4;
                    self.actor.action_flags2 &= !0x10;
                    self.return_neutral(data, if self.actor.motion != 0x46 { 2 } else { 0x1a })?;
                }
                return Ok(());
            }
            _ => (),
        }
        self.fall_move();
        Ok(())
    }
}

impl Player {
    fn triangle_clearance(&mut self, stage: &Stage) {
        let position = self.actor.stage_position - Vec3::Y * 60.0;
        let height = if self.actor.definition == 1 {
            -120.0
        } else {
            -80.0
        };
        let query = Query {
            mask: 0x840000,
            exclude: 0,
            player: true,
        };
        let hits = query.search(
            &stage.groups,
            position,
            Vec3::Y * height,
            Search::Many {
                radius: 40.0,
                capacity: 16,
            },
        );
        let mut correction = hits.line.map_or(0.0, |hit| -height - hit.distance);
        for contact in hits.contacts {
            let normal = contact.normal(&stage.groups);
            if normal.y > 0.9 && (position - contact.position).with_y(0.0).length_squared() < 900.0
            {
                correction = correction.min(normal.y * (-height - contact.distance));
            }
        }
        self.actor.movement.y += correction;
    }

    pub(super) fn triangle_jump(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.step {
            0 => {
                self.actor.action_flags2 &= !0x140;
                self.set_yaw(self.action_facing);
                self.relative_heading = wrap(self.actor.rotation.y + PI);
                self.move_mode = 5;
                self.change_motion(data, 0x50, 8)?;
                self.model.hold(true);
                let params = data.jumps[5];
                self.air.jump = Some(params);
                self.air.speed = params.initial_speed;
                self.actor.command_speed = 4.5 + params.horizontal_speed;
                self.triangle_clearance(stage);
                self.actor.command_angle = self.relative_heading;
                self.actor.step = 1;
            }
            1 => {
                if self.motion_end() {
                    self.triangle_clearance(stage);
                    self.change_motion(data, 0x51, 0)?;
                    self.actor.step = 2;
                }
            }
            2 => {
                if self.jump_end() {
                    self.camera_action = 0;
                    self.change_motion(data, 0x49, 0)?;
                    self.model.hold(true);
                    self.actor.step = 3;
                } else if !self.try_claws(stage) {
                    self.check_jump_attack(data, stage, m, timer);
                    self.orbit(data.jumps[5]);
                }
            }
            3 => self.finish_jump(data)?,
            _ => (),
        }
        Ok(())
    }

    fn begin_jump_attack(&mut self, data: &Resources) -> Result<()> {
        self.actor.action_flags |= 0x10;
        self.model.hold(true);
        self.actor.action_flags2 = (self.actor.action_flags2 | 0x110) & !0x80;
        self.change_motion(data, 0x52, 0)
    }

    pub(super) fn bs04_jump_attack(
        &mut self,
        data: &Resources,
        m: &mut crate::mission::Mission,
    ) -> Result<()> {
        let params = data.bs04_jump;
        match self.actor.step {
            0 => {
                self.actor.flags |= 0x30000;
                self.begin_jump_attack(data)?;
                self.air.jump = Some(params);
                self.air.speed = params.initial_speed;
                self.actor.command_speed = params.horizontal_speed;
                self.item.held = Some(m.spread_item(&self.actor, &data.items, 0x276a)?);
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1
                    && self.model.frame > 0.3 * f32::from(data.resolve(self.selected_motion)?.end)
                {
                    self.release_spread(m)?;
                    self.actor.step = 2;
                }
                if self.jump_end() {
                    self.change_motion(data, 0x49, 0)?;
                    self.model.hold(true);
                    self.actor.step = 3;
                    return Ok(());
                }
            }
            3 => {
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        self.orbit(params);
        Ok(())
    }

    pub(super) fn jump_attack(&mut self, data: &Resources) -> Result<()> {
        match self.actor.step {
            0 => {
                self.begin_jump_attack(data)?;
                self.actor.step = 1;
            }
            1 => {
                if self.jump_end() {
                    self.camera_action = 0;
                    self.change_motion(data, 0x53, 0)?;
                    self.model.hold(true);
                    self.actor.step = 2;
                    return Ok(());
                }
            }
            2 => {
                if self.motion_end() {
                    self.actor.action_flags2 &= !0x10;
                    self.return_neutral(data, 3)?;
                }
                return Ok(());
            }
            _ => (),
        }
        if let Some(params) = self.air.jump {
            self.orbit(params);
        } else {
            self.fall_move();
        }
        self.actor.action_flags2 |= 0x110;
        Ok(())
    }

    fn attach_ceiling(&mut self, stage: &Stage, control: Control) -> bool {
        if self.actor.abilities & 0x400 == 0
            || self.input.buttons.held & R1 == 0
            || control.pending_precaution == 16
            || self.actor.action_flags & 0x400 != 0
        {
            return false;
        }
        let position = self.actor.position.with_y(self.actor.ceiling_height + 30.0);
        let query = Query {
            mask: 0x840000,
            exclude: 0,
            player: true,
        };
        let Some(hit) = query
            .search(&stage.groups, position, -60.0 * Vec3::Y, Search::Line)
            .line
        else {
            return false;
        };
        if hit.surface(&stage.groups).flags & 0x180000 != 0x80000
            || hit.normal(&stage.groups).y < 0.8
        {
            return false;
        }
        self.actor.change_action(0x66);
        self.actor.ledge.anchor = hit.position;
        self.actor.contact_position.y = hit.position.y;
        true
    }

    pub(super) fn air_floor(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
    ) -> Result<()> {
        let ground = Ground::new(stage);
        if self.actor.action_flags2 & 0x40 != 0 {
            if !self.actor.landing(&stage.groups, &ground) {
                self.actor.try_hold(stage, &self.model, control.game_flags);
            }
            return Ok(());
        }
        let head = self.actor.action_flags2 & 0x10100 == 0x10100;
        if head {
            self.actor.action_flags2 |= 0x10;
        }
        if self.attach_ceiling(stage, control) {
            return Ok(());
        }
        if head {
            if self.actor.action == 0x64 {
                self.actor.action_flags2 &= !0x10;
                if self.catch_overhang(stage, control.game_flags) {
                    return Ok(());
                }
                self.actor.action_flags2 |= 0x10;
            }
            self.actor.rotation.x = 0.0;
            self.actor.action_flags2 |= 0x800;
            self.change_motion(data, 0x45, 0)?;
            self.actor.change_action(0x19);
            self.model.world_bounds = self.model.local_bounds.map(|p| self.model.translation + p);
        }
        if self.input.buttons.held & L2 == 0 {
            let mut probe = self.actor.stage_position;
            probe.y += self.actor.movement.y - 10.0;
            let height = ground.player_altitude(probe).height.y;
            if height < probe.y {
                self.actor.movement.y += height - probe.y;
            }
        }
        if !head {
            self.actor.try_hold(stage, &self.model, control.game_flags);
        }
        Ok(())
    }
}

pub(super) enum FallEnd {
    Playing,
    Ground,
    Air,
}

impl Player {
    pub(super) fn start_fixed_fall(&mut self, speed: f32, acceleration: f32) {
        self.actor.action_flags2 = (self.actor.action_flags2 | 0x78) & !0x80;
        self.model.hold(true);
        self.air.speed = speed;
        self.air.initial_speed = speed;
        self.air.acceleration = acceleration;
        self.air.jump = None;
    }

    pub(super) fn end_fixed_fall(&mut self) {
        if self.actor.action_flags2 & 0x20 != 0 {
            self.actor.action_flags2 &= !0xe0;
            self.actor.action_flags &= !4;
        }
    }

    pub(super) fn fall_after_motion(&mut self) -> bool {
        self.actor.action_flags2 & 4 != 0 && matches!(self.fixed_fall(), FallEnd::Ground)
    }

    pub(super) fn fixed_fall(&mut self) -> FallEnd {
        if self.actor.action_flags & 4 != 0 {
            if self.actor.action_flags2 & 0x80 != 0 {
                self.actor.action_flags2 &= !0x80;
                self.actor.action_flags &= !4;
                self.air.speed = self.air.initial_speed;
            } else {
                self.air.speed = self.air.speed.max(-45.0);
                self.actor.movement.y += self.air.speed;
                self.air.speed += self.air.acceleration;
            }
        }
        if !self.motion_end() {
            FallEnd::Playing
        } else if self.actor.action_flags & 4 != 0 {
            FallEnd::Air
        } else {
            FallEnd::Ground
        }
    }
}

impl Player {
    pub(super) fn aerial_orbit(&mut self) {
        self.airborne_movement(self.air.acceleration, true);
        self.add_movement(self.model.rotation.y, self.actor.command_speed);
        self.actor.command_speed *= self.actor.command_damping;
    }

    pub(super) fn aerial_attack(&mut self, data: &Resources) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(9);
                self.camera_action = 0;
                self.change_motion(data, 90, 2)?;
                self.actor.action_flags = 0;
                self.actor.action_flags2 |= 0x18;
                self.model.hold(true);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 91, 0)?;
                self.actor.action_flags = 0x14;
                self.air.speed = 18.0;
                self.air.acceleration = 1.0;
                self.actor.command_speed = 7.0;
                self.actor.command_damping = 0.97;
                self.actor.step = 2;
            }
            2 if self.jump_end() => {
                self.change_motion(data, 145, 0)?;
                self.actor.step = 3;
            }
            2 => self.aerial_orbit(),
            3 if self.motion_end() => self.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }
}

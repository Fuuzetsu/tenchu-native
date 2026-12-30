use super::{Control, Player, Resources};
use crate::{
    Stage,
    input::{CIRCLE, CROSS, R1, TRIANGLE},
    math::wrap,
    mission::Mission,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct WallPose {
    style: usize,
    previous: usize,
    step: i16,
    state: i8,
    offset: f32,
    pub camera: f32,
    return_yaw: f32,
    turn_speed: f32,
    turn_cooldown: i16,
    forward_frames: i16,
    saved_motion: i32,
    saved_step: i16,
}

impl WallPose {
    fn style(&mut self, style: usize) {
        self.style = style;
        self.offset = [PI, -FRAC_PI_2, FRAC_PI_2][style];
        self.turn_cooldown = 30;
    }

    fn idle(&self) -> i32 {
        0x86 + self.style as i32
    }
    fn mode(&self) -> u16 {
        8 + self.style as u16
    }
    fn side(&self, index: usize) -> usize {
        if self.style == 2 { 1 - index } else { index }
    }
    fn angle(&self, index: usize) -> f32 {
        [-FRAC_PI_2, FRAC_PI_2][self.side(index)]
    }
}

impl Player {
    // attachReturnFacing and ropeBodyHeight share one float. Mirror writes
    // into both JP-19 checkpoint fields since low water hooks skip rope step 0.
    pub(super) fn set_attachment_return(&mut self, value: f32) {
        self.wall.return_yaw = value;
        self.item.grapple.height = value;
    }

    fn set_attachment_turn(&mut self, speed: f32) {
        self.wall.turn_speed = speed;
        self.item.turn_speed = speed;
    }

    pub(super) fn try_attach(&mut self, stage: &Stage, control: Control, moving: bool) -> bool {
        if control.pending_precaution == 17 || self.enter_crawl(stage, control) {
            return false;
        }
        self.actor
            .attach(stage, moving, self.input.level, self.move_direction)
    }

    pub fn wall_state(&self) -> i8 {
        if !matches!(self.actor.action, 0x1c | 0x61) {
            0
        } else if matches!(self.camera_action, 11..=14) {
            3
        } else {
            self.wall.state
        }
    }

    /// Player_CtrlCamDummyPositionSet runs on the first hanging or ceiling
    /// callback. The contact tick may still carry the hook launch height.
    pub fn attachment_camera_height(&self) -> Option<f32> {
        let c = &self.actor;
        match c.action {
            0x1a | 0x66 if c.step != 0 => self.camera_dummy_height,
            0x61 if c.action_flags & 0x80000000 != 0 => self.camera_dummy_height,
            _ => None,
        }
    }

    pub fn wall_camera_yaw(&self) -> Option<f32> {
        let attached = match self.actor.action {
            0x1c => true,
            // Water hooks retain attachItemSide from the last throw. Only
            // wall throws and claws request the heading for action 0x61.
            0x61 => self.item.code == 0x274e || self.actor.action_flags & 8 != 0,
            _ => false,
        };
        (self.actor.step != 0 && attached).then_some(self.wall.camera)
    }

    fn wall_start(&mut self, data: &Resources) -> Result<()> {
        self.actor.think(6);
        self.actor.action_flags &= !2;
        self.actor.action_flags2 &= !8;
        self.model.hold(false);
        let yaw = self.actor.rotation.y;
        let facing = self.actor.attachment.facing;
        let angle = wrap((yaw + PI) - facing);
        let style = if angle > -5.0 * PI / 6.0 && angle <= -FRAC_PI_6 {
            2
        } else if (FRAC_PI_6..5.0 * PI / 6.0).contains(&angle) {
            1
        } else {
            0
        };
        self.wall.style(style);
        self.change_motion(data, self.wall.idle(), 12)?;
        self.set_attachment_return(yaw);
        self.set_attachment_turn(wrap(yaw - facing) / 12.0);
        self.air.steer_delay = 12;
        self.wall.camera = wrap(facing + self.wall.offset);
        self.camera_action = self.wall.mode();
        self.actor.attachment.corner = 0;
        self.actor.step = 1;
        self.actor.time = 0;
        self.actor.attachment.corner_frames = 0;
        self.wall.forward_frames = 0;
        self.wall.step = 0;
        self.actor.attachment.turned = 1;
        self.wall.turn_cooldown = 0;
        self.wall.previous = style;
        self.wall.state = 0;
        Ok(())
    }

    fn wall_corner(&mut self, side: usize) {
        self.camera_action = [12, 11][self.wall.side(side)];
        if self.wall.style != 0 {
            self.wall.offset = if (self.wall.style == 1) == (self.camera_action == 11) {
                PI
            } else {
                -PI
            };
            self.wall.camera = wrap(self.actor.attachment.facing + self.wall.offset);
        }
    }

    fn slide_input(&self, angle: f32, side: usize) -> bool {
        self.input.level > 0
            && wrap(self.move_direction - wrap(angle + self.wall.angle(side))).abs() <= 1.2217305
    }

    fn begin_slide(&mut self, data: &Resources, side: usize, corner: bool) -> Result<()> {
        self.change_motion(data, [0x89, 0x8a][self.wall.side(side)], 8)?;
        if matches!(self.camera_action, 11..=14) {
            self.wall.style(0);
        }
        if matches!(self.camera_action, 11 | 13) && side == 0
            || matches!(self.camera_action, 12 | 14) && side == 1
        {
            self.camera_action = 8;
            if corner {
                self.actor.attachment.corner = 0;
            } else {
                self.actor.attachment.corner_frames = 0;
            }
        }
        self.wall.step = 1 + side as i16;
        Ok(())
    }

    fn wall_idle(&mut self, data: &Resources) -> Result<()> {
        self.wall.state = 1;
        for side in 0..2 {
            if self.slide_input(self.model.angles.y, side) {
                return self.begin_slide(data, side, false);
            }
        }
        if self.wall.previous != self.wall.style {
            self.wall.previous = self.wall.style;
            self.camera_action = self.wall.mode();
            if self.actor.motion != self.wall.idle() {
                self.change_motion(data, self.wall.idle(), 8)?;
            }
        }
        Ok(())
    }

    fn wall_slide(&mut self, data: &Resources) -> Result<()> {
        let side = (self.wall.step - 1) as usize;
        self.wall.state = 2;
        if self.actor.attachment.turned == 0 && self.actor.attachment.corner_frames >= 3 {
            self.wall_corner(side);
            self.wall.state = 3;
            self.actor.attachment.turned = 1;
        }
        if self.actor.attachment.corner >= 3 {
            self.change_motion(
                data,
                if self.actor.motion == 0x8a {
                    0x88
                } else {
                    0x87
                },
                8,
            )?;
            self.wall_corner(side);
            self.wall.step += 2;
        } else if !self.slide_input(self.actor.rotation.y, side) {
            let motion = match self.camera_action {
                9 | 12 => 0x87,
                10 | 11 => 0x88,
                _ => self.wall.idle(),
            };
            self.change_motion(data, motion, 8)?;
            self.wall.step = 0;
        } else {
            let facing = wrap(self.model.angles.y + self.wall.angle(side));
            self.actor.attachment.move_facing = facing;
            self.add_movement(facing, 1.5);
        }
        Ok(())
    }
}

impl Player {
    fn turn_wall_camera(&mut self) {
        let axis = self.input.axes[0];
        match self.camera_action {
            11..=14 => {
                self.camera_action = match (self.camera_action, axis) {
                    (14, 0) => 12,
                    (11, 0) => 13,
                    (12, 7..) => 14,
                    (13, 7..) => 11,
                    _ => self.camera_action,
                };
            }
            _ if self.wall.turn_cooldown <= 0
                && (self.wall.step < 3 || matches!(self.wall.step, 32 | 34)) =>
            {
                match (self.wall.style, axis) {
                    (0, 0) => self.wall.style(1),
                    (0, 7..) => self.wall.style(2),
                    (2, 0) | (1, 7..) => self.wall.style(0),
                    _ => (),
                }
            }
            _ => self.wall.turn_cooldown = self.wall.turn_cooldown.wrapping_sub(1),
        }
    }

    fn wall_release(&mut self) {
        if self.actor.step == 3 {
            let yaw = self.model.angles.y;
            self.set_attachment_return(wrap(match self.camera_action {
                9 => yaw - FRAC_PI_2,
                10 => FRAC_PI_2 + yaw,
                _ => PI + yaw,
            }));
            self.set_attachment_turn(wrap(self.wall.return_yaw - yaw) / 12.0);
            self.actor.step = 4;
        }
        self.turn(self.wall.turn_speed);
        let delay = self.air.steer_delay;
        self.air.steer_delay += 1;
        if delay >= 12 {
            self.set_yaw(self.wall.return_yaw);
            self.actor.action_flags &= !8;
            self.camera_action = 0;
            self.actor
                .change_action(if self.actor.flags & 0x8000 != 0 { 1 } else { 5 });
        }
    }

    fn wall_keys(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.input.buttons.held & R1 == 0 {
            self.change_motion(data, 0, 3)?;
            self.actor.action_flags &= !8;
            self.actor.step = 3;
            return Ok(());
        }
        if self.input.buttons.buffered & CROSS != 0 {
            let action =
                super::locomotion::direction_choice(self.previous_stick, [0x10, 0xf, 0x11, 0x12]);
            self.actor.change_action(action);
            return Ok(());
        }
        if self.actor.abilities & 2 != 0
            && self.actor.status & 0x10 == 0
            && self.input.buttons.buffered & CIRCLE != 0
        {
            self.wall.saved_motion = self.actor.motion;
            self.wall.saved_step = self.wall.step;
            self.wall.step = 20;
            return Ok(());
        }
        if self.camera_action != self.wall.mode() && self.input.buttons.buffered & TRIANGLE != 0 {
            let left = matches!(self.actor.motion, 0x87 | 0x89);
            self.item.motion = if left { 0x8b } else { 0x8c };
            self.item.side = if left { 1 } else { 2 };
            self.item.saved_motion = self.actor.motion;
            self.item.saved_step = 2;
            if self.try_item(data, m, timer)? {
                return Ok(());
            }
        }
        if self.input.level > 0
            && wrap(self.move_direction - wrap(self.actor.rotation.y)).abs() < 0.6981317
        {
            self.wall.forward_frames += 1;
            if self.wall.forward_frames > 20 {
                self.add_movement(self.actor.rotation.y, 20.0);
                self.crouch(data)?;
                self.set_yaw(self.wall.camera);
                self.actor.action_flags &= !8;
            }
        }
        Ok(())
    }

    fn wall_gimmick(&mut self, data: &Resources, active: bool) -> Result<()> {
        match self.wall.step {
            5 | 6 => {
                if self.wall.step == 5 {
                    self.change_motion(data, 0x86, 8)?;
                    self.wall.style(0);
                    self.actor.action_flags2 |= 0x800000;
                    self.actor.flags |= 0x40;
                    self.wall.step = 6;
                    self.wall.state = 5;
                }
                if !self.model.blending() {
                    self.wall.step += 1;
                }
            }
            7 => {
                self.actor.attachment.facing = wrap(self.actor.rotation.y);
                self.wall.camera = wrap(self.actor.attachment.facing + self.wall.offset);
                if !active {
                    self.actor.action_flags2 &= !0x800000;
                    self.actor.flags &= !0x40;
                    self.set_attachment_return(self.model.angles.y);
                    self.set_attachment_turn(0.0);
                    self.wall.style = 0;
                    self.wall.previous = 0;
                    self.wall.step = 8;
                }
            }
            8 => self.wall.step = 0,
            _ => (),
        }
        Ok(())
    }

    fn wall_whistle(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.wall.step {
            20 => {
                self.change_motion(data, 0x94, 4)?;
                self.wall.step = 21;
            }
            21 if self.model.index > 32 => {
                self.whistle_requested = true;
                self.play_whistle(m, timer);
                self.wall.step = 22;
            }
            21 if self.input.buttons.held & R1 == 0 => self.wall.step = 23,
            21 | 22 => {
                if self.motion_end() {
                    self.wall.step = 23;
                }
            }
            23 => {
                self.change_motion(data, self.wall.saved_motion, 4)?;
                self.wall.step = self.wall.saved_step;
            }
            _ => (),
        }
        Ok(())
    }

    fn wall_cloth(&mut self, data: &Resources) -> Result<()> {
        let step = self.wall.step;
        match step {
            30 => {
                self.change_motion(data, 0xe3, 4)?;
                self.model.hold(true);
                self.actor.action_flags |= 0x80000000000;
                self.wall.step = 31;
            }
            31 => {
                if self.motion_end() {
                    self.change_motion(data, 0xe4, 0)?;
                    self.model.hold(false);
                    self.wall.step = 32;
                }
            }
            32 => {
                if self.wall.style != self.wall.previous {
                    self.wall.previous = self.wall.style;
                    self.camera_action = self.wall.mode();
                }
                if self.input.buttons.held & (CIRCLE | R1) != (CIRCLE | R1) {
                    self.change_motion(data, 0xe5, 0)?;
                    self.model.hold(true);
                    self.actor.action_flags &= !0x80000000000;
                    self.wall.step = if self.input.buttons.held & CIRCLE == 0 {
                        34
                    } else {
                        33
                    };
                }
                self.turn_wall_camera();
            }
            33 => {
                if self.motion_end() {
                    self.neutral_motion(data, 16, 16)?;
                }
            }
            34 => {
                if self.motion_end() {
                    self.change_motion(data, 0x96, 0)?;
                    self.wall.step = 35;
                }
                self.turn_wall_camera();
            }
            35 if self.motion_end() => {
                if self.input.buttons.held & R1 == 0 {
                    self.neutral_motion(data, 16, 16)?;
                } else {
                    self.change_motion(data, self.wall.idle(), 4)?;
                    self.wall.step = if matches!(self.wall.saved_step, 1 | 2) {
                        0
                    } else {
                        self.wall.saved_step
                    };
                    self.model.hold(false);
                }
            }
            _ => (),
        }
        Ok(())
    }
}

impl Player {
    pub(super) fn attached(
        &mut self,
        data: &Resources,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.step {
            0 => return self.wall_start(data),
            1 => {
                let delay = self.air.steer_delay;
                self.air.steer_delay -= 1;
                if delay > 0 {
                    self.turn(-self.wall.turn_speed);
                } else {
                    self.set_yaw(self.actor.attachment.facing);
                    self.actor.action_flags |= 8;
                    self.actor.step = 2;
                }
                return Ok(());
            }
            3 | 4 => {
                self.wall_release();
                return Ok(());
            }
            _ => (),
        }
        self.wall.camera = wrap(self.actor.attachment.facing + self.wall.offset);
        let gimmick = control.gimmick_flags & 0x40000000 != 0;
        if self.wall.step < 5 {
            if gimmick {
                self.wall.step = 5;
            } else if self.actor.abilities & 0x10 != 0 && self.input.buttons.held & CIRCLE != 0 {
                self.wall.saved_motion = self.actor.motion;
                self.wall.saved_step = self.wall.step;
                self.wall.step = 30;
            }
        }
        match self.wall.step {
            0 => self.wall_idle(data)?,
            1 | 2 => self.wall_slide(data)?,
            3 | 4 => {
                self.wall.state = 3;
                let side = (4 - self.wall.step) as usize;
                if self.slide_input(self.actor.rotation.y, side) {
                    return self.begin_slide(data, side, true);
                }
            }
            5..=8 => return self.wall_gimmick(data, gimmick),
            20..=23 => return self.wall_whistle(data, m, timer),
            30..=35 => return self.wall_cloth(data),
            _ => (),
        }
        self.turn_wall_camera();
        self.wall_keys(data, m, timer)
    }
}

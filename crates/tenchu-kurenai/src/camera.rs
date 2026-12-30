//! Player control at 10900 and view update at 12000.
mod aim;
mod control;
mod follow;
mod quake;
mod script;
pub use quake::Quake;

/// Pick a visible surface. Leaving the height grid is not a surface hit.
pub fn surface(stage: &Stage, from: Vec3, to: Vec3) -> Option<Vec3> {
    follow::trace(stage, from, to, false).map(|(point, _)| point)
}

/// Stage obstruction used by the follow camera, including ground grid exits.
pub fn obstruction(stage: &Stage, from: Vec3, to: Vec3) -> Option<Vec3> {
    follow::line(stage, from, to).map(|(point, _)| point)
}

use crate::{
    Stage,
    ground::Ground,
    input::Port,
    math::{normalized, wrap},
    mission::{HitEvent, Mission},
    motion::{orientation, transform},
    player::{Player, View},
    projection::{Projection, camera_yaw},
};
use glam::{Vec2, Vec3};
use tenchu_assets::{
    Result,
    kurenai::camera::{Mode, Presets},
};

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Pair {
    eye: Vec3,
    target: Vec3,
}

fn rotate_y(v: Vec3, yaw: f32) -> Vec3 {
    let (s, c) = crate::math::trig::sin_cos(yaw);
    Vec3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
}

fn pitch_around(eye: Vec3, target: Vec3, pitch: f32) -> Vec3 {
    let v = eye - target;
    let (s, c) = crate::math::trig::sin_cos(pitch);
    Vec3::new(v.x, c * v.y - s * v.z, s * v.y + c * v.z) + target
}

impl Pair {
    fn translate(self, offset: Vec3) -> Self {
        Self {
            eye: self.eye + offset,
            target: self.target + offset,
        }
    }

    fn world(self, anchor: Vec3, yaw: f32) -> Self {
        Self {
            eye: rotate_y(self.eye, yaw) + anchor,
            target: rotate_y(self.target, yaw) + anchor,
        }
    }

    fn damp(&mut self, desired: Self, speed: f32, immediate: bool) {
        if immediate {
            *self = desired;
        } else {
            self.eye += (desired.eye - self.eye) * speed;
            self.target += (desired.target - self.target) * speed;
        }
    }

    fn angles(self) -> Vec2 {
        let d = self.eye - self.target;
        let yaw = wrap(crate::math::atan2(d.x, d.z));
        let pitch = wrap(crate::math::atan2(-d.y, rotate_y(d, -yaw).z));
        Vec2::new(pitch, yaw)
    }

    fn direction(self, pitch: f32, yaw: f32, offset: f32) -> Vec3 {
        let angles = self.angles();
        let rotation = orientation(
            Vec3::new(wrap(angles.x + pitch), wrap(offset + (angles.y + yaw)), 0.),
            Vec3::ZERO,
        );
        transform(
            rotation,
            (Vec3::Z * self.eye.distance(self.target)).extend(1.),
        )
        .truncate()
    }
}

struct Frame<'a> {
    stage: &'a Stage,
    ground: Ground<'a>,
    data: &'a Presets,
    position: Vec3,
    facing: f32,
    anchor: Vec3,
    mode: Mode,
    request: u16,
    axes: [usize; 4],
    enabled: bool,
    zoom: bool,
}

impl Frame<'_> {
    fn offset(&self, index: usize) -> Pair {
        self.data.offsets[index].into()
    }
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Camera {
    pub mode: usize,
    previous: usize,
    state: i32,
    pub yaw: f32,
    pub pitch: f32,
    pub focal_length: f32,
    pub distance: f32,
    pub direct: bool,
    pub indoor: bool,
    pub reset: u8,
    script: Option<script::Script>,
    technique_driver: Option<(usize, i32)>,
    /// Initial attribute if GetMapGroundHight leaves the stack byte untouched.
    pub attribute_fallback: u8,
    hold: i16,
    anchor: Vec3,
    previous_yaw: f32,
    local: Pair,
    stored: Pair,
    visible: Pair,
    offset: Vec2,
    turn_frames: i8,
    yaw_frames: i8,
    pitch_frames: i8,
    zoom_frames: i8,
    collision_delay: i8,
    collision_frames: i8,
    shake: aim::Shake,
}

impl Camera {
    pub fn new(player: &Player, data: &Presets) -> Self {
        let mode = data.modes[0];
        let offset = data.offsets[mode.offset];
        let local = Pair::from(offset).translate(data.anchors[mode.anchor].into());
        let anchor = player.actor.stage_position;
        let yaw = player.model.rotation.y;
        let stored = local.world(anchor, yaw);
        Self {
            anchor,
            yaw,
            previous_yaw: yaw,
            state: mode.state,
            local,
            stored,
            visible: stored,
            distance: 60.,
            focal_length: 450.,
            ..Default::default()
        }
    }

    pub fn view(&self) -> View {
        let Pair { eye, target } = self.script.as_ref().map_or(self.visible, |t| t.visible);
        View {
            eye,
            target,
            yaw: camera_yaw(eye, target),
            direct: self.direct,
        }
    }

    pub fn projection(&self, quake: &Quake) -> Projection {
        Projection::camera(self.view(), self.focal(), quake.center, quake.roll)
    }

    pub fn tick(
        &mut self,
        (player, roster): (&Player, &crate::enemy::Roster),
        data: &Presets,
        stage: &Stage,
        port: &Port,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.tick_with_input(
            (player, roster),
            (data, stage),
            (port, m.game.flags & 1 == 0),
            m,
            &mut None,
            timer,
        )
    }

    pub(crate) fn tick_with_input(
        &mut self,
        (player, roster): (&Player, &crate::enemy::Roster),
        (data, stage): (&Presets, &Stage),
        (port, enabled): (&Port, bool),
        m: &mut Mission,
        shared_cut: &mut Option<script::SharedCut>,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.update_script((player, roster), data, stage, m, shared_cut, timer)?;
        m.quake.tick(&mut m.random, timer);
        if m.game.event_active || m.game.player_pauses != 0 {
            return Ok(());
        }
        if player.quake_requests != 0 {
            m.camera_flags |= 2;
        }
        let mut request = control::mode(
            player.camera_action,
            player.input.buttons,
            &mut self.hold,
            &mut m.camera_flags,
        );
        self.direct = m.camera_flags & 1 != 0;
        if self.script.is_some() {
            self.reset |= 4;
            return Ok(());
        }
        if self.reset & 2 != 0 {
            request |= 0x8000;
        }
        let index = usize::from(request & 0x1fff);
        let mode = *data
            .modes
            .get(index)
            .ok_or_else(|| format!("Invalid Kurenai camera request {request:#x}"))?;
        if index != self.mode {
            if mode.state != data.modes[self.mode].state {
                self.state = mode.state;
            }
            self.previous = self.mode;
            self.mode = index;
        }
        if self.reset & 4 != 0 && mode.state == 1000 {
            self.state = 1000;
        }
        let c = &player.actor;
        let mut position = c.stage_position;
        if let Some(height) = player.attachment_camera_height() {
            position.y = height;
        }
        let ctx = Frame {
            stage,
            ground: Ground::new(stage),
            data,
            position,
            facing: player.wall_camera_yaw().unwrap_or(player.model.rotation.y),
            anchor: data.anchors[mode.anchor].into(),
            mode,
            request,
            axes: port.axes.map(usize::from),
            enabled,
            zoom: c.abilities & 0x100 != 0,
        };
        match self.state {
            0 | 1 => self.follow(&ctx),
            1000 | 1001 => self.aim(&ctx, &mut m.random, timer),
            2000 | 2001 | 3000 | 3001 | 3100 | 3200 | 3201 => {
                self.cling(&ctx, &mut m.random, timer)
            }
            state => return Err(format!("Invalid Kurenai camera state {state}")),
        }
        self.anchor = position;
        self.previous_yaw = ctx.facing;
        self.reset = 0;
        Ok(())
    }
}

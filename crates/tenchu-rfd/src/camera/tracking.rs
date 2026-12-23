use super::*;
use crate::math::{self, Matrix};

const REGION: i32 = 4;
const SHOT: i32 = 49;
const EVENT: i32 = 50;
const REBASE: i32 = 48;
const ORIGIN: Point = [0., 0., 0., 1.];

use crate::{
    collision::{Probe, Stage},
    random::Random,
    terrain::{Terrain, normalize},
};
use glam::Vec3;
use tenchu_assets::darkness::camera::{Cameras, Profile};

mod event;
mod follow;
mod look;
mod modes;
mod regions;
mod shake;
mod shots;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Tracking {
    control: u32,
    actor: u32,
    position: u32,
    heading: f32,
    view: i32,
    sticks: u32,
    focal: [f32; 2],
    mode: i32,
    param: i32,
    reset: i32,
    flags: u32,
    locks: u32,
    skills: u32,
    stage: u32,
    zone: u32,
    work: u32,
    released: u32,
    joint: i32,
    activity: u32,
}

struct Frame<'a, 'm> {
    t: Tracking,
    profile: &'a Profile,
    cameras: &'a Cameras,
    ram: &'a mut Memory<'m>,
    collision: &'a mut Stage,
    terrain: &'a Terrain,
    navigation: &'a mut Navigation,
    rng: &'a mut Random,
    probe: Probe,
    banks: &'a Banks,
    stage_data: Option<&'a tenchu_assets::darkness::collision::StageData>,
}

impl Frame<'_, '_> {
    fn pal(&self) -> bool {
        self.t.flags & 0x0800_0000 != 0
    }
    fn frames(&self, n: i16) -> i16 {
        if self.pal() {
            (f32::from(n) * (5. / 6.)) as i16
        } else {
            n
        }
    }
    fn rate(&self, value: f32) -> f32 {
        if self.pal() { value * 1.2 } else { value }
    }
    fn line(&mut self, target: Point, eye: Point) -> u32 {
        self.probe
            .check_line(self.collision, self.terrain, target, eye)
    }
}

// CameraController after its collision body. Shot playback and the
// camera shake use the same position, orientation and motion history.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Control {
    eye_history: [Point; 3],
    target_history: [Point; 3],
    eye: Point,
    target: Point,
    base: Point,
    offset: Point,
    local_eye: Point,
    local_target: Point,
    angles: Point,
    target_angles: Point,
    transform: Matrix,
    pose: i32,
    subject: Point,
    anchor: Point,
    heading: f32,
    current: f32,
    pitch: f32,
    entry: f32,
    previous_heading: f32,
    previous_subject: Point,
    radius: f32,
    mode: i32,
    previous_mode: i32,
    param: i32,
    view: i32,
    state: i16,
    turn: i16,
    unused: i16,
    clip: u8,
    override_state: u8,
    zoom: f32,
    buttons: u32,
    pressed: u32,
    sticks: u32,
    character: i16,
    reserved: i16,
    tilt: i16,
    pan: i16,
    transition: i16,
    phase: i16,
    idle: i16,
    look: u8,
    player: u8,
    region_heading: f32,
    region: i8,
    changed: u8,
    blocked: u8,
    unknown: u8,
    shake_type: i8,
    shake_index: i8,
    shake_phase: u8,
    shake_counter: u8,
    shake_frame: i16,
    padding: i16,
    shake_scale: f32,
    shake_amount: f32,
    camera: u32,
    viewport: u32,
    motion: [u32; 8],
    shot: [u32; 8],
    presets: u32,
}

const _: () = assert!(size_of::<Control>() == 520 && size_of::<Tracking>() == 80);

fn add(mut point: Point, delta: Point) -> Point {
    for i in 0..3 {
        point[i] += delta[i];
    }
    point
}

impl Control {
    fn align(&mut self, nav: &Navigation, heading: f32) {
        if self.player != 0 || !nav.entering {
            return;
        }
        let Some(view) = nav.view else {
            return;
        };
        self.current = heading;
        self.previous_heading = heading;
        self.target = self.anchor;
        self.eye = add(self.target, view.offset());
        self.angles[0] = -view.pitch;
        self.angles[1] = 0.;
        self.entry = -view.pitch;
        self.target_angles = ORIGIN;
    }

    fn orbit(&self, f: &mut Frame<'_, '_>) -> Result<()> {
        let nav = &mut f.navigation;
        let t = &f.t;
        let ram = &mut f.ram;
        if self.player != 0 || !nav.follow || self.state != 0 || t.actor == 0 {
            return Ok(());
        }
        let Some(view) = nav.view else {
            return Ok(());
        };
        let mut target = self.subject;
        target[1] += ram.read::<f32>(t.actor + 68)? * 0.6;
        target[3] = 1.;
        let eye =
            f.collision
                .orbit_eye(f.terrain, target, add(target, view.offset()), &mut nav.clip);
        ram.write(self.camera, bytes_of(&eye))?;
        ram.write(self.camera + 64, bytes_of(&target))?;
        nav.visible = true;
        Ok(())
    }

    fn world_offset(&self) -> Point {
        let rotation = math::rotation_y(self.current);
        add(
            self.anchor,
            math::transform(&rotation, add(self.base, self.offset)),
        )
    }

    fn rebase(&mut self, heading: f32) {
        self.mode = self.previous_mode;
        self.eye_history = [ORIGIN; 3];
        self.target_history = [ORIGIN; 3];
        let offset = self.world_offset();
        let rotation = math::rotation_y(-self.current);
        for (i, value) in offset[..3].iter().enumerate() {
            self.eye[i] -= value;
            self.target[i] -= value;
        }
        self.eye[3] = offset[3];
        self.target[3] = offset[3];
        self.local_eye = math::transform(&rotation, self.eye);
        self.local_target = math::transform(&rotation, self.target);
        self.current = heading;
        self.anchor = self.subject;
        let offset = self.world_offset();
        self.target = add(offset, self.target);
        self.eye = add(offset, self.eye);
    }

    fn update(&mut self, f: &mut Frame<'_, '_>) -> Result<()> {
        let t = f.t;
        if matches!(self.mode, SHOT | EVENT) {
            return Ok(());
        }
        self.align(f.navigation, t.heading);
        self.subject = f.ram.read(t.position)?;
        self.heading = t.heading;
        (self.buttons, self.pressed, self.sticks) = if t.actor != 0 {
            (
                f.ram.read(t.actor + 824)?,
                f.ram.read(t.actor + 832)?,
                t.sticks,
            )
        } else {
            (0, 0, 0)
        };
        if self.mode == REBASE {
            self.rebase(t.heading);
        }
        f.ram.write(self.camera + 80, bytes_of(&t.focal[0]))?;
        let mut region = false;
        if !matches!(self.mode, SHOT | 46 | 9) {
            let special = t.view == REGION && matches!(self.mode,6..=8|18..=35);
            if t.view == REGION && !special {
                region = true;
                self.region_view(
                    f,
                    self.view != REGION || matches!(self.previous_mode, SHOT | 46 | 9),
                )?;
            } else {
                self.changed = 0;
                if self.view == REGION && !special {
                    let mode = self.mode;
                    self.reset(f, self.anchor, self.region_heading, 0)?;
                    self.change(f, mode, 0, self.anchor, self.heading, false)?;
                    self.changed = 1;
                }
                self.region = -1;
            }
        }
        self.view = t.view;
        if !region {
            match self.mode {
                10 => {
                    self.reset(f, self.subject, t.heading, 0)?;
                    self.follow(f)?;
                }
                11 | 12 if self.previous_subject[1] == self.subject[1] => {
                    self.change(f, 0, 0, self.subject, t.heading, false)?
                }
                43 => self.follow(f)?,
                9 | 16 | 17 => self.motion(f)?,
                _ => {
                    self.anchor = self.subject;
                    self.follow(f)?;
                }
            }
        }
        self.previous_subject = self.subject;
        self.previous_heading = self.heading;
        self.orbit(f)?;
        self.shake(f.ram, f.cameras, t.flags)?;
        self.axes(f)
    }
}

pub(super) fn run(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    let cameras = &host.files.cameras;
    if matches!(operation, op::CameraShake | op::StartShake | op::StopShake) {
        let mut control: Control = ram.read(a + 160)?;
        match operation {
            op::CameraShake => control.shake(ram, cameras, b)?,
            op::StartShake => control.start_shake(ram, cameras, b as i8, c as i8, d)?,
            _ => control.reset_shake(ram, b)?,
        }
        ram.write(a + 160, bytes_of(&control))?;
        return Ok(0);
    }
    if operation == op::DisableShotCollision {
        return ram.write(a + 644 + 23, &[2]).map(|_| 0);
    }
    let mut t: Tracking = ram.read(a)?;
    if operation == op::NewController {
        t.control = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: b,
                priority: 0,
                size: 680,
                label: *b"Play",
                alternate: 0,
                group: 128,
            },
        )?;
        ram.write(t.control + 32, bytes_of(&[ORIGIN; 2]))?;
        crate::bodies::Contacts::init_body(ram, t.control, 1., -1., 10)?;
        ram.write(t.control + 26, &[128])?;
        ram.write(c + 80, bytes_of(&800f32))?;
    }
    let address = t.control;
    let mut control = if operation == op::NewController {
        Control {
            character: t.param as i16,
            player: t.mode as u8,
            camera: c,
            viewport: d,
            ..Control::zeroed()
        }
    } else {
        ram.read(address + 160)?
    };
    let profile = cameras
        .profiles
        .get(control.character as usize)
        .ok_or("Unknown RFD camera character")?;
    let active = if t.activity != 0 {
        let activity: crate::terrain::Activity = ram.read(t.activity)?;
        activity.visible(
            Vec3::new(11620., -3569., -7410.),
            &host.terrain,
            &host.files.regions,
        )
    } else {
        false
    };
    let probe = Probe {
        active: active.into(),
        stage: t.stage,
        position: ram.read(address + 32)?,
        rotation: ram.read(address + 52)?,
        radius: ram.read(address + 64)?,
        ..Probe::zeroed()
    };
    let mut frame = Frame {
        banks: &host.camera_banks,
        stage_data: host.files.stage(t.stage).ok(),
        t,
        cameras,
        profile,
        ram,
        probe,
        collision: &mut host.collision,
        terrain: &host.terrain,
        navigation: &mut host.navigation,
        rng: &mut host.rng,
    };
    match operation {
        op::CameraTracking => control.update(&mut frame)?,
        op::StartShot => control.begin_shot(&mut frame, b, c as u8)?,
        op::StartCameraEvent => control.begin_event(&mut frame, b, c, d)?,
        op::EndCameraEvent => control.end_event(&mut frame)?,
        op::RunCameraSequence => {
            match control.mode {
                SHOT => control.advance_shot(&mut frame)?,
                EVENT => control.advance_event(&mut frame)?,
                _ => return Ok(0),
            }
            control.shake(frame.ram, cameras, t.flags)?;
        }
        op::NewController | op::ResetController => {
            let position = frame.ram.read(t.position)?;
            control.reset(&mut frame, position, t.heading, t.reset)?;
            if operation == op::NewController {
                control.reset_shake(frame.ram, t.flags)?;
            }
        }
        op::ChangeView => {
            let position = frame.ram.read(t.position)?;
            control.change(
                &mut frame,
                t.mode,
                t.param,
                position,
                t.heading,
                t.reset != 0,
            )?;
        }
        _ => unreachable!(),
    }
    frame
        .ram
        .write(address + 32, bytes_of(&frame.probe.position))?;
    frame
        .ram
        .write(address + 52, bytes_of(&frame.probe.rotation))?;
    frame.ram.write(address + 160, bytes_of(&control))?;
    if control.player == 0 {
        let eye: Point = frame.ram.read(control.camera)?;
        let target: Point = frame.ram.read(control.camera + 64)?;
        host.camera_banks.view =
            if control.mode == EVENT || control.mode == SHOT && control.shot_id() > 5 {
                None
            } else {
                Some(PlayerView {
                    eye: xyz(eye).to_array(),
                    target: xyz(target).to_array(),
                    stealth: control.mode == SHOT,
                })
            };
    }
    Ok(address)
}

fn xyz(v: Point) -> Vec3 {
    Vec3::from_slice(&v)
}
fn point(v: Vec3) -> Point {
    v.extend(1.).to_array()
}
fn angles(eye: Point, target: Point) -> (f32, f32, f32) {
    let ray = xyz(eye) - xyz(target);
    let yaw = math::wrap(ray.x.atan2(ray.z));
    let local = math::transform(&math::rotation_y(-yaw), point(ray));
    (
        math::wrap((-local[1]).atan2(local[2])),
        yaw,
        xyz(local).length(),
    )
}
fn heading(eye: Point, target: Point) -> f32 {
    math::wrap((eye[0] - target[0]).atan2(eye[2] - target[2]))
}
fn pitch_eye(eye: Point, target: Point, pitch: f32) -> Point {
    let mut transform = math::rotation_x(pitch);
    transform[3] = point(xyz(target));
    math::transform(
        &transform,
        (xyz(eye) - xyz(target)).extend(target[3]).to_array(),
    )
}
fn along(start: Point, finish: Point, distance: f32) -> Point {
    point(normalize(xyz(finish) - xyz(start)) * distance + xyz(start))
}

fn advance(
    history: &mut [Point; 3],
    start: Point,
    end: Point,
    rate: f32,
    filtered: bool,
    limit: bool,
) -> Point {
    let mut motion = (xyz(end) - xyz(start)) * rate;
    if filtered && limit && motion.length() > 16. {
        motion = normalize(motion) * 16.;
    }
    history.rotate_left(1);
    history[2] = point(motion);
    if filtered {
        motion = motion * 0.5 + xyz(history[1]) * 0.3 + xyz(history[0]) * 0.2;
    }
    point(xyz(start) + motion)
}

impl Control {
    fn locked(&self, f: &Frame<'_, '_>) -> bool {
        f.t.locks & 32 != 0 || crate::arena::locked(f.t.locks, self.player)
    }
    fn turn_towards(&mut self, rate: f32) {
        let angle = math::wrap(self.heading - self.current);
        self.current = math::wrap(self.current + math::wrap(angle * rate));
    }
    fn approach(&mut self, goal: [Point; 2], rate: f32, filtered: bool) {
        self.eye = advance(
            &mut self.eye_history,
            self.eye,
            goal[0],
            rate,
            filtered,
            self.mode != 13,
        );
        self.target = advance(
            &mut self.target_history,
            self.target,
            goal[1],
            rate,
            filtered,
            self.mode != 13,
        );
    }
    fn display(&self, f: &mut Frame<'_, '_>, eye: Point) -> Result<()> {
        f.ram.write(self.camera, bytes_of(&eye))?;
        f.ram.write(self.camera + 64, bytes_of(&self.target))
    }
    fn axes(&self, f: &mut Frame<'_, '_>) -> Result<()> {
        let eye: Point = f.ram.read(self.camera)?;
        let target: Point = f.ram.read(self.camera + 64)?;
        let forward: Point = std::array::from_fn(|i| eye[i] - target[i]);
        f.ram
            .write(self.camera + 32, bytes_of(&[forward, [0., 1., 0., 0.]]))
    }
    fn place(&mut self) {
        self.transform = math::IDENTITY;
        self.transform[3] = point(xyz(self.offset) + xyz(self.base));
    }
    fn world(&self, heading: f32, pose: &mut [Point; 2]) -> [Point; 2] {
        let transform = math::multiply(self.transform, math::rotation_y(heading));
        pose[0][3] = 1.;
        pose[1][3] = 1.;
        pose.map(|v| add(math::transform(&transform, v), self.anchor))
    }
    fn orient(&mut self) -> [Point; 2] {
        let mut pose = [self.local_eye, self.local_target];
        let world = self.world(self.current, &mut pose);
        [self.local_eye, self.local_target] = pose;
        world
    }
    fn clip(
        &mut self,
        f: &mut Frame<'_, '_>,
        pose: &mut [Point; 2],
        radius: Option<f32>,
    ) -> Result<bool> {
        let p = &mut f.probe;
        [p.eye, p.target] = *pose;
        p.anchor = self.anchor;
        p.offset = self.base;
        p.heading = self.current;
        p.clip = self.radius;
        let hit = p.clip(f.collision, f.terrain, f.ram, f.t.work, radius)?;
        self.radius = p.clip;
        *pose = [p.eye, p.target];
        Ok(hit)
    }
    fn reset(
        &mut self,
        f: &mut Frame<'_, '_>,
        position: Point,
        heading: f32,
        mode: i32,
    ) -> Result<()> {
        self.subject = position;
        self.anchor = position;
        self.previous_subject = position;
        self.current = heading;
        self.heading = heading;
        self.previous_heading = heading;
        self.angles = ORIGIN;
        self.target_angles = ORIGIN;
        self.eye_history = [ORIGIN; 3];
        self.target_history = [ORIGIN; 3];
        self.offset = ORIGIN;
        self.radius = 0.;
        self.pitch = 0.;
        self.state = 0;
        if mode == 0 {
            self.mode = 0;
            self.previous_mode = 0;
            // Use the direction of the close-up pose at the full follow distance.
            let [eye, target] = f.profile.poses[0];
            let distance = xyz(target).distance(xyz(eye));
            let [eye, target] = f.profile.poses[23];
            self.local_eye = along(target, eye, distance);
            self.local_target = target;
            self.base = f.profile.offsets[0];
            self.pose = 0;
            self.transition = 0;
        } else if mode == 1 {
            self.pose = -2;
            self.transition = 0;
        }
        self.place();
        [self.eye, self.target] = self.orient();
        if f.line(self.target, self.eye) != 0 {
            self.eye = f.probe.eye;
        }
        self.display(f, self.eye)?;
        self.axes(f)
    }

    fn change(
        &mut self,
        f: &mut Frame<'_, '_>,
        mode: i32,
        param: i32,
        position: Point,
        yaw: f32,
        reset: bool,
    ) -> Result<()> {
        if self.mode == EVENT {
            return Ok(());
        }
        self.param = param;
        if mode == REBASE && !reset {
            self.previous_mode = self.mode;
            self.mode = mode;
            return Ok(());
        }
        if mode == 0 && matches!(self.mode, 21..=35) {
            self.current = heading(self.eye, self.target);
        }
        self.previous_mode = self.mode;
        self.mode = mode;
        self.phase = 0;
        self.subject = position;
        self.heading = yaw;
        let modes = &f.profile.modes;
        let settings = modes.get(mode as usize).ok_or("Invalid RFD camera mode")?;
        self.base = f.profile.offsets[settings.offset];
        if (modes[self.previous_mode as usize].transition == 0 || reset) && self.view < REGION {
            self.reset(
                f,
                self.subject,
                self.heading,
                i32::from(matches!(mode, 9 | 16)),
            )?;
            self.mode = mode;
        }
        if self.mode == 36 && self.buttons & WHITE == 0 {
            self.angles[0] = -0.27925268;
        }
        Ok(())
    }
}

// Both directions share a timer. Reversing the stick can start at full speed.
fn ramp(f: &Frame<'_, '_>, axis: i8, count: &mut i16, limits: [i16; 3]) -> f32 {
    let level = match axis {
        3..=5 => {
            *count = 0;
            return 0.;
        }
        2 | 6 => 0,
        1 | 7 => 1,
        _ => 2,
    };
    *count = count.wrapping_add(1).min(f.frames(limits[level]));
    if axis < 3 { -1. } else { 1. }
}

use super::*;
use crate::math::{self, Matrix};

const REGION: i32 = 4;
const SHOT: i32 = 49;
const EVENT: i32 = 50;
const REBASE: i32 = 48;
const ORIGIN: Point = [0., 0., 0., 1.];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Tracking {
    control: u32,
    actor: u32,
    position: u32,
    heading: f32,
    view: i32,
    sticks: u32,
    focal: f32,
    mode: i32,
    reset: i32,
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

const _: () = assert!(size_of::<Control>() == 520 && size_of::<Tracking>() == 36);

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

    fn orbit(
        &self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        t: &Tracking,
    ) -> Result<()> {
        let nav = &mut host.navigation;
        if self.player != 0 || !nav.follow || self.state != 0 || t.actor == 0 {
            return Ok(());
        }
        let Some(view) = nav.view else {
            return Ok(());
        };
        let mut target = self.subject;
        target[1] += ram.read::<f32>(t.actor + 68)? * 0.6;
        target[3] = 1.;
        let eye = host.collision.orbit_eye(
            &host.terrain,
            target,
            add(target, view.offset()),
            &mut nav.clip,
        );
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

    fn begin(&mut self, ram: &mut Memory<'_>, t: &mut Tracking) -> Result<u32> {
        self.subject = ram.read(t.position)?;
        self.heading = t.heading;
        (self.buttons, self.pressed, self.sticks) = if t.actor != 0 {
            (ram.read(t.actor + 824)?, ram.read(t.actor + 832)?, t.sticks)
        } else {
            (0, 0, 0)
        };
        if self.mode == REBASE {
            self.rebase(t.heading);
        }
        ram.write(self.camera + 80, bytes_of(&t.focal))?;
        if !matches!(self.mode, SHOT | 46 | 9) {
            let special = t.view == REGION && matches!(self.mode,6..=8|18..=35);
            if t.view == REGION && !special {
                t.reset =
                    i32::from(self.view != REGION || matches!(self.previous_mode, SHOT | 46 | 9));
                return Ok(0x101);
            }
            if self.view == REGION && !special {
                t.mode = self.mode;
                return Ok(0x202);
            }
            self.changed = 0;
            self.region = -1;
        }
        Ok(self.follow(t))
    }

    fn follow(&mut self, t: &Tracking) -> u32 {
        self.view = t.view;
        match self.mode {
            10 => {
                self.anchor = self.subject;
                0x404
            }
            11 | 12 if self.previous_subject[1] == self.subject[1] => 0x505,
            43 => 0x506,
            9 => 0x607,
            16 => 0x608,
            17 => 0x509,
            _ => {
                self.anchor = self.subject;
                0x506
            }
        }
    }

    fn step(&mut self, ram: &mut Memory<'_>, t: &mut Tracking, step: u32) -> Result<u32> {
        match step >> 8 {
            0 if matches!(self.mode, SHOT | EVENT) => return Ok(0),
            0 => return self.begin(ram, t),
            1 => self.view = REGION,
            2 => return Ok(0x303),
            3 => {
                self.changed = 1;
                self.region = -1;
                return Ok(self.follow(t));
            }
            4 => return Ok(0x506),
            5 => {}
            6 => {
                ram.write(self.camera, bytes_of(&self.eye))?;
                ram.write(self.camera + 64, bytes_of(&self.target))?;
            }
            7 => {
                let eye: Point = ram.read(self.camera)?;
                let target: Point = ram.read(self.camera + 64)?;
                let forward: Point = std::array::from_fn(|i| eye[i] - target[i]);
                ram.write(self.camera + 32, bytes_of(&[forward, [0., 1., 0., 0.]]))?;
                return Ok(0);
            }
            _ => unreachable!(),
        }
        self.previous_subject = self.subject;
        self.previous_heading = self.heading;
        Ok(0x70a)
    }
}

pub(super) fn run(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    addr: u32,
    step: u32,
) -> Result<u32> {
    let mut t: Tracking = ram.read(addr)?;
    let mut c: Control = ram.read(t.control + 160)?;
    if step == 0 {
        c.align(&host.navigation, t.heading);
    }
    let command = c.step(ram, &mut t, step)?;
    if command == 0x70a {
        c.orbit(host, ram, &t)?;
    }
    ram.write(addr, bytes_of(&t))?;
    ram.write(t.control + 160, bytes_of(&c))?;
    Ok(command)
}

pub(super) fn select(ram: &mut Memory<'_>, control: u32, index: u32) -> Result<()> {
    let presets: u32 = ram.read(control + 676)?;
    let poses: u32 = ram.read(presets + 8)?;
    let pose: [Point; 2] = ram.read(poses + index * 32)?;
    ram.write(control + 320, bytes_of(&pose))
}

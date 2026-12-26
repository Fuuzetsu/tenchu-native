//! Per-tick state before input dispatch. The views here precede the
//! camera updates in the game draw pass by one tick.
use crate::{
    Game, Operation, Pad, State,
    graphics::Device,
    host::{Host, Memory, op},
    math::Matrix,
    tasks::Spec,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::mem::offset_of;
use tenchu_assets::{ReadAt, Result};

include!(concat!(env!("OUT_DIR"), "/application.rs"));

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Application {
    flags: u32,
    check: u32,
    ports: u32,
    left: u32,
    right: u32,
    graphics: u32,
    screens: u32,
    camera: [u32; 2],
    view: [u32; 2],
    projection: [u32; 2],
    ortho: [u32; 2],
    story: u32,
    playing: u32,
    stop: u32,
    time: u32,
    full: u32,
    rectangle: u32,
    state: u32,
    normal: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Viewport {
    focal: f32,
    scale: [f32; 2],
    center: [f32; 2],
    depth: [f32; 2],
    near: f32,
    far: f32,
    screen: Matrix,
    other: Matrix,
}

const _: () = assert!(size_of::<Application>() == 92 && size_of::<Viewport>() == 164);

fn normalize(v: Vec3) -> Vec3 {
    let length = v.dot(v).sqrt();
    if length == 0. {
        Vec3::ZERO
    } else {
        v * (1. / length)
    }
}
fn look(eye: Vec3, target: Vec3) -> Matrix {
    let z = normalize(target - eye);
    let x = normalize(Vec3::Y.cross(z));
    let y = z.cross(x);
    [
        [x.x, y.x, z.x, 0.],
        [x.y, y.y, z.y, 0.],
        [x.z, y.z, z.z, 0.],
        [-x.dot(eye), -y.dot(eye), -z.dot(eye), 1.],
    ]
}

impl Viewport {
    fn matrices(self, half: f32) -> (Matrix, Matrix) {
        let (n, f) = (self.near, self.far);
        let scale = n / self.focal;
        let (r, t) = (half * scale, 240. * scale);
        let (l, b) = (-r, -t);
        let projection = [
            [2. * n / (r - l), 0., 0., 0.],
            [0., 2. * n / (t - b), 0., 0.],
            [(l + r) / (l - r), (t + b) / (b - t), f / (f - n), 1.],
            [0., 0., n * f / (n - f), 0.],
        ];
        let ortho = [
            [2. / (2. * half), 0., 0., 0.],
            [0., 2. / 480., 0., 0.],
            [0., 0., 1. / (f - n), 0.],
            [0., 0., n / (n - f), 1.],
        ];
        (projection, ortho)
    }
}

pub(crate) fn extra_view(
    ram: &mut Memory<'_>,
    screens: u32,
    outputs: [[u32; 2]; 2],
    source: tenchu_core::math::Matrix,
    split: bool,
) -> Result<()> {
    let mut view = crate::math::IDENTITY;
    let signs = [1., -1., 1.];
    for column in 0..3 {
        for row in 0..3 {
            view[column][row] =
                f32::from(source.rotation[row][column]) / 4096. * signs[column] * signs[row];
        }
        view[3][column] = source.translation[column] as f32 / 10. * signs[column];
    }
    for (i, [matrix, projection]) in outputs.into_iter().enumerate() {
        let screen = if split { i + 1 } else { 0 };
        let mut viewport: Viewport = ram.read(screens + (screen * size_of::<Viewport>()) as u32)?;
        viewport.focal = f32::from(tenchu_core::projection::DISTANCE) * 2.;
        let (lens, _) = viewport.matrices(if split { 160. } else { 320. });
        ram.write(matrix, bytes_of(&view))?;
        ram.write(projection, bytes_of(&lens))?;
    }
    Ok(())
}

impl Application {
    fn views(&self, ram: &mut Memory<'_>, split: bool) -> Result<()> {
        let half = if split { 160. } else { 320. };
        for i in 0..=usize::from(split) {
            let screen = if split { i + 1 } else { 0 };
            let center = [2048., 1888., 2208.][screen];
            let vp: Viewport = ram.read(self.screens + (screen * size_of::<Viewport>()) as u32)?;
            let position = |offset| -> Result<Vec3> {
                let [x, y, z] = ram.read::<[f32; 3]>(self.camera[i] + offset)?;
                Ok(Vec3::new(
                    (vp.center[0] - center) + x,
                    -y + (vp.center[1] - 2048.),
                    z,
                ))
            };
            let view = look(position(0)?, position(64)?);
            let (projection, ortho) = vp.matrices(half);
            ram.write(self.view[i], bytes_of(&view))?;
            ram.write(self.projection[i], bytes_of(&projection))?;
            ram.write(self.ortho[i], bytes_of(&ortho))?;
            if !split {
                let slot = offset_of!(Device, transforms) + size_of::<Matrix>();
                ram.write(self.graphics + slot as u32, bytes_of(&projection))?;
            }
        }
        Ok(())
    }

    fn begin<S: ReadAt>(&self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<u32> {
        let split = self.flags & 0x04000000 != 0;
        let pads = host.input.pads;
        let [first, second] = ram.read::<[i32; 2]>(self.ports)?;
        if (split || self.check != 0)
            && first >= 0
            && second < 0
            && pads.iter().flatten().count() >= 2
            && let Some(i) = pads.iter().enumerate().position(|(i, p)| {
                i as i32 != first && p.is_some_and(|p| p.buttons & Pad::START != 0)
            })
        {
            ram.write(self.ports + 4, bytes_of(&(i as i32)))?;
        }
        self.views(ram, split)?;
        let held = pads.iter().flatten().fold(0, |keys, p| keys | p.buttons);
        let pressed = held & !host.movie_keys;
        host.movie_keys = held;
        if ram.read::<i16>(self.playing)? != 0 {
            if pressed & (Pad::START | Pad::A) != 0 {
                ram.write(self.time, bytes_of(&1000f32))?;
                ram.write(self.stop, &[1])?;
            }
            return Ok(ADVANCE_VIDEO);
        }
        match ram.read::<i8>(self.story)? {
            0 => Ok(0),
            1..=6 => Ok(OPEN_VIDEO),
            _ => Err("Invalid RFD story movie".into()),
        }
    }

    fn update<S: ReadAt>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        previous: u32,
        result: u32,
    ) -> Result<u32> {
        match previous {
            0 => {
                let next = self.begin(host, ram)?;
                if next != 0 {
                    return Ok(next);
                }
            }
            OPEN_VIDEO if result != 0 => {
                ram.write(self.state, bytes_of(&(self.flags & !0x01800000)))?;
                return Ok(if self.flags & 0x08000000 != 0 {
                    MOVIE_25
                } else {
                    MOVIE_30
                });
            }
            MOVIE_25 | MOVIE_30 => {
                ram.write(self.full, bytes_of(&1u32))?;
                let channel = std::array::from_fn::<_, 256, _>(|i| i as u8);
                host.graphics.frame.gamma = Some(Box::new(bytemuck::cast([channel; 3])));
                ram.write(self.rectangle, bytes_of(&[0., 0., 640., 480f32]))?;
                ram.write(self.playing, bytes_of(&1i16))?;
            }
            ADVANCE_VIDEO => {
                ram.write(self.playing, bytes_of(&(result as i16)))?;
                if result as i16 == 0 {
                    return Ok(CLOSE_VIDEO);
                }
            }
            CLOSE_VIDEO => {
                host.graphics.frame.gamma = Some(Box::new(ram.read(self.normal)?));
                ram.write(self.story, &[0])?;
                ram.write(self.playing, &[0; 2])?;
            }
            _ => {}
        }
        // The frame sends the previous tick's motor settings before polling the pads.
        let left = ram.read::<[f32; 2]>(self.left)?;
        let right = ram.read::<[f32; 2]>(self.right)?;
        for (i, port) in ram.read::<[i32; 2]>(self.ports)?.into_iter().enumerate() {
            if let Some(Some(_)) = host.input.pads.get(port as usize) {
                host.motors[port as usize] =
                    [(left[i] * 65535.) as u16, (right[i] * 65535.) as u16];
            }
        }
        Ok(0)
    }
}

impl<S: ReadAt> Game<S> {
    pub(crate) fn advance(&mut self) -> Result<State> {
        self.host
            .tools
            .clear_inactive_edits(&self.runtime.memory(), self.host.layout)?;
        let address = self.runtime.invoke(&mut self.host, Operation::Poll, 0, 0)?;
        let frame: Application = self.runtime.memory().read(address)?;
        let (mut command, mut result) = (0, 0);
        loop {
            command = frame.update(&mut self.host, &mut self.runtime.memory(), command, result)?;
            if command == 0 {
                break;
            }
            result = self
                .runtime
                .invoke(&mut self.host, Operation::Movie, command, 0)?;
        }
        self.run_console()?;
        self.runtime.extra_presentation(&mut self.host)?;
        let state = self.host.inspect(&self.runtime.memory())?;
        self.host.audio.mix_tick(&self.host.files, &state)?;
        if let Some(extra) = &mut self.host.extra {
            if let Some(director) = &extra.gaisen {
                extra
                    .dialogue
                    .synchronize(director.source.tick, &director.source.music);
            } else if let Some(director) = &extra.tenchu2 {
                let frame = director.state.frame;
                if frame >= 0 {
                    let cues: &[Option<i16>] = if director.state.ending.is_some() {
                        &[None]
                    } else if frame == 0 {
                        &[Some(0)]
                    } else {
                        &[]
                    };
                    extra.dialogue.synchronize(frame as u64 + 1, cues);
                }
            }
            let volume = self.host.audio.effects_volume();
            if extra
                .dialogue
                .mix(state.mission_time, &mut self.host.audio.output, volume)
            {
                for (output, music) in self
                    .host
                    .audio
                    .output
                    .iter_mut()
                    .zip(self.host.audio.music.iter_mut())
                {
                    output[0] -= music[0];
                    output[1] -= music[1];
                    *music = [0.; 2];
                }
            }
        }
        Ok(state)
    }
}

fn device() -> Device {
    let mut state = Device::zeroed();
    state.viewport = [0, 0, 640, 480];
    state.depth = [0., 1.];
    for m in &mut state.transforms {
        *m = glam::Mat4::IDENTITY.to_cols_array_2d();
    }
    for stage in &mut state.stage {
        stage[0] = 1;
        stage[1] = 1;
        stage[12] = 1;
        stage[16] = 1;
    }
    // Xbox texture stage zero, linear sampling with color modulation.
    for (slot, value) in [(3, 2), (4, 2), (12, 4), (14, 2), (16, 2), (18, 2)] {
        state.stage[0][slot] = value;
    }
    // Xbox render-state indices from render.h.
    for (slot, value) in [
        (57, 0x203),
        (58, 0x206),
        (59, 1),
        (61, 1),
        (62, 0x302),
        (63, 0x303),
        (64, 1),
        (65, 1),
        (67, 0x01010101),
        (74, 0x8006),
        (93, 3),
        (103, 1),
        (105, 1),
        (115, 0x808080),
        (143, 1),
        (147, 0x901),
        (151, 1),
        (152, 1),
    ] {
        state.render[slot] = value;
    }
    state
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::BootVideo => {
            ram.write(a, bytes_of(&device()))?;
            let mut normal = [0; 256];
            let mut inverted = [0; 256];
            for (i, value) in normal.iter_mut().enumerate() {
                *value = (i as f32 * 1.3).min(255.) as u8;
                if i >= 160 {
                    inverted[255 - i] = ((i - 160) as f32 / 255. * 255.) as u8;
                }
            }
            ram.write(b, bytes_of(&[normal; 3]))?;
            ram.write(c, bytes_of(&[inverted; 3]))?;
            ram.write(d, bytes_of(&[-2i32; 2]))?;
            host.graphics.frame.gamma = Some(Box::new(bytemuck::cast([normal; 3])));
        }
        op::PauseTask => {
            host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: 0,
                    priority: 0,
                    size: 32,
                    label: *b"PAUS",
                    alternate: a,
                    group: 1,
                },
            )?;
        }
        _ => unreachable!(),
    }
    Ok(0)
}

pub(crate) fn player_camera(ram: &Memory<'_>, actor: u32) -> Result<Option<u32>> {
    let pointer = ram.read::<u32>(actor + 936)?;
    if pointer == 0 {
        return Ok(None);
    }
    let camera = ram.read::<u32>(pointer)?;
    Ok((camera != 0).then_some(camera))
}

// Reuse the presentation camera's handedness, eye rounding and shake offset.
pub(crate) fn arena_camera(
    ram: &Memory<'_>,
    actor: u32,
    split: bool,
) -> Result<Option<crate::arena::Camera>> {
    let Some(camera) = player_camera(ram, actor)? else {
        return Ok(None);
    };
    let player = u32::from(ram.read::<u8>(actor + 915)?);
    let viewport = if !split && player == 0 {
        crate::runtime::arena_full_viewport()
    } else {
        crate::runtime::arena_viewport(player)
    };
    let center = if !split {
        2048.
    } else if player == 0 {
        1888.
    } else if player == 1 {
        2208.
    } else {
        2048.
    };
    let [x, y] = ram.read::<[f32; 2]>(viewport + 12)?;
    let position = |offset| -> Result<Vec3> {
        let [px, py, pz] = ram.read::<[f32; 3]>(camera + offset)?;
        Ok(Vec3::new(px + (x - center), -py + (y - 2048.), pz))
    };
    Ok(Some(crate::arena::Camera {
        view: if player == 0 || player == 1 && split {
            ram.read(crate::runtime::arena_presented_view(player))?
        } else {
            look(position(0)?, position(64)?)
        },
        focal: ram.read(camera + 80)?,
    }))
}

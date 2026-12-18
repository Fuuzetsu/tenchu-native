use super::{Sky, mesh::argb};
use crate::{
    Command, Device, Draw, Frame,
    effects::Point,
    math::{Matrix, inverse, transform, wrap},
};
use bytemuck::{Pod, Zeroable};
use std::f32::consts::{PI, TAU};
use tenchu_assets::darkness::sky::{Landscape, Preset, Skies};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct View {
    pub primary: [f32; 4],
    eye: [f32; 4],
    target: [f32; 4],
    center: [f32; 2],
    near: f32,
    far: f32,
    pub stage: u32,
    layout: u32,
    viewport: u32,
    connected: u32,
    pub suspended: u32,
    moon: u32,
    stars: u32,
    sky: u32,
    landscape: u32,
    alternate_layout: u32,
    disc: u32,
    alternate_sky: u32,
    second_sky: u32,
    alternate_landscape: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Tile {
    position: [f32; 4],
    color: u32,
    uv: [f32; 2],
}

fn rotation_y(angle: f32) -> Matrix {
    let (s, c) = (angle.sin(), angle.cos());
    [[c, 0., -s, 0.], IDENTITY[1], [s, 0., c, 0.], IDENTITY[3]]
}

impl View {
    fn projection(&self) -> Matrix {
        let (n, f) = (self.near, self.far);
        let ratio = n / 500.;
        let w = if self.viewport == 0 || self.connected != 0 {
            320.
        } else {
            160.
        };
        let (x, y) = (w * ratio, 240. * ratio);
        [
            [2. * n / (x + x), 0., 0., 0.],
            [0., 2. * n / (y + y), 0., 0.],
            [-0., -0., f / (f - n), 1.],
            [0., 0., n * f / (n - f), 0.],
        ]
    }

    fn tile_offset(&self, land: &Landscape, span: f32) -> [f32; 2] {
        // orbitAngles rotates into the eye's heading before computing pitch.
        let [x, y, z, _] = std::array::from_fn(|i| self.target[i] - self.eye[i]);
        let mut yaw = wrap(x.atan2(z));
        let [_, vertical, depth, _] = transform(&rotation_y(-yaw), [x, y, z, 1.]);
        let pitch = wrap((-vertical).atan2(depth)) / PI;
        if yaw < 0. {
            yaw += TAU;
        }
        let mut left = land.offset as f32 + span * -(yaw / TAU);
        if left < 0. {
            left += span;
        } else if left >= span {
            left -= span;
        }
        let top = (land.horizon * 2) as f32 + 1600. * pitch;
        [left, top]
    }
}

const DEPTH_WRITE: usize = 64;
const DEPTH: usize = 143;
const LIGHTING: usize = 102;
const SHADE: usize = 66;
const CULL: usize = 147;
const ALPHA_TEST: usize = 60;
const BLEND: usize = 59;
const SOURCE: usize = 62;
const DESTINATION: usize = 63;
const OPERATION: usize = 74;
const ADD: u32 = 0x8006;
const SUBTRACT: u32 = 0x800b;
const CCW: u32 = 0x901;
const GOURAUD: u32 = 0x1d01;
const STRIP: u32 = 6;
const QUADS: u32 = 8;
const IDENTITY: Matrix = [
    [1., 0., 0., 0.],
    [0., 1., 0., 0.],
    [0., 0., 1., 0.],
    [0., 0., 0., 1.],
];

struct Pass<'a> {
    view: View,
    device: &'a mut Device,
    frame: &'a mut Frame,
}

impl Pass<'_> {
    fn submit<T: Pod>(&mut self, primitive: u32, vertices: &[T]) {
        if self.device.render[67] == 0 && self.device.render[144] == 0 {
            return;
        }
        self.frame.commands.push(Command::Draw(Box::new(Draw {
            device: *self.device,
            primitive,
            streams: [
                bytemuck::cast_slice(vertices).to_vec(),
                Vec::new(),
                Vec::new(),
            ],
            indices: (0..vertices.len() as u16).collect(),
            strides: [size_of::<T>() as u32, 0, 0],
            queue_slot: None,
            letterbox: false,
            background: true,
        })));
    }

    fn landscape(&mut self, land: &Landscape) {
        let frames = land.rows * land.textures;
        let tiles = land.repeats * frames;
        let span = (land.width * tiles) as f32;
        let cell_size = 256 / land.rows;
        let [x, y] = self.view.tile_offset(land, span);
        let offset = self.view.center[0] - [2048., 1888., 2208.][self.view.viewport as usize];
        let top = y + (self.view.center[1] - 2048.);
        let bottom = land.height as f32 * 2. + top;
        for tile in 0..tiles {
            let mut left = (land.width * tile) as f32 + x + offset;
            let mut right = land.width as f32 + left;
            if left > 640. {
                left -= span;
                right -= span;
            } else if right < 0. {
                left += span;
                right += span;
            }
            if !(left <= 640. && right >= 0.) {
                continue;
            }
            let cell = (tile % frames) % land.rows;
            let v = [
                (cell * cell_size) as f32 + 0.5,
                ((cell + 1) * cell_size) as f32 - 0.5,
            ];
            let quad: [Tile; 4] = std::array::from_fn(|i| Tile {
                position: [[left, right][i & 1], [top, bottom][i / 2], 0., 1.],
                color: argb(land.color),
                uv: [[0.5, 255.5][i & 1] / 256., v[i / 2] / 256.],
            });
            let state = &mut self.device.render;
            state[ALPHA_TEST] = u32::from(land.flags & 96 != 0);
            if land.flags & 96 != 0 {
                state[SOURCE] = 0x302;
                state[DESTINATION] = 1;
                if land.flags & 32 == 0 {
                    state[OPERATION] = SUBTRACT;
                }
            }
            state[CULL] = CCW;
            self.device.textures[0] = if land.alternate {
                self.view.alternate_landscape
            } else {
                self.view.landscape
            };
            self.device.shader = 0x144;
            self.device.transforms[6] = IDENTITY;
            self.submit(STRIP, &quad);
            if land.flags & 64 != 0 {
                self.device.render[OPERATION] = ADD;
            }
        }
    }

    fn layer(&mut self, vertices: &[Point], flags: u8, offset: f32) {
        let state = &mut self.device.render;
        state[BLEND] = u32::from(flags & 48 != 0);
        if flags & 16 != 0 {
            state[DESTINATION] = 1;
        } else if flags & 32 != 0 {
            state[OPERATION] = SUBTRACT;
            state[DESTINATION] = 1;
        }
        self.device.transforms[2] = IDENTITY;
        self.device.transforms[2][2][0] = offset;
        self.device.stage[0][21] = 2;
        self.device.shader = 0x142;
        if flags & 0x40 != 0 {
            self.device.render[CULL] = 0x900;
            self.submit(QUADS, &vertices[..640]);
            self.device.render[CULL] = CCW;
            self.submit(5, &vertices[640..]);
        } else {
            self.device.render[CULL] = CCW;
            self.submit(QUADS, vertices);
        }
        self.device.stage[0][21] = 0;
    }

    fn dome(&mut self, sky: &Sky, preset: &Preset) {
        let [x, y, z, _] = self.view.eye;
        let mut world = rotation_y(preset.rotation);
        self.device.textures[0] = match (sky.preset, sky.variant) {
            (Some(35..), 1) if self.view.layout == 2 => self.view.alternate_layout,
            (Some(35..), 1) => self.view.alternate_sky,
            (Some(35..), 2..) => self.view.second_sky,
            _ => self.view.sky,
        };
        for layer in 0..=usize::from(preset.flags & 4 != 0) {
            let (vertical, height) = if layer == 0 {
                (1., preset.height)
            } else if preset.alternate_height != 0. {
                (-1., preset.alternate_height)
            } else {
                (-1., -preset.height)
            };
            world[1][1] = vertical;
            world[3] = [x, -(y + height), z, 1.];
            self.device.transforms[6] = world;
            self.layer(&sky.vertices, preset.flags, sky.offsets[0]);
            self.device.render[OPERATION] = ADD;
            if preset.scroll[1] > 0. {
                self.layer(&sky.vertices, preset.flags, sky.offsets[1]);
                if preset.flags & 32 != 0 {
                    self.device.render[OPERATION] = ADD;
                }
            }
        }
    }

    fn billboards(&mut self, sky: &Sky, stars: Option<&[[f32; 4]; 32]>) {
        let Some(mut world) = inverse(&self.device.transforms[0]) else {
            return;
        };
        let [x, y, z, _] = self.view.eye;
        if let Some(stars) = stars {
            for &[dx, dy, dz, r] in stars {
                let points: [Point; 4] = std::array::from_fn(|i| Point {
                    position: [[0., 2. * r][i & 1], [0., 2. * r][i / 2], 0.],
                    color: 0xff408080,
                    uv: [[160.5, 191.5][i & 1] / 256., [96.5, 127.5][i / 2] / 256.],
                });
                world[3] = [x + dx, -(y + dy), z + dz, 1.];
                self.device.transforms[6] = world;
                self.device.render[ALPHA_TEST] = 1;
                self.device.render[SOURCE] = 0x302;
                self.device.render[DESTINATION] = 1;
                self.device.render[CULL] = 0;
                self.device.shader = 0x142;
                self.device.textures[0] = self.view.stars;
                self.submit(STRIP, &points);
            }
        }
        if self.view.moon != 0 {
            let [x, y, z] = sky.moon.origin;
            world[3] = [x, -y, z, 1.];
            self.device.transforms[6] = world;
            self.device.transforms[1] = self.view.projection();
            self.device.render[SOURCE] = 0x302;
            self.device.render[DESTINATION] = 0x303;
            self.device.render[CULL] = 0;
            self.device.shader = 0x142;
            self.device.textures[0] = self.view.disc;
            self.submit(STRIP, &sky.moon.points());
        }
    }
}

impl Sky {
    pub(crate) fn draw(
        &mut self,
        tables: &Skies,
        view: View,
        device: &mut Device,
        frame: &mut Frame,
    ) -> bool {
        let port = view.viewport as usize;
        let projection = device.transforms[1];
        let stage = device.stage[0];
        if device.target == 0 {
            frame.sky_start.get_or_insert(frame.commands.len());
        }
        device.stage[0][12] = 4;
        device.stage[0][16] = 6;
        for index in [14, 18] {
            device.stage[0][index] = 2;
            device.stage[0][index + 1] = 0;
        }
        device.render[DEPTH_WRITE] = 0;
        device.render[DEPTH] = 0;
        device.render[LIGHTING] = 0;
        device.render[SHADE] = GOURAUD;
        // Landscape uses the projection left by the previous dome in this viewport.
        device.transforms[1] = self.projection[port];
        let mut pass = Pass {
            view,
            device,
            frame,
        };
        if self.landscape_active
            && let Some(index) = self.landscape
        {
            pass.landscape(&tables.landscapes[index]);
        }
        let mut drew_stars = false;
        if let Some(index) = self.preset {
            let preset = &tables.presets[index];
            if self.visible(tables, &view) {
                self.projection[port] = view.projection();
                pass.device.transforms[1] = self.projection[port];
                pass.dome(self, preset);
            }
            drew_stars = preset.flags & 2 != 0;
            if drew_stars || view.moon != 0 {
                pass.device.render[SHADE] = 0x1d00;
                pass.billboards(self, drew_stars.then_some(&tables.stars));
            }
        }
        device.transforms[1] = projection;
        device.render[DEPTH_WRITE] = 1;
        device.render[DEPTH] = 1;
        device.render[SHADE] = GOURAUD;
        device.stage[0] = stage;
        drew_stars
    }
}

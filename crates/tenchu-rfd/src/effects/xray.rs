//! Tesshu cut-ins suspend the world while their four screen layers keep moving.
use crate::{
    graphics::{
        packet::{TexturedPacket, fixed},
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    math::wrap,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::FRAC_PI_4;
use tenchu_assets::{ReadAt, Result, darkness::hud::XRay};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Layer {
    x: f32,
    y: f32,
    pivot: [f32; 2],
    dx: f32,
    dy: f32,
    width: f32,
    height: f32,
    scale: f32,
    angle: f32,
    timer: i16,
    phase: i16,
    active: i16,
    padding: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Cut {
    kind: i16,
    life: i16,
    background: Layer,
    moving: Layer,
    second: Layer,
    mask: Layer,
}

impl Layer {
    fn place(&mut self, scale: f32, [x, y]: [f32; 2], pivot: [f32; 2], [w, h]: [f32; 2]) {
        self.x = x * scale;
        self.y = y * scale;
        self.pivot = pivot.map(|v| v * scale);
        self.width = w * scale;
        self.height = h * scale;
        self.active = 1;
    }

    fn slide(&mut self, scale: f32, [x, y]: [f32; 2], wait: i16, duration: i16) {
        self.dx = x * scale / f32::from(duration);
        self.dy = y * scale / f32::from(duration);
        self.timer = wait + duration;
    }

    fn start(&mut self, kind: i16, k: f32, second: bool) {
        self.scale = 1.;
        self.phase = 1;
        match (second, kind) {
            (false, 0) => {
                self.place(k, [-4., -4.], [-4., -4.], [32., 32.]);
                self.timer = 5;
            }
            (false, 1) => {
                self.place(k, [-5., 8.], [-12., 2.], [32., 18.]);
                self.slide(k, [-10., 7.], 5, 3);
            }
            (false, 2) => {
                self.place(k, [7., -3.], [7., -19.], [16., 24.]);
                self.slide(k, [-4., 12.], 5, 2);
            }
            (false, 3) => {
                self.place(k, [-43., 9.], [0.; 2], [16., 2.]);
                self.slide(k, [30., 0.], 15, 5);
            }
            (false, 4) => {
                self.place(k, [48., -2.], [0.; 2], [16., 24.]);
                self.slide(k, [-29., -6.], 10, 5);
            }
            (false, 6) => {
                self.place(k, [-10., -10.], [0.; 2], [8.; 2]);
                self.slide(k, [8., 0.], 15, 2);
            }
            (true, 0) => {
                self.place(k, [56.; 2], [0.; 2], [24.; 2]);
                self.slide(k, [-53., -48.], 30, 15);
            }
            (true, 4) => {
                self.place(k, [-48., 11.], [0.; 2], [16., 24.]);
                self.slide(k, [31., -3.], 10, 5);
            }
            _ => {}
        }
    }

    fn motion(&mut self, kind: i16, second: bool) {
        let (duration, turn, recoil) = match (second, kind) {
            (false, 0) => {
                self.scale = match self.timer {
                    14 => 1.06,
                    18 => 0.96,
                    _ => 1.,
                };
                self.timer = (self.timer + 1) % 30;
                return;
            }
            (false, 1) => (3, -2.607522, 0.15707964),
            (false, 2) => (2, -1.0367256, 0.09424778),
            (false, 3) => (5, 0., 0.),
            (false, 4) => (5, 0.5340708, -0.09424778),
            (false, 6) => (2, -FRAC_PI_4, 0.09424778),
            (true, 0) => (15, 0., 0.),
            (true, 4) => (5, -0.5340708, 0.09424778),
            _ => return,
        };
        if self.timer == 0 {
            if self.phase == 1 && kind != 0 {
                self.timer = 3;
                self.phase = 2;
            }
            return;
        }
        if self.phase == 2 {
            if kind == 3 {
                self.x -= self.dx * 0.05;
            } else {
                self.angle = wrap(self.angle + recoil / f32::from(duration));
            }
        } else if self.timer <= duration {
            self.angle = wrap(self.angle + turn / f32::from(duration));
            self.x += self.dx;
            self.y += self.dy;
        }
        self.timer -= 1;
    }

    fn bounds(&self, y_scale: f32) -> [i32; 4] {
        [
            fixed(self.x - self.width),
            fixed((self.y - self.height) * y_scale),
            fixed(self.x + self.width),
            fixed((self.y + self.height) * y_scale),
        ]
        .map(|v| v + 0x8000)
    }

    fn rotated(&self, q: &mut Queue, y_scale: f32, [u, v, du, dv]: [i16; 4]) {
        let mut packet =
            TexturedPacket::rectangle([0; 4], [u, v, u + du, v + dv], 0xfffffe, 0x80808080);
        for (i, point) in packet.position.iter_mut().enumerate() {
            let x = ([-self.width, self.width][i % 2] - self.pivot[0]) * self.scale;
            let y = ([-self.height, self.height][i / 2] - self.pivot[1]) * self.scale;
            let range = (x * x + y * y).sqrt();
            let angle = wrap(wrap(x.atan2(y)) + self.angle);
            point[0] = 0x8000 + fixed(self.x + angle.sin() * range);
            point[1] = 0x8000 + fixed((self.y + angle.cos() * range) * y_scale);
        }
        q.textured(&packet, false);
    }
}

impl Cut {
    fn step(&mut self, tile: XRay) {
        self.life -= 1;
        if self.background.phase == 0 {
            let k = tile.scale;
            self.background = Layer {
                width: tile.width * 0.5 * k,
                height: tile.height * 0.5 * k,
                phase: 1,
                ..Layer::zeroed()
            };
            self.mask = self.background;
            match self.kind {
                1 => {
                    self.background.y = -25. * k;
                    self.mask.x = -15. * k;
                    self.mask.width = 50. * k;
                    self.mask.height = 50. * k;
                }
                2 => {
                    self.background.y = -18. * k;
                    self.mask.width = 36. * k;
                    self.mask.height = 36. * k;
                }
                6 => self.mask.height += 10. * k,
                _ => {}
            }
            self.moving.start(self.kind, k, false);
            self.second.start(self.kind, k, true);
        } else {
            self.moving.motion(self.kind, false);
            self.second.motion(self.kind, true);
        }
    }

    fn draw(&self, q: &mut Queue, tile: XRay, y_scale: f32) -> Result<()> {
        q.blend = Blend::Translucent;
        q.screen_rectangle(
            [0., 0., 640., 480.],
            0xfffffc as f32 / 150994944.,
            0xff000000,
        );
        q.select(16)?;
        let mut u = tile.u;
        let mut v = tile.v;
        if self.life < 15 {
            match self.kind {
                4 => u += fixed(tile.width) as i16,
                5 => v += fixed(tile.height) as i16,
                _ => {}
            }
        }
        let background = TexturedPacket::rectangle(
            self.background.bounds(y_scale),
            [
                u,
                v,
                u + fixed(tile.width - 1.) as i16,
                v + fixed(tile.height - 1.) as i16,
            ],
            0xfffffd,
            0x80808080,
        );
        if self.kind != 1 {
            q.textured(&background, false);
        }
        let moving = match self.kind {
            0 => Some([3072, 3072, 1024, 1024]),
            1 => Some([16, 2496, 992, 576]),
            2 => Some([1264, 1024, 512, 768]),
            3 => Some([0, 2304, 512, 64]),
            4 => Some([768, 1792, 512, 768]),
            6 => Some([1264, 1792, 256, 256]),
            _ => None,
        };
        if let Some(uv) = moving {
            self.moving.rotated(q, y_scale, uv);
        }
        if self.kind == 1 {
            q.textured(&background, false);
        }
        match self.kind {
            0 => self.second.rotated(q, y_scale, [1040, 16, 736, 736]),
            4 => self.second.rotated(q, y_scale, [1272, 1816, -496, 720]),
            _ => {}
        }
        let bounds = self.mask.bounds(y_scale);
        let uv = match self.kind {
            0..=2 | 4 => Some([16, 16, 1008, 1008]),
            6 => Some([3080, 2056, 4088, 3064]),
            _ => None,
        };
        if let Some(uv) = uv {
            q.textured(
                &TexturedPacket::rectangle(bounds, uv, 0xffffff, 0x80808080),
                false,
            );
        }
        // The original solid packet leaves its flags unwritten. All six
        // masked variants submit the borders with translucent blending.
        if self.kind != 3 {
            let [x, y, right, bottom] = bounds;
            for [x0, y0, x1, y1] in [
                [0x6c00, 0x7900, x, 0x8700],
                [right, 0x7900, 0x9400, 0x8700],
                [0x6c00, 0x7900, 0x9400, y],
                [0x6c00, bottom, 0x9400, 0x8700],
            ] {
                q.rectangle(
                    [[x0, y0, 0xffffff, 0], [x1, y1, 0xffffff, 0]],
                    0x80000000,
                    0x40,
                );
            }
        }
        Ok(())
    }
}

fn aim(q: &mut Queue, player: u32, valid: bool, split: bool) -> Result<()> {
    if player >= 2 {
        return Ok(());
    }
    let x = 0x6c00
        + if split {
            [160, 480][player as usize]
        } else {
            320
        } * 16;
    let mut packet = TexturedPacket::rectangle(
        [x - 256, 0x7900 + 104 * 16, x + 256, 0x7900 + 120 * 16],
        [0xe08, 0x208, 0x1008, 0x408],
        0xffffef,
        if valid { 0xc6d0d0d0 } else { 0xc6505050 },
    );
    packet.flags |= 0x16;
    q.select(2)?;
    q.blend = Blend::Translucent;
    q.textured(&packet, false);
    Ok(())
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::AimMarker {
        aim(&mut host.graphics.queue, a, b != 0, c != 0)?;
        return Ok(0);
    }
    if service == op::XRay {
        if d == 0 || a >= 7 {
            return Ok(0);
        }
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: b,
                priority: 23000,
                size: 32 + size_of::<Cut>() as u32,
                label: *b"XRay",
                alternate: c,
                group: 3,
            },
        )?;
        let cut = Cut {
            kind: a as i16,
            life: match a {
                0 => 60,
                1 | 2 => 20,
                _ => 30,
            },
            ..Cut::zeroed()
        };
        ram.write(task + 32, bytes_of(&cut))?;
        host.tasks.suspend_gameplay(1);
        let flags = ram.read::<u32>(d)? | 1;
        ram.write(d, bytes_of(&flags))?;
        return Ok(task);
    }
    let mut cut = ram.read::<Cut>(a + 32)?;
    let tile = host.files.hud.xrays[cut.kind as usize];
    if b != 0 {
        if d != 0 || cut.life == 0 {
            host.tasks.suspend_gameplay(0);
            let flags = ram.read::<u32>(b)? & !1;
            ram.write(b, bytes_of(&flags))?;
            Tasks::destroy(ram, a)?;
            return Ok(0);
        }
        cut.step(tile);
        ram.write(a + 32, bytes_of(&cut))?;
    }
    cut.draw(&mut host.graphics.queue, tile, f32::from_bits(c))?;
    Ok(0)
}

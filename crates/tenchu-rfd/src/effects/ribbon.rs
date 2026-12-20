//! The blade leaves an eight-sample ribbon. Reflective trails read one
//! projected sample behind the tip and inner edge independently.
use super::{Frame, View, arc::difference, impact::add, strike::scale, tag};
use crate::{
    host::{Host, Memory, op},
    math::{self, IDENTITY, Matrix},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

type Point = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ribbon {
    tip: [Point; 8],
    inner: [Point; 8],
    subdivisions: i16,
    history: i16,
}

pub(super) fn spline(points: &[Point], segment: usize, t: f32) -> Point {
    const BASIS: Matrix = [
        [-1. / 6., 0.5, -0.5, 1. / 6.],
        [0.5, -1., 0.5, 0.],
        [-0.5, 0., 0.5, 0.],
        [1. / 6., 4. / 6., 1. / 6., 0.],
    ];
    let weights = math::transform(&BASIS, [t * t * t, t * t, t, 1.]);
    let controls = [
        points[segment.saturating_sub(1)],
        points[segment],
        points[segment + 1],
        points[(segment + 2).min(points.len() - 1)],
    ];
    math::transform(&controls, weights)
}

impl Ribbon {
    fn sample(&mut self, trail: &[[Point; 2]; 8], index: i16, id: u16, capture: bool) {
        for i in 0..8 {
            let offset = (i as i16).min(self.history);
            let [inner, tip] = trail[(index.wrapping_sub(offset) & 7) as usize];
            self.tip[i] = tip;
            let scale = if capture {
                (i as f32) * (0.8 / 7.) + 0.2
            } else {
                match id {
                    20 => 0.5,
                    33 => 0.1,
                    _ => 0.8,
                }
            };
            self.inner[i] = std::array::from_fn(|k| {
                let difference = tip[k] - inner[k];
                inner[k]
                    + if k == 3 {
                        difference
                    } else {
                        difference * scale
                    }
            });
        }
        self.subdivisions = 8;
    }

    fn emit(&self, view: &mut View, id: u16, capture: bool) {
        let start = if capture {
            let tag = if id == 35 {
                tag::CAPTURE_STRIP
            } else {
                tag::CAPTURE_STRIP_ADD
            };
            view.header(0., tag, None, IDENTITY)
        } else {
            view.solid_header(tag::SOLID_STRIP, 0.)
        };
        let color = match id {
            4 | 6 => 0xff5060b0,
            7 => 0xd84e9450,
            35 => 0x80404040,
            _ => 0xff808080,
        };
        let n = self.subdivisions.max(0) as usize;
        let mut last = [[0.; 2]; 2];
        for segment in 0..7 {
            for index in 0..n * 2 {
                let t = (index / 2) as f32 / n as f32;
                let edge = index % 2;
                let points = if edge == 0 { &self.tip } else { &self.inner };
                let [x, y, z, _] = spline(points, segment, t);
                view.words
                    .extend([x.to_bits(), (-y).to_bits(), z.to_bits()]);
                if capture {
                    let uv = view.ribbon_uv([x, -y, z, 1.]);
                    if segment == 0 && index < 2 {
                        last[edge] = uv;
                    }
                    view.words.push(color);
                    view.words.extend(last[edge].map(f32::to_bits));
                    last[edge] = uv;
                } else {
                    let alpha = if edge == 0 {
                        (26. - (segment * 16 + index) as f32 * 26. / 128.) as i16
                    } else {
                        0
                    };
                    view.words.push((alpha as u32) << 24 | 0x707080);
                }
            }
        }
        view.words.push((n * 14) as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

impl View {
    pub(super) fn ribbon_uv(&self, point: Point) -> [f32; 2] {
        let world = math::transform(&IDENTITY, point);
        let eye = math::transform(&self.camera, world);
        let [mut x, mut y, _, w] = math::transform(&self.projection, eye);
        if w != 0. {
            x /= w;
            y /= w;
        }
        let [width, height] = self.capture;
        let half = if self.online { 0. } else { self.half as f32 };
        let divisor = if self.split && !self.online { 2. } else { 1. };
        x = width / 4. * x + width / 4. + half * (width / 2.);
        y = -(height / 2.) * y + height / 2.;
        [x * 2. / divisor, y]
    }
}

pub(crate) fn draw(ram: &mut Memory<'_>, [item, command, frame, end]: [u32; 4]) -> Result<u32> {
    let update = command <= 2;
    let capture = matches!(command, 2 | 4);
    let address = item + 920;
    let parent = ram.read::<u32>(item + 580)?;
    if end != 0 || ram.read::<u32>(parent + 212)? & 0x200000 == 0 {
        if update {
            ram.write(address + 258, &[0; 2])?;
        }
        return Ok(0);
    }
    let frame: Frame = ram.read(frame)?;
    let id = ram.read::<u16>(item + 164)?;
    let mut ribbon: Ribbon = ram.read(address)?;
    if update {
        ribbon.sample(&ram.read(item + 664)?, ram.read(item + 166)?, id, capture);
    }
    frame.draw_views(ram, |view| ribbon.emit(view, id, capture))?;
    if update {
        if ribbon.history < 7 {
            ribbon.history += 1;
        }
        ram.write(address, bytes_of(&ribbon))?;
    }
    Ok(1)
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Wave {
    tip: [Point; 8],
    inner: [Point; 8],
    velocity: Point,
    timer: i16,
    pad: i16,
}

pub(crate) fn wave<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    item: u32,
    velocity: Point,
) -> Result<u32> {
    let index = ram.read::<u16>(item + 166)?;
    let mut wave = Wave {
        velocity,
        timer: 60,
        ..Wave::zeroed()
    };
    for i in 0..8 {
        let sample = u32::from(index.wrapping_sub(i as u16 + 1) & 7);
        let [base, tip] = ram.read::<[Point; 2]>(item + 664 + 32 * sample)?;
        wave.tip[i] = tip;
        wave.inner[i] = add(scale(difference(tip, base), 0.2), base);
    }
    super::rites::schedule(
        host,
        ram,
        *b"inpu",
        [op::StepWaveRibbon, op::DrawWaveRibbon],
        &wave,
    )
}

pub(crate) fn stop_wave(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Wave, timer) as u32,
        bytes_of(&0i16),
    )
}

pub(super) fn step_wave<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &super::story::Scene,
    update: bool,
) -> Result<bool> {
    let mut wave: Wave = ram.read(id + 32)?;
    if update {
        if scene.end || wave.timer == 0 {
            crate::tasks::Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        for point in wave.tip.iter_mut().chain(&mut wave.inner) {
            *point = add(*point, wave.velocity);
        }
        wave.timer -= 1;
        ram.write(id + 32, bytes_of(&wave))?;
        if wave.timer % 2 == 0 {
            let mut origin = wave.inner[7];
            let (y, hit) = host
                .collision
                .effect_floor(&host.terrain, glam::Vec3::from_slice(&origin));
            if let Some(hit) = hit {
                let roles = host.cues.roles;
                let index = ram.read::<u32>(roles.buffer)? + roles.hit;
                ram.write(index, bytes_of(&hit))?;
            }
            origin[1] = y;
            super::blast::columns::spawn_spout(host, ram, origin, 30., [0x1d1e20; 2], 1)?;
        }
    }
    scene.frame.draw_views(ram, |view| {
        super::storm::strip(view, &wave.tip, &wave.inner, 2, super::storm::Ribbon::Wave)
    })?;
    Ok(true)
}

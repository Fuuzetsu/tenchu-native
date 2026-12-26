//! Fixed-rate loading screen. Even an immediate load must wait for the
//! animated destination label and both fades before releasing the mission.
mod draw;
use crate::{
    graphics::{
        Graphics,
        packet::{Sprite, TexturedPacket, argb},
        queue::Queue,
    },
    host::{Host, Memory, op},
    math::wrap,
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result, darkness::hud::Route};

#[derive(Clone, Copy)]
struct Blip {
    active: bool,
    x: f32,
    y: f32,
    size: f32,
}

pub(crate) struct Loading {
    route: Route,
    status: u32,
    destination: i16,
    phase: u32,
    travel: u32,
    hints: i32,
    elapsed: u32,
    marker: u32,

    alpha: f32,
    position: f32,
    speed: f32,
    zoom: f32,
    width: f32,
    angle: Option<f32>,
    timer: i32,
    origin_alpha: u32,
    points: [Blip; 256],
}

impl Loading {
    fn new(route: Route, stage: u32, status: u32) -> Self {
        Self {
            route,
            status,
            destination: if stage == 9 { 8 } else { stage as i16 },
            phase: 0,
            travel: 0,
            hints: 0,
            elapsed: 0,
            marker: 0x80808080,
            alpha: 0.,
            position: 0.,
            speed: 1. / route.duration * 0.5,
            zoom: 1.,
            width: 0.,
            angle: None,
            timer: 0,
            origin_alpha: 128,
            points: [Blip {
                active: false,
                x: 0.,
                y: 0.,
                size: 8.,
            }; 256],
        }
    }

    fn advance(&mut self) -> bool {
        match self.travel {
            0 => self.travel = 1,
            1 => {
                self.position += self.speed;
                if self.position > 1. {
                    self.position = 1.;
                    self.travel = 2;
                }
            }
            2 => self.travel = 3,
            _ => return true,
        }
        false
    }

    fn tick(&mut self, graphics: &mut Graphics, ready: bool, gray: u32) -> bool {
        let overlay = &mut graphics.overlay;
        if self.phase == 0 {
            overlay.fade.start(10, 1);
            overlay.indicator(
                &mut graphics.queue,
                op::PulseMenuIndicator,
                [421, 151, 1, gray],
            );
            self.advance();
            self.phase = 1;
        }
        if self.phase == 1 {
            self.alpha += 1. / 60.;
            if self.alpha < 1. {
                return false;
            }
            self.phase = 10;
        }
        if self.phase == 10 && self.advance() {
            self.phase = 11;
        }
        // The original switch falls through to the ready test even if
        // Travel has not finished (the fullscreen variant has no label).
        if matches!(self.phase, 10 | 11) {
            if !ready || self.width < 256. {
                return false;
            }
            self.timer = 128;
            self.phase += 1;
            self.fade_marker();
            return false;
        }
        match self.phase {
            12 => self.fade_marker(),
            13 | 14 => {
                if self.phase == 13 {
                    self.timer -= 1;
                    if self.timer < 0 {
                        overlay.fade.start(60, 2);
                        self.phase = 14;
                    }
                }
                self.zoom = (self.zoom * 0.996).max(0.1);
                if self.phase == 14 {
                    self.alpha = (self.alpha - 1. / 60.).max(0.);
                    if overlay.fade.complete() {
                        self.phase = 100;
                    }
                }
            }
            100 => return true,
            _ => {}
        }
        false
    }

    fn fade_marker(&mut self) {
        if self.timer <= 128 {
            self.marker = (self.marker & 0xffffff) | ((self.timer as u32) << 24);
        }
        self.timer -= 2;
        if self.timer < 0 {
            self.marker = 0;
            self.timer = 60;
            self.phase += 1;
        }
    }

    fn trace(&mut self) {
        self.elapsed += 1;
        let index = (self.elapsed >> 4) as usize;
        if index >= self.points.len() {
            self.angle = None;
            return;
        }
        let [x, y] = self.route.start;
        let [tx, ty] = self.route.end;
        let p = [
            [x, y],
            [x * 0.75 + tx * 0.25, (y + ty) * 0.5],
            [x * 0.1 + tx * 0.9, y * 0.25 + ty * 0.75],
            [tx, ty],
        ];
        let [x, y] = sample(p, self.position);
        let blip = &mut self.points[index];
        blip.x = x;
        blip.y = y;
        if self.elapsed & 15 != 0 {
            blip.size = 5.;
        }
        if index >= 2 {
            let prev = &mut self.points[index - 2];
            prev.active = true;
            self.angle = Some(wrap(
                wrap(((prev.x - x) * 10.).atan2((prev.y - y) * 10.))
                    - 3. * std::f32::consts::FRAC_PI_4,
            ));
        }
    }
}

fn sample(path: [[f32; 2]; 4], position: f32) -> [f32; 2] {
    let mut t = position * 2.;
    let span = usize::from(t >= 1.);
    if span != 0 {
        t -= 1.;
    }
    let u = 1. - t;
    let a = 0.5 * u * u;
    let b = u * t + 0.5;
    let c = t * t * 0.5;
    std::array::from_fn(|i| a * path[span][i] + b * path[span + 1][i] + c * path[span + 2][i])
}

pub(crate) fn start(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    [callback, status, stage, layout]: [u32; 4],
) -> Result<u32> {
    let (row, index) = match stage {
        0..=9 => (layout, stage),
        29..=30 => (layout, stage - 19),
        _ => (0, 0),
    };
    let route = host
        .files
        .hud
        .routes
        .get(row as usize)
        .ok_or("Invalid loading layout")?[index as usize];
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            label: *b"Load",
            priority: 4096,
            group: 2,
            size: 4688,
        },
    )?;
    host.loading_screen = Some(Box::new(Loading::new(route, stage, status)));
    Ok(task)
}

pub(crate) fn update(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    [task, stage, flags, gray]: [u32; 4],
) -> Result<u32> {
    let loading = host
        .loading_screen
        .as_mut()
        .ok_or("Missing RFD loading screen")?;
    let mut game = ram.read::<u32>(flags)?;
    let indicator = ram.read(gray)?;
    let graphics = &mut host.graphics;
    if loading.tick(graphics, ram.read::<i32>(loading.status)? != 0, indicator) {
        ram.write(gray, bytes_of(&1u32))?;
        game |= 0x1000000;
        ram.write(flags, bytes_of(&game))?;
        ram.write(loading.status, bytes_of(&-1i32))?;
        host.loading_screen = None;
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    if game & 0x4000000 == 0 && stage <= 9 || matches!(stage, 29 | 30) {
        loading.map(&mut graphics.queue)?;
    } else {
        loading.fullscreen(graphics, stage, indicator)?;
    }
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrow_waits_for_two_intervals_and_starts_between_control_points() {
        let mut screen = Loading::new(
            Route {
                from: 1,
                start: [8., 12.],
                end: [88., 92.],
                duration: 300.,
            },
            2,
            0,
        );
        screen.trace();
        assert_eq!([screen.points[0].x, screen.points[0].y], [18., 32.]);
        for _ in 1..31 {
            screen.advance();
            screen.trace();
        }
        assert!(screen.angle.is_none());
        assert!(!screen.points[0].active);
        screen.trace();
        assert!(screen.angle.is_some());
        assert!(screen.points[0].active);
        assert!(!screen.points[1].active);
    }

    #[test]
    fn fullscreen_load_takes_an_extra_ready_tick_during_travel() -> Result<()> {
        let mut graphics = Graphics::default();
        let mut screen = Loading::new(
            Route {
                duration: 300.,
                ..Default::default()
            },
            20,
            0,
        );
        for _ in 0..60 {
            assert!(!screen.tick(&mut graphics, true, 0));
            screen.fullscreen(&mut graphics, 20, 0)?;
        }
        assert_eq!(screen.phase, 1);
        assert!(!screen.tick(&mut graphics, true, 0));
        assert_eq!((screen.phase, screen.timer), (11, 126));
        assert!(!screen.tick(&mut graphics, true, 0));
        assert_eq!((screen.phase, screen.timer), (12, 126));
        assert!(!screen.tick(&mut graphics, true, 0));
        assert_eq!(screen.marker, 0x7e808080);
        Ok(())
    }
}

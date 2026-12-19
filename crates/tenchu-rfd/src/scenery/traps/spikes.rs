use super::*;
use crate::graphics::{packet::fixed, queue::Blend};
use std::f32::consts::FRAC_PI_2;

const FADE: u32 = 172;
const ROTATION: u32 = 128;
const WOBBLE: f32 = 1.1170107;

impl<S: ReadAt> Traps<'_, '_, S> {
    fn draw(&mut self, b: u32, m: u32, trail: bool) -> Result<()> {
        let s = self.props.s;
        self.props
            .host
            .request(self.props.ram, op::AdvanceModel, [m, s.motion, 0, 0])?;
        self.props
            .host
            .request(self.props.ram, op::ModelBounds, [m, s.bounds, 0, 0])?;
        if self.props.submit_visible(m, 0x1002, false)?
            && trail
            && self.get::<u16>(b + FLAGS)? & STREAK != 0
        {
            let trail = self.get(b + TRAIL)?;
            trail::draw(
                self.props.ram,
                [trail, m + 288, self.frame.effects, self.frame.projection],
            )?;
        }
        Ok(())
    }
    pub(super) fn redraw(&mut self) -> Result<()> {
        for i in 0..12 {
            let b = body(self.task, i);
            let m = self.get::<u32>(b + MODEL)?;
            if m != 0 && self.get::<u16>(b + FLAGS)? & VISIBLE != 0 {
                self.put(m + POSITION + 12, 1f32)?;
                self.draw(b, m, true)?;
            }
        }
        Ok(())
    }
    pub(super) fn shadows(&mut self) -> Result<()> {
        if self.props.s.end != 0 {
            return Tasks::destroy(self.props.ram, self.task);
        }
        self.props.host.graphics.queue.blend = Blend::Translucent;
        let t = self.get::<u32>(self.task + 32)?;
        for i in 0..12 {
            let b = body(t, i);
            let m = self.get::<u32>(b + MODEL)?;
            if m == 0 || self.get::<u16>(b + FLAGS)? & SHADOW == 0 {
                continue;
            }
            let lo = self.point(m + 256)?;
            let hi = self.point(m + 272)?;
            let y = self.get::<f32>(b + FLOOR)?;
            let mat = self.get::<math::Matrix>(self.frame.view)?;
            self.put(self.frame.projection, mat)?;
            let color = ((self.get::<f32>(m + FADE)? / 4.) as u32) << 24;
            // projectOutside checks x > clipMin.x OR x < clipMax.x. All four
            // corners therefore count, even outside the viewport.
            let corners = [(lo.x, hi.z), (lo.x, lo.z), (hi.x, hi.z), (hi.x, lo.z)].map(|(x, z)| {
                let [u, v, d, w] = mat.map(|r| r[0] * x + r[1] * y + r[2] * z + r[3]);
                let q = 1. / w;
                [fixed(u * q), fixed(v * q), (d * q) as i32, (w * q) as i32]
            });
            self.props.host.graphics.queue.solid(corners, color, 0x40);
        }
        Ok(())
    }
    fn spike(&mut self, b: u32, m: u32, launch: bool) -> Result<()> {
        self.props.put(b + ROT, self.point(m + ROTATION)?)?;
        Contacts::init_body(
            self.props.ram,
            b,
            if launch { 15. } else { 20. },
            -20.,
            10032,
        )?;
        self.put(b + 136, [0u8, 2])?;
        self.put(b + 154, 0u16)?;
        self.put(b + 90, 160i16)?;
        self.put(b + 148, 1u32)?;
        self.put(b + 76, 15f32)?;
        self.put(m + FADE, 128f32)?;
        if !launch {
            self.unregister(b)?;
        }
        self.flags(b, VISIBLE | SHADOW | DETONATED | RESET | LAUNCH, 0)?;
        if launch {
            self.put(b + RANGE, self.get::<f32>(b + RANGE)? - 140.)?;
        }
        self.put(b + STEP, 1u16)
    }
    fn travel(&mut self, b: u32, m: u32, d: f32) -> Result<()> {
        self.put(b + TRAVEL, d)?;
        let p =
            (self.point(self.get(b + ORIGIN)?)? + self.point(self.get(b + DIR)?)? * d).with_w(1.);
        self.props.put(m + POSITION, p)?;
        let a = self.point(m + ROTATION)?;
        let basis = math::pitch_yaw(a.x, a.y);
        self.put(self.frame.projection, basis)?;
        let tip = Vec4::from_array(math::transform(&basis, [0., 10., -150., 0.]));
        self.props.put(b + POS, p + tip)
    }
    pub(super) fn extend(&mut self, b: u32) -> Result<()> {
        let m = self.get::<u32>(b + MODEL)?;
        let mut phase = self.get::<u16>(b + STEP)?;
        if phase == 0 {
            self.spike(b, m, false)?;
            self.props.put(m + ROTATION, self.point(b + ROT)?)?;
            self.props
                .put(m + POSITION, self.point(self.get(b + ORIGIN)?)?)?;
            self.flags(b, 0, SHADOW | VISIBLE)?;
            phase = 1;
        }
        if phase == 1 && self.get::<u16>(b + FLAGS)? & LAUNCH != 0 {
            self.register(b)?;
            self.flags(b, RESET, 0)?;
            self.put(b + TRAVEL, 0f32)?;
            phase = 2;
        }
        if phase == 2 && self.down(b + COUNT)? <= 0 {
            phase = 3;
        }
        match phase {
            3 => {
                let d = self.get::<f32>(b + TRAVEL)? + 60.;
                let range = self.get::<f32>(b + RANGE)?;
                if d >= range {
                    phase = 4;
                    self.flags(b, LAUNCH, 0)?;
                }
                self.travel(b, m, d.min(range))?;
            }
            4 => {
                self.unregister(b)?;
                let end = self.get::<u32>(b + END)?;
                if end != 0 {
                    self.emit(5, b, 0)?;
                    self.emit(6, end, 0)?;
                }
                if self.get::<u16>(b + INDEX)? == 0 {
                    self.emit(7, end, 0)?;
                }
                phase = 5;
            }
            5 => {
                let d = self.get::<f32>(b + TRAVEL)? - 2.;
                if d <= 0. {
                    phase = 6;
                }
                self.travel(b, m, d.max(0.))?;
            }
            6 => {
                self.flags(b, 0, RESET)?;
                phase = 1;
            }
            _ => {}
        }
        self.put(b + STEP, phase)?;
        self.draw(b, m, false)
    }
    fn shift(&self, p: Vec4, yaw: f32, d: f32) -> Vec4 {
        Vec4::new(p.x + yaw.sin() * d, p.y, p.z + yaw.cos() * d, p.w)
    }
    pub(super) fn fire(&mut self, b: u32) -> Result<()> {
        let m = self.get::<u32>(b + MODEL)?;
        let mut phase = self.get::<u16>(b + STEP)?;
        if phase == 0 {
            self.spike(b, m, true)?;
            phase = 1;
        }
        let start = self.point(self.get(b + ORIGIN)?)?;
        if phase == 1 {
            let a = self.point(b + ROT)?;
            self.props.put(m + ROTATION, a)?;
            self.props.put(m + POSITION, self.shift(start, a.y, 90.))?;
            let address = self.get(b + TRAIL)?;
            trail::start(
                self.props.ram,
                address,
                [[-2., 0., 0., 1.], [2., 0., 0., 1.]],
                [[32., 32., 32., 128.], [32., 32., 32., 0.]],
            )?;
            self.flags(b, 0, VISIBLE)?;
            self.put(b + STEP, 2u16)?;
            phase = 2;
        }
        if phase == 2 {
            if self.get::<u16>(b + FLAGS)? & LAUNCH == 0 {
                return Ok(());
            }
            self.put(b + COUNT, 3i16)?;
            phase = 3;
        }
        if phase == 3 {
            let p = self.point(m + POSITION)?;
            self.props
                .put(m + POSITION, self.shift(p, self.get(m + ROTATION_Y)?, -30.))?;
            if self.down(b + COUNT)? <= 0 {
                self.flags(b, RESET, SHADOW)?;
                self.put(b + TRAVEL, 0f32)?;
                self.put(b + COUNT, 30i16)?;
                phase = 4;
            }
        }
        if phase == 4 && self.down(b + COUNT)? <= 0 {
            self.flags(b, 0, STREAK)?;
            self.register(b)?;
            phase = 5;
        }
        if phase == 5 {
            let d = self.get::<f32>(b + TRAVEL)? + 60.;
            let range = self.get::<f32>(b + RANGE)?;
            if d > range {
                phase = 6;
                self.flags(b, LAUNCH, 0)?;
            }
            self.travel(b, m, d.min(range))?;
        } else if phase == 8 {
            self.put(m + FADE, 128f32)?;
            self.flags(b, 0, RESET)?;
            self.props.put(m + POSITION, start)?;
            self.props.put(b + POS, start)?;
            return self.put(b + STEP, 1u16);
        } else if matches!(phase, 6 | 7) {
            if phase == 6 {
                self.impact(b, m)?;
                phase = 7;
            }
            self.wobble(b, m)?;
            let value = self.get::<f32>(m + FADE)? - 1.;
            self.put(m + FADE, value)?;
            if value < 10. {
                self.flags(b, SHADOW | VISIBLE, 0)?;
                phase = 8;
            }
        }
        self.put(b + STEP, phase)?;
        self.put(m + POSITION + 12, 1f32)?;
        self.draw(b, m, true)
    }
    fn impact(&mut self, b: u32, m: u32) -> Result<()> {
        let i = self.get::<u16>(b + INDEX)?;
        let end = self.get::<u32>(b + END)?;
        let light = self.frame.lights + 16 * u32::from(i);
        self.emit(5, b, 0)?;
        self.props.put(
            light,
            self.shift(self.point(end)?, self.get(m + ROTATION_Y)?, 25.),
        )?;
        self.emit(6, light, 0)?;
        self.unregister(b)?;
        let amplitude = 7. + self.props.host.rng.unit() * 2.;
        let step = if self.props.host.rng.below(10) < 5 {
            -WOBBLE
        } else {
            WOBBLE
        };
        self.put(b + 192, [0., 0., amplitude, amplitude, step])?;
        self.props.put(b + POS, self.point(m + POSITION)?)?;
        self.props.put(b + ROT, self.point(m + ROTATION)?)?;
        if matches!(i, 0 | 2) {
            self.emit(7, end, 0)?;
        }
        self.flags(b, STREAK, 0)
    }
    fn wobble(&mut self, b: u32, m: u32) -> Result<()> {
        let [v, h, y, x, step] = self.get::<[f32; 5]>(b + 192)?;
        let v = wrap(v + WOBBLE);
        let h = wrap(h + step);
        let mut p = self.point(b + POS)?;
        p.y -= v.sin() * y;
        p = self.shift(p, wrap(self.get::<f32>(b + 52)? + FRAC_PI_2), h.cos() * x);
        let damp = |a: f32| {
            let a = a * 0.9;
            if a.abs() < 0.1 { 0. } else { a }
        };
        self.put(b + 192, [v, h, damp(y), damp(x)])?;
        let end = self.point(self.get(b + END)?)?;
        let p = (normalize((p - end).truncate()) * 190.).extend(0.) + end;
        self.props.put(m + POSITION, p)?;
        self.props.put(m + ROTATION, rows::angles(end - p))
    }
}

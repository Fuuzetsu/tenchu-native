use super::*;
use crate::graphics::queue::Blend;
use bytemuck::Zeroable;

fn tint(alpha: f32) -> u32 {
    ((alpha as u32 & 255) << 24) | 0x808080
}

impl Loading {
    fn color(&self) -> u32 {
        if self.phase < 10 {
            tint(self.alpha * 128.)
        } else {
            0x80808080
        }
    }
    pub(super) fn map(&mut self, q: &mut Queue) -> Result<()> {
        if self.route.from != 255 && self.phase == 10 {
            self.trace();
        }
        let [cx, cy] = std::array::from_fn(|i| {
            (self.route.end[i] - self.route.start[i]) * self.position + self.route.start[i]
        });
        let mut map = TexturedPacket::rectangle(
            [
                1728 << 4,
                (1936 + 40) << 4,
                (1728 + 639) << 4,
                (1936 + 167) << 4,
            ],
            [0; 4],
            0xffff00,
            self.color(),
        );
        map.coordinates([
            (cx - 320. * self.zoom) / 1024.,
            (cy - 128. * self.zoom) / 819.,
            (320. * self.zoom + cx) / 1024.,
            (128. * self.zoom + cy) / 819.,
        ]);
        q.select(17)?;
        q.blend = Blend::Clamped;
        q.textured(&map, true);
        q.select(18)?;
        q.blend = Blend::Translucent;
        self.markers(q, cx, cy);
        self.labels(q, cx, cy);
        q.screen_rectangle([0., 0., 640., 94.], 0.11111108, 0xff000000);
        q.screen_rectangle([0., 350., 640., 480.], 0.11111108, 0xff000000);
        self.strips(q)?;
        self.hints += 4;
        Ok(())
    }

    fn markers(&mut self, q: &mut Queue, cx: f32, cy: f32) {
        let shadow = argb(self.marker & 0xff000000);
        let face = argb(self.marker);
        for p in self.points.iter_mut().filter(|p| p.active) {
            p.size = (p.size * 0.976).max(3.);
            let bounds = [
                p.x - p.size - cx + 324.,
                p.y - p.size - cy + 244.,
                p.x + p.size - cx + 324.,
                p.y + p.size - cy + 244.,
            ];
            let uv = [19.5 / 512., 216.5 / 256., 24.5 / 512., 221.5 / 256.];
            q.screen_sprite(bounds, 0.11110941, shadow, uv);
            q.screen_sprite(bounds.map(|x| x - 4.), 0.11110947, face, uv);
        }
        if let Some(angle) = self.angle {
            let p = self.points[(self.elapsed >> 4) as usize];
            let x = p.x - cx + 324.;
            let y = p.y - cy + 244.;
            let s = angle.sin() * 19.;
            let c = angle.cos() * 19.;
            let quad = [
                [x + s, y + c],
                [x - c, y + s],
                [x + c, y - s],
                [x - s, y - c],
            ];
            let uv = [0.5 / 512., 216.5 / 256., 18.5 / 512., 234.5 / 256.];
            q.screen_quad(quad, 0.11110941, shadow, uv);
            q.screen_quad(quad.map(|v| v.map(|x| x - 4.)), 0.11110947, face, uv);
        }
    }

    fn labels(&mut self, q: &mut Queue, cx: f32, cy: f32) {
        let mut alpha = if self.marker >> 24 == 128 {
            tint(self.alpha * 128.) & 0xff000000
        } else {
            0x80000000
        };
        let inv = 1. / self.zoom;
        let mut label = |[x, y]: [f32; 2], stage: i16, width: Option<f32>, alpha: u32| {
            let right = if let Some(w) = width {
                x - cx - 128. + w
            } else {
                x - cx + 128.
            };
            let bounds = [
                (x - cx - 128.) * inv + 320.,
                (y - cy - 36.) * inv + 240.,
                right * inv + 320.,
                (y - cy - 12.) * inv + 240.,
            ];
            let (u, row) = if stage >= 29 {
                (256.5, stage - 29)
            } else {
                (0.5, stage)
            };
            let v = f32::from(row) * 24.;
            let right = match width {
                Some(w) if stage < 29 => w,
                Some(w) => w + u,
                None => 256. + u,
            };
            let bottom = if width.is_none() { v + 24. } else { v + 24.5 };
            let uv = [u / 512., (v + 0.5) / 256., right / 512., bottom / 256.];
            q.screen_sprite(bounds, 0.11111101, argb(alpha), uv);
            q.screen_sprite(
                bounds.map(|x| x - 3.),
                0.11111106,
                argb(alpha | 0x808080),
                uv,
            );
        };
        if self.phase >= 11 {
            self.width = (self.width + 2.5).min(256.);
            label(self.route.end, self.destination, Some(self.width), alpha);
        }
        if self.route.from != 255 {
            if (self.elapsed >> 4) > 4 {
                alpha = self.origin_alpha << 24;
                self.origin_alpha = self.origin_alpha.saturating_sub(1);
            }
            label(self.route.start, self.route.from, None, alpha);
        }
    }

    fn strips(&self, q: &mut Queue) -> Result<()> {
        q.select(19)?;
        q.blend = Blend::Translucent;
        let alpha = self.alpha.clamp(0., 1.);
        let mut strip = Sprite::zeroed();
        strip.flags = 0x140;
        strip.rgba = tint(alpha * 128.);
        strip.bounds(1728, 1936 + 4, 640, 36);
        strip.corners[1][1] -= 8;
        strip.corners[0][2] = 0xffffff;
        strip.corners[1][2] = 0xffffff;
        strip.region([8, 8, (640 << 4) - 8, (72 << 4) - 8]);
        q.sprite(&strip);
        let mut brightness = 0.;
        if self.hints < 2880 {
            let v = (72 + 48 * (self.hints / 960)) as i16;
            strip.region([8, (v << 4) + 8, (640 << 4) - 8, ((v + 48) << 4) - 8]);
            let angle = (self.hints % 960) as f32 / 960. * std::f32::consts::PI;
            brightness = (angle.sin() * 192. * alpha).min(128.);
        }
        strip.bounds(1728, 1936 + 175, 640, 24);
        strip.rgba = tint(brightness);
        q.sprite(&strip);
        Ok(())
    }

    pub(super) fn fullscreen(
        &mut self,
        graphics: &mut Graphics,
        stage: u32,
        gray: u32,
    ) -> Result<()> {
        let q = &mut graphics.queue;
        q.select(19)?;
        q.blend = Blend::Translucent;
        if (20..=25).contains(&stage) {
            let mut page = Sprite::zeroed();
            page.bounds(1728, 1936, 640, 224);
            page.corners[0][2] = 0xf00000;
            page.region([8, 8, (640 << 4) + 8, (448 << 4) + 8]);
            page.flags = 0x140;
            page.rgba = self.color();
            q.sprite(&page);
        } else {
            q.rectangle(
                [
                    [1728 << 4, 1936 << 4, 0xffff00, 0],
                    [(1728 + 640) << 4, (1936 + 240) << 4, 0, 0],
                ],
                0x80000000,
                0,
            );
        }
        graphics
            .overlay
            .indicator(q, op::PulseMenuIndicator, [421, 135, 0, gray]);
        self.width = 256.;
        Ok(())
    }
}

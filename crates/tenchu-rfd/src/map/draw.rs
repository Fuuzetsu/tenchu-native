use super::{Display, Input, Map, area};
use crate::{
    graphics::{
        packet::{TexturedPacket as Quad, fixed},
        queue::{Blend, Queue},
    },
    host::Memory,
    math::wrap,
};
use glam::Vec3;
use tenchu_assets::{Result, darkness::map::Tile};

struct View {
    left: i32,
    top: i32,
    width: i32,
    half: i32,
    scale: f32,
}

impl View {
    fn new(d: &Display, s: &Input) -> Self {
        let (cx, width, height) = match d.viewport {
            0 => (0x8000, 320, 200.),
            1 => (0x7600, 256, 128.),
            _ => (0x8a00, 256, 128.),
        };
        let half = d.slide * width / 2 / 10;
        let top = 0x8000 - fixed(height * s.scale[d.viewport.min(1)]);
        Self {
            left: cx - (half << 4),
            top,
            width,
            half,
            scale: s.scale[d.viewport],
        }
    }
    fn marker(&self, [x, y]: [f32; 2]) -> [i32; 2] {
        let scale = self.width as f32 / 256.;
        [
            self.left + fixed(x * scale),
            self.top + (fixed(self.scale * 2. * (y * scale)) >> 1),
        ]
    }
    fn icon(&self, q: &mut Queue, [x, y]: [i32; 2], radius: i32, top: i16, depth: i32, color: u32) {
        let dx = radius << 4;
        let dy = fixed(radius as f32 * self.scale);
        q.textured(
            &Quad::rectangle(
                [x - dx, y - dy, x + dx, y + dy],
                [0xe08, top, 0xff8, top + 0x1f0],
                depth,
                color,
            ),
            false,
        );
    }
    fn tile(&self, q: &mut Queue, tile: &Tile, dim: bool) {
        let x = |px| self.left + fixed(px as f32 * (self.half * 2) as f32 / 256.);
        let y = |py| {
            self.top + (fixed(py as f32 * self.width as f32 / 256.) as f32 * self.scale) as i32
        };
        let [u, v] = tile.uv.map(i32::from);
        let [w, h] = tile.size.map(i32::from);
        let [l, t] = tile.origin.map(i32::from);
        q.textured(
            &Quad::rectangle(
                [x(l), y(t), x(l + w), y(t + h)],
                [u, v, u + (w - 1) * 16, v + (h - 1) * 16].map(|i| i as i16),
                0xfffff1,
                if dim { 0x30303030 } else { 0x80808080 },
            ),
            false,
        );
    }
    fn arrow(&self, q: &mut Queue, [x, y]: [i32; 2], angle: f32, pulse: u32, player: usize) {
        let heading = wrap(angle - std::f32::consts::FRAC_PI_4);
        let dx = (heading.sin() * 16.) as i32;
        let dy = (heading.cos() * 16.) as i32;
        let points = [(-dx, dy), (-dy, -dx), (dy, dx), (dx, -dy)];
        for i in 0..=1 {
            let color = if i == 0 {
                0x80000000
            } else {
                0x80000000 | ((pulse + 128) << (16 * player))
            };
            let mut arrow = Quad::rectangle([0; 4], [0xc10, 0x610, 0xdf0, 0x7f0], 0, color);
            arrow.position = points.map(|(a, b)| {
                [
                    x + a * 16 - i * 32,
                    y + fixed(b as f32 * self.scale) - i * 16,
                    0xfffff2 + i,
                    0,
                ]
            });
            q.textured(&arrow, false);
        }
    }
}

impl Map<'_> {
    fn objective(&self, d: &Display, s: &Input) -> Option<[f32; 2]> {
        let matches = |area: i16| area == 0 || area == d.area as i16;
        if self.layout == 18 {
            let (_, target) = self
                .data
                .training
                .iter()
                .find(|([area, event], _)| matches(*area) && i32::from(*event) == s.event)?;
            return Some(
                area::pixels(self.projection(d.area), Vec3::from_array(*target)).map(f32::trunc),
            );
        }
        let group = match self.layout {
            0..=9 => self.layout,
            17 => 10,
            19 => 11,
            20 => 12,
            _ => return None,
        };
        self.data.objectives[group]
            .get(s.hero as usize)?
            .iter()
            .find_map(|&[x, y, area, until]| {
                (matches(area) && (until == 0 || i32::from(until) > s.event))
                    .then_some([x as f32, y as f32])
            })
    }
    pub(super) fn draw(
        &self,
        q: &mut Queue,
        ram: &Memory<'_>,
        d: &Display,
        s: &Input,
    ) -> Result<()> {
        let view = View::new(d, s);
        if d.slide != 0 {
            q.blend = Blend::Translucent;
            q.select(25)?;
            q.textured(
                &Quad::rectangle(
                    [
                        view.left,
                        view.top,
                        view.left + (view.half << 5),
                        view.top + fixed(view.width as f32 * view.scale),
                    ],
                    [8, 8, 0xff8, 0xff8],
                    0xfffff0,
                    0x80808080,
                ),
                false,
            );
        }
        if let Some(tiles) = self
            .data
            .tiles
            .get(self.layout)
            .filter(|row| !row.is_empty())
        {
            let current = tiles.iter().find(|t| t.area == d.area);
            q.blend = Blend::Translucent;
            q.select(if current.is_none_or(|t| t.layer == 5) {
                26
            } else {
                27
            })?;
            if d.slide != 0 {
                if let Some(t) = current {
                    for under in tiles
                        .iter()
                        .filter(|v| v.area == t.underlay && v.area != v.underlay)
                    {
                        view.tile(q, under, true);
                    }
                }
                for t in tiles {
                    if t.area == 0 && d.area >= t.underlay {
                        view.tile(q, t, false);
                    }
                    if d.area == t.area {
                        view.tile(q, t, false);
                    }
                }
            }
        }
        if d.slide < 10 {
            return Ok(());
        }
        let project = |p| view.marker(area::pixels(self.projection(d.area), p));
        q.blend = Blend::Translucent;
        q.select(6)?;
        for player in [d.player, 1 - d.player] {
            let id = s.players[player];
            if id == 0 {
                continue;
            }
            if player != d.player
                && (d.viewport == 0
                    || crate::actors::effects::level(ram.read(id + 800)?, ram.read(id + 914)?) == 2
                    || ram.read::<u32>(id + 800)? & 0x200000 != 0)
            {
                continue;
            }
            let p = Vec3::from_array(ram.read(id + 600)?);
            view.arrow(q, project(p), ram.read(id + 1188)?, d.pulse, player);
        }
        for &id in d.markers.iter().take_while(|&&id| id != 0) {
            let p = Vec3::from_array(ram.read(id + 304)?);
            let code = ram.read::<i16>(id + 132)?;
            match self.stage {
                3 if ram.read::<f32>(s.players[0] + 600)? < 12000. && p.x < 12000. => {}
                2 | 3 | 7 | 15 | 17 | 25 if d.area != self.area(p) => continue,
                29 if s.hero == 0 && code == 10049 && s.event != 0 => continue,
                _ => {}
            }
            let (top, tint) = if code == 10013 {
                let [r, g, b] = ram
                    .read::<[f32; 3]>(id + 352)?
                    .map(|x| (x * 2.) as i32 as u32);
                (0x608, r | (g << 8) | (b << 16))
            } else {
                (0x408, 0x6c)
            };
            view.icon(
                q,
                project(p),
                8,
                top,
                0xfffff5,
                ((d.pulse * 2 + 40) << 24) | tint,
            );
        }
        if let Some([x, y]) = self.objective(d, s) {
            let w = view.width as f32;
            let point = [
                view.left + fixed(x * w / 256.),
                view.top + fixed(y * w / 256. * view.scale),
            ];
            q.select(2)?;
            view.icon(
                q,
                point,
                12,
                0x208,
                0xfffff3,
                ((d.pulse + 225) << 24) | 0xe1e1eb,
            );
        }
        Ok(())
    }
}

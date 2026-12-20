use super::*;
use crate::lighting::bank::Bank;
use tenchu_assets::darkness::ordnance::Tables;

pub(super) fn color([r, g, b, a]: Vector) -> u32 {
    u32::from_be_bytes([
        a as i32 as u8,
        r as i32 as u8,
        g as i32 as u8,
        b as i32 as u8,
    ])
}

fn mix(a: Vector, b: Vector, t: f32) -> Vector {
    std::array::from_fn(|i| a[i] * (1. - t) + b[i] * t)
}

fn corners(radius: f32, angle: f32, z: f32, tint: u32, uv: [[f32; 2]; 4]) -> [Point; 4] {
    let s = angle.sin() * radius;
    let c = angle.cos() * radius;
    let xy = [(s, c), (-c, s), (c, -s), (-s, -c)];
    std::array::from_fn(|i| Point {
        position: [xy[i].0, xy[i].1, z],
        color: tint,
        uv: uv[i],
    })
}

fn tile([x, y, w, h]: [f32; 4]) -> [[f32; 2]; 4] {
    std::array::from_fn(|i| [[x, w][i % 2] / 256., [y, h][i / 2] / 256.])
}

pub(super) fn glow(
    view: &mut View,
    point: Vector,
    radius: f32,
    angle: f32,
    tint: u32,
    smoke: bool,
) -> bool {
    let uv = if smoke {
        [0.5, 224.5, 31.5, 255.5]
    } else {
        [128.5, 128.5, 191.5, 191.5]
    };
    let points = corners(radius, angle, 0., tint, tile(uv));
    let mut center = [0., 0., 0., 1.];
    if !smoke {
        for (i, c) in center[..2].iter_mut().enumerate() {
            *c = points.iter().map(|v| v.position[i]).sum::<f32>() * 0.25;
        }
    }
    let world = view.facing(Vec3::from_slice(&point));
    let (z, rejected) = view.test_point(transform(&world, center));
    if !rejected {
        view.enqueue(
            z,
            if smoke {
                Material::Alpha(6)
            } else {
                Material::Add(2)
            },
            world,
            points,
        );
    }
    !rejected
}

pub(super) fn streak(view: &mut View, ends: [Vector; 2], colors: [Vector; 2]) {
    let [head, tail] = colors.map(|mut c| {
        c[3] = (c[3] * 2.).min(255.);
        color(c)
    });
    let uv = tile([0.5, 144.5, 31.5, 159.5]);
    // The original prepares a diamond cap but queues the vertical strip twice.
    for vertical in [false, true, true] {
        let points = std::array::from_fn(|i| {
            let [x, y, z, width] = ends[i / 2];
            let offset = width * [-0.5, 0.5][i % 2];
            if vertical {
                Vec3::new(x, -y + offset, z)
            } else {
                Vec3::new(x + offset, -y, z)
            }
        });
        let center = points.iter().copied().sum::<Vec3>() * 0.25;
        let (z, rejected) = view.test_point(center.extend(1.).to_array());
        if !rejected {
            view.world_quad(z, Material::Add(6), points, uv, [head, head, tail, tail]);
        }
    }
}

impl Spark {
    fn point(&self, age: i32, width: f32) -> Vector {
        let mut drag = 1.;
        let mut distance = 1.;
        for _ in 0..age {
            drag *= 0.97;
            distance += drag;
        }
        let mut p = Vec3::from_slice(&self.velocity) * distance + Vec3::from_slice(&self.position);
        p.y += 0.3283 * 0.5 * age as f32 * age as f32;
        p.extend(width).to_array()
    }

    fn alive(&mut self) -> bool {
        if self.progress < 1. {
            true
        } else {
            self.phase += 1;
            false
        }
    }
}

impl Firework {
    fn interpolate(&self, t: f32, tail: bool) -> Vector {
        if t <= 0. {
            self.start
        } else if t < 0.5 {
            mix(self.start, self.mid, if tail { t * 2. } else { t })
        } else if t >= 1. {
            self.end
        } else {
            mix(self.mid, self.end, (t - 0.5) * 2.)
        }
    }
    pub(super) fn light(
        &self,
        lights: &mut Bank,
        mut tint: Vector,
        strength: f32,
        radius: f32,
    ) -> Vector {
        for i in 0..3 {
            tint[i] *= 1. / 256.;
            tint[i] *= tint[3] * strength;
        }
        tint[3] = 1.;
        lights.flash(
            Vec3::from_slice(&self.position).to_array(),
            Vec3::from_slice(&tint).to_array(),
            radius,
        );
        tint
    }
    pub(super) fn burst<S>(
        &mut self,
        host: &mut Host<S>,
        sparks: &mut [Spark],
        views: &mut [View],
        selected: usize,
        advance: bool,
    ) -> bool {
        if advance {
            self.angle = wrap(self.angle + 0.02617994);
            self.size *= self.scale;
            self.alpha *= self.fade;
            self.position[1] += sparks.first().map_or(0, |s| s.age) as f32 * 0.2383;
        }

        let mut live = false;
        let mut light = [0.; 4];
        for screen in 0..views.len() {
            glow(
                &mut views[screen],
                self.position,
                self.size * 2.,
                self.angle,
                (self.alpha as u32) << 24 | 0x808080,
                false,
            );
            for s in &mut *sparks {
                if s.phase != 1 {
                    continue;
                }
                let ends = [s.point(s.age, 10.), s.point((s.age - 10).max(0), 8.)];
                light = self.interpolate(s.progress, false);
                let mut tail = self.interpolate(s.progress - s.rate * 10., true);
                tail[3] = 0.;
                host.spark_tail = ends[1];
                if advance && screen == 0 {
                    s.age += 1;
                    s.progress += s.rate;
                }
                streak(&mut views[selected], ends, [light, tail]);
                live |= s.alive();
            }
            light = self.light(&mut host.lights, light, 0.5, 2500.);
        }
        live
    }
    fn strike_color(&self, t: f32) -> u32 {
        // At both endpoints the fast copies run opposite the interior blend.
        let c = if 1. - t >= 1. {
            self.end
        } else if 1. - t <= 0. {
            self.start
        } else {
            mix(self.start, self.end, t)
        };
        color(c)
    }
    pub(super) fn impact(
        &mut self,
        tables: &Tables,
        sparks: &mut [Spark],
        view: &mut View,
        advance: bool,
    ) -> bool {
        if advance {
            self.angle = wrap(self.angle + 0.09599311);
            self.size *= self.scale;
            self.alpha *= self.fade;
            self.frame_time -= 1;
            if self.frame_time <= 0 {
                self.age += 1;
                self.frame_time = tables
                    .delays
                    .get(self.age as usize)
                    .copied()
                    .unwrap_or(100)
                    .into();
            }
        }
        let mut world = view.facing(Vec3::from_slice(&self.position));
        world[3][3] = 1.;
        let tint = (self.alpha as u32) << 24 | 0x808080;
        let quad = corners(
            self.size * 0.5,
            self.angle,
            self.size * 0.5,
            tint,
            tables.tile,
        );
        let depth = transform(&view.camera, world[3])[2];
        view.enqueue(depth, Material::Add(tables.texture), world, quad);
        let start = view.solid_header(tag::LINES_ADD, view.camera[3][2]);
        let mut lines = 0;
        let mut live = false;
        for s in sparks {
            if s.phase == 0 {
                live = true;
            }
            if s.phase != 1 {
                continue;
            }
            let [x, y, z, _] = s.position;
            let [dx, dy, dz, _] = s.velocity;
            view.words.extend([
                x.to_bits(),
                (-y).to_bits(),
                z.to_bits(),
                self.strike_color(s.progress) & 0xffffff,
                (x + dx).to_bits(),
                (-y - dy).to_bits(),
                (z + dz).to_bits(),
                self.strike_color(s.progress + s.rate),
            ]);
            lines += 1;
            if advance {
                for i in 0..3 {
                    s.position[i] += s.velocity[i];
                    s.velocity[i] *= 0.9998;
                }
                s.velocity[1] += 0.4383;
                s.progress += s.rate;
            }
            live |= s.alive();
        }
        view.words.push(lines);
        view.words[start] = (view.words.len() - start) as u32;
        live
    }
}

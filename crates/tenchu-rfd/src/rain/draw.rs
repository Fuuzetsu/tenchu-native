use super::*;
use crate::{
    effects::{Material, Point, View},
    math::{IDENTITY, Matrix, multiply, rotation, transform},
    terrain::Terrain,
};
use tenchu_assets::darkness::rain::Rain;

fn translated(p: Vec3) -> Matrix {
    let mut world = IDENTITY;
    world[3] = [p.x, -p.y, p.z, 1.];
    world
}

fn vertices(positions: [[f32; 3]; 4], uv: [[f32; 2]; 4], color: u32) -> [Point; 4] {
    std::array::from_fn(|i| Point {
        position: positions[i],
        color,
        uv: uv[i],
    })
}

fn rect(u: f32, v: f32, du: f32, dv: f32) -> [[f32; 2]; 4] {
    [[u, v], [u + du, v], [u, v + dv], [u + du, v + dv]]
}

fn center(points: [[f32; 3]; 4]) -> [f32; 4] {
    let mut p = [0.; 4];
    for q in points {
        for i in 0..3 {
            p[i] += q[i];
        }
    }
    [p[0] * 0.25, p[1] * 0.25, p[2] * 0.25, 1.]
}

pub(super) struct Fan {
    pub world: Matrix,
    pub size: f32,
    pub uv: [[f32; 2]; 4],
    pub edge: u32,
    pub color: u32,
}

impl Fan {
    pub fn draw(self, view: &mut View, ring: bool) -> bool {
        let (depth, clipped) = view.test_point(transform(&self.world, [0., 0., 0., 1.]));
        if clipped {
            return false;
        }
        let s = self.size;
        let positions = if ring {
            [[s, 5., 0.], [0., 5., s], [0., 5., -s], [-s, 5., 0.]]
        } else {
            [[-s, -s, 0.], [s, -s, 0.], [-s, s, 0.], [s, s, 0.]]
        };
        let center = Point {
            position: [0., if ring { 5. } else { 0. }, 0.],
            color: self.color,
            uv: std::array::from_fn(|i| self.uv.iter().map(|v| v[i]).sum::<f32>() / 4.),
        };
        view.fan(
            depth,
            4,
            self.world,
            center,
            vertices(positions, self.uv, self.edge),
        );
        true
    }
}

impl Storm {
    pub fn draw(
        &self,
        view: &mut View,
        area: Area,
        frames: [usize; 2],
        terrain: &Terrain,
        tables: &Rain,
    ) {
        let height = |p: Vec3| terrain.height(Vec3::new(p.x, 1., p.z), false).0;
        let limit = |n| area.limit(self.center, n);
        let streak_uv = rect(96. / 256., 96. / 256., 15. / 256., 15. / 256.);
        for &Streak { head, tail, active } in &self.streaks {
            if !active || sheltered(head) || head.y >= height(head) {
                continue;
            }
            let positions = [
                [head.x - 25., -head.y, head.z],
                [head.x + 25., -head.y, head.z],
                [tail.x - 25., -tail.y, tail.z],
                [tail.x + 25., -tail.y, tail.z],
            ];
            let (depth, clipped) = view.test_point(transform(&IDENTITY, center(positions)));
            if !clipped {
                view.enqueue(
                    depth,
                    Material::Add(4),
                    IDENTITY,
                    vertices(positions, streak_uv, 0x28808080),
                );
            }
        }
        let mist = vertices(
            [
                [-150., 0., 0.],
                [0., 150., 0.],
                [0., -150., 0.],
                [150., 0., 0.],
            ],
            rect(0.5 / 256., 192.5 / 256., 63. / 256., 63. / 256.),
            0x08606060,
        );
        for &Mist { p, active } in &self.mist[..limit(self.mist.len())] {
            if !active || covered(p) || p.y >= height(p) {
                continue;
            }
            let world = view.facing(p);
            let (depth, clipped) = view.test_point(transform(&world, [0., 0., 0., 1.]));
            if !clipped {
                view.enqueue(depth, Material::Add(4), world, mist);
            }
        }
        if self.started {
            let mid = center(tables.corners);
            for (i, leaf) in self
                .leaves
                .iter()
                .take(limit(self.leaves.len()))
                .enumerate()
            {
                if covered(leaf.p) {
                    continue;
                }
                let world = multiply(rotation(leaf.angles), translated(leaf.p));
                let c = transform(&world, mid);
                if -c[1] >= height(Vec3::from_slice(&c)) {
                    continue;
                }
                let (depth, clipped) = view.test_point(c);
                if !clipped {
                    let [a, b, c, d] =
                        rect(tables.columns[i % 2], 96.5 / 256., 15. / 256., 15. / 256.);
                    let color = (u32::from(leaf.alpha) << 24) | 0xa87030;
                    view.enqueue(
                        depth,
                        Material::Alpha(4),
                        world,
                        vertices(tables.corners, [a, c, b, d], color),
                    );
                }
            }
        }
        let [u, v] = tables.rings[frames[0]];
        let ring_uv = rect(u, v, 63.5 / 256., 63.5 / 256.);
        let spray_uv = rect(
            (frames[1] as f32 * 32. + 0.5) / 256.,
            96.5 / 256.,
            31. / 256.,
            31. / 256.,
        );
        for (ring, drops, uv) in [
            (true, &self.rings[..], ring_uv),
            (false, &self.spray[..], spray_uv),
        ] {
            for drop in &drops[..limit(drops.len())] {
                if sheltered(drop.p) {
                    // Spray ends at the first roof. Rings skip just that point.
                    if ring {
                        continue;
                    }
                    return;
                }
                Fan {
                    world: if ring {
                        translated(drop.p)
                    } else {
                        view.facing(drop.p)
                    },
                    size: drop.size,
                    uv,
                    edge: 0x282828,
                    color: (u32::from(drop.alpha / 2) << 24) | 0x505050,
                }
                .draw(view, ring);
            }
        }
    }
}

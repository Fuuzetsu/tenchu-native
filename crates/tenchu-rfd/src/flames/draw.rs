use super::{CandleCore, Glow, Layers, Particle, Task};
use crate::{
    effects::{Material, Vertex, View},
    lighting::bank::Bank,
    random::Random,
};
use glam::Vec3;

fn cell(x: f32, y: f32) -> [[f32; 2]; 4] {
    [
        [x + 0.5, y + 0.5],
        [x + 31.5, y + 0.5],
        [x + 0.5, y + 31.5],
        [x + 31.5, y + 31.5],
    ]
    .map(|p| p.map(|t| t / 256.))
}

fn campfire(view: &mut View, p: &Particle) {
    if !p.active || p.life == 0 {
        return;
    }
    let x = p.angle.cos() * p.size;
    let y = p.angle.sin() * p.size;
    let corners = [[-x, -y], [y, -x], [-y, x], [x, y]];
    let uv = cell(f32::from(p.frame) * 32., 160.);
    let vertices = std::array::from_fn(|i| {
        let [x, y] = corners[i];
        let [u, v] = uv[i];
        Vertex { x, y, u, v }
    });
    view.billboard(
        p.position,
        vertices,
        u32::from(p.alpha) << 24 | 0x803010,
        Material::Add(6),
    );
}

fn particle(view: &mut View, p: &Particle, y: f32, tint: u32, material: Material) {
    if !p.active || p.alpha == 0 {
        return;
    }
    let size = p.size;
    let uv = cell(f32::from(p.frame) * 32., y);
    // The fire strip advances in U along the vertical edge of the card.
    let vertices = std::array::from_fn(|i| {
        let [u, v] = uv[i];
        Vertex {
            x: if i & 2 == 0 { -size } else { size },
            y: if i & 1 == 0 { -size } else { size },
            u,
            v,
        }
    });
    view.billboard(
        p.position,
        vertices,
        u32::from(p.alpha) << 24 | tint,
        material,
    );
}

fn sprite(size: f32, bottom: f32, at: [f32; 2]) -> [Vertex; 4] {
    let uv = cell(at[0], at[1]);
    std::array::from_fn(|i| {
        let [u, v] = uv[i];
        Vertex {
            x: if i & 1 == 0 { -size } else { size },
            y: if i & 2 == 0 {
                bottom
            } else {
                bottom + 2. * size
            },
            u,
            v,
        }
    })
}

fn halo(
    views: &mut [View],
    p: Vec3,
    glow: Glow,
    radius: f32,
    tint: u32,
    texture: u32,
    at: [f32; 2],
) {
    if !glow.active {
        return;
    }
    let quad = sprite(radius, -radius, at);
    for view in views {
        view.billboard(
            p,
            quad,
            u32::from(glow.alpha) << 24 | tint,
            Material::Add(texture),
        );
    }
}

fn candle_core(views: &mut [View], core: CandleCore, blue: bool) {
    if !core.active {
        return;
    }
    let color = if blue { 0x202060 } else { 0x804010 };
    let r = core.size;
    // Both passes overwrite the animated cell with this fixed glow.
    let cell = [160., 96.];
    for view in views {
        if view.billboard(
            core.position,
            sprite(r, 0., cell),
            color | 0x80000000,
            Material::Add(2),
        ) {
            view.billboard(
                core.position - Vec3::Y * (r * 0.5),
                sprite(r, -r, cell),
                color | 0x40000000,
                Material::Add(2),
            );
        }
    }
}

impl Task {
    pub(super) fn draw(
        &self,
        views: &mut [View],
        positions: &[Vec3],
        ids: &[i16],
        bank: &mut Bank,
        rng: &mut Random,
    ) {
        let flags = self.flags;
        let blue = flags & 32 != 0;
        for (i, &p) in positions.iter().enumerate() {
            match &self.layers {
                Layers::Campfire(particles) => {
                    for f in particles.iter() {
                        campfire(&mut views[0], f);
                    }
                }
                Layers::Candle(sites) => {
                    let site = &sites[i];
                    if flags & 1 != 0 {
                        let color = if blue { 0x173dff } else { 0x808080 };
                        for v in &mut *views {
                            for f in &site.fire {
                                particle(v, f, 96., color, Material::Add(6));
                            }
                        }
                    }
                    if flags & 2 != 0 {
                        candle_core(views, site.core, blue);
                    }
                    if flags & 12 != 0 {
                        let color = match (flags & 2 != 0, blue) {
                            (true, true) => 0x202060,
                            (true, false) => 0x804010,
                            (false, true) => 0x12444e,
                            (false, false) => 0xbc8a4e,
                        };
                        let y = if flags & 4 != 0 { 96. } else { 64. };
                        halo(views, p, site.glow, 24., color, 2, [160., y]);
                    }
                    if flags & 16 != 0 {
                        let color = if blue { 0x3c4442 } else { 0x101010 };
                        for v in &mut *views {
                            for s in &site.smoke {
                                particle(v, s, 0., color, Material::Alpha(6));
                            }
                        }
                    }
                }
                Layers::Torch(sites) => {
                    let site = &sites[i];
                    if flags & 1 != 0 {
                        if flags & 0x100 != 0
                            && let Some(&id) = ids.get(i)
                            && id != 0
                        {
                            bank.torch(id as usize, site.fire[0].alpha);
                        }
                        for v in &mut *views {
                            for f in &site.fire {
                                particle(v, f, 96., 0xc0a080, Material::Add(6));
                            }
                        }
                        for v in &mut *views {
                            for f in &site.core {
                                if f.active {
                                    v.diamond(
                                        f.position,
                                        f.size,
                                        u32::from(f.alpha) << 24 | 0xffffff,
                                        rng,
                                    );
                                }
                            }
                        }
                    }
                    if flags & 4 != 0 {
                        halo(views, p, site.glow, 50., 0x6c3a14, 2, [160., 96.]);
                    }
                    if flags & 16 != 0 {
                        for v in &mut *views {
                            for s in &site.smoke {
                                particle(v, s, 0., 0x363028, Material::Alpha(6));
                            }
                        }
                    }
                }
                Layers::Lantern(sites) => {
                    let site = &sites[i];
                    let (glow, tint) = if flags & 64 != 0 {
                        (0x806c58, 0x606020)
                    } else if blue {
                        (0x766c80, 0x202060)
                    } else {
                        (0x804e3a, 0x606060)
                    };
                    if flags & 4 != 0 {
                        halo(views, p, site.glow, 80., glow, 6, [224., 64.]);
                    }
                    if flags & 16 != 0 {
                        for v in &mut *views {
                            for m in &site.motes {
                                particle(v, &m.particle, 0., tint, Material::Alpha(6));
                            }
                        }
                    }
                }
            }
        }
    }
}

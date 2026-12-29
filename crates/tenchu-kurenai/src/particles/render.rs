//! Projected effect primitives use the original 12.4 pixel grid and inverse depth.
use crate::{projection::Projection, world::World};
use glam::{Vec3, Vec4};

mod animation;
pub(super) use animation::attached_visible;
mod arrow;
mod burning;
mod cloth;
pub use cloth::cloth;
mod explosion;
mod fireworks;
mod framebuffer;
pub(super) use framebuffer::warp;
mod items;
pub(crate) mod menu;
mod spline;
mod thunder;
mod weapons;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Frame {
    pub(super) origin: Vec3,
    pub(super) samples: Vec<super::Particle>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texture {
    Page(usize),
    Slot(i32),
    /// Current 512x224 frame. Read before each sprite.
    Framebuffer,
    /// The first visible grid cell copies the frame into a 256x224 surface.
    Distortion {
        capture: bool,
    },
    Solid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Copy,
    Alpha,
    Add,
    Subtract,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// GS pixel coordinates, projected Z and Q. FST primitives set Q to one.
    pub position: Vec4,
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Primitive {
    Line([Vertex; 2]),
    Triangle([Vertex; 3]),
    Quad([Vertex; 4]),
}

struct Draw<'a> {
    view: Projection,
    emit: &'a mut dyn FnMut(Texture, Blend, Primitive),
}

fn fixed(value: f32) -> f32 {
    (value * 16.) as i32 as f32 / 16.
}

fn quantize(p: Vec4) -> Vec4 {
    Vec4::new(fixed(p.x), fixed(p.y), p.z.trunc(), p.w)
}

pub(crate) fn quad(
    positions: [Vec4; 4],
    uv: [f32; 2],
    extent: [f32; 2],
    color: [u8; 4],
) -> Primitive {
    Primitive::Quad(vertices(positions, uv, extent, color))
}

fn vertices(positions: [Vec4; 4], uv: [f32; 2], extent: [f32; 2], color: [u8; 4]) -> [Vertex; 4] {
    std::array::from_fn(|i| Vertex {
        position: positions[i],
        uv: [
            uv[0] + if i & 1 == 0 { 0. } else { extent[0] },
            uv[1] + if i < 2 { 0. } else { extent[1] },
        ],
        color,
    })
}

impl Draw<'_> {
    fn project(&self, p: Vec3) -> Option<Vec4> {
        self.view.project(p).map(quantize)
    }

    /// RPSCA1 also produces screen coordinates for clipped strip vertices.
    fn projected(&self, p: Vec3) -> Option<(Vec4, bool)> {
        self.view
            .project_visible(p)
            .map(|(p, visible)| (quantize(p), visible))
    }
}

/// Build the draw requests without advancing the associated tasks.
pub fn draw(
    world: &World,
    view: Projection,
    viewer: Vec3,
    emit: impl FnMut(Texture, Blend, Primitive),
) {
    draw_for(world, view, viewer, 0, emit);
}

/// The local display can be camera 1 without a split in network play.
pub fn draw_for(
    world: &World,
    view: Projection,
    viewer: Vec3,
    camera: usize,
    emit: impl FnMut(Texture, Blend, Primitive),
) {
    draw_with_precipitation(world, view, viewer, camera, true, emit);
}

/// An optional weather renderer can replace CreateEffect's rain, ground
/// splashes, bone droplets and lightning. Leaves, mist and script effects
/// still draw. All original tasks keep advancing regardless of this choice.
pub fn draw_with_precipitation(
    world: &World,
    view: Projection,
    viewer: Vec3,
    camera: usize,
    precipitation: bool,
    mut emit: impl FnMut(Texture, Blend, Primitive),
) {
    let mut draw = Draw {
        view,
        emit: &mut emit,
    };
    draw.weapons(world);
    for (kind, origin, samples) in world
        .mission
        .particles
        .stage
        .frames(&world.display.environment, world.mission.game.paused)
    {
        draw.samples(world, kind, origin, samples);
    }
    for priority in [20000, 22000, 23000, 23001] {
        if priority == 22000 {
            draw.items(world, viewer);
            continue;
        }
        for task in world
            .mission
            .particles
            .tasks
            .iter()
            .rev()
            .filter(|t| t.priority() == priority)
        {
            match task {
                super::Task::Animation(a) => draw.animation(world, a),
                super::Task::Arrow(a) => draw.arrow(a),
                super::Task::Explosion(a) => draw.explosion(a),
                super::Task::Burning(b) => draw.burning(world, b),
                super::Task::Firework(f) => draw.firework(f, world.mission.game.paused),
            }
        }
        if priority == 23000 {
            let weather = &world.mission.particles.stage.weather;
            let split = world
                .partner
                .as_deref()
                .is_some_and(|p| p.separate_view(&world.mission));
            let second = camera == 1 && split;
            let frames = |player| weather.frames(world.mission.game.paused, player);
            // Bone splashes travel with their actor. Both cameras can see
            // them, but only one camera-relative field belongs in each view.
            if precipitation && split {
                for (kind, origin, samples) in frames(!second).filter(|f| f.0 == 268) {
                    draw.samples(world, kind, origin, samples);
                }
            }
            for (kind, origin, samples) in frames(second) {
                if !precipitation && matches!(kind, 143..=145 | 253 | 268) {
                    continue;
                }
                draw.samples(world, kind, origin, samples);
            }
        }
    }
}

//! Projected effect primitives use the original 12.4 pixel grid and inverse depth.
use crate::{
    projection::Projection,
    world::{SkinActor, World},
};
use glam::{Vec3, Vec4};

mod animation;
pub(super) use animation::attached_visible;
mod arrow;
mod burning;
mod cloth;
pub use cloth::cloth;
mod stain;
pub use stain::{Stain, spray_segments, stains};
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

/// Project a world-space effect vertex onto the same GS grid as a particle.
pub fn project(view: Projection, p: Vec3) -> Option<Vec4> {
    view.project(p).map(quantize)
}

impl Draw<'_> {
    fn project(&self, p: Vec3) -> Option<Vec4> {
        project(self.view, p)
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
    draw_layers(
        world,
        view,
        viewer,
        Room {
            camera,
            ..Default::default()
        },
        LayerOptions {
            precipitation,
            pool_scale: 1.,
            player_pools: true,
            replaced_ropes: &[],
        },
        |_, texture, blend, primitive| emit(texture, blend, primitive),
    );
}

impl super::Animation {
    fn player_pool(&self, world: &World) -> bool {
        self.kind == 281
            && self.owner.is_some_and(|id| {
                id == world.player.actor.id
                    || world
                        .partner
                        .as_ref()
                        .is_some_and(|p| id == p.player.actor.id)
            })
    }

    fn draw_age(&self, world: &World) -> Option<(Vec3, u32)> {
        if self.frame.samples.is_empty() {
            return None;
        }
        let elapsed = world.data.effects[usize::from(self.kind)].duration[1] - self.frames - 1;
        Some((self.frame.origin, u32::try_from(elapsed).ok()?))
    }
}

/// First water layer from ground requests 139–143 and 150. The shorter
/// spray and ring layers are companions, not additional contacts.
pub fn splashes(world: &World) -> impl Iterator<Item = (Vec3, u32, u16)> + '_ {
    world.mission.particles.tasks.iter().filter_map(|task| {
        let super::Task::Animation(a) = task else {
            return None;
        };
        if !matches!(a.kind, 38..=40 | 201 | 279) {
            return None;
        }
        let (position, age) = a.draw_age(world)?;
        Some((position, age, a.kind))
    })
}

/// The lead task on the setup field of a hit or death spray. A delayed
/// particle can reset the duration during playback, so draw_age alone
/// would register the same wound again.
pub fn blood_contacts(world: &World) -> impl Iterator<Item = (usize, Vec3, Option<f32>)> + '_ {
    world.mission.particles.tasks.iter().filter_map(|task| {
        let super::Task::Animation(a) = task else {
            return None;
        };
        let yaw = match a.kind {
            2 => Some(a.direction.y),
            6 => None,
            _ => return None,
        };
        matches!(a.phase, super::Phase::Set).then_some((a.owner?, a.position, yaw))
    })
}

/// CreateHitEffect 61/62 starts both 18 (flash) and 19 (trails).
/// Sample the longer task once per contact, in fields since its first draw.
pub fn weapon_impacts(world: &World) -> impl Iterator<Item = (Vec3, u32)> + '_ {
    world.mission.particles.tasks.iter().filter_map(|task| {
        let super::Task::Animation(a) = task else {
            return None;
        };
        if a.kind != 19 {
            return None;
        }
        a.draw_age(world)
    })
}

/// One long smoke task accompanies each muzzle flash. Watch 155 only
/// for a gun impact. The explosive decoy also uses 155, without a base.
pub fn gunfire(world: &World) -> impl Iterator<Item = (Vec3, Option<Vec3>, u32)> + '_ {
    world.mission.particles.tasks.iter().filter_map(|task| {
        let super::Task::Animation(a) = task else {
            return None;
        };
        let direction = match a.kind {
            151 | 159 => Some(a.direction.normalize_or_zero()),
            155 if a.owner.is_some() => None,
            _ => return None,
        };
        // Smoke waits ten callbacks and begins drawing on the tenth.
        // The gun flash fires on the first callback, beside 150/158.
        let (origin, age) = if direction.is_some() {
            let lead = super::Animation::MUZZLE_SMOKE_DELAY - 1;
            if a.delay != 0 {
                (a.position, u32::from(lead.checked_sub(a.delay)?))
            } else {
                let (p, elapsed) = a.draw_age(world)?;
                (p, elapsed + u32::from(lead))
            }
        } else {
            a.draw_age(world)?
        };
        (age < 32).then_some((origin, direction, age))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Other,
    Torch,
    BloodSpray,
    BloodMark,
    BloodPool,
}

impl Layer {
    fn of(task: &super::Task) -> Self {
        let super::Task::Animation(a) = task else {
            return Self::Other;
        };
        // CreateHitEffect 54, CreateKillBlood 55 and cutscene calls 202/203.
        match a.kind {
            2 | 3 | 6..=8 | 13 | 14 | 20 | 23 | 105 | 294 => Self::BloodSpray,
            126 => Self::BloodMark,
            281 => Self::BloodPool,
            _ => Self::Other,
        }
    }
}

fn in_layer(
    view: Projection,
    layer: Layer,
    emit: &mut impl FnMut(Layer, Texture, Blend, Primitive),
    draw: impl FnOnce(&mut Draw<'_>),
) {
    draw(&mut Draw {
        view,
        emit: &mut |texture, blend, primitive| emit(layer, texture, blend, primitive),
    });
}

/// Shared model and effect selection for one gameplay camera. The host
/// may identify an occluded hero from the actual opaque scenery batches.
#[derive(Default, Clone, Copy)]
pub struct Room {
    pub camera: usize,
    pub preview: bool,
    pub occluded: Option<SkinActor>,
}

impl Room {
    pub fn includes(self, world: &World, actor: SkinActor) -> bool {
        self.preview || (self.occluded != Some(actor) && world.skin_in_room(actor, self.camera))
    }

    /// GroundEffect leaves the spray at the contact after the foot
    /// moves away. Only exclude a contact after confirming the body is
    /// behind missing scenery and the point is in the other area alone.
    pub fn splash_visible(self, world: &World, origin: Vec3) -> bool {
        if self.preview || self.occluded.is_none() {
            return true;
        }
        let g = &world.mission.game;
        let areas = world
            .streaming
            .layout
            .visibility(
                &world.stage,
                origin.into(),
                g.cutscene_status,
                g.judgment,
                0,
            )
            .areas;
        let views = world.objects.areas;
        areas & views[self.camera] != 0 || areas & views[1 - self.camera] == 0
    }

    fn owner(self, world: &World, id: usize) -> bool {
        let actor = if id == world.player.actor.id {
            SkinActor::Player
        } else if id == crate::coop::PARTNER {
            SkinActor::Partner
        } else if world
            .roster
            .semimaru
            .as_deref()
            .is_some_and(|s| s.unit.actor.id == id)
        {
            SkinActor::Semimaru
        } else if let Some(slot) = id
            .checked_sub(0x100)
            .filter(|&s| s < world.roster.slot_count())
        {
            SkinActor::Enemy(slot)
        } else {
            return true;
        };
        self.includes(world, actor)
    }
}

pub struct LayerOptions<'a> {
    pub precipitation: bool,
    pub pool_scale: f32,
    pub player_pools: bool,
    /// Item IDs for which the renderer has already built a 3D rope.
    pub replaced_ropes: &'a [usize],
}

/// Retain the task layer across projection, including the splines and
/// subtractive passes that share their sprite page with other effects.
pub fn draw_layers(
    world: &World,
    view: Projection,
    viewer: Vec3,
    room: Room,
    LayerOptions {
        precipitation,
        pool_scale,
        player_pools,
        replaced_ropes,
    }: LayerOptions<'_>,
    mut emit: impl FnMut(Layer, Texture, Blend, Primitive),
) {
    in_layer(view, Layer::Other, &mut emit, |draw| {
        draw.weapons(world, room)
    });
    for (kind, origin, samples) in room.stage_frames(world) {
        let layer = if matches!(kind, 1 | 194 | 198) {
            Layer::Torch
        } else {
            Layer::Other
        };
        in_layer(view, layer, &mut emit, |draw| {
            draw.samples(world, kind, origin, samples)
        });
    }
    for priority in [20000, 22000, 23000, 23001] {
        if priority == 22000 {
            in_layer(view, Layer::Other, &mut emit, |draw| {
                draw.items(world, viewer, room, replaced_ropes)
            });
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
            in_layer(view, Layer::of(task), &mut emit, |draw| match task {
                super::Task::Animation(a) => {
                    // A ground mark, projectile or spray can outlive the
                    // actor and reach a different room. Only gate effects
                    // that still follow a particular body.
                    if super::status::tracked(a.kind)
                        && a.owner.is_some_and(|id| !room.owner(world, id))
                    {
                        return;
                    }
                    if player_pools || !a.player_pool(world) {
                        draw.animation(world, a, room, pool_scale);
                    }
                }
                super::Task::Arrow(a) => draw.arrow(a),
                super::Task::Explosion(a) => draw.explosion(a),
                super::Task::Burning(b) => {
                    if room.owner(world, b.owner) {
                        draw.burning(world, b);
                    }
                }
                super::Task::Firework(f) => draw.firework(f, world.mission.game.paused),
            });
        }
        if priority == 23000 {
            in_layer(view, Layer::Other, &mut emit, |draw| {
                let weather = &world.mission.particles.stage.weather;
                let split = world
                    .partner
                    .as_deref()
                    .is_some_and(|p| p.separate_view(&world.mission));
                let second = room.camera == 1 && split;
                let other = if second {
                    SkinActor::Player
                } else {
                    SkinActor::Partner
                };
                let frames = |player| weather.frames(world.mission.game.paused, player);
                // Bone splashes travel with their actor. Both cameras can see
                // them, but only one camera-relative field belongs in each view.
                if precipitation && split && room.includes(world, other) {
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
            });
        }
    }
}

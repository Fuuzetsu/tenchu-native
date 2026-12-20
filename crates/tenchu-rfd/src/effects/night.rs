//! Flying sprites tethered to stage sites. Motion and drawing have
//! separate distance checks, and wing jitter consumes RNG on redraw too.
pub(crate) mod group;
pub(crate) mod lights;
use super::{Material, Point, Vertex, View, story::Scene, tag};
use crate::{
    host::{Host, Memory, op},
    math::{self, wrap},
    random::Random,
    tasks::{Spec, Tasks, callback},
    terrain::{Activity, normalize},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{
    Result,
    darkness::night::{Tables, Wings},
};

type Vector = [f32; 4];

#[derive(Clone, Copy)]
pub(crate) enum Flock {
    Moths,
    Fireflies,
    Bats,
    Mosquitoes,
}

impl Flock {
    fn sites(self, tables: &Tables) -> (&[Vector], &[u8]) {
        match self {
            Self::Moths => (&tables.moths.targets, &tables.moths.counts),
            Self::Bats => (&tables.bats.targets, &tables.bats.counts),
            Self::Mosquitoes => (&tables.mosquitoes.targets, &tables.mosquitoes.counts),
            Self::Fireflies => (&tables.fireflies.targets, &tables.fireflies.counts),
        }
    }

    fn label(self) -> [u8; 4] {
        match self {
            Self::Moths => *b"Moth",
            Self::Bats => *b"Bat\0",
            Self::Mosquitoes => *b"Mosq",
            Self::Fireflies => *b"frfl",
        }
    }
}

fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    size: u32,
    update: u32,
    draw: u32,
) -> Result<u32> {
    host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            priority: 23000,
            group: 17,
            size,
            callback: callback(update),
            alternate: callback(draw),
        },
    )
}

pub(crate) fn flock<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    kind: Flock,
    stage: u32,
) -> Result<()> {
    let range = if matches!(kind, Flock::Fireflies) {
        match stage {
            4 => 0..4,
            12 | 22 => 4..6,
            _ => return Ok(()),
        }
    } else {
        0..kind.sites(&host.files.night).0.len()
    };
    for i in range {
        let (sites, counts) = kind.sites(&host.files.night);
        let (pos, count) = (sites[i], counts[i]);
        for _ in 0..count {
            let id = schedule(host, ram, kind.label(), 96, op::StepFlock, op::DrawFlock)?;
            ram.write(id + 32, &[kind as u8, i as u8])?;
        }
        if matches!(kind, Flock::Fireflies) {
            let id = schedule(host, ram, *b"hota", 48, op::StepGlow, op::DrawGlow)?;
            ram.write(id + 32, bytes_of(&pos))?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Orbit {
    center: Vector,
    position: Vector,
    angle: f32,
    turn: f32,
    rise: f32,
    radius: f32,
    extra: f32,
    frame: i16,
    scatter: i16,
    phase: i16,
    stop: i16,
}

struct Player {
    position: Vec3,
    disturb: bool,
}

impl Player {
    fn sample<S>(host: &Host<S>, ram: &Memory<'_>) -> Result<Self> {
        let actor = ram.read::<u32>(host.layout.players)?;
        let mut position = Vec3::from_array(ram.read(actor + 600)?);
        position.y -= 100.;
        Ok(Self {
            position,
            disturb: ram.read::<u32>(actor + 800)? & 0x100 != 0,
        })
    }
}

impl Orbit {
    fn advance(
        &mut self,
        target: Vec3,
        rng: &mut Random,
        player: &Player,
        limits: Option<(f32, f32)>,
    ) {
        let (lo, hi, scale, distance, duration) = if let Some((inner, outer)) = limits {
            (
                inner,
                outer,
                90. / outer,
                outer * 1.25,
                (outer * 1.15) as i16,
            )
        } else {
            (40., 90., 1., 120., 110)
        };
        let center = Vec3::from_slice(&self.center);
        let center = center + normalize(target - center) * (5. * scale);
        self.center[..3].copy_from_slice(&center.to_array());
        self.radius = (self.radius + (rng.unit() - 0.5 * scale)).clamp(lo, hi);
        if self.scatter == 0 {
            if player.disturb && player.position.distance(target) < distance {
                self.scatter = duration;
            }
        } else {
            if self.scatter > 100 {
                self.extra += rng.unit() * (5. * scale) + 10.;
            } else {
                self.extra -= rng.unit() + scale;
            }
            self.extra = self.extra.max(0.);
            self.scatter -= 1;
        }
        self.turn += (rng.unit() - 0.5) * (0.02 * scale);
        if self.turn > 0.1 * scale {
            self.turn -= 0.01 * scale;
        }
        if self.turn < -0.1 * scale {
            self.turn += 0.01 * scale;
        }
        self.angle = wrap(self.angle + self.turn);
        self.position[0] = center.x + (self.radius + self.extra) * self.angle.cos();
        self.position[2] = center.z + (self.radius + self.extra) * self.angle.sin();
        self.rise += rng.unit() - 0.5 * scale;
        if self.position[1] > target.y + 20. * scale {
            self.rise = -0.5 * scale;
        } else if self.position[1] < target.y - 40. * scale {
            self.rise = 0.5 * scale;
        }
        self.position[1] += self.rise;
    }

    fn wings(&self, view: &mut View, rng: &mut Random, wings: &Wings, color: u32, texture: u32) {
        let angle = wrap(if self.turn > 0. {
            -self.angle
        } else {
            -self.angle + PI
        });
        let [x, y, z, _] = self.position;
        let mut world = math::IDENTITY;
        world[3] = [x, -y, z, 1.];
        let world = math::multiply(math::rotation_y(angle), world);
        let mut center = Vec3::ZERO;
        let points = std::array::from_fn(|i| {
            let mut p = Vec3::from_slice(&wings.vertices[(self.frame as usize / 3) * 4 + i]);
            let jitter = (rng.unit() - 0.2) * 2.;
            match i {
                0 => p.x -= jitter,
                1 => p.y += jitter,
                2 => p.y -= jitter,
                _ => p.x += jitter,
            }
            center += p;
            Point {
                position: p.to_array(),
                color,
                uv: wings.uv[i],
            }
        });
        let (depth, outside) = view.test_point(math::transform(
            &world,
            (center * 0.25).extend(1.).to_array(),
        ));
        if !outside {
            view.enqueue(depth, Material::Alpha(texture), world, points);
        }
    }

    fn draw(&self, kind: Flock, view: &mut View, rng: &mut Random, tables: &Tables) {
        match kind {
            Flock::Moths => self.wings(view, rng, &tables.moth, 0x80606060, 1),
            Flock::Bats => self.wings(view, rng, &tables.bat, 0xc0141414, 4),
            Flock::Fireflies => {
                let mut vertices = Vertex::square(10., [0.; 4]);
                for (v, [u, t]) in vertices.iter_mut().zip(tables.firefly) {
                    v.u = u;
                    v.v = t;
                }
                let color = ((self.frame as u32 * 40) << 24) | 0x324b9b;
                view.billboard(
                    Vec3::from_slice(&self.position),
                    vertices,
                    color,
                    Material::Add(4),
                );
            }
            Flock::Mosquitoes => {
                let [x, y, z, _] = self.position;
                let mut world = math::IDENTITY;
                world[3] = [x, -y, z, 1.];
                let (depth, outside) = view.test_point(world[3]);
                if outside {
                    return;
                }
                let start = view.begin(tag::POINTS, depth);
                view.words.extend([0x42, 16]);
                view.words
                    .extend(world.into_iter().flatten().map(f32::to_bits));
                view.words.extend([0, 0, 0, 0xc0404040, 1]);
                view.words[start] = (view.words.len() - start) as u32;
            }
        }
    }
}

fn sprite<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let [kind, index] = ram.read::<[u8; 2]>(id + 32)?;
    let kind = match kind {
        0 => Flock::Moths,
        1 => Flock::Fireflies,
        2 => Flock::Bats,
        3 => Flock::Mosquitoes,
        _ => return Err("Invalid RFD flying sprite".into()),
    };
    let mut bug = ram.read::<Orbit>(id + 36)?;
    if advance && (scene.end || bug.stop != 0) {
        return Tasks::destroy(ram, id);
    }
    let target = *kind
        .sites(&host.files.night)
        .0
        .get(usize::from(index))
        .ok_or("Invalid RFD flying site")?;
    let p = Vec3::from_slice(&target);
    let firefly = matches!(kind, Flock::Fireflies);
    let eye = Vec3::from_slice(&scene.frame.eye(ram, 0)?);
    if !Activity::sample(host, ram)?.visible(p, &host.terrain, &host.files.regions)
        || !firefly && p.distance(eye) >= 2000.
    {
        return Ok(());
    }
    if advance {
        if bug.phase == 0 {
            bug.center = target;
            bug.radius = if firefly { 20. } else { 70. };
            bug.position = [bug.radius, p.y, 0., 1.];
            bug.phase = 1;
            return ram.write(id + 36, bytes_of(&bug));
        }
        let player = Player::sample(host, ram)?;
        bug.advance(p, &mut host.rng, &player, None);
        bug.frame = (bug.frame + 1) % if firefly { 11 } else { 6 };
        ram.write(id + 36, bytes_of(&bug))?;
        if matches!(kind, Flock::Bats | Flock::Mosquitoes)
            && Vec3::from_slice(&bug.position).distance(eye) >= 2000.
        {
            return Ok(());
        }
    }
    if bug.phase != 0 {
        scene.frame.draw_views(ram, |view| {
            bug.draw(kind, view, &mut host.rng, &host.files.night)
        })?;
    }
    Ok(())
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    match service {
        op::StepFlock | op::DrawFlock => sprite(host, ram, id, scene, service == op::StepFlock),
        op::StepGlow | op::DrawGlow => {
            if scene.end && service == op::StepGlow {
                return Tasks::destroy(ram, id);
            }
            let center = Vec3::from_array(ram.read(id + 32)?);
            if Activity::sample(host, ram)?.visible(center, &host.terrain, &host.files.regions) {
                let mut vertices = Vertex::square(60., [0.; 4]);
                for (i, v) in vertices.iter_mut().enumerate() {
                    v.u = [64.5, 95.5][i / 2] / 256.;
                    v.v = [0.5, 31.5][i % 2] / 256.;
                }
                scene.frame.draw_views(ram, |v| {
                    v.billboard(center, vertices, 0x404a6070, Material::Add(4));
                })?;
            }
            Ok(())
        }
        op::StepFireflyGroup | op::DrawFireflyGroup => {
            group::step(host, ram, id, scene, service == op::StepFireflyGroup)
        }
        op::StepLampGlow => lights::lamps(host, ram, id, scene),
        op::StepBeams | op::DrawBeams => {
            lights::step(host, ram, id, scene, service == op::StepBeams)
        }
        _ => unreachable!(),
    }
}

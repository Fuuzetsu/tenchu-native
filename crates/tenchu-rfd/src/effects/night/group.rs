//! The stage 30 groups seed multiple fireflies before advancing any.
//! Each individual switches brightness after drawing the peak frame.
use super::{
    Host, Material, Memory, Orbit, Player, Random, Scene, Tasks, Vec3, Vector, Vertex, View,
    normalize, op, schedule,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Firefly {
    unused: [u32; 8],
    group: u32,
    start: Vector,
    target: Vector,
    orbit: Orbit,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Group {
    center: Vector,
    phase: i32,
    active: i32,
    color: i32,
    rate: f32,
    inner: f32,
    outer: f32,
    flies: [Firefly; 10],
}

impl Firefly {
    fn draw(&self, view: &mut View, color: i32) {
        if self.orbit.phase == 0 {
            return;
        }
        let rgb = match color.cmp(&0) {
            std::cmp::Ordering::Less => 0x324b9b,
            std::cmp::Ordering::Greater => 0x9b4b64,
            std::cmp::Ordering::Equal => 0x9b9b32,
        };
        let color = ((self.orbit.frame as u32 * 2) << 24) | rgb;
        let quad = Vertex::square(8., [128.5, 128.5, 255.5, 255.5].map(|n| n / 256.));
        view.billboard(
            Vec3::from_slice(&self.orbit.position),
            quad,
            color,
            Material::Add(4),
        );
    }
    fn spawn(&mut self, center: Vec3, inner: f32, outer: f32, rng: &mut Random) {
        let radius = rng.unit() * outer;
        let direction = normalize(Vec3::from_slice(&crate::effects::scatter(rng, 2.)));
        let start = direction * radius + center;
        self.start[..3].copy_from_slice(&start.to_array());
        self.target = self.start;
        let angle = rng.unit() * 2. * std::f32::consts::PI;
        let orbit = rng.unit() * outer;
        self.orbit = Orbit {
            center: self.start,
            angle,
            radius: orbit,
            position: [
                start.x + angle.cos() * orbit,
                start.y,
                start.z + angle.sin() * orbit,
                1.,
            ],
            phase: if radius < inner { 3 } else { 1 },
            ..Orbit::zeroed()
        };
    }
}

impl Group {
    fn add(&mut self, task: u32) {
        if let Some(fly) = self.flies.iter_mut().find(|b| b.group == 0) {
            fly.group = task;
            fly.orbit.phase = 0;
            fly.orbit.stop = 0;
        }
    }

    fn advance(&mut self, task: u32, rng: &mut Random, player: &Player, view: &mut View) {
        if self.phase == 0 {
            for _ in 0..rng.below(10) {
                self.add(task);
            }
            self.phase = 1;
        } else if self.active < 10 && rng.unit() < self.rate {
            self.add(task);
        }
        for fly in &mut self.flies {
            if fly.group == 0 {
                continue;
            }
            if fly.orbit.stop != 0 {
                fly.group = 0;
                self.active -= 1;
                continue;
            }
            if fly.orbit.phase == 0 {
                fly.spawn(Vec3::from_slice(&self.center), self.inner, self.outer, rng);
                self.active += 1;
                continue;
            }
            if fly.orbit.phase <= 2 {
                fly.orbit.advance(
                    Vec3::from_slice(&fly.target),
                    rng,
                    player,
                    Some((self.inner, self.outer)),
                );
            }
            let rising = matches!(fly.orbit.phase, 1 | 3);
            if rising {
                fly.orbit.frame += 1;
            } else {
                fly.orbit.frame -= 1;
                if fly.orbit.frame < 0 {
                    fly.orbit.frame = 0;
                    fly.orbit.stop = 1;
                }
            }
            fly.draw(view, self.color);
            if rising && fly.orbit.frame >= 30 {
                fly.orbit.frame = 90;
                fly.orbit.phase += 1;
            }
        }
    }
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    for i in 0..host.files.night.clouds.len() {
        let id = schedule(
            host,
            ram,
            *b"FF2_",
            32 + size_of::<Group>() as u32,
            op::StepFireflyGroup,
            op::DrawFireflyGroup,
        )?;
        let site = &host.files.night.clouds[i];
        let [x, y, z, tint] = site.center;
        let group = Group {
            center: [x, y, z, 1.],
            color: tint as i32,
            rate: site.rate,
            inner: site.inner,
            outer: site.outer,
            ..Group::zeroed()
        };
        ram.write(id + 32, bytes_of(&group))?;
    }
    Ok(())
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    if advance && scene.end {
        return Tasks::destroy(ram, task);
    }
    let mut group = ram.read::<Group>(task + 32)?;
    let mut view = scene.frame.view(ram, 0)?;
    if advance {
        let player = Player::sample(host, ram)?;
        group.advance(task, &mut host.rng, &player, &mut view);
        ram.write(task + 32, bytes_of(&group))?;
    } else {
        for fly in &group.flies {
            if fly.group != 0 {
                fly.draw(&mut view, group.color);
            }
        }
    }
    scene.frame.append(ram, &view)
}

use super::{
    Frame, Host, Material, Memory, Mote, Random, Result, Spec, Tasks, Vec3, Vertex, View, fall, op,
    paper, sphere, wrap,
};
use crate::terrain::normalize;
use std::f32::consts::{PI, TAU};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Seal {
    callbacks: u32,
    source: u32,
    mode: i16,
    phase: u8,
    delay: u8,
    life: u8,
    visible: bool,
    point: Vec3,
    previous: Vec3,
    direction: Vec3,
    corners: [Vec3; 4],
    sphere: Option<u32>,
    smoke: [Mote; 32],
    ring: Option<Box<Ring>>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Ring {
    radius: f32,
    sheets: [Sheet; 5],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Sheet {
    angle: f32,
    corners: [Vec3; 4],
    smoke: [Mote; 32],
}

fn emit(
    motes: &mut [Mote; 32],
    rng: &mut Random,
    corners: [Vec3; 4],
    velocity: Vec3,
    restart: bool,
) {
    for mote in motes {
        if !mote.active {
            mote.point = corners[0] + (corners[1] - corners[0]) * rng.unit();
            mote.point += (corners[2] - corners[0]) * rng.unit();
            mote.point += Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * 6.));
            mote.velocity = Vec3::new(0., 0.4, 0.) + velocity;
            mote.start(rng, 12., 8.);
        } else {
            mote.move_smoke(false, restart);
        }
    }
}

impl Ring {
    fn new() -> Box<Self> {
        let mut ring = Box::<Self>::default();
        for (i, sheet) in ring.sheets.iter_mut().enumerate() {
            sheet.angle = wrap(i as f32 / 5. * TAU + PI);
        }
        ring
    }

    fn tick(
        &mut self,
        rng: &mut Random,
        direction: Vec3,
        corners: [Vec3; 4],
        expanding: bool,
        rotate: bool,
    ) {
        self.radius = if expanding {
            (self.radius + 5.).min(50.)
        } else {
            (self.radius - 1.).max(0.)
        };
        for sheet in &mut self.sheets {
            if rotate {
                sheet.angle = wrap(sheet.angle + 0.05);
            }
            let side = sheet.angle.sin() * self.radius;
            let offset = Vec3::new(
                side * direction.z,
                sheet.angle.cos() * self.radius,
                side * -direction.x,
            );
            sheet.corners = corners.map(|c| offset + c);
            emit(&mut sheet.smoke, rng, sheet.corners, Vec3::ZERO, true);
        }
    }

    fn draw(&self, view: &mut View) {
        for sheet in &self.sheets {
            paper(view, sheet.corners, (self.radius * 2.) as u8);
        }
        for sheet in &self.sheets {
            for (i, mote) in sheet.smoke.iter().enumerate() {
                mote.draw(view, if i < 16 { 0 } else { 0x401010 });
            }
        }
    }
}

impl Seal {
    fn place(&mut self, ram: &Memory<'_>) -> Result<()> {
        if self.phase <= 1 {
            self.point = Vec3::from_array(ram.read(self.source)?);
        }
        let delta = self.point - self.previous;
        if self.delay == 0 && delta.length_squared() > 1. {
            self.direction = normalize(delta);
        }
        if self.phase <= 1 {
            let across = normalize(Vec3::new(self.direction.z, 0., -self.direction.x)) * 5.;
            let axis = if self.phase == 0 {
                Vec3::Y * 15.
            } else {
                self.direction * 15.
            };
            self.corners = [
                self.point - axis - across,
                self.point - axis + across,
                self.point + axis - across,
                self.point + axis + across,
            ];
            if self.phase == 0 {
                if self.delay != 0 {
                    self.delay -= 1;
                } else {
                    self.phase = 1;
                }
                self.visible = true;
            }
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        paper(view, self.corners, 128);
        let tint = match self.mode {
            0 => 0x101060,
            1 => 0x401010,
            _ => 0x104010,
        };
        let uv = [224.5, 64.5, 255.5, 95.5].map(|u| u / 256.);
        view.billboard(
            self.point,
            Vertex::square(20., uv),
            0x30000000 | tint,
            Material::Add(6),
        );
        if let Some(ring) = &self.ring {
            ring.draw(view);
        }
        let smoke = if self.mode == 0 { 0x101040 } else { tint };
        for (i, mote) in self.smoke.iter().enumerate() {
            mote.draw(view, if i < 16 { 0 } else { smoke });
        }
    }
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    callbacks: u32,
    source: u32,
    direction: Vec3,
    mode: i16,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks + 8)?;
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            size: 10692,
            label: *b"Ohud",
        },
    )?;
    let seal = Seal {
        callbacks,
        source,
        mode,
        direction: normalize(direction),
        previous: Vec3::from_array(ram.read(source)?),
        delay: if mode == 1 { 40 } else { 0 },
        life: 190,
        ring: (mode == 1).then(Ring::new),
        ..Default::default()
    };
    host.charms.flying.insert(task, Box::new(seal));
    Ok(task)
}

pub(crate) fn advance<S>(host: &mut Host<S>, ram: &mut Memory<'_>, task: u32) -> Result<u32> {
    let Some(seal) = host.charms.flying.get_mut(&task) else {
        return Ok(0);
    };
    match (seal.mode, seal.phase) {
        (0, 0 | 1) => {
            seal.phase = 2;
            host.audio.stereo(0xd5b, None, false, [0x3fff; 2]);
        }
        (0, 2) | (1 | 2, 0 | 1) => {
            if let Some(id) = seal.sphere
                && let Some(s) = host.charms.spheres.get_mut(&id)
            {
                s.closing = true;
            }
            seal.phase = 3;
            let (callbacks, point, mode) = (seal.callbacks, seal.point, seal.mode);
            fall(host, ram, callbacks, point, mode)?;
            return Ok(1);
        }
        _ => {}
    }
    Ok(0)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [task, frame, flags, _] = args;
    match op {
        op::FlyingOfuda => {
            let [callbacks, source, direction, mode] = args;
            return start(
                host,
                ram,
                callbacks,
                source,
                Vec3::from_array(ram.read(direction)?),
                mode as i16,
            );
        }
        op::AdvanceOfuda => return advance(host, ram, task),
        op::StepOfudaSphere => return sphere::step(host, ram, task, frame, flags),
        op::StepFlight => {}
        _ => unreachable!(),
    }
    let Some(seal) = host.charms.flying.get_mut(&task) else {
        return Ok(0);
    };
    if flags & 1 != 0 {
        if flags & 2 != 0 || seal.life == 0 {
            host.charms.flying.remove(&task);
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        seal.place(ram)?;
        if seal.phase == 2 && seal.sphere.is_none() {
            let [callback, alternate] = ram.read::<[u32; 2]>(seal.callbacks + 16)?;
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback,
                    alternate,
                    priority: 23000,
                    group: 17,
                    size: 1028,
                    label: *b"Huda",
                },
            )?;
            host.charms
                .spheres
                .insert(id, Box::new(sphere::Sphere::new(seal.point)));
            seal.sphere = Some(id);
        }
        if seal.phase == 3 {
            seal.life = 0;
        }
        if let Some(ring) = &mut seal.ring {
            ring.tick(
                &mut host.rng,
                seal.direction,
                seal.corners,
                seal.phase == 0,
                seal.delay == 0,
            );
        }
        emit(
            &mut seal.smoke,
            &mut host.rng,
            seal.corners,
            seal.direction,
            seal.life >= 180,
        );
        seal.previous = seal.point;
    }
    if !seal.visible {
        return Ok(0);
    }
    let frame: Frame = ram.read(frame)?;
    host.graphics.queue.select(6)?;
    frame.draw_views(ram, |view| seal.draw(view))?;
    Ok(1)
}

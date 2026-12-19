//! BS06 sets two triangles spinning around a stationary counter body.
//! The body outlives its visual circle and removes itself on its own timer.
use super::*;
use crate::effects::ofuda::flight;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Circle {
    center: Vector,
    points: [Vector; 6],
    effects: [u32; 6],
    angles: [f32; 6],
    owner: u32,
    radius: f32,
    spin: f32,
    tilt: [f32; 2],
    height: [f32; 2],
    action: i32,
    phase: i16,
    timer: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Counter {
    owner: u32,
    circle: u32,
    unused: u8,
    registered: u8,
    phase: i16,
    timer: i16,
    pad: i16,
}

fn circle<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    owner: u32,
    callbacks: u32,
    paper: u32,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 9300,
            group: 2,
            label: *b"CHM_",
            size: BODY + size_of::<Circle>() as u32,
        },
    )?;
    let center = ram.read(owner + 600)?;
    let mut group = Circle {
        center,
        owner,
        points: [center; 6],
        radius: 10.,
        action: ram.read(owner + 808)?,
        tilt: [std::f32::consts::FRAC_PI_6, -0.34906587],
        height: [80., 130.],
        ..Circle::zeroed()
    };
    let interval = 2.0943952;
    let mut angle = 0.;
    for i in 0..6 {
        if i == 3 {
            angle = interval / 2.;
        }
        group.angles[i] = angle;
        angle += interval;
        let source = id + BODY + std::mem::offset_of!(Circle, points) as u32 + i as u32 * 16;
        ram.write(source, bytes_of(&center))?;
        group.effects[i] = flight::start(host, ram, paper, source, Vec3::Z, 2)?;
    }
    ram.write(id + BODY, bytes_of(&group))?;
    Ok(id)
}

fn counter<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    owner: u32,
    callbacks: u32,
    paper: u32,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks + 8)?;
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 9300,
            group: 16,
            label: *b"BULL",
            size: PULSE + size_of::<Counter>() as u32,
        },
    )?;
    let descriptor = ram.read::<u32>(owner + 816)?;
    let body = Record {
        position: ram.read(owner + 600)?,
        rotation: ram.read(owner + MODEL_ROTATION)?,
        radius: 110.,
        height: ram.read(descriptor + 40)?,
        category: 13001,
        shape: super::super::super::CYLINDER,
        damage_flags: 0x1000,
        flags: 4,
        damage: 20.,
        serial: host.actors.serial(),
        ..Record::zeroed()
    };
    ram.write(id + BODY, bytes_of(&body))?;
    let trap = Counter {
        owner,
        circle: circle(host, ram, owner, callbacks, paper)?,
        ..Counter::zeroed()
    };
    ram.write(id + PULSE, bytes_of(&trap))?;
    Ok(id)
}

impl Circle {
    fn advance(&mut self) {
        match self.phase {
            0 => {
                self.radius += 10.;
                if self.radius >= 100. {
                    self.radius = 100.;
                    self.phase = 1;
                    self.timer = 10;
                }
            }
            1 => {
                self.timer -= 1;
                if self.timer <= 0 {
                    self.spin = 0.17453294;
                    self.timer = 39;
                    self.phase = 2;
                }
            }
            2 => {
                self.timer -= 1;
                if self.timer < 0 {
                    self.phase = 100;
                }
            }
            _ => {}
        }
    }
    fn position(&mut self, ram: &mut Memory<'_>, projection: u32) -> Result<()> {
        for i in 0..6 {
            let side = i / 3;
            let angle = math::wrap(self.angles[i] + self.spin);
            self.angles[i] = angle;
            let matrix = math::multiply(math::rotation_y(angle), math::rotation_x(self.tilt[side]));
            ram.write(projection, bytes_of(&matrix))?;
            let p = math::transform(&matrix, [0., 0., self.radius, 1.]);
            self.points[i] = std::array::from_fn(|j| p[j] + self.center[j]);
            self.points[i][1] -= self.height[side];
        }
        Ok(())
    }
}

fn step_body(ram: &mut Memory<'_>, id: u32, advance: bool, end: bool) -> Result<u32> {
    let mut c: Counter = ram.read(id + PULSE)?;
    if end || advance && (c.circle == 0 || c.phase == 100) {
        return Ok(if c.registered != 0 { 6 } else { 4 });
    }
    if !advance {
        return Ok(0);
    }
    let mut register = false;
    match c.phase {
        0 => {
            c.timer = 20;
            c.phase = 1;
        }
        1 => {
            c.timer -= 1;
            if c.timer < 0 {
                register = true;
                c.registered = 1;
                c.timer = 40;
                c.phase = 2;
            }
        }
        2 => {
            c.timer -= 1;
            if c.timer < 0 {
                c.phase = 100;
            }
        }
        _ => {}
    }
    ram.write(id + PULSE, bytes_of(&c))?;
    Ok(u32::from(register))
}

pub(super) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [id, b, c, d]: [u32; 4],
) -> Result<u32> {
    match op {
        op::CounterBody => counter(host, ram, id, b, c),
        op::CounterCircle => circle(host, ram, id, b, c),
        op::StepCounterBody => step_body(ram, id, b != 0, c != 0),
        op::StepCounterCircle => {
            let mut group: Circle = ram.read(id + BODY)?;
            if c != 0 || d != 0 && group.phase == 100 {
                for effect in group.effects {
                    if effect != 0 {
                        flight::advance(host, ram, effect)?;
                    }
                }
                Tasks::destroy(ram, id)?;
            } else {
                if d != 0 {
                    group.advance();
                }
                // The alternate callback still turns the rings on pause.
                group.position(ram, b)?;
                ram.write(id + BODY, bytes_of(&group))?;
            }
            Ok(0)
        }
        _ => unreachable!(),
    }
}

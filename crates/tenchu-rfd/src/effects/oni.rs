//! The ten bands, drop, flame and refraction share a visibility test.
//! The two arm trails have independent enable bits and no health gate.
use super::{
    Material, Point, Vertex, View,
    arc::difference,
    blade::{Blade, OniFire, Source, Tint, rise},
    impact::add,
    rites::schedule,
    storm::{Ribbon, strip},
    story::Scene,
    strike::scale,
    tag,
};
use crate::{
    host::{Host, Memory, op},
    math::{self, IDENTITY, Matrix, wrap},
    model,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Owner {
    model: u32,
    health: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Drop {
    owner: Owner,
    position: Vector,
    previous: Vector,
    velocity: Vector,
    height: f32,
    splashed: i16,
    delay: i16,
    phase: i16,
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Band {
    owner: Owner,
    period: f32,
    time: f32,
    radius: f32,
    angle: f32,
    spin: f32,
    offset: f32,
    tile: i16,
    pad: i16,
    pulse_period: f32,
    pulse_time: f32,
    pulse: f32,
    tile_timer: i16,
    phase: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fire {
    owner: Owner,
    blade: Blade,
    fire: OniFire,
    stop: i16,
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Mirror {
    owner: Owner,
    blade: Blade,
    position: [Vector; 10],
    velocity: [Vector; 10],
    radius: [f32; 10],
    life: [i16; 10],
    phase: [i16; 10],
    stop: i16,
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Aura {
    model: u32,
    tip: [[Vector; 8]; 2],
    inner: [[Vector; 8]; 2],
    enabled: [i16; 2],
    subdivisions: i16,
    phase: i16,
    slot: u32,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [model, b, c, _]: [u32; 4],
) -> Result<u32> {
    if op == op::StartOni {
        let owner = Owner { model, health: b };
        for i in 0..10 {
            let band = Band {
                owner,
                offset: (i * -2) as f32,
                ..Band::zeroed()
            };
            schedule(
                host,
                ram,
                *b"snak",
                [op::StepOniBand, op::DrawOniBand],
                &band,
            )?;
        }
        let drop = Drop {
            owner,
            previous: model::joint_point(ram, model, 15)?,
            ..Drop::zeroed()
        };
        schedule(
            host,
            ram,
            *b"oniB",
            [op::StepOniDrop, op::DrawOniDrop],
            &drop,
        )?;
        let mirror = Mirror {
            owner,
            ..Mirror::zeroed()
        };
        schedule(
            host,
            ram,
            *b"oniM",
            [op::StepOniMirror, op::DrawOniMirror],
            &mirror,
        )?;
        return schedule(
            host,
            ram,
            *b"oniF",
            [op::StepOniFire, op::DrawOniFire],
            &Fire {
                owner,
                ..Fire::zeroed()
            },
        );
    }

    let table = host.cues.roles.oni;
    for slot in 0..2 {
        let address = table + 4 * slot;
        let current = ram.read::<u32>(address)?;
        if op == op::SetOniAura {
            if current != 0 && ram.read::<u32>(current + 32)? == model {
                ram.write(current + 548, bytes_of(&[b as i16, c as i16]))?;
                break;
            }
        } else if current == 0 {
            let aura = Aura {
                model,
                slot,
                ..Aura::zeroed()
            };
            let id = schedule(
                host,
                ram,
                *b"oniK",
                [op::StepOniAura, op::DrawOniAura],
                &aura,
            )?;
            ram.write(address, bytes_of(&id))?;
            return Ok(id);
        }
    }
    Ok(0)
}

impl Aura {
    fn sample(&mut self, ram: &Memory<'_>) -> Result<()> {
        for (side, joint) in [30, 25].into_iter().enumerate() {
            self.tip[side][0] = model::joint_point(ram, self.model, joint)?;
            self.inner[side][0] = model::joint_point(ram, self.model, joint - 2)?;
            for edge in [&mut self.tip[side], &mut self.inner[side]] {
                if self.phase == 0 {
                    let first = edge[0];
                    edge.fill(first);
                } else {
                    edge.copy_within(0..7, 1);
                }
            }
        }
        self.subdivisions = 6;
        self.phase = 1;
        Ok(())
    }
    fn draw(&self, view: &mut View) {
        for side in 0..2 {
            if self.enabled[side] != 0 {
                strip(
                    view,
                    &self.tip[side],
                    &self.inner[side],
                    self.subdivisions as usize,
                    Ribbon::Oni,
                );
            }
        }
    }
}

impl Band {
    fn advance(&mut self, rng: &mut Random) {
        if self.phase == 0 {
            self.period = rng.unit() + 5.;
            self.time = rng.unit() * 5.;
            self.angle = wrap(rng.unit() * TAU);
            self.spin = (rng.unit() - 0.5) * 0.1;
            self.tile = rng.below(4) as i16;
            self.pulse_period = rng.unit() * 3. + 3.;
            self.pulse_time = rng.unit() * 3.;
            self.phase = 1;
        } else {
            self.time += 0.1;
            if self.time >= self.period {
                self.time -= self.period;
            }
            self.angle = wrap(self.angle + self.spin);
            self.tile_timer = (self.tile_timer + 1) & 7;
            if self.tile_timer == 0 {
                self.tile = (self.tile + 1) & 3;
            }
            self.pulse_time += 0.1;
            if self.pulse_time >= self.pulse_period {
                self.pulse_time -= self.pulse_period;
            }
        }
        self.radius = wrap(self.time / self.period * TAU).sin() * 3. + 8.;
        self.pulse = wrap(self.pulse_time / self.pulse_period * TAU).sin() + 1.;
    }
    fn draw(&self, view: &mut View, attachment: Matrix) {
        let point = |angle: f32, z: f32| {
            let around = math::multiply(math::rotation_z(wrap(angle)), attachment);
            let [x, y, z, _] = math::transform(&around, [0., self.radius, z, 1.]);
            [x, -y, z, 1.]
        };
        let center = math::transform(&IDENTITY, point(self.angle, self.offset));
        let (depth, reject) = view.test_point(center);
        if reject {
            return;
        }
        let start = view.header(depth, tag::STRIP, Some(8), IDENTITY);
        for j in 0..12 {
            let i = (j / 2) as f32;
            let side = (j % 2) as f32;
            let [x, y, z, _] = point(i / 5. * TAU + self.angle, side * (-20.) + self.offset);
            let vertex = Point {
                position: [x, y, z],
                color: 0x7c0b070a,
                uv: [
                    (i * 6. + 128.5) / 256.,
                    (f32::from(self.tile) * 16. + 128.5 + side * 16.) / 256.,
                ],
            };
            view.words
                .extend_from_slice(cast_slice(std::slice::from_ref(&vertex)));
        }
        view.words.push(12);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

impl Drop {
    fn advance(&mut self, rng: &mut Random, ram: &Memory<'_>) -> Result<bool> {
        if self.phase == 0 {
            self.position = model::joint_point(ram, self.owner.model, 15)?;
            self.position[3] = 1.;
            self.velocity = scale(difference(self.position, self.previous), 0.5);
            self.velocity[3] = 0.;
            self.height = self.position[1] - ram.read::<f32>(self.owner.model + 116)?;
            self.splashed = 0;
            self.delay = rng.below(180) as i16;
            self.phase = 1;
        } else {
            self.velocity[1] += 0.5;
            self.position = add(self.position, self.velocity);
            self.height += self.velocity[1];
            if self.delay != 0 {
                if self.height >= 0. {
                    self.delay -= 1;
                    if self.splashed == 0 {
                        self.splashed = 1;
                        return Ok(true);
                    }
                }
            } else {
                self.previous = model::joint_point(ram, self.owner.model, 15)?;
                self.phase = 0;
            }
        }
        Ok(false)
    }
    fn draw(&self, view: &mut View) {
        let mut quad = Vertex::square(0.6, [128.5, 32.5, 143.5, 47.5].map(|v| v / 256.));
        quad[2].y = 0.15;
        quad[3].y = 0.15;
        view.billboard(
            Vec3::from_slice(&self.position),
            quad,
            0x80800000,
            Material::Alpha(2),
        );
    }
}

impl Mirror {
    fn advance(&mut self, rng: &mut Random, wind: Option<Vector>) {
        for i in 0..10 {
            if self.phase[i] == 0 {
                (self.position[i], self.velocity[i]) = self.blade.emit(rng, 0.3);
                self.life[i] = rng.below(30) as i16;
                self.radius[i] = 20.;
                self.phase[i] = 1;
            } else {
                rise(&mut self.position[i], &mut self.velocity[i], wind);
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else {
                    self.phase[i] = 0;
                }
                self.radius[i] -= 0.4;
            }
        }
    }
    fn draw(&self, view: &mut View, rng: &mut Random) {
        for i in 0..10 {
            if self.phase[i] != 0 {
                view.diamond(
                    Vec3::from_slice(&self.position[i]),
                    self.radius[i],
                    0x80ffffff,
                    rng,
                );
            }
        }
    }
}

fn visible(stage: i16, layout: u16, health: f32) -> bool {
    match (stage, layout) {
        (8, 1) => true,
        (9, 1) => false,
        _ => health >= 1. || health.is_nan(),
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    let advance = matches!(
        service,
        op::StepOniBand | op::StepOniDrop | op::StepOniFire | op::StepOniMirror | op::StepOniAura
    );
    let model = ram.read::<u32>(id + 32)?;
    let end = advance && (scene.end || ram.read::<u32>(model + 212)? & 0x400 != 0);
    if matches!(service, op::StepOniAura | op::DrawOniAura) {
        let mut aura = ram.read::<Aura>(id + 32)?;
        if end {
            ram.write(host.cues.roles.oni + 4 * aura.slot, &[0; 4])?;
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        if advance {
            aura.sample(ram)?;
            ram.write(id + 32, bytes_of(&aura))?;
        }
        if aura.phase == 0 {
            return Ok(false);
        }
        scene.frame.draw_views(ram, |view| aura.draw(view))?;
        return Ok(true);
    }
    let stop = match service {
        op::StepOniFire => std::mem::offset_of!(Fire, stop),
        op::StepOniMirror => std::mem::offset_of!(Mirror, stop),
        _ => 0,
    };
    if end || (stop != 0 && ram.read::<i16>(id + 32 + stop as u32)? != 0) {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    let health = ram.read::<u32>(id + 36)?;
    if ram.read::<u32>(model + 376)? != ram.read::<u32>(host.cues.roles.render)?
        || !visible(
            ram.read(host.layout.stage)?,
            ram.read(host.layout.layout)?,
            ram.read(health)?,
        )
    {
        return Ok(false);
    }
    let blade = |ram: &Memory<'_>| -> Result<Blade> {
        Ok(Blade::new(
            model::joint_point(ram, model, 14)?,
            model::joint_point(ram, model, 15)?,
        ))
    };
    match service {
        op::StepOniBand | op::DrawOniBand => {
            let mut band = ram.read::<Band>(id + 32)?;
            if advance {
                band.advance(&mut host.rng);
                ram.write(id + 32, bytes_of(&band))?;
            }
            if band.phase == 0 {
                return Ok(false);
            }
            let matrix = model::attachment(
                ram,
                model,
                14,
                ram.read(host.sky_data.display)?,
                host.files.rig.tables.axes,
            )?;
            scene
                .frame
                .draw_views(ram, |view| band.draw(view, matrix))?;
            return Ok(true);
        }
        op::StepOniDrop | op::DrawOniDrop => {
            let mut drop = ram.read::<Drop>(id + 32)?;
            if advance {
                let mist = drop.advance(&mut host.rng, ram)?;
                ram.write(id + 32, bytes_of(&drop))?;
                if mist {
                    host.blood.start_poison(
                        ram,
                        &mut host.pool,
                        &mut host.tasks,
                        &mut host.rng,
                        id + 40,
                        true,
                    )?;
                }
            }
            if drop.phase != 0 && drop.height < 0. {
                scene.frame.draw_views(ram, |view| drop.draw(view))?;
            }
        }
        op::StepOniFire | op::DrawOniFire => {
            let mut fire = ram.read::<Fire>(id + 32)?;
            if advance {
                fire.blade = blade(ram)?;
                fire.fire.particles().advance(
                    &mut host.rng,
                    [fire.blade; 2],
                    scene.frame.wind_vector(ram)?,
                    Source::Oni,
                );
                ram.write(id + 32, bytes_of(&fire))?;
            }
            scene
                .frame
                .draw_views(ram, |view| fire.fire.particles().draw(view, Tint::Oni))?;
        }
        _ => {
            let mut mirror = ram.read::<Mirror>(id + 32)?;
            if advance {
                mirror.blade = blade(ram)?;
                mirror.advance(&mut host.rng, scene.frame.wind_vector(ram)?);
                ram.write(id + 32, bytes_of(&mirror))?;
            }
            scene
                .frame
                .draw_views(ram, |view| mirror.draw(view, &mut host.rng))?;
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::visible;
    #[test]
    fn second_layout_swaps_the_visible_oni_at_the_stage_boundary() {
        assert!(!visible(8, 0, 0.));
        assert!(visible(8, 1, 0.));
        assert!(!visible(9, 1, 80.));
        assert!(visible(9, 2, 80.));
    }
}

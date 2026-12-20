//! Foot and landing events dispatch water, snow and model-specific effects in order.
use super::{View, story::Scene, tag};
use crate::{
    host::{Host, Memory, op},
    model,
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spark {
    center: [f32; 4],
    head: [[f32; 4]; 8],
    tail: [[f32; 4]; 8],
    velocity: [[f32; 4]; 8],
    alpha: [u8; 8],
    remaining: [i16; 8],
    life: i16,
    phase: [i16; 8],
    pad: i16,
}

impl Spark {
    fn spawn<S>(host: &mut Host<S>, ram: &mut Memory<'_>, point: u32) -> Result<u32> {
        let spark = Self {
            center: ram.read(point)?,
            life: 17,
            ..Self::zeroed()
        };
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: callback(op::StepFootSpark),
                alternate: callback(op::DrawFootSpark),
                group: 17,
                priority: 23000,
                label: *b"HtSp",
                size: 32 + size_of::<Self>() as u32,
            },
        )?;
        ram.write(id + 32, bytes_of(&spark))?;
        Ok(id)
    }
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..8 {
            if self.phase[i] == 0 {
                let v = super::scatter(rng, 8.);
                self.velocity[i] = v;
                self.tail[i] = super::impact::add(self.center, v);
                self.head[i] = super::impact::add(self.tail[i], v);
                self.alpha[i] = (rng.below(16) + 239) as u8;
                self.remaining[i] = rng.below(15) as i16;
                self.phase[i] = 1;
            } else {
                if i % 2 != 0 {
                    self.velocity[i][1] += 0.3;
                }
                self.tail[i] =
                    std::array::from_fn(|axis| self.head[i][axis] - self.velocity[i][axis]);
                self.head[i] = super::impact::add(self.head[i], self.velocity[i]);
                if self.remaining[i] != 0 {
                    self.remaining[i] -= 1;
                } else if self.life > 15 {
                    self.phase[i] = 0;
                }
                self.alpha[i] = self.alpha[i].saturating_sub(16);
            }
        }
        self.life -= 1;
    }

    fn draw(&self, view: &mut View) {
        let world = |[x, y, z, _]: [f32; 4]| Vec3::new(x, -y, z);
        let center = self.head.into_iter().map(world).sum::<Vec3>() / 8.;
        let (depth, outside) = view.test_point(center.extend(1.).to_array());
        if outside {
            return;
        }
        let start = view.solid_header(tag::LINES_ADD, depth);
        let mut count = 0;
        for i in 0..8 {
            if self.phase[i] == 0 || self.remaining[i] == 0 {
                continue;
            }
            view.words
                .extend(world(self.head[i]).to_array().map(f32::to_bits));
            view.words.push((u32::from(self.alpha[i]) << 24) | 0xff8850);
            view.words
                .extend(world(self.tail[i]).to_array().map(f32::to_bits));
            view.words.push(0xffe890);
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

fn material<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, p, scratch, _]: [u32; 4],
) -> Result<()> {
    if ram.read::<u32>(host.layout.flags)? & 0x04000000 != 0 {
        return Ok(());
    }
    let stage = ram.read::<u16>(host.layout.stage)?.into();
    let snow = actor != 0 && host.files.stage(stage)?.material(ram.read(actor + 912)?) == 11;
    let position = ram.read::<[f32; 4]>(p)?;
    for _ in 0..3 {
        let delta = [
            (host.rng.unit() - 0.5) * 60.,
            0.,
            (host.rng.unit() - 0.5) * 60.,
            0.,
        ];
        let point = super::impact::add(position, delta);
        ram.write(scratch, bytes_of(&point))?;
        if snow {
            host.request(ram, op::StartWeather, [3, scratch, 1, 0])?;
        } else if host
            .terrain
            .water_at(
                stage,
                Vec3::from_slice(&point),
                &host.files.regions.shallows,
            )
            .0
            != 0
        {
            super::spray::start(host, ram, [scratch, stage, 1 | (1 << 16), 0])?;
        } else {
            host.request(ram, op::StartDust, [scratch, stage, 1, 0])?;
        }
    }
    Ok(())
}

fn contact<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, value, kind, scratch]: [u32; 4],
) -> Result<()> {
    let model = actor + 160;
    let distance = ram.read::<f32>(model + 100)?;
    if distance.is_nan()
        || distance >= 1300. * 1300.
        || kind == 3 && ram.read::<u16>(actor + 910)? != 0
    {
        return Ok(());
    }
    let stage = ram.read::<u16>(host.layout.stage)?.into();
    let split = ram.read::<u32>(host.layout.flags)? & 0x04000000;
    let id = ram.read::<u16>(model + 216)?;
    let landing = kind == 4;
    let point = if landing {
        actor + 600
    } else {
        ram.write(scratch, bytes_of(&model::joint_point(ram, model, value)?))?;
        scratch
    };
    if kind != 3 {
        let splash = if landing { 1 | (value << 16) } else { 2 };
        super::spray::start(host, ram, [point, stage, splash, 0])?;
    }
    super::ripple::at(host, ram, ram.read(point)?, stage, false)?;
    if kind == 3 {
        return Ok(());
    }
    if host.files.stage(stage)?.material(ram.read(actor + 912)?) == 11 {
        let (event, spread) = if landing { (3, value) } else { (4, 0) };
        host.request(ram, op::StartWeather, [event, point, spread, 0])?;
    }
    if kind != 1 || matches!(stage, 7..=9) {
        host.request(ram, op::StartDust, [point, stage, 0, 0])?;
    }
    if landing {
        if matches!(id, 18 | 27) {
            for joint in [29, 24] {
                ram.write(scratch, bytes_of(&model::joint_point(ram, model, joint)?))?;
                host.request(ram, op::StartTintedDust, [scratch, 0x303030, 0, 0])?;
            }
        }
    } else if matches!(id, 18 | 19 | 27) {
        ram.write(scratch, bytes_of(&model::joint_point(ram, model, value)?))?;
        match id {
            19 => Spark::spawn(host, ram, scratch)?,
            18 => host.request(
                ram,
                op::StartDust,
                [scratch, stage, 1 | if split != 0 { 2 } else { 0 }, 0],
            )?,
            _ => host.request(ram, op::StartTintedDust, [scratch, 0x303030, 0, 0])?,
        };
    }
    Ok(())
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    if service == op::MaterialEffect {
        material(host, ram, args)?;
        return Ok(0);
    }
    if service == op::FootContact {
        contact(host, ram, args)?;
        return Ok(0);
    }
    Spark::spawn(host, ram, args[0])
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<bool> {
    let mut spark = ram.read::<Spark>(id + 32)?;
    if advance {
        if scene.end || spark.life == 0 {
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        spark.advance(&mut host.rng);
        ram.write(id + 32, bytes_of(&spark))?;
    }
    scene.frame.draw_views(ram, |view| spark.draw(view))?;
    Ok(true)
}

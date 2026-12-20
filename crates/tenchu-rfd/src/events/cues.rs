//! Timed story effects use the preceding shot sample. Even while playback
//! is inactive the stage task samples the clock for the following tick.
use crate::effects::{sphere::cut as sphere, story::ending};
use crate::{
    Game,
    blood::Blood,
    cascade::{SourceKind, TrailKind},
    effects::{self, blast, life, story::portal},
    host::{Host, Memory, op},
    river::Layer,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};
#[derive(Clone, Copy)]
enum Cue {
    Change,
    Death,
    Blood,
    Drops,
    Mark,
    Spray,
    Thunder,
    Flash(i16),
    Dust(u32),
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Bindings {
    frame: effects::Frame,
    pub(crate) wind: u32,
    cameras: [u32; 2],
    size: [u32; 2],
    language: u32,
    progress: u32,
    pub(crate) portal: u32,
    pub(crate) points: u32,
    pub(crate) roles: effects::story::Bindings,
}

impl Bindings {
    pub(crate) fn effects(self, ram: &Memory<'_>, flags: u32) -> Result<effects::Frame> {
        let mut frame = self.frame;
        frame.sample(ram, flags, self.wind, self.cameras, self.size)?;
        Ok(frame)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sample {
    event: i8,
    stage: u8,
    cut: i16,
    frame: i16,
    pad: i16,
}

fn sample<S>(host: &Host<S>, ram: &mut Memory<'_>, task: u32, stage: u8) -> Result<()> {
    let stamp = Sample {
        stage,
        event: ram.read(host.sky_data.event)?,
        cut: ram.read(host.sky_data.cut)?,
        frame: ram.read(host.layout.frame)?,
        pad: 0,
    };
    ram.write(task + 32, bytes_of(&stamp))
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, stage: u8) -> Result<()> {
    let mut label = *b"Cut0";
    label[3] += if stage < 10 { stage } else { stage / 10 };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            size: 40,
            priority: 0,
            group: 2,
            callback: callback(op::TimedCue),
            alternate: 0,
        },
    )?;
    sample(host, ram, task, stage)
}

impl<S: ReadAt> Game<S> {
    pub(crate) fn run_cues(&mut self, task: u32) -> Result<()> {
        let ram = &mut self.runtime.memory();
        let stamp = ram.read::<Sample>(task + 32)?;
        if ram.read::<u32>(self.host.sky_data.signals)? & 1 != 0 {
            if matches!(stamp.stage, 1 | 6 | 7) {
                self.host.last_life = 0;
            }
            return Tasks::destroy(ram, task);
        }
        let layout = ram.read(self.host.layout.layout)?;
        let portal = ram.read(self.host.cues.portal)?;
        if ram.read::<u32>(self.host.layout.mission_flags)? & 1 != 0 {
            Scene(self).play(stamp, layout, portal)?;
        } else if stamp.stage == 4 && portal != 0 {
            ram.write(
                portal + portal::VISIBLE,
                bytes_of(&i16::from(stamp.event == 1)),
            )?;
        }
        sample(&self.host, &mut self.runtime.memory(), task, stamp.stage)
    }
}

struct Scene<'a, S>(&'a mut Game<S>);
impl<S: ReadAt> Scene<'_, S> {
    fn point(&mut self, cue: Cue, point: [f32; 3]) -> Result<()> {
        let host = &mut self.0.host;
        let mut ram = self.0.runtime.memory();
        let b = host.cues.roles;
        let [x, y, z] = point;
        let origin = point.into();
        match cue {
            Cue::Change => {
                effects::transitions::cloud(host, &mut ram, origin)?;
            }
            Cue::Flash(duration) => effects::transitions::cut(host, &mut ram, origin, duration)?,
            Cue::Dust(color) => {
                effects::dust::colored(host, &mut ram, origin, color)?;
            }
            Cue::Thunder => {
                host.lightning.start(
                    &mut ram,
                    &mut host.pool,
                    &mut host.tasks,
                    &mut host.rng,
                    0,
                    Some(origin),
                )?;
            }
            Cue::Blood | Cue::Drops => {
                if Blood::mode(ram.read::<u16>(b.region)?.into()) != 0 {
                    let drop_cut = if matches!(cue, Cue::Drops) {
                        Some(ram.read(host.sky_data.cut)?)
                    } else {
                        None
                    };
                    host.blood.start_scene(
                        &mut ram,
                        &mut host.pool,
                        &mut host.tasks,
                        b.blood,
                        origin,
                        drop_cut,
                    )?;
                }
            }
            Cue::Death | Cue::Mark | Cue::Spray => {
                let p = host.cues.points;
                ram.write(p, bytes_of(&[x, y, z, 1.]))?;
                let mode = Blood::mode(ram.read::<u16>(b.region)?.into());
                if matches!(cue, Cue::Spray) {
                    let stage = ram.read::<u16>(host.layout.stage)?.into();
                    effects::spray::start(host, &mut ram, [p, stage, b.sprays, 2])?;
                } else if matches!(cue, Cue::Death) {
                    let [update, draw] = b.blood;
                    let split = ram.read::<u32>(host.layout.flags)? & 0x04000000 != 0;
                    host.blood.start(
                        &mut ram,
                        &mut host.pool,
                        &mut host.tasks,
                        [update, draw, p, mode | if split { 4 } else { 0 }],
                    )?;
                } else if mode == 1 {
                    ram.write(p + 16, bytes_of(&[0f32, -1., 0., 0.]))?;
                    host.blood.add(&ram, [p, p + 16, 0, 3])?;
                }
            }
        }
        Ok(())
    }
    fn blast(&mut self, p: [f32; 3], delay: i16, size: f32) -> Result<()> {
        blast::start(
            &mut self.0.host,
            &mut self.0.runtime.memory(),
            p,
            delay,
            size,
        )
    }
    fn life(&mut self, p: [f32; 3], steady: bool, mystic: bool) -> Result<()> {
        self.0.host.last_life = life::start(
            &mut self.0.host,
            &mut self.0.runtime.memory(),
            p,
            steady,
            mystic,
        )?;
        Ok(())
    }
    fn group(&mut self, positions: &[[f32; 3]]) -> Result<()> {
        if self.0.host.last_life == 0 {
            for &p in positions {
                self.life(p, true, false)?;
            }
        }
        Ok(())
    }
    fn stop(&mut self) -> Result<()> {
        let task = std::mem::take(&mut self.0.host.last_life);
        if task != 0 {
            life::stop(&mut self.0.runtime.memory(), task)?;
        }
        Ok(())
    }

    fn play(&mut self, s: Sample, layout: u16, portal: u32) -> Result<()> {
        let step = (s.event, s.cut, s.frame);
        match (s.stage, layout) {
            (0, 1) if step == (3, 0, 175) => self.point(Cue::Change, [11960., -210., -5320.])?,
            (0, 2) => match step {
                (0, 11, t) => {
                    let japanese = self
                        .0
                        .runtime
                        .memory()
                        .read::<u16>(self.0.host.cues.language)?
                        == 0;
                    match t.wrapping_sub(if japanese { 332 } else { 490 }) {
                        0 => self.point(Cue::Death, [12375., -163., -6944.])?,
                        20 => {
                            self.point(Cue::Death, [12375., -163., -6954.])?;
                            self.point(Cue::Death, [12365., -163., -6944.])?;
                        }
                        40 => {
                            self.point(Cue::Death, [12375., -163., -6964.])?;
                            self.point(Cue::Death, [12375., -163., -6974.])?;
                        }
                        _ => {}
                    }
                }
                (3, 12, 95) => self.blast([1439., -1541., -8721.], 50, 60.)?,
                (3, 13, 2) => blast::shimmer(&mut self.0.host, &mut self.0.runtime.memory())?,
                (3, 14, 100) => self.blast([2965., -1665., -9080.], 130, 2.5)?,
                (3, 15, 210) => self.blast([1795., -1600., -9550.], 40, 0.)?,
                (3, 15, 255) => self.blast([1495., -1550., -9550.], 30, 0.)?,
                (3, 15, 320) => self.blast([1730., -1510., -9650.], 140, 0.)?,
                _ => {}
            },
            (1, 0) => match step {
                (2, 0, 15) | (2, 1, 25) => self.point(Cue::Change, [22580., -658., -10861.])?,
                (2, 0, 55) => self.point(Cue::Change, [22580., -678., -10861.])?,
                (2, 0, 95) => self.point(Cue::Change, [22580., -698., -10861.])?,
                (2, 1, 2) => self.point(Cue::Change, [22580., -618., -10861.])?,
                (2, 2, 320) => self.point(Cue::Blood, [22546., -676., -10864.])?,
                (2, 3, 2) => {
                    self.point(Cue::Drops, [22540., -615., -10861.])?;
                    self.point(Cue::Drops, [22581., -615., -10799.])?;
                }
                (2, 4, 2) => self.group(&[[5.5, -109., 16.], [6., -109., -140.]])?,
                (2, 4, 300) => self.stop()?,
                _ => {}
            },
            (3, 1) => match step {
                (2, 1, t @ (150 | 155 | 160)) => {
                    let p = [
                        [16501., -491., -3452.],
                        [16531., -491., -3432.],
                        [16561., -491., -3472.],
                    ][(t as usize - 150) / 5];
                    self.point(Cue::Mark, p)?;
                }
                (2, 5, 55) => self.life([26., -271., 0.], false, false)?,
                (2, 6, t @ (70 | 145 | 220 | 295 | 370 | 445)) => {
                    let [y, z] = [
                        [-262., -115.],
                        [-273., -70.],
                        [-285., -23.],
                        [-285., 23.],
                        [-273., 70.],
                        [-262., 115.],
                    ][(t as usize - 70) / 75];
                    self.life([-78., y, z], false, false)?;
                }
                _ => {}
            },
            (3, 2..) if step == (1, 1, 2) => {
                self.point(Cue::Mark, [15450., -492., -2845.])?;
                self.point(Cue::Mark, [15550., -492., -2815.])?;
            }
            (4, 0) => self.portal(step, portal)?,
            (5, 0) => match step {
                (0, 4, 2) | (1, 1, 2) => {
                    blast::appear::group(&mut self.0.host, &mut self.0.runtime.memory(), s.cut)?
                }
                (2, 7, 67) => self.point(Cue::Flash(220), [2153.773, -1804.01, -4063.696])?,
                _ => {}
            },
            (6, 0) => match step {
                (0, 2, 68) => self.point(Cue::Dust(0x303030), [3626., -4700., -1310.])?,
                (2, 0, 2) => {
                    let list = self.0.host.layout.actors;
                    let ram = &mut self.0.runtime.memory();
                    for i in 0..ram.read::<i16>(list + 704)? {
                        let actor = ram.read::<u32>(list + 4 * i as u32)?;
                        if actor != 0 && ram.read::<u16>(actor + 376)? == 18 {
                            crate::campaign::process::bits(ram, actor + 372, 0, 0x400)?;
                            break;
                        }
                    }
                }
                (2, 4, 2) => self.group(&[[-51.989, -104., -65.425]])?,
                (2, 11, 650) => self.stop()?,
                (2, 14, 2) => sphere::start(&mut self.0.host, &mut self.0.runtime.memory())?,
                (2, 14, 3) => sphere::pulse(&mut self.0.host, &mut self.0.runtime.memory())?,
                _ => {}
            },
            (7, 0) => match step {
                (1, 2, 280) => self.blast([4050., -6400., -900.], 240, 40.)?,
                (1, 2, 300) => self.blast([4100., -6450., -950.], 200, 40.)?,
                (1, 2, 320) => self.blast([4000., -6500., -850.], 160, 40.)?,
                (1, 9, 2) => self.group(&[
                    [50., -88., 234.],
                    [-64., -88., 302.],
                    [24., -88., 78.],
                    [-247., -88., 250.],
                    [-88., -88., 154.],
                    [-286., -88., -123.],
                ])?,
                (1, 9, 100) => self.stop()?,
                _ => {}
            },
            (8, 0) if step == (1, 4, 100) => {
                for _ in 0..3 {
                    let mut p = [5285., -2900., -13700.];
                    for v in &mut p {
                        *v += (self.0.host.rng.unit() - 0.5) * 100.;
                    }
                    blast::bursts::start(&mut self.0.host, &mut self.0.runtime.memory(), p.into())?;
                }
            }
            (8, 1) => match step {
                (1, 15, 10) => self.point(Cue::Flash(70), [5400., -2800., -14000.])?,
                (1, 15, 100) => self.blast([5380., -2860., -13700.], 100, 0.)?,
                (1, 15, 110) => self.blast([5590., -2860., -13700.], 100, 0.)?,
                (1, 16, 2) => self.blast([5400., -2820., -13655.], 140, 0.)?,
                _ => {}
            },
            (9, 0 | 1) => self.ending(layout, step)?,
            (26, 0 | 1) => {
                if self.0.host.waterfall == 0 {
                    let mut ram = self.0.runtime.memory();
                    let host = &mut self.0.host;
                    host.waterfalls(&mut ram, SourceKind::Basin)?;
                    if layout == 0 {
                        host.waterfalls(&mut ram, SourceKind::Crest)?;
                    }
                    host.attach_water(&mut ram, TrailKind::Footsteps)?;
                }
                if layout == 0 {
                    match step {
                        (0, 0, 2) => {
                            portal::start(
                                &mut self.0.host,
                                &mut self.0.runtime.memory(),
                                [600., -2000., -1200., 1.],
                                0.,
                            )?;
                        }
                        (1, 0, 2) => self
                            .0
                            .host
                            .start_river(&mut self.0.runtime.memory(), Layer::Flash)?,
                        (1, 2, 2) => self
                            .0
                            .host
                            .attach_water(&mut self.0.runtime.memory(), TrailKind::Spray(2))?,
                        (1, 4, 2) => self
                            .0
                            .host
                            .attach_water(&mut self.0.runtime.memory(), TrailKind::Fall(4))?,
                        (1, 9, 2) => self
                            .0
                            .host
                            .start_river(&mut self.0.runtime.memory(), Layer::Fall)?,
                        (1, 9, 25) => self.0.host.waterfalls(
                            &mut self.0.runtime.memory(),
                            SourceKind::Pillar([7501.6, 14083.3, -5170.].into()),
                        )?,
                        _ => {}
                    }
                }
            }
            (30, 1) if step == (1, 10, 2) => self.group(&[
                [-162.52144, -146.69832, 222.37086],
                [-161.90158, -146.82234, 107.140274],
                [-161.64653, -146.82234, -7.274896],
                [-162.22435, -146.81306, -122.00585],
                [-162.48314, -146.8326, -237.5674],
            ])?,
            _ => {}
        }
        Ok(())
    }

    fn portal(&mut self, step: (i8, i16, i16), portal: u32) -> Result<()> {
        match step {
            (0, 0, 2) | (1, 15, 119) if portal != 0 => self
                .0
                .runtime
                .memory()
                .write(portal + portal::VISIBLE, &[0; 2])?,
            (0, 1, 280) => {
                if portal != 0 {
                    self.0
                        .runtime
                        .memory()
                        .write(portal + portal::VISIBLE, bytes_of(&1i16))?;
                }
                portal::beam(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    [11363.3, -4087.7, -6787.8, 1.],
                    [11880., -3745., -6790., 1.],
                    1,
                )?;
            }
            (1, 10, 420) if portal != 0 => {
                portal::tint(&mut self.0.host, &mut self.0.runtime.memory(), 0)?
            }
            (1, 12, 260) if portal != 0 => {
                portal::tint(&mut self.0.host, &mut self.0.runtime.memory(), 1)?
            }
            (1, 13, 31) => self.point(Cue::Spray, [11643., -3568., -6858.])?,
            (1, 13, 97) => self.point(Cue::Spray, [11649., -3568., -6895.])?,
            (1, 17, 2) if portal != 0 => self
                .0
                .runtime
                .memory()
                .write(portal + portal::VISIBLE, bytes_of(&1i16))?,
            (1, 23, 2) if portal != 0 => {
                portal::tint(&mut self.0.host, &mut self.0.runtime.memory(), 2)?
            }
            (1, 27, 2) if portal != 0 => {
                portal::release(&mut self.0.host, &mut self.0.runtime.memory())?
            }
            (1, 38, 160) | (1, 39, 2) => self.point(Cue::Thunder, [11699., -3563.1, -6780.2])?,
            (1, 41, 70) => ending::wind(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                [-50., 0., 0.],
                41,
            )?,
            (1, 42, 2) => {
                for height in [350., 220., 200., 150., 100., 50.] {
                    blast::ring(&mut self.0.host, &mut self.0.runtime.memory(), height)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn ending(&mut self, layout: u16, step: (i8, i16, i16)) -> Result<()> {
        let (_, cut, _) = step;
        let alt = self
            .0
            .runtime
            .memory()
            .read::<i8>(self.0.host.cues.progress + 2 * u32::from(layout))?
            != 0;
        if layout == 1 {
            match step {
                (1, 5, 330) => sphere::cocoon(&mut self.0.host, &mut self.0.runtime.memory())?,
                (1, 6..=8, 2) => ending::wind(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    [0., 0., -50.],
                    cut,
                )?,
                (2, 1, 600) if alt => {
                    ending::discharge(&mut self.0.host, &mut self.0.runtime.memory())?
                }
                (3, 0, 2) if alt => ending::lens(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    ending::Lens::SecondA,
                )?,
                (1, 2, 110) if !alt => self.point(Cue::Flash(0), [1500., -1150., -700.])?,
                (2, 0, 2) if !alt => ending::lens(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    ending::Lens::SecondB,
                )?,
                (2, 3, 2) if !alt => blast::rubble(&mut self.0.host, &mut self.0.runtime.memory())?,
                _ => {}
            }
            return Ok(());
        }
        let arc = if alt { 15 } else { 14 };
        match step {
            (1, 3, 202) | (1, 4..=8, 2) => {
                if !matches!(cut, 5 | 8) {
                    ending::energy(&mut self.0.host, &mut self.0.runtime.memory(), cut)?;
                }
                ending::wind(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    [0., 0., -50.],
                    cut,
                )?;
            }
            (2, 2, 15) => {
                effects::enchant::burst_at(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    [1483., -1147., -1532., 1.],
                )?;
            }
            (2, 9, 5) => ending::shot(&mut self.0.host, &mut self.0.runtime.memory())?,
            (2, 10, 46 | 105 | 135) => blast::columns::wave(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                [1500., -1000., -1800.],
            )?,
            (2, 10, 75) => blast::columns::wave(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                [1500., -1000., -1850.],
            )?,
            (2, 13, 20) => sphere::eye(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                [1465.3, -1103.5, -2006.7, 1.],
            )?,
            (3, 6, 10) if !alt => {
                blast::spark::start(
                    &mut self.0.host,
                    &mut self.0.runtime.memory(),
                    [1460., -1000., -1680., 1.],
                )?;
            }
            (4, 0, 2) => {
                effects::cut::start(&mut self.0.host, &mut self.0.runtime.memory(), 4, 0, 0)?;
            }
            (4, 12, 2) if alt => ending::lens(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                ending::Lens::First,
            )?,
            (4, 11, 2) if !alt => ending::lens(
                &mut self.0.host,
                &mut self.0.runtime.memory(),
                ending::Lens::First,
            )?,
            (4, _, 400) if cut == arc - 1 => self.life([1607.2, -3081.6, -12196.], false, false)?,
            (4, _, t @ (20 | 35 | 50 | 65 | 80 | 95)) if cut == arc => {
                let [x, z] = [
                    [1543.6, -12113.1],
                    [1460.8, -12049.5],
                    [1364.3, -12009.6],
                    [1260.8, -11996.],
                    [1157.3, -12009.6],
                    [1060.8, -12049.5],
                ][(t as usize - 20) / 15];
                self.life([x, -3081.6, z], false, false)?;
            }
            (4, _, 30) if cut == arc + 3 => self.life(
                if alt {
                    [1357., -3128., -12590.]
                } else {
                    [1355., -3139., -12575.]
                },
                false,
                true,
            )?,
            _ => {}
        }
        Ok(())
    }
}

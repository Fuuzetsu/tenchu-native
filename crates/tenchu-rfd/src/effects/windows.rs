//! Mission windows, spotlights and the item room's ten slats.
pub(in crate::effects) mod spot;
use super::{Frame, Material, Point, View};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result, darkness::areas::scenery::Windows};

const ITEM: u32 = 1;
const SPOT: u32 = 2;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    frame: Frame,
    area: Activity,
    signals: u32,
    mission: u32,
    event: i32,
    cut: i32,
}

fn schedule<S>(host: &mut Host<S>, ram: &mut Memory<'_>, kind: u32, size: u32) -> Result<u32> {
    let (update, draw) = match kind {
        ITEM => (op::StepItemWindow, op::DrawItemWindow),
        SPOT => (op::StepSpot, op::DrawSpot),
        _ => (op::StepWindow, op::DrawWindow),
    };
    let label = if kind == SPOT { *b"Spot" } else { *b"winl" };
    host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(update),
            alternate: callback(draw),
            group: 17,
            priority: 23000,
            label,
            size,
        },
    )
}

fn start<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    stage: u32,
    kind: u32,
) -> Result<u32> {
    if kind != ITEM && !matches!(stage, 1..=7 | 10 | 26) {
        return Ok(0);
    }
    let size = if matches!(stage, 1 | 4) { 44 } else { 48 };
    let task = schedule(host, ram, kind, size)?;
    if stage == 4 {
        ram.write(task + 40, bytes_of(&0x1000u32))?;
    }
    spot::place(host, ram, stage)?;
    Ok(task)
}

fn scroll(ram: &mut Memory<'_>, task: u32, stage: u32) -> Result<()> {
    let at = if matches!(stage, 1 | 4) {
        task + 32
    } else {
        task + 36
    };
    let [mut u, mut v] = ram.read::<[f32; 2]>(at)?;
    u += 0.01;
    if u >= 64. {
        u -= 64.;
    }
    if stage == 26 {
        v += 0.05;
        if v >= 64. {
            v -= 64.;
        }
    } else {
        v -= 0.1;
        if v <= 0. {
            v += 64.;
        }
    }
    ram.write(at, bytes_of(&[u, v]))?;
    if stage == 2 {
        let mut streak = ram.read::<f32>(task + 44)? - 1.1;
        if streak <= 0. {
            streak += 64.;
        }
        ram.write(task + 44, bytes_of(&streak))?;
    }
    Ok(())
}

struct Beam {
    stage: u32,
    eye: Vec3,
    flash: bool,
}

impl Beam {
    fn tint(&self, index: usize, distance: f32) -> u32 {
        let level = match self.stage {
            0 => 10,
            1 | 4 => 55,
            2 => match (self.flash, index) {
                (true, 0..=5 | 12..=17) => 30,
                (true, _) | (false, 0..=5) => 20,
                (false, 12..=17) => 0,
                _ => 10,
            },
            _ => 20,
        };
        let a = if distance < 100. {
            0
        } else if distance < 300. {
            ((distance - 100.) * 0.005 * level as f32) as u32
        } else {
            level
        };
        match self.stage {
            0 => a << 24 | 0x07606060,
            1 | 4 => a << 24 | 0x0c0c0c,
            2 => a << 24 | 0x373c41,
            26 => (a * 2) << 24 | 0x606060,
            _ => a << 24 | 0x606060,
        }
    }
    fn face(&self, view: &mut View, index: usize, points: [Vec3; 4]) {
        let v = points.map(|p| Vec3::new(p.x, -p.y, p.z));
        let tested = v.map(|p| view.test_point(p.extend(1.).to_array()));
        if tested.iter().all(|p| p.1) {
            return;
        }
        let distances = [self.eye.distance(v[1]), self.eye.distance(v[3])];
        if matches!(self.stage, 1 | 4) && distances.iter().any(|&d| d > 2000.) {
            return;
        }
        let end = match self.stage {
            1 | 4 => 0x0c0c0c,
            2 => 0x373c41,
            _ => 0x808080,
        };
        let color = [
            self.tint(index, distances[0]),
            end,
            self.tint(index, distances[1]),
            end,
        ];
        let uv = [
            [0.245, 0.245],
            [0.245, 0.495],
            [0.495, 0.245],
            [0.495, 0.495],
        ];
        let depth = if self.stage == 3 {
            tested[3].0
        } else {
            (v[0].z + v[1].z + v[2].z + v[3].z) / 4.
        };
        view.world_quad(depth, Material::Add(8), v, uv, color);
    }
    fn draw(&self, view: &mut View, art: &Windows, visible: impl Fn(Vec3) -> bool) {
        match art {
            Windows::Panes(grid) => {
                for pane in grid {
                    self.face(view, 0, pane.map(Vec3::from_array));
                }
            }
            Windows::Beams(rows) => {
                if self.stage == 6 && !visible(Vec3::from_array(rows[0][0])) {
                    return;
                }
                for (i, row) in rows.iter().enumerate() {
                    let mut points = row.map(Vec3::from_array);
                    if self.stage == 2 && i < 18 {
                        for p in &mut points {
                            p.x += 5426.;
                            p.z -= 665.;
                        }
                    }
                    if !matches!(self.stage, 0 | 10 | 26) && !visible(points[3]) {
                        continue;
                    }
                    for face in 0..4 {
                        let quad = std::array::from_fn(|slot| points[(face * 2 + slot) % 8]);
                        self.face(view, i, quad);
                    }
                }
            }
        }
    }
}

impl Input {
    fn visible(&self, host: &Host<impl ReadAt>, point: Vec3) -> bool {
        self.area.visible(point, &host.terrain, &host.files.regions)
    }
    fn step(
        &self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        task: u32,
        kind: u32,
        advance: bool,
    ) -> Result<u32> {
        if advance && (self.signals & 1 != 0 || kind == ITEM && ram.read::<u16>(task + 32)? != 0) {
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        if kind == SPOT {
            return self.spot(host, ram, task, advance);
        }
        let stage = if kind == ITEM {
            0
        } else {
            self.area.stage as u32
        };
        if advance {
            scroll(ram, task, stage)?;
            if stage == 2 {
                let flash = host.request(ram, op::Flashing, [0; 4])? as u16;
                ram.write(task + 32, bytes_of(&flash))?;
            }
        }
        if matches!(stage, 0 | 4 | 26) && self.mission & 1 != 0
            || stage == 4 && self.area.mask & ram.read::<u32>(task + 40)? == 0
        {
            return Ok(0);
        }
        let Some((_, art)) = host
            .files
            .regions
            .scenery
            .windows
            .iter()
            .find(|(id, _)| *id == stage)
        else {
            return Ok(0);
        };
        let beam = Beam {
            stage,
            eye: self.frame.camera(ram, 0)?.eye,
            flash: stage == 2 && ram.read::<u16>(task + 32)? != 0,
        };
        let split = stage == 10 && self.frame.split != 0;
        for half in 0..=usize::from(split) {
            let mut view = self.frame.view(ram, half)?;
            beam.draw(&mut view, art, |p| self.visible(host, p));
            self.frame.append(ram, &view)?;
        }
        Ok(u32::from(stage == 10))
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, _, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::StartWindows => start(host, ram, a, b),
        op::StartSpot => spot::start(host, ram, ram.read(a)?),
        _ => unreachable!(),
    }
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    service: u32,
) -> Result<()> {
    let kind = match service {
        op::StepSpot | op::DrawSpot => SPOT,
        op::StepItemWindow | op::DrawItemWindow => ITEM,
        _ => 0,
    };
    let advance = matches!(service, op::StepWindow | op::StepItemWindow | op::StepSpot);
    let input = Input {
        frame: host.cues.effects(ram, host.layout.flags)?,
        area: Activity::sample(host, ram)?,
        signals: ram.read(host.sky_data.signals)?,
        mission: ram.read(host.layout.mission_flags)?,
        event: ram.read::<i8>(host.sky_data.event)?.into(),
        cut: ram.read::<i16>(host.sky_data.cut)?.into(),
    };
    if input.step(host, ram, task, kind, advance)? != 0 {
        ram.write(host.cues.roles.view, bytes_of(&input.frame.split))?;
    }
    Ok(())
}

use super::{Material, Model, SecondaryMotion, Vertex, secondary};
use crate::{
    math::normalized,
    motion::{product, transform},
};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::{
    motion::Rig,
    scenery::BackgroundCloth,
    skin::{Character, Cloth, Strip},
};

const STEP: f32 = 1. / 7.;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Fabric {
    panels: Vec<[Line; 2]>,
    reset: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Line {
    positions: [Vec3; 8],
    velocities: [Vec3; 8],
    length: f32,
}

fn matrix(model: &Model, rig: &Rig, strip: &Strip) -> Mat4 {
    product(
        model.bone(strip.bone),
        Mat4::from_cols_array(&rig.bind[strip.bone]),
    )
}

fn point(matrix: Mat4, p: [f32; 3]) -> Vec3 {
    transform(matrix, Vec3::from(p).extend(1.)).truncate()
}

fn interpolate(start: Vec3, end: Vec3) -> [Vec3; 8] {
    let mut weight = 0f32;
    std::array::from_fn(|_| {
        let value = if weight >= 1. {
            end
        } else {
            start * (1. - weight) + end * weight
        };
        weight += STEP;
        value
    })
}

impl Line {
    fn new(strip: &Strip, matrix: Mat4) -> Self {
        let start = point(matrix, strip.start);
        let end = point(matrix, strip.end);
        Self {
            positions: interpolate(start, end),
            velocities: [Vec3::ZERO; 8],
            length: STEP * start.distance(end),
        }
    }

    fn step(&mut self, strip: &Strip, matrix: Mat4, wind: Vec3, floor: Option<f32>) {
        let offset = (Vec3::from(strip.end) - Vec3::from(strip.start)) * STEP;
        let step = transform(matrix, offset.extend(1.)).truncate() - matrix.w_axis.truncate();
        let old = self.positions;
        self.positions[0] = point(matrix, strip.start);
        self.velocities[0] = self.positions[0] - old[0];
        self.length = STEP * self.positions[0].distance(point(matrix, strip.end));
        let mut weight = 0.25;
        for (i, &previous) in old.iter().enumerate().skip(1) {
            let mut p = previous;
            if let Some(limit) = floor
                && p.y >= limit
            {
                p.y = limit;
            } else {
                p += self.velocities[i] * (1.25 - weight);
                let tension = 1. - strip.tension;
                p += step * ((1. - weight) * (tension * tension));
                p += wind * (0.5 + weight * strip.wind);
                p.y += 4. * strip.gravity;
            }
            self.constrain(i, p);
            weight += 0.25;
        }
    }

    fn constrain(&mut self, i: usize, p: Vec3) {
        let origin = self.positions[i - 1];
        let old = self.positions[i];
        self.positions[i] = origin + normalized(p - origin) * self.length;
        self.velocities[i] = self.positions[i] - old;
    }

    fn pose(&self, strip: &Strip, motion: SecondaryMotion, floor: Option<f32>) -> [Vec3; 8] {
        let mut points = self.positions;
        let gravity = 4. * strip.gravity;
        let pull = gravity / (self.length + gravity).max(f32::EPSILON);
        for i in 1..8 {
            let span = self.positions[i] - self.positions[i - 1];
            let velocity = self.velocities[i] * (1.25 - i as f32 * 0.25);
            let mut next = motion.link(span, velocity, Vec3::Y * span.length(), pull);
            let anchor = points[i - 1];
            if let Some(floor) = floor {
                next = secondary::limit(span, next, Vec3::Y, floor - anchor.y);
            }
            points[i] = anchor + next;
        }
        points
    }

    fn background(&mut self, strip: &Strip, wind: Vec3, fraction: &mut impl FnMut() -> f32) {
        self.velocities[0] = Vec3::from(strip.start) - self.positions[0];
        self.positions[0] = Vec3::from(strip.start);
        let mut weight = 0.25;
        for i in 1..8 {
            let mut p = self.positions[i] + self.velocities[i] * (1.25 - weight);
            p += wind * (0.5 + weight * strip.wind + 0.3 * fraction());
            p.y += 4. * strip.gravity;
            self.constrain(i, p);
            weight += 0.25;
        }
    }
}

impl Fabric {
    pub(crate) fn interpolate_pose(&mut self, previous: &Self, alpha: f32) {
        for (to, from) in self
            .panels
            .iter_mut()
            .flatten()
            .zip(previous.panels.iter().flatten())
        {
            for (point, old) in to.positions.iter_mut().zip(from.positions) {
                *point = old.lerp(*point, alpha);
            }
            for (v, old) in to.velocities.iter_mut().zip(from.velocities) {
                *v = old.lerp(*v, alpha);
            }
        }
    }

    pub(crate) fn initialize(&mut self) {
        self.reset = true;
    }

    fn new(cloth: &Cloth, model: &Model, rig: &Rig) -> Self {
        let panels = cloth
            .panels
            .iter()
            .map(|pair| pair.each_ref().map(|s| Line::new(s, matrix(model, rig, s))))
            .collect();
        Self {
            panels,
            reset: false,
        }
    }
}

pub(super) fn update(character: &Character, model: &mut Model, active: bool, wind: Vec3) {
    let (Some(cloth), Some(level)) = (&character.cloth, character.level(0)) else {
        return;
    };
    let mut fabric = std::mem::take(&mut model.cloth);
    let reset = fabric.reset;
    if fabric.panels.len() != cloth.panels.len() {
        fabric = Fabric::new(cloth, model, &level.rig);
    }
    let floor = (model.render_flags & 0x80000 != 0).then_some(model.translation.y - 0.2);
    for (lines, pair) in fabric.panels.iter_mut().zip(&cloth.panels) {
        for (line, strip) in lines.iter_mut().zip(pair) {
            let matrix = matrix(model, &level.rig, strip);
            if reset {
                let start = point(matrix, strip.start);
                let end = start + Vec3::Y * (line.length / STEP);
                line.positions = interpolate(start, end);
                line.velocities.fill(Vec3::ZERO);
            }
            if active {
                line.step(strip, matrix, wind, floor);
            }
        }
    }
    fabric.reset = false;
    model.cloth = fabric;
}

fn normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    normalized((b - a).cross(c - a))
}

pub(super) fn draw(
    character: &Character,
    model: &Model,
    palette: usize,
    motion: SecondaryMotion,
    emit: &mut impl FnMut(Material, [Vertex; 3]),
) {
    let (Some(cloth), Some(level)) = (&character.cloth, character.level(0)) else {
        return;
    };
    let initial;
    let fabric = if model.cloth.panels.len() == cloth.panels.len() {
        &model.cloth
    } else {
        initial = Fabric::new(cloth, model, &level.rig);
        &initial
    };
    let material = Material::new(
        palette + cloth.texture,
        model.render_flags,
        0x25c,
        false,
        true,
    );
    let floor = (model.render_flags & 0x80000 != 0).then_some(model.translation.y - 0.2);
    let extra = (motion.cloth && motion.strength > 0. && !model.cloth.panels.is_empty())
        .then_some((motion, floor));
    draw_panels(&fabric.panels, cloth, material, extra, emit)
}

fn draw_panels(
    panels: &[[Line; 2]],
    cloth: &Cloth,
    material: Material,
    extra: Option<(SecondaryMotion, Option<f32>)>,
    emit: &mut impl FnMut(Material, [Vertex; 3]),
) {
    for (lines, pair) in panels.iter().zip(&cloth.panels).rev() {
        let posed;
        let positions = if let Some((motion, floor)) = extra {
            posed = [0, 1].map(|side| lines[side].pose(&pair[side], motion, floor));
            posed.each_ref()
        } else {
            lines.each_ref().map(|l| &l.positions)
        };
        let [l, r] = positions;
        let mut vertices = [Vertex::default(); 16];
        for i in 0..8 {
            let normals = if i == 7 {
                [normal(r[i], l[i], l[i - 1]), normal(r[i - 1], r[i], l[i])]
            } else {
                [normal(l[i + 1], l[i], r[i]), normal(l[i], r[i], r[i + 1])]
            };
            for side in 0..2 {
                vertices[i * 2 + side] = Vertex {
                    position: positions[side][i],
                    normal: normals[side],
                    color: [1.; 4],
                    uv: pair[side].uv[i].map(|v| f32::from(v) / 4096.),
                    w: 1.,
                    screen: None,
                };
            }
        }
        for i in 2..16 {
            emit(
                material,
                [
                    vertices[i - 2 + (i & 1)],
                    vertices[i - 1 - (i & 1)],
                    vertices[i],
                ],
            );
        }
    }
}

/// BGCLTH. Only displayed strips advance. Each one reads Timer 0
/// seven times even when both the regional wind and all gusts are zero.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct StageCloth {
    entries: Vec<Backdrop>,
    mask: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Backdrop {
    last_update: u32,
    panels: Vec<[Line; 2]>,
}

impl StageCloth {
    pub(crate) fn tick(
        &mut self,
        data: &[BackgroundCloth],
        mask: u32,
        wind: &crate::wind::Wind,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.mask = mask;
        self.entries.resize_with(data.len(), Backdrop::default);
        for (state, entry) in self.entries.iter_mut().zip(data) {
            if entry.visibility & mask == 0 {
                continue;
            }
            if state.panels.len() != entry.cloth.panels.len() {
                // BGclothInitialize sets the right velocity explicitly.
                // Freshly allocated left strips start at rest in this port.
                state.panels = entry
                    .cloth
                    .panels
                    .iter()
                    .map(|pair| {
                        pair.each_ref()
                            .map(|strip| Line::new(strip, Mat4::IDENTITY))
                    })
                    .collect();
            }
            if m.game.paused || state.last_update == m.total_count {
                continue;
            }
            state.last_update = m.total_count;
            for (lines, pair) in state.panels.iter_mut().zip(&entry.cloth.panels) {
                for (line, strip) in lines.iter_mut().zip(pair) {
                    line.background(strip, wind.at(Vec3::from(strip.start)), &mut || {
                        m.random.fraction(timer())
                    });
                }
            }
        }
    }

    pub fn draw(&self, data: &[BackgroundCloth], emit: impl FnMut(usize, Material, [Vertex; 3])) {
        self.draw_in(data, u32::MAX, emit);
    }

    /// BgClothDispTask tests each SSP visibility bit before requesting
    /// its strips. Both views share one simulation of the active panels.
    pub fn draw_in(
        &self,
        data: &[BackgroundCloth],
        areas: u32,
        mut emit: impl FnMut(usize, Material, [Vertex; 3]),
    ) {
        let mask = self.mask & areas;
        for (i, (state, entry)) in self.entries.iter().zip(data).enumerate() {
            if entry.visibility & mask != 0 {
                // BGCLTH is submitted in Path2Group0Env, before ZbuffNormal.
                let mut material = Material::new(entry.cloth.texture, 0, 0x25c, false, true);
                material.alpha_test = 2;
                material.equal_depth = false;
                draw_panels(
                    &state.panels,
                    &entry.cloth,
                    material,
                    None,
                    &mut |mat, tri| emit(i, mat, tri),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::Mission, wind::Wind};
    use tenchu_assets::pixels::Image;

    #[test]
    fn wind_moves_each_column_once_per_count_and_preserves_attachment_length() {
        let column = |x| Strip {
            bone: 0,
            start: [x, 0., 0.],
            end: [x, 70., 0.],
            tension: 1.,
            gravity: 0.,
            wind: 2.,
            uv: [[0; 2]; 8],
        };
        let data = [BackgroundCloth {
            visibility: 4,
            cloth: Cloth {
                texture: 0,
                panels: vec![[column(0.), column(30.)]],
            },
            texture: Image {
                size: [1, 1],
                rgba: vec![255; 4],
            },
        }];
        let mut state = StageCloth::default();
        let mut m = Mission::new(0, 1);
        m.total_count = 7;
        let mut wind = Wind::new(0);
        wind.speed = Vec3::X * 5.;
        state.tick(&data, 2, &wind, &mut m, &mut || panic!());
        state.draw(&data, |_, _, _| panic!());
        let mut n = 0;
        state.tick(&data, 4, &wind, &mut m, &mut || {
            n += 1;
            0
        });
        assert_eq!(n, 14);
        let positions = state.entries[0].panels[0][0].positions;
        assert_eq!(positions[0], Vec3::ZERO);
        assert!(positions[1].abs_diff_eq(Vec3::new(4.472136, 8.944272, 0.), 1e-5));
        assert!(
            positions
                .windows(2)
                .all(|pair| (pair[0].distance(pair[1]) - 10.).abs() < 1e-5)
        );
        state.tick(&data, 4, &wind, &mut m, &mut || panic!());
        m.game.paused = true;
        m.total_count += 1;
        state.tick(&data, 4, &wind, &mut m, &mut || panic!());
        let mut triangles = 0;
        state.draw_in(&data, 2, |_, _, _| panic!());
        state.draw_in(&data, 4, |_, _, tri| {
            if triangles == 0 {
                assert_eq!(tri[0].position, Vec3::ZERO);
                assert_eq!(tri[1].position, Vec3::X * 30.);
                assert_eq!(tri[2].position, positions[1]);
                assert!(tri[0].normal.abs_diff_eq(Vec3::Z, 1e-6));
            }
            triangles += 1;
        });
        assert_eq!(triangles, 14);
        m.game.paused = false;
        state.tick(&data, 4, &wind, &mut m, &mut || 0);
        assert_ne!(state.entries[0].panels[0][0].positions, positions);
    }
}

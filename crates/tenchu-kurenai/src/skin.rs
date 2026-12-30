//! Character dynamics advance on game ticks. Drawing only reads model state.
mod attachment;
mod cloth;
mod packet;
mod secondary;
pub use secondary::SecondaryMotion;
mod visibility;
pub use attachment::Attachments;
pub use cloth::{Fabric, StageCloth};
pub use packet::ModelView;
pub use visibility::{RigidGroup, intersects_view};
pub(crate) use visibility::{clip_flags, rigid_in_view};
pub mod shadow;
mod shapes;
pub use shapes::Shape;

use crate::random::Random;
use crate::{
    cutscene::cast::{Placement, Prop},
    motion::{Model, orientation, product, transform},
};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::{
    motion::{BONES, Rig},
    skin::{Batch, Character, Geometry, Mesh, Point, Skin},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
    pub color: [f32; 4],
    /// Homogeneous weight for STQ interpolation. Most vertices have W = 1.
    pub w: f32,
    /// Absolute GS XYZ before FTOI4 and unrounded reciprocal W when
    /// the VU transforms this point with a precomposed camera matrix.
    pub screen: Option<[f32; 4]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Material {
    pub texture: Option<usize>,
    /// Depth-writing threshold on a 0..255 alpha scale.
    pub alpha_test: u8,
    pub equal_depth: bool,
    pub rgb_only: bool,
    pub blend: bool,
    pub cull: bool,
    pub lit: bool,
    pub scissor: bool,
    pub flags: u32,
    pub primitive: u16,
}

impl Material {
    fn batch(batch: &Batch, palette: usize, flags: u32, legacy: bool) -> Self {
        let mut m = Self::new(
            palette + batch.texture,
            flags,
            batch.primitive,
            legacy,
            batch.colors.is_none(),
        );
        m.scissor = batch.scissor;
        m
    }

    fn new(texture: usize, flags: u32, primitive: u16, legacy: bool, lit: bool) -> Self {
        Self {
            texture: Some(texture),
            alpha_test: if legacy {
                2
            } else if flags & 0x10000 != 0 {
                128
            } else if flags & 0x20000 != 0 {
                8
            } else {
                192
            },
            equal_depth: !legacy,
            rgb_only: if legacy {
                flags & 1 != 0
            } else {
                flags & 0x20000 == 0
            },
            blend: primitive & 0x40 != 0,
            cull: legacy,
            lit,
            scissor: false,
            primitive,
            flags,
        }
    }
}

type Matrices = [Mat4; BONES + 2];

fn joint(model: &Model, rig: &Rig, i: usize) -> Mat4 {
    let j = if i >= BONES { i - 17 } else { i };
    product(model.bone(i), Mat4::from_cols_array(&rig.bind[j]))
}

/// Follow a point in bind space without depending on either camera's LOD.
pub fn bind_matrix(skin: &Skin, model: &Model, index: usize) -> Option<Mat4> {
    let Geometry::Character(character) = &skin.geometry else {
        return None;
    };
    let base = character.level(0)?;
    (index < BONES + 2).then(|| joint(model, &base.rig, index))
}

fn matrices(model: &Model, rig: &Rig) -> Matrices {
    std::array::from_fn(|i| joint(model, rig, i))
}

fn deform(p: &Point, bones: &[Mat4], projection: Option<&[Mat4]>) -> Vertex {
    let [a, b] = p.bones.map(usize::from);
    let position = Vec3::from(p.position).extend(1.);
    let pose = |matrices: &[Mat4]| {
        let first = transform(matrices[a], position);
        if p.weights == [4096, 0] {
            first
        } else {
            let [wa, wb] = p.weights.map(|v| f32::from(v) / 4096.);
            first * wa + transform(matrices[b], position) * wb
        }
    };
    let world = pose(bones);
    // The VU uses the first matrix alone for a two-bone normal.
    Vertex {
        position: world.truncate() / world.w,
        normal: transform(bones[a], Vec3::from(p.normal).extend(0.)).truncate(),
        uv: [0.; 2],
        color: [1.; 4],
        w: world.w,
        screen: projection.map(|m| ModelView::divide(pose(m)).to_array()),
    }
}

enum Points<'a> {
    Original,
    Blend(&'a Mesh, f32),
    Adjust(&'a dyn Fn(usize, Point) -> Point),
}

fn emit_mesh(
    mesh: &Mesh,
    bones: &[Mat4],
    palette: usize,
    flags: u32,
    points: Points<'_>,
    view: Option<(&ModelView, &[Mat4])>,
    emit: &mut impl FnMut(Material, [Vertex; 3], Option<(&Batch, [usize; 3])>),
) {
    let mut vertices = [Vertex::default(); 72];
    for (index, batch) in mesh.iter().enumerate() {
        let material = Material::batch(batch, palette, flags, bones.len() == 1);
        // Scissored batches retain the undivided position for Z cuts.
        let projection = view.filter(|_| !material.scissor).map(|(_, m)| m);
        if let Points::Blend(target, amount) = points {
            let mix = |a: [f32; 3], b: [f32; 3]| {
                (Vec3::from(a) * (1. - amount) + Vec3::from(b) * amount).to_array()
            };
            for (dst, (a, b)) in vertices
                .iter_mut()
                .zip(batch.points.iter().zip(&target[index].points))
            {
                *dst = deform(
                    &Point {
                        position: mix(a.position, b.position),
                        normal: mix(a.normal, b.normal),
                        ..*b
                    },
                    bones,
                    projection,
                );
            }
        } else if let Points::Adjust(adjust) = points {
            for (dst, p) in vertices.iter_mut().zip(&batch.points) {
                *dst = deform(&adjust(batch.texture, *p), bones, projection);
            }
        } else {
            for (dst, p) in vertices.iter_mut().zip(&batch.points) {
                *dst = deform(p, bones, projection);
            }
        }
        if let Some(colors) = &batch.colors {
            for (v, rgb) in vertices.iter_mut().zip(colors) {
                let [r, g, b] = rgb.map(|c| c.trunc() / 128.);
                v.color = [r, g, b, 1.];
            }
        }
        let suppressed = if material.scissor
            && let Some((view, projection)) = view
        {
            view.fans(
                batch,
                &mut vertices,
                projection[0],
                material,
                &mut |m, t| emit(m, t, None),
            )
        } else {
            [false; 72]
        };
        let vertex = |i: usize| {
            let corner = batch.corners[i];
            Vertex {
                uv: corner.uv,
                ..vertices[usize::from(corner.index)]
            }
        };
        for indices in triangle_indices(batch) {
            if !suppressed[indices[2]] {
                emit(material, indices.map(vertex), Some((batch, indices)));
            }
        }
    }
}

/// The GS advances a strip even at suppressed corners.
pub fn triangle_indices(batch: &Batch) -> impl Iterator<Item = [usize; 3]> + '_ {
    let list = batch.primitive & 7 == 3;
    (2..batch.corners.len())
        .step_by(if list { 3 } else { 1 })
        .filter(move |&i| list || !batch.corners[i].skip)
        .map(move |i| {
            let parity = if list { 0 } else { i & 1 };
            [i - 2 + parity, i - 1 - parity, i]
        })
}

pub(crate) fn draw_distance(model: &Model, eye: Vec3, focal_length: f32) -> f32 {
    if model.flags & 0x80000000 != 0 {
        eye.distance_squared(model.translation)
    } else {
        eye.distance_squared(model.position) / (focal_length / 450.)
    }
}

fn lod(character: &Character, model: &Model, eye: Vec3, focal_length: f32) -> Option<usize> {
    let mut lod = model.lod;
    if lod != 0 && lod & 0x80 == 0 {
        let distance = draw_distance(model, eye, focal_length);
        lod = match (distance - 40000.) as i32 {
            ..250000 => 1,
            250000..1000000 => 2,
            1000000..25000000 => 3,
            _ => return None,
        };
    }
    if lod & 3 >= 2 {
        // The file mapper shifts after the final bit, then LOD shifts by 7.
        // This leaves model slots 0..3 in availability bits 5..2, reversed.
        let mask = character
            .levels
            .iter()
            .enumerate()
            .fold(0, |bits, (i, level)| {
                bits | (u32::from(level.is_some()) << (5 - i))
            });
        let desired = 1u32.wrapping_shl(lod.into());
        if mask & desired == 0 {
            lod -= 1;
            if mask & (desired >> 1) == 0 {
                lod -= 1;
            }
        }
        lod = lod.max(1);
    }
    Some(usize::from(lod & 3))
}

/// Distance and hide flags at request time. View clipping is handled by the renderer.
pub fn visible(skin: &Skin, model: &Model, eye: Vec3, in_cutscene: bool) -> bool {
    !model.skipped_request
        && model.render_flags & 0x3000 == 0
        && in_range(skin, eye.distance_squared(model.position), in_cutscene)
}

/// Camera range at skin request time, using squared world distance.
pub fn in_range(skin: &Skin, distance: f32, in_cutscene: bool) -> bool {
    let near = if matches!(skin.resource, 20 | 36) {
        14400.
    } else {
        1225.
    };
    distance <= 16000000. && (in_cutscene || distance > near)
}

/// Advance a submitted model once on a running simulation tick. Calls to
/// draw can then be repeated without consuming another animation frame.
pub fn advance(
    skin: &Skin,
    model: &mut Model,
    eye: Vec3,
    focal_length: f32,
    wind: Vec3,
    random: &mut Random,
    timer: &mut impl FnMut() -> u16,
) {
    let Geometry::Character(character) = &skin.geometry else {
        return;
    };
    if model.render_flags & 0x3000 != 0 {
        return;
    }
    model.camera_distance_squared = draw_distance(model, eye, focal_length);
    let active = model.flags & 0x40000000 != 0;
    model.flags &= !0x40000000;
    if let Some(lod) = lod(character, model, eye, focal_length) {
        let passes = if model.render_flags & 0x18000 != 0 {
            2
        } else {
            1
        };
        for _ in 0..passes {
            if active {
                shapes::update(character, model, lod);
            }
            attachment::update(character, model, active, wind, random, timer);
        }
        cloth::update(character, model, active, wind);
    }
}

pub fn draw(
    skin: &Skin,
    model: &Model,
    eye: Vec3,
    focal_length: f32,
    emit: impl FnMut(Material, [Vertex; 3]),
) {
    draw_with_motion(
        skin,
        model,
        eye,
        focal_length,
        SecondaryMotion::default(),
        emit,
    );
}

pub fn draw_with_motion(
    skin: &Skin,
    model: &Model,
    eye: Vec3,
    focal_length: f32,
    motion: SecondaryMotion,
    emit: impl FnMut(Material, [Vertex; 3]),
) {
    draw_with_body(skin, model, eye, focal_length, motion, |_, _| false, emit)
}

/// The base mesh shares a palette and pose with expressions and optional parts.
pub struct Body<'a> {
    pub lod: usize,
    pub mesh: &'a Mesh,
    pub bones: &'a [Mat4],
    view: Option<(&'a ModelView, &'a [Mat4])>,
    palette: usize,
    flags: u32,
}

impl Body<'_> {
    /// Submit this body's native triangles with their matching bind positions.
    /// Legacy scissor fans can introduce corners outside the source mesh.
    pub fn draw(&self, emit: impl FnMut(Material, [Vertex; 3], Option<[Vec3; 3]>)) {
        self.submit(Points::Original, emit);
    }

    /// Apply cosmetic offsets before skinning and projection. Paint keeps the
    /// original bind positions so it follows the deformed surface.
    pub fn draw_adjusted(
        &self,
        adjust: impl Fn(usize, Point) -> Point,
        emit: impl FnMut(Material, [Vertex; 3], Option<[Vec3; 3]>),
    ) {
        self.submit(Points::Adjust(&adjust), emit);
    }

    fn submit(
        &self,
        points: Points<'_>,
        mut emit: impl FnMut(Material, [Vertex; 3], Option<[Vec3; 3]>),
    ) {
        emit_mesh(
            self.mesh,
            self.bones,
            self.palette,
            self.flags,
            points,
            self.view,
            &mut |m, t, source| {
                let bind = source.map(|(batch, indices)| {
                    indices.map(|j| {
                        Vec3::from(batch.points[usize::from(batch.corners[j].index)].position)
                    })
                });
                emit(m, t, bind);
            },
        );
    }

    pub fn material(&self, index: usize) -> Material {
        Material::batch(&self.mesh[index], self.palette, self.flags, false)
    }
}

/// Replace only the body draw when the callback returns true.
pub fn draw_with_body<F: FnMut(Material, [Vertex; 3])>(
    skin: &Skin,
    model: &Model,
    eye: Vec3,
    focal_length: f32,
    motion: SecondaryMotion,
    body: impl FnOnce(Body<'_>, &mut F) -> bool,
    emit: F,
) {
    draw_character(skin, model, (eye, focal_length), None, motion, body, emit)
}

impl ModelView {
    /// As for draw_with_body, with precomposed VU matrices on native meshes.
    pub fn draw_with_body<F: FnMut(Material, [Vertex; 3])>(
        &self,
        skin: &Skin,
        model: &Model,
        motion: SecondaryMotion,
        body: impl FnOnce(Body<'_>, &mut F) -> bool,
        emit: F,
    ) {
        draw_character(
            skin,
            model,
            (self.eye, self.focal_length),
            Some(self),
            motion,
            body,
            emit,
        )
    }
}

fn draw_character<F: FnMut(Material, [Vertex; 3])>(
    skin: &Skin,
    model: &Model,
    (eye, focal_length): (Vec3, f32),
    view: Option<&ModelView>,
    motion: SecondaryMotion,
    body: impl FnOnce(Body<'_>, &mut F) -> bool,
    mut emit: F,
) {
    let Geometry::Character(character) = &skin.geometry else {
        return;
    };
    if model.render_flags & 0x3000 != 0 {
        return;
    }
    let Some(lod) = lod(character, model, eye, focal_length) else {
        return;
    };
    let Some(level) = character.level(lod) else {
        return;
    };
    let bones = matrices(model, &level.rig);
    let mut palette = (model.palette as usize & 3) * skin.texture_slots;
    if palette >= skin.textures.len() {
        palette = 0;
    }
    // skin_draw.c installs camera × (bone × bind) once per palette.
    // The VU blends the resulting homogeneous positions before DIV.
    let compose = |bones: &Matrices| view.map(|v| bones.map(|b| product(v.matrix, b)));
    let clip = compose(&bones);
    let projection = view.zip(clip.as_ref().map(Matrices::as_slice));
    let replaced = body(
        Body {
            lod,
            mesh: &level.mesh,
            bones: &bones,
            view: projection,
            palette,
            flags: model.render_flags,
        },
        &mut emit,
    );
    let mut submit = |mesh: &Mesh, blend: Option<(&Mesh, f32)>| {
        emit_mesh(
            mesh,
            &bones,
            palette,
            model.render_flags,
            blend.map_or(Points::Original, |(target, amount)| {
                Points::Blend(target, amount)
            }),
            projection,
            &mut |m, t, _| emit(m, t),
        )
    };
    if !replaced {
        submit(&level.mesh, None);
    }
    if lod < 2 && model.render_flags & 0x10 == 0 {
        for (channel, shape) in model.shapes.iter().enumerate() {
            if model.parts & (0x100 << channel) != 0
                && let Some(source) = character.shape(lod, channel, shape.source as usize)
                && let Some(target) = character.shape(lod, channel, shape.target as usize)
            {
                if lod != 0 {
                    submit(if shape.blend > 0.5 { target } else { source }, None);
                } else if shape.blend >= 1. {
                    submit(target, None);
                } else {
                    let mix = shape.blend > 0. && !std::ptr::eq(source, target);
                    submit(source, mix.then_some((target, shape.blend)));
                }
            }
        }
    }
    for (i, mesh) in character.optional.iter().enumerate() {
        if model.parts & (1 << i) != 0
            && let Some(mesh) = mesh
        {
            submit(mesh, None);
        }
    }
    if model.parts & 0x2000 != 0
        && lod < 2
        && let Some(mesh) = character.detail[lod]
            .as_ref()
            .or(character.detail[0].as_ref())
    {
        submit(mesh, None);
    }
    if model.parts & 0x1000 != 0
        && let Some(base) = character.level(0)
    {
        for (i, data) in character.attachments.iter().enumerate() {
            if let Some(data) = data {
                let local = model.attachments.matrices(
                    model,
                    &base.rig,
                    i,
                    data,
                    motion.attachment(skin.resource, data.parent),
                );
                let clip = compose(&local);
                emit_mesh(
                    &data.level.mesh,
                    &local,
                    palette,
                    model.render_flags,
                    Points::Original,
                    view.zip(clip.as_ref().map(Matrices::as_slice)),
                    &mut |m, t, _| emit(m, t),
                );
            }
        }
    }
    cloth::draw(character, model, palette, motion, &mut emit);
}

/// Cutscene items can follow a character or stand at a fixed world position.
pub fn prop_matrix(prop: &Prop, owner: &Model) -> Option<Mat4> {
    if !prop.visible {
        return None;
    }
    Some(match prop.placement {
        Placement::Bone(bone) => owner.mount_matrix(bone),
        Placement::Fixed(start) => orientation(Vec3::Y * start.yaw, start.position.into()),
    })
}

/// Rigid legacy models use the owning task's world matrix directly.
pub fn draw_weapon(skin: &Skin, matrix: Mat4, emit: impl FnMut(Material, [Vertex; 3])) {
    draw_object(skin, matrix, None, emit);
}

fn draw_object(
    skin: &Skin,
    matrix: Mat4,
    view: Option<(&ModelView, &[Mat4])>,
    mut emit: impl FnMut(Material, [Vertex; 3]),
) {
    if let Geometry::Object { mesh, flags, .. } = &skin.geometry {
        emit_mesh(
            mesh,
            &[matrix],
            0,
            u32::from(*flags),
            Points::Original,
            view,
            &mut |m, t, _| emit(m, t),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonunit_weight_preserves_homogeneous_position_and_first_normal() {
        let p = Point {
            position: [4., 0., 0.],
            normal: [1., 0., 0.],
            bones: [0, 1],
            weights: [2048, 1024],
        };
        let mut second = Mat4::from_rotation_z(std::f32::consts::PI);
        second.w_axis = glam::Vec4::new(8., 0., 0., 1.);
        let bones = [Mat4::IDENTITY, second];
        let camera = crate::projection::Projection::player(
            crate::player::View {
                eye: Vec3::NEG_Z * 128.,
                ..Default::default()
            },
            450.,
        );
        let combined = bones.map(|m| product(camera.matrix, m));
        let v = deform(&p, &bones, Some(&combined));
        // W before DIV is 128 * (2048 + 1024) / 4096.
        let screen = v.screen.unwrap();
        assert_eq!(screen[3], 1. / 96.);
        assert_eq!(screen[0], 2048. + 4. * 450. / 128.);
        assert_eq!(v.position.x, 4.);
        assert_eq!(v.w, 0.75);
        assert_eq!(v.normal, Vec3::X);
    }
}

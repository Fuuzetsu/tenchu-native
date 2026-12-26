//! The clip length counts half-frames. Banked clips keep the sampled
//! positions before the rotation keys. External clips interleave 30 keys.
use super::{
    rotation::{self, Quaternion},
    *,
};
mod actor;
mod bank;
pub(crate) mod cinematic;
pub(crate) mod death;
mod rig;
pub(crate) mod styles;
pub use actor::AnimationClock;
pub(crate) use actor::clip;
pub(crate) use rig::Rig;
pub(crate) mod step;

const HOLD: u32 = 1;
const DISABLE: u32 = 2;
const FINISHED: u32 = 4;
const NO_TRANSLATION: u32 = 16;
const FIXED: u32 = 32;
pub(super) const OLD: u32 = 0x6d444c4f;
pub(super) const NEW: u32 = 0x6d57454e;
const SLOW: [f32; 8] = [1., 0.4, 0.3, 0.2, 0.1, 0.03125, 0.015625, 0.0078125];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Scene {
    pub(super) mode: u32,
    pub(super) device: u32,
    pub(super) scratch: u32,
    pub(super) flags: u32,
    pub(super) active: u32,
    pub(super) display: u32,
    pub(super) index: u32,
    resources: u32,
    files: u32,
    bounds: u32,
    frames: i32,
}

pub(crate) fn blend_duration(ram: &mut Memory<'_>, context: u32, frames: i32) -> Result<()> {
    ram.write(
        context + std::mem::offset_of!(Scene, frames) as u32,
        bytemuck::bytes_of(&frames),
    )
}

type Key = [i16; 4];
type Position = [f32; 3];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Bone {
    transform: Matrix,
    rotation: Quaternion,
    position: Key,
    adjustment: Key,
    translate: u8,
    blend: u8,
    evaluated: u8,
    reserved: [u8; 13],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Description {
    names: [u8; 64],
    inverse_bind: Matrix,
    bind: Matrix,
    external_position: Position,
    parent: i8,
    child: i8,
    sibling: i8,
    palette: i8,
    joint: i8,
    reserved: [u8; 15],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Playback {
    bones: i8,
    ended: u8,
    repeat: u8,
    reserved: u8,
    frame: i16,
    clip: i16,
    bank_id: i16,
    unused: i16,
    time: f32,
    speed: f32,
    base_speed: f32,
    length: i16,
    apply: u8,
    new_motion: u8,
    padding: u8,
    blending: u8,
    padding2: [u8; 2],
    root: Position,
    reserved2: f32,
    blend_time: f32,
    blend_frames: i8,
    blend_enabled: u8,
    previous_clip: i16,
    previous_frame: i16,
    reserved3: i16,
    previous_bank: u32,
    external: u8,
    padding3: [u8; 3],
    external_motion: u32,
}

fn interpolate(a: Position, b: Position, t: f32) -> Position {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn unpack(k: Key) -> Quaternion {
    k.map(|n| f32::from(n) * (1. / 30000.))
}
fn position([x, y, z, _]: Key) -> Position {
    [x, y, z].map(|n| f32::from(n) * (1. / 32.))
}
fn external_rotation(k: Key) -> Quaternion {
    let [x, y, z, w] = k.map(|n| f32::from(n) * (1. / 4096.));
    [-x, y, -z, -w]
}
fn external_position(k: Key) -> Position {
    let [x, y, z] = position(k);
    [x, -y, z]
}

struct Clip {
    bank: u32,
    tracks: u32,
    frames: i16,
}

impl Clip {
    fn read(ram: &Memory<'_>, bank: u32, index: i32) -> Result<Self> {
        let header = bank.wrapping_add(ram.read(bank.wrapping_add_signed((index + 2) * 4))?);
        Ok(Self {
            bank,
            tracks: header + 16,
            frames: ram.read(header + 6)?,
        })
    }

    fn track(&self, ram: &Memory<'_>, joint: i8) -> Result<u32> {
        Ok(self
            .bank
            .wrapping_add(ram.read(self.tracks.wrapping_add_signed(i32::from(joint) * 4))?))
    }
}

impl Playback {
    fn interpolate(&self) -> bool {
        self.speed < 1. && (self.ended == 0 || self.repeat != 0)
    }

    fn next_inside(&self) -> bool {
        i32::from(self.frame) * 2 + 2 < i32::from(self.length)
    }

    fn banked(
        &self,
        ram: &Memory<'_>,
        clip: &Clip,
        d: &Description,
        bone: &mut Bone,
        imported: Option<&styles::PlayerMotion>,
    ) -> Result<(Position, Quaternion)> {
        let track = clip.track(ram, d.joint)?;
        let [translate, rotate] = ram.read::<[u8; 2]>(track)?;
        let base = track + 2;
        let rotations = (base + 8)
            .wrapping_add_signed(i32::from(translate) * ((i32::from(clip.frames) + 1) / 2 - 1) * 8);
        let sample = |address: u32, animated: u8| {
            address.wrapping_add_signed(if animated != 0 {
                i32::from(self.frame) * 8
            } else {
                0
            })
        };
        let p = sample(base, translate);
        let r = sample(rotations, rotate);
        let borrowed = imported.and_then(|m| m.rotation(self, d.joint));
        let mut q = match borrowed {
            Some(q) => q,
            None => unpack(ram.read(r)?),
        };
        let mut pos = if match d.joint {
            1 => self.apply != 0,
            4 | 6 => true,
            _ => translate != 0,
        } {
            position(ram.read(p)?)
        } else {
            let [x, y, z, _] = d.bind[3];
            [x, y, z]
        };
        if self.blending != 0 {
            let t = self.blend_time / (f32::from(self.blend_frames) * 0.5);
            if bone.blend != 0 {
                q = rotation::slerp(bone.rotation, q, t);
            }
            if bone.translate != 0 {
                pos = interpolate(position(bone.position), pos, t);
            }
        } else if self.interpolate() {
            let t = self.time - f32::from(self.frame);
            if borrowed.is_none() && rotate != 0 && bone.blend != 0 {
                // The last rotation wraps. The position sample never does.
                let next = if self.next_inside() {
                    r + 8
                } else if self.repeat != 0 {
                    rotations
                } else {
                    r
                };
                q = rotation::slerp(q, unpack(ram.read(next)?), t);
            }
            if translate != 0 {
                let next = if self.next_inside() { p + 8 } else { p };
                pos = interpolate(pos, position(ram.read(next)?), t);
            }
        }
        bone.rotation = rotation::multiply(q, unpack(bone.adjustment));
        for (v, slot) in pos.into_iter().zip(&mut bone.position) {
            *slot = (v * 32.) as i32 as i16;
        }
        Ok((pos, bone.rotation))
    }

    fn external_pose(&self, ram: &Memory<'_>, d: &Description) -> Result<(Position, Quaternion)> {
        let keys = (self.external_motion + 16).wrapping_add_signed(i32::from(self.frame) * 30 * 8);
        let mut pos = d.external_position;
        let mut q = [0., 0., 0., 1.];
        let angle = match d.joint {
            0 => Some(0),
            1 => Some(2),
            5 => Some(4),
            7 => Some(6),
            8..=30 => Some(d.joint as u32 - 1),
            _ => None,
        };
        let point = match d.joint {
            1 => Some(1),
            4 => Some(3),
            6 => Some(5),
            _ => None,
        };
        let t = self.time - f32::from(self.frame);
        let step = if self.next_inside() { 30 * 8 } else { 0 };
        if let Some(i) = angle {
            let at = keys + 8 * i;
            q = external_rotation(ram.read(at)?);
            if self.interpolate() {
                q = rotation::slerp(q, external_rotation(ram.read(at + step)?), t);
            }
        }
        if let Some(i) = point {
            let at = keys + 8 * i;
            pos = external_position(ram.read(at)?);
            if self.interpolate() {
                pos = interpolate(pos, external_position(ram.read(at + step)?), t);
            }
        }
        Ok((pos, q))
    }

    fn finish_blend(&mut self) -> bool {
        if self.blending == 0 || self.blend_frames <= 0 {
            return false;
        }
        self.blend_time += self.speed;
        if self.blend_time as i32 >= i32::from(self.blend_frames) / 2 {
            self.blend_time = 0.;
            self.blending = 0;
        }
        true
    }

    fn advance_time(&mut self) {
        let last = i32::from(self.length) - 1;
        if self.ended != 0 {
            if self.repeat != 0 {
                self.ended = 0;
                self.time = 0.;
            } else {
                self.time = last as f32 * 0.5;
            }
        }
        if self.ended == 0 {
            self.time += self.speed;
        }
        if (self.time * 2.) as i32 > last {
            self.time = last as f32 * 0.5;
            self.ended = 1;
        }
        self.frame = self.time as i32 as i16;
    }
}

fn bounds(bones: &[Bone], world: Matrix) -> [Position; 2] {
    let mut low = [1000000.; 3];
    let mut high = [-1000000.; 3];
    for bone in bones {
        let v = bone.transform[3];
        for i in 0..3 {
            if v[i] < low[i] {
                low[i] = v[i];
            }
            if v[i] > high[i] {
                high[i] = v[i];
            }
        }
    }
    [low, high].map(|[x, y, z]| {
        let [x, y, z, w] = math::transform(&world, [x, y, z, 1.]);
        [x / w, y / w, z / w]
    })
}

/// Reuse the animated joint transforms with the new mesh's own inverse bind.
/// Neither file order nor the raw palette slot is a joint identity.
pub(super) fn dress(ram: &mut Memory<'_>, source: u32, mesh: u32) -> Result<bool> {
    let mut joints = [None; 31];
    let from = ram.read::<u32>(source + 0x938)?;
    let to = ram.read::<u32>(mesh + 0x938)?;
    for i in 0..u32::from(ram.read::<u8>(source + 0x1890)?) {
        let d: Description = ram.read(from + i * 224)?;
        if let Some(j) = joints.get_mut(d.joint as usize) {
            *j = Some(ram.read::<Matrix>(source + 0x940 + i * 112)?);
        }
    }
    for i in 0..u32::from(ram.read::<u8>(mesh + 0x1890)?) {
        let d: Description = ram.read(to + i * 224)?;
        let Some(Some(joint)) = joints.get(d.joint as usize) else {
            return Ok(false);
        };
        ram.write(mesh + 0x940 + i * 112, bytes_of(joint))?;
        if d.palette >= 0 {
            let palette = math::multiply(d.inverse_bind, *joint);
            ram.write(mesh + 0x330 + d.palette as u32 * 64, bytes_of(&palette))?;
        }
    }
    Ok(true)
}

fn evaluate(
    ram: &mut Memory<'_>,
    mesh: u32,
    state: &mut Playback,
    bones: &mut [Bone],
    clip: Option<&Clip>,
    imported: Option<&styles::PlayerMotion>,
) -> Result<()> {
    let skeleton = ram.read::<u32>(mesh + 0x938)?;
    for i in 0..bones.len() {
        let d: Description = ram.read(skeleton + i as u32 * size_of::<Description>() as u32)?;
        let bone = &mut bones[i];
        bone.evaluated = 0;
        let (point, q) = if let Some(clip) = clip {
            state.previous_bank = clip.bank;
            state.previous_clip = state.clip;
            state.previous_frame = state.frame;
            state.banked(ram, clip, &d, bone, imported)?
        } else {
            state.external_pose(ram, &d)?
        };
        if d.joint == 1 {
            state.root = point;
        }
        let mut local = rotation::matrix(q);
        local[3][..3].copy_from_slice(&point);
        if d.parent >= 0 {
            let parent = bones
                .get(d.parent as usize)
                .ok_or("Invalid RFD bone parent")?;
            local = math::multiply(local, parent.transform);
        }
        bones[i].transform = local;
        if d.palette >= 0 {
            if d.palette >= 24 {
                return Err("Invalid RFD bone palette index".into());
            }
            let palette = math::multiply(d.inverse_bind, local);
            ram.write(mesh + 0x330 + d.palette as u32 * 64, bytes_of(&palette))?;
        }
    }
    ram.write(mesh + 0x940, bytemuck::cast_slice(bones))
}

pub(super) fn play(
    ram: &mut Memory<'_>,
    mesh: u32,
    [device, scratch, split, active]: [u32; 4],
    imported: Option<&styles::PlayerMotion>,
) -> Result<()> {
    let bank = ram.read::<u32>(mesh + 0x930)?;
    let mut state: Playback = ram.read(mesh + 0x1890)?;
    if state.external == 0 && bank == 0 {
        return Ok(());
    }
    let mut storage: [Bone; 35] = ram.read(mesh + 0x940)?;
    let bones = storage
        .get_mut(..state.bones as usize)
        .ok_or("Invalid RFD bone count")?;
    if state.external != 0 {
        state.external_motion = bank;
        // External interpolation sees the previous length until after evaluation.
        evaluate(ram, mesh, &mut state, bones, None, None)?;
        if bank != 0 && !state.finish_blend() {
            state.length = ram.read(bank + 6)?;
            state.advance_time();
        }
    } else {
        let clip = Clip::read(ram, bank, i32::from(state.clip))?;
        state.length = clip.frames;
        let world: Matrix = ram.read(mesh + 16)?;
        let mut outside = false;
        if split == 0 {
            let camera = visibility::camera(ram, device)?;
            let transform = math::multiply(world, camera[0]);
            ram.write(scratch, bytes_of(&transform))?;
            ram.write(mesh + 0x50, bytes_of(&transform[3][2]))?;
            let [low, high] = ram.read::<[Position; 2]>(mesh + 0x6c)?;
            outside = visibility::outside(camera, low.map(|x| x - 200.), high.map(|x| x + 200.));
        }
        if (!outside || active != 0) && state.new_motion == 0 {
            let imported = imported
                .filter(|m| m.rotations.len() == usize::from(clip.frames as u16).div_ceil(2));
            evaluate(ram, mesh, &mut state, bones, Some(&clip), imported)?;
        }
        state.new_motion = 0;
        ram.write(mesh + 0x6c, bytes_of(&bounds(bones, world)))?;
        if !state.finish_blend() {
            state.advance_time();
        }
    }
    ram.write(mesh + 0x1890, bytes_of(&state))
}

fn motion_point(ram: &Memory<'_>, bank: u32, index: u32, frame: i32) -> Result<Option<[f32; 4]>> {
    if bank != 0 {
        let clip = Clip::read(ram, bank, (index as i32).wrapping_sub(2))?;
        if frame <= i32::from(clip.frames) {
            let at = (clip.track(ram, 1)? + 2).wrapping_add_signed(frame / 2 * 8);
            let [x, y, z] = position(ram.read(at)?);
            return Ok(Some([x, -y, z, 1.]));
        }
    }
    Ok(None)
}

pub(crate) fn sample(ram: &mut Memory<'_>, [out, bank, index, frame]: [u32; 4]) -> Result<()> {
    if let Some(point) = motion_point(ram, bank, index, frame as i32)? {
        ram.write(out, bytes_of(&point))?;
    }
    Ok(())
}

pub(crate) fn first_point(
    ram: &Memory<'_>,
    actor: u32,
    animation: u32,
    resources: u32,
) -> Result<Option<[f32; 4]>> {
    actor_point(ram, actor, animation, resources, 0)
}

pub(crate) fn actor_point(
    ram: &Memory<'_>,
    actor: u32,
    animation: u32,
    resources: u32,
    frame: i32,
) -> Result<Option<[f32; 4]>> {
    let [offset, bank, _] = actor::clip(ram, actor, false, animation)?;
    let bank = slots::animation(ram, resources, bank.into())?;
    motion_point(ram, bank, offset.into(), frame)
}

pub(crate) fn shared_origin(
    ram: &Memory<'_>,
    actor: u32,
    animation: u32,
    resources: u32,
) -> Result<[f32; 4]> {
    let [offset, bank, _] = actor::clip(ram, actor, true, animation)?;
    let bank = slots::animation(ram, resources, bank.into())?;
    motion_point(ram, bank, offset.into(), 0)?
        .ok_or_else(|| "Missing RFD shared motion offset".into())
}

pub(crate) fn opposite(
    ram: &mut Memory<'_>,
    actor: u32,
    animation: u32,
    resources: u32,
    projection: u32,
) -> Result<[f32; 2]> {
    let mut point =
        first_point(ram, actor, animation, resources)?.ok_or("Missing RFD motion offset")?;
    for v in &mut point[..3] {
        *v += *v;
    }
    let heading = math::wrap(ram.read::<f32>(actor + 160 + 132)? + std::f32::consts::PI);
    let rotation = math::multiply(math::IDENTITY, math::rotation_y(heading));
    ram.write(projection, bytes_of(&rotation))?;
    let [x, _, z, _] = math::transform(&rotation, point);
    Ok([x, z])
}

pub(crate) fn play_action(
    ram: &mut Memory<'_>,
    rig: &Rig,
    [resources, files]: [u32; 2],
    actor: u32,
    animation: u32,
    frames: u32,
) -> Result<()> {
    play_clip(
        ram,
        rig,
        [resources, files],
        actor,
        animation,
        frames,
        false,
    )
}

pub(crate) fn play_clip(
    ram: &mut Memory<'_>,
    rig: &Rig,
    [resources, files]: [u32; 2],
    actor: u32,
    animation: u32,
    frames: u32,
    shared: bool,
) -> Result<()> {
    let scene = Scene {
        resources,
        files,
        frames: frames as i32,
        ..Scene::zeroed()
    };
    actor::play(ram, scene, rig, shared, actor + 160, animation, 0)
}

pub(crate) fn rotate(
    ram: &mut Memory<'_>,
    mesh: u32,
    index: u32,
    [x, y, z]: [f32; 3],
    scratch: u32,
) -> Result<()> {
    let xy = math::multiply(math::rotation_x(x), math::rotation_y(y));
    let roll = math::rotation_z(z);
    ram.write(scratch, bytes_of(&roll))?;
    let adjustment =
        rotation::from_matrix(math::multiply(xy, roll)).map(|v| (v * 30000.) as i32 as i16);
    let at = (mesh + 0x940 + 88).wrapping_add_signed((index as i32) * 112);
    ram.write(at, bytes_of(&adjustment))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loop_boundary_wraps_rotation_only() -> Result<()> {
        let mut bytes = vec![0; 256];
        let mut ram = Memory(&mut bytes);
        let clip = Clip {
            bank: 0,
            tracks: 16,
            frames: 4,
        };
        ram.write(16, bytes_of(&64u32))?;
        ram.write(64, &[1, 1])?;
        ram.write(
            66,
            bytemuck::cast_slice(&[
                [32_i16, 0, 0, 0],
                [96, 0, 0, 0],
                [0, 0, 0, 30000],
                [0, 0, 30000, 0],
            ]),
        )?;
        let playback = Playback {
            frame: 1,
            time: 1.5,
            length: 4,
            repeat: 1,
            speed: 0.5,
            ..Playback::zeroed()
        };
        let mut bone = Bone {
            blend: 1,
            adjustment: [0, 0, 0, 30000],
            ..Bone::zeroed()
        };
        let (point, q) = playback.banked(&ram, &clip, &Description::zeroed(), &mut bone, None)?;
        assert_eq!(point, [3., 0., 0.]);
        assert_eq!(q[2], q[3]);
        assert!((q[3] - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.000001);
        Ok(())
    }

    #[test]
    fn blending_uses_half_length_and_defers_motion() {
        let mut state = Playback {
            blending: 1,
            blend_frames: 5,
            speed: 0.5,
            length: 7,
            ..Playback::zeroed()
        };
        for _ in 0..4 {
            assert!(state.finish_blend());
        }
        assert!(!state.finish_blend());
        assert_eq!(state.time, 0.);
        for _ in 0..7 {
            state.advance_time();
        }
        assert_eq!((state.frame, state.ended), (3, 1));
        state.repeat = 1;
        state.advance_time();
        assert_eq!((state.time, state.frame, state.ended), (0.5, 0, 0));
    }
}

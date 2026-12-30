//! Gameplay skeleton and KMTv playback. A motion frame is one game tick at speed 1.
//! A packed key row spans two frames.
use crate::math::wrap;
pub(crate) use bind::inverse;
use bones::{Bone, WORK, unpack};
pub(crate) use bones::{orientation, product, transform};
use glam::{Mat4, Vec2, Vec3};
use tenchu_assets::kurenai::motion::{BONES, Clip, Frame, Rig};
use tenchu_assets::kurenai::sequence::Command;

mod bind;
pub(crate) mod bones;

const SLOW: [f32; 8] = [1.0, 0.4, 0.3, 0.2, 0.1, 0.03125, 0.015625, 0.0078125];
const BIND: u32 = 0x80000000;
const HOLD: u32 = 1;
const FINISHED: u32 = 4;
const BLENDING: u32 = 0x40;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Model {
    bones: [Bone; WORK],
    pub matrix: Mat4,
    pub translation: Vec3,
    pub angles: Vec3,
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: f32,
    pub parts: u32,
    pub shapes: [crate::skin::Shape; 4],
    pub attachments: crate::skin::Attachments,
    pub cloth: crate::skin::Fabric,
    pub palette: i8,
    pub lod: u8,
    pub flags: u32,
    pub render_flags: u32,
    pub ambient_color: [f32; 3],
    pub nearest_lights: [u8; 2],
    pub weapon_lights: [u8; 2],
    pub camera_distance_squared: f32,
    pub skipped_request: bool,
    pub frame: f32,
    pub index: i32,
    pub speed: f32,
    bind_ready: bool,
    next_command: usize,
    slow: u8,
    pub bone10: Vec2,
    pub local_bounds: [Vec3; 2],
    pub world_bounds: [Vec3; 2],
}

fn frame_index(frame: f32) -> i32 {
    ((frame * 1000.0 + 5.0) as i32) / 1000
}

impl Model {
    pub(crate) fn relax_hands(&mut self) {
        for hand in &mut self.shapes[2..] {
            hand.set(0, 1.);
        }
    }

    pub fn new(rig: &Rig) -> Self {
        Self {
            bones: bones::initialize(rig),
            matrix: Mat4::IDENTITY,
            translation: Vec3::ZERO,
            angles: Vec3::ZERO,
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: 1.0,
            parts: rig.parts,
            shapes: Default::default(),
            attachments: Default::default(),
            cloth: Default::default(),
            palette: 0,
            lod: 1,
            flags: 0x80000000,
            render_flags: 0,
            ambient_color: [0.; 3],
            nearest_lights: [0; 2],
            weapon_lights: [0; 2],
            camera_distance_squared: 0.,
            skipped_request: false,
            frame: 0.0,
            index: 0,
            speed: 1.0,
            bind_ready: false,
            next_command: 0,
            slow: 0,
            bone10: Vec2::ZERO,
            local_bounds: [Vec3::ZERO; 2],
            world_bounds: [Vec3::ZERO; 2],
        }
    }

    pub(crate) fn switch_skin(&mut self, rig: &Rig) {
        self.index = 0;
        self.bind_ready = false;
        self.render_flags = 6;
        self.lod = 0;
        self.parts = rig.parts;
        self.shapes = Default::default();
        self.attachments = Default::default();
        self.cloth = Default::default();
        for (i, bone) in self.bones.iter_mut().enumerate() {
            let source = if i >= BONES { i - 17 } else { i };
            bone.parent = if i == 28 {
                Some(27)
            } else {
                rig.parents[source]
            };
            bone.valid = false;
            if !matches!(i, 1 | 4 | 6) {
                bone.start = rig.translations[source].into();
                bone.end = bone.start;
            }
        }
    }

    /// Blend the display transforms of a presentation copy only. Local
    /// animation keys, command cursors and collision never consume this pose.
    pub fn interpolate_pose(
        &mut self,
        previous: &Self,
        alpha: f32,
        blend: fn(Mat4, Mat4, f32) -> Mat4,
    ) {
        self.matrix = blend(previous.matrix, self.matrix, alpha);
        self.position = previous.position.lerp(self.position, alpha);
        self.translation = previous.translation.lerp(self.translation, alpha);
        for (to, from) in self.world_bounds.iter_mut().zip(previous.world_bounds) {
            *to = from.lerp(*to, alpha);
        }
        for (bone, old) in self.bones.iter_mut().zip(&previous.bones) {
            bone.world = blend(old.world, bone.world, alpha);
        }
        self.attachments
            .interpolate_pose(&previous.attachments, alpha, blend);
        self.cloth.interpolate_pose(&previous.cloth, alpha);
    }

    pub fn bone(&self, index: usize) -> Mat4 {
        self.bones.get(index).unwrap_or(&self.bones[0]).world
    }

    /// boneGetMatrix with matrix mode zero for mounted legacy models.
    pub fn mount_matrix(&self, bone: usize) -> Mat4 {
        Self::mount_axes(self.bone(bone), bone)
    }

    pub(crate) fn mount_axes(parent: Mat4, bone: usize) -> Mat4 {
        if matches!(bone, 0 | 1 | 4..=7) {
            parent
        } else {
            Mat4::from_cols(
                -parent.z_axis,
                -parent.y_axis,
                -parent.x_axis,
                parent.w_axis,
            )
        }
    }

    pub fn bone_position(&self, index: usize) -> Vec3 {
        self.bone(index).w_axis.truncate()
    }

    pub fn set_slow_frames(&mut self, frames: u8) {
        self.slow = frames.min(7);
    }

    pub fn blending(&self) -> bool {
        self.flags & BLENDING != 0
    }

    pub fn held(&self) -> bool {
        self.flags & HOLD != 0
    }

    pub fn hold(&mut self, hold: bool) {
        if hold {
            self.flags |= HOLD;
        } else {
            self.flags &= !HOLD;
        }
    }

    fn update(&mut self, invalidate: usize) {
        for bone in &mut self.bones[..invalidate] {
            bone.valid = false;
        }
        self.local_bounds = bones::update(&mut self.bones, self.matrix, self.scale, self.parts)
            .map(|p| p - self.translation);
    }

    fn update_root(&mut self) {
        self.matrix = orientation(self.angles, self.translation);
        self.update(2);
    }

    /// The request step invalidates 25 bones starting at zero, even though the
    /// source loop counter starts at two. It runs on the simulation clock.
    pub fn finish_pose(&mut self, update_bounds: bool) {
        self.skipped_request = false;
        self.update(BONES - 2);
        if update_bounds {
            self.refresh_bounds();
        }
    }

    pub(crate) fn passage_pose(&mut self) {
        // The ordinary request can reuse joints 25 and 26 and resolve
        // a foot against a parent on the far side of the passage.
        self.update(WORK);
        self.refresh_bounds();
    }

    fn refresh_bounds(&mut self) {
        self.world_bounds = self.local_bounds.map(|p| self.translation + p);
    }

    pub fn adjust_sole(&mut self, reference: &Rig) -> f32 {
        let mut work = bones::initialize(reference);
        for (i, (bone, source)) in work.iter_mut().zip(&mut self.bones).enumerate() {
            bone.local = source.local;
            source.valid = false;
            if i != 1 {
                bone.local.w_axis = bone.start.extend(1.0);
            }
        }
        bones::update(&mut work, self.matrix, self.scale, self.parts);
        let height = work[2].world.w_axis.y.max(work[3].world.w_axis.y);
        let original = self.bone_position(2).y.max(self.bone_position(3).y);
        self.bones[0].local.w_axis.y += height - original;
        self.update(0);
        height
    }

    pub fn set_position(&mut self, position: Vec3) {
        self.translation += position - self.position;
        self.position = position;
        self.update_root();
    }

    pub fn set_direction(&mut self, angles: Vec3) {
        let delta = angles - self.rotation;
        let rotation = orientation(delta, Vec3::ZERO);
        let shift = transform(rotation, (self.translation - self.position).extend(1.0));
        self.rotation = angles;
        self.angles = (self.angles + delta).map(wrap);
        self.translation = shift.truncate() + self.position;
        self.update_root();
    }

    pub fn select(&mut self, clip: &Clip, position: Vec3, angles: Vec3, blend: i16) {
        self.angles = angles;
        self.translation = position;
        self.frame = 0.0;
        self.index = -1;
        self.next_command = 0;
        self.flags &= !0x80000004;
        if blend != 0 {
            self.flags |= BLENDING;
            self.bones[0].reset_root();
            self.update_root();
            self.transition(&clip.frames[0], blend);
        } else {
            self.flags &= !BLENDING;
            self.initialize_clip(clip, false);
        }
    }

    fn initialize_clip(&mut self, clip: &Clip, cutscene: bool) {
        self.execute(clip, true, cutscene);
        self.index = 0;
        self.frame = 0.0;
    }

    pub(crate) fn scene_motion(&mut self, clip: &Clip, position: Vec3, hold: bool) {
        if self.parts & 0x1000 != 0 {
            self.attachments.initialize();
        }
        self.cloth.initialize();
        self.flags = u32::from(hold);
        self.translation = position;
        self.angles = Vec3::ZERO;
        self.frame = 0.;
        self.index = -1;
        self.initialize_clip(clip, true);
        self.world_bounds = self
            .local_bounds
            .map(|p| transform(self.matrix, p.extend(1.)).truncate());
    }

    pub(crate) fn tick_scene(&mut self, clip: &Clip) {
        self.execute(clip, false, true);
    }

    pub fn select_anchored(
        &mut self,
        clip: &Clip,
        position: Vec3,
        angles: Vec3,
        bone: usize,
    ) -> f32 {
        let previous = self.bone_position(bone);
        self.select(clip, position, angles, 0);
        self.anchor_height(previous.y, bone)
    }

    fn anchor_height(&mut self, height: f32, bone: usize) -> f32 {
        let shift = height - self.bone_position(bone).y;
        self.translation.y += shift;
        self.position.y += shift;
        self.matrix.w_axis.y += shift;
        self.update(2);
        shift
    }

    fn transition(&mut self, next: &Frame, frames: i16) {
        self.flags &= !8;
        let step = 1.0 / f32::from(frames);
        for index in 0..BONES {
            let (translation, rotation) = unpack(next, index);
            let bone = &mut self.bones[index];
            if (index == 0 && self.flags & 0x200 == 0) || (index == 1 && self.flags & 0x100 != 0) {
                bone.blend = 1.0;
                bone.step = 0.0;
            } else {
                bone.blend = 0.0;
                bone.step = step;
            }
            if let Some(p) = translation {
                bone.end = p;
            }
            bone.to = rotation;
            if index == 10 || index == 11 {
                self.bones[index + 17].to = rotation;
            }
        }
    }

    fn interpolate(&mut self, end: u16, cutscene: bool) -> bool {
        self.flags |= 0x40000000;
        if cutscene {
            self.bone10 = Vec2::ZERO;
        }
        for (index, bone) in self.bones.iter_mut().enumerate() {
            bone.interpolate(index, self.frame, self.flags, end);
            if index == 10 && !cutscene {
                let correction = product(
                    crate::math::rotation::z(self.bone10.y),
                    crate::math::rotation::x(self.bone10.x),
                );
                let translation = bone.local.w_axis;
                bone.local = product(correction, bone.local);
                bone.local.w_axis = translation;
            }
        }
        self.update(0);
        if self.bones[BONES - 1].blend >= 1.0 {
            self.flags |= 8;
            self.flags &= !0x310;
            true
        } else {
            self.flags &= !8;
            false
        }
    }

    fn set_keys(&mut self, clip: &Clip, initialize: bool) {
        let last = usize::from(clip.end / 2);
        let (a, b) = if initialize {
            (0, 1)
        } else if self.index >= i32::from(clip.end) {
            (last, if self.held() { last } else { 0 })
        } else {
            let first = (self.index.max(0) as usize) >> 1;
            (first, first + 1)
        };
        let fraction = ((self.frame * 1000.0 + 0.5) as i32) % 1000;
        let weight = if initialize {
            0.0
        } else {
            (fraction / 2) as f32 * 0.001
        };
        for (index, bone) in self.bones.iter_mut().enumerate() {
            bone.blend = weight;
            if index >= BONES {
                continue;
            }
            let (start, from) = unpack(&clip.frames[a], index);
            let (end, to) = unpack(&clip.frames[b], index);
            if (index >= 2 || initialize || self.flags & 2 == 0 || self.index == 0)
                && let (Some(start), Some(end)) = (start, end)
            {
                bone.start = start;
                bone.end = end;
            }
            if initialize || !matches!(index, 2 | 3 | 4 | 6) {
                bone.from = from;
            }
            bone.to = to;
        }
    }

    fn advance(&mut self, end: f32, scale: f32) -> bool {
        if self.slow > 0 {
            self.slow -= 1;
        }
        if self.frame < 0.0 && self.speed < 0.0 {
            if self.held() {
                self.frame = 0.0;
                self.flags |= FINISHED;
            } else {
                self.frame += end;
            }
            return true;
        }
        if self.held() {
            if self.frame >= end {
                self.flags |= FINISHED;
                self.frame = end;
                return true;
            }
        } else if self.frame >= end - 1.0 {
            self.frame = 0.0;
            return true;
        }
        self.frame = ((self.frame + self.speed * scale) * 100.0 + 0.5) as i32 as f32 * 0.01;
        false
    }

    fn execute(&mut self, clip: &Clip, initialize: bool, cutscene: bool) -> bool {
        let end = f32::from(clip.end);
        if self.flags & 0x20 == 0 {
            self.matrix = orientation(self.angles, self.translation);
        }
        if self.flags & FINISHED != 0 {
            self.index = clip.end.into();
            self.frame = end;
            self.interpolate(clip.end, cutscene);
            return true;
        }
        if self.flags & BIND != 0 {
            self.bind_pose();
            return false;
        }
        let scale = SLOW[self.slow as usize];
        for bone in &mut self.bones {
            bone.step = (self.speed * 0.5).abs() * scale;
        }
        if clip.end == 0 {
            self.frame = 0.0;
        }
        self.index = frame_index(self.frame);
        if initialize || self.index & 1 == 0 {
            self.set_keys(clip, initialize);
        }
        self.interpolate(clip.end, cutscene);
        let completed = !initialize && self.advance(end, scale);
        self.index = frame_index(self.frame);
        self.position = self.bone_position(0);
        self.flags &= !0x80;
        completed
    }

    /// SequenceExcute is called before motionExecuteGame. A loop consumes
    /// the end bit and rewinds the cursor, then reads the first command next tick.
    pub fn commands<'a>(&mut self, clip: &'a Clip, action_flags2: &mut u64) -> &'a [Command] {
        if self.flags & BIND != 0 {
            if self.index >= 0 {
                *action_flags2 &= !4;
            }
            return &[];
        }
        let Some(sequence) = &clip.sequence else {
            return &[];
        };
        if self.index < 0 {
            return &[];
        }
        let commands = &sequence.commands;
        if self.next_command == commands.len() {
            if *action_flags2 & 4 != 0 {
                *action_flags2 &= !4;
                if !self.held() {
                    self.next_command = 0;
                }
            }
            return &[];
        }
        let start = self.next_command;
        while let Some(command) = commands.get(self.next_command) {
            if !(self.index - 1..=self.index).contains(&i32::from(command.frame)) {
                break;
            }
            self.next_command += 1;
        }
        &commands[start..self.next_command]
    }

    pub fn tick(&mut self, clip: &Clip, cutscene: bool) -> bool {
        let completed = if self.blending() {
            if self.interpolate(clip.end, cutscene) {
                self.flags &= !BLENDING;
            }
            false
        } else {
            self.execute(clip, false, cutscene)
        };
        let axis = self.bones[0].local.z_axis * 10.0;
        self.rotation = self.angles;
        self.rotation.y = wrap(wrap(crate::math::atan2(axis.x, axis.z)) + self.angles.y);
        if completed {
            self.translation = self.position;
            self.angles.y = self.rotation.y;
            self.bones[0].reset_root();
            self.update_root();
        }
        completed
    }
}

#[cfg(test)]
mod tests;

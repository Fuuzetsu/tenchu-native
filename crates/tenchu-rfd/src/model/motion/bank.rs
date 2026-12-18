//! Model animation requests use indices including the tag and count.
//! The mesh holds the zero-based clip number. External clips hold an offset
//! in the lighting record and a pointer to the track on the mesh.
use super::*;
use crate::host::op;

fn accepts(count: u32, index: u32) -> bool {
    index >= 2 && index <= count.wrapping_add(2)
}

impl Playback {
    fn select(&mut self, ram: &Memory<'_>, bank: u32, index: u32) -> Result<()> {
        let i = index.wrapping_sub(2) as i32;
        if bank != 0 && i >= 0 && i < ram.read::<i32>(bank + 4)? {
            if self.blend_enabled != 0 {
                self.blending = 1;
            }
            self.clip = i as i16;
            self.frame = 0;
            self.time = 0.;
            self.ended = 0;
            if self.blend_frames == 1 {
                self.blend_time = 0.5;
            }
        }
        Ok(())
    }

    fn clear_blend(&mut self) {
        self.blend_enabled = 0;
        self.blending = 0;
        self.blend_frames = 0;
    }

    fn bank(
        &mut self,
        ram: &Memory<'_>,
        scene: &Scene,
        mut current: u32,
        id: u32,
        target: u32,
        blend: bool,
    ) -> Result<u32> {
        if self.external != 0 {
            current = 0;
            self.external = 0;
        }
        if blend {
            if scene.frames == 0 {
                self.clear_blend();
            } else {
                self.blend_frames = scene.frames as i8;
                self.blend_enabled = 1;
            }
            self.previous_bank = current;
            if current != target {
                // More than one resource can share the same animation bank.
                for index in 0..107 {
                    if scene.animation(ram, index)? == target {
                        current = target;
                        self.bank_id = index as i16;
                        break;
                    }
                }
            }
        } else {
            self.clear_blend();
            if current != target && ram.read::<u32>(scene.files + id * 16 + 4)? != 0 {
                current = target;
                self.bank_id = id as i16;
            }
        }
        Ok(current)
    }
}

fn joint_flag(
    ram: &mut Memory<'_>,
    mesh: u32,
    map: u32,
    joint: u32,
    field: u32,
    value: u8,
) -> Result<()> {
    let index = i32::from(ram.read::<i8>(map + joint)?);
    let at = (mesh + 0x940 + field).wrapping_add_signed(index * 112);
    ram.write(at, &[value])
}

fn prepare_blend(ram: &mut Memory<'_>, scene: &Scene, model: u32, mesh: u32) -> Result<()> {
    let flags = ram.read::<u32>(model + 80)? & !BLEND_COMPLETE;
    ram.write(model + 80, bytes_of(&flags))?;
    ram.write(model + 96, &[0; 4])?;
    let step = 1. / scene.frames as f32;
    for i in 0..u32::from(ram.read::<u16>(model + 362)?) {
        let at = pose(ram, model, i)?;
        let skip = match i {
            0 => flags & 0x200 != 0,
            1 => flags & 0x100 != 0,
            _ => false,
        };
        let weights = if skip { [1., 0.] } else { [0., step] };
        ram.write(at + 8, bytes_of(&weights))?;
        if i <= 1 {
            // In this call the loop index is the flag; the skip bit chooses the joint.
            joint_flag(ram, mesh, scene.map, u32::from(!skip), 97, i as u8)?;
        }
    }
    Ok(())
}

fn bind_motion(
    ram: &mut Memory<'_>,
    model: u32,
    command: u32,
    legacy: bool,
    blend: bool,
) -> Result<()> {
    ram.write(model + 44, bytes_of(&[command, command.wrapping_add(16)]))?;
    if !blend {
        let flags = ram.read::<u32>(model + 80)? & !(NO_MOTION | FINISHED);
        ram.write(model + 80, bytes_of(&flags))?;
        ram.write(model + 84, &[0; 4])?;
        ram.write(model + 96, bytes_of(&-1_i32))?;
        if legacy {
            let frames = i32::from(ram.read::<i16>(command + 6)?);
            ram.write(model + 88, bytes_of(&(((frames - 1) & 0x7ffe) as f32)))?;
        }
    }
    Ok(())
}

impl Scene {
    fn animation(&self, ram: &Memory<'_>, id: u32) -> Result<u32> {
        ram.read(self.resources + id * 0x110 + 8)
    }

    // Returns whether the source immediately takes an animation step.
    pub(super) fn start(
        &self,
        ram: &mut Memory<'_>,
        op: u32,
        model: u32,
        id: u32,
        index: u32,
    ) -> Result<bool> {
        let flags = ram.read::<u32>(model + 80)?;
        let mesh = ram.read::<u32>(model + 384)?;
        let blend = matches!(op, op::BlendMotion | op::BlendExternal);
        let disabled = |ram: &mut Memory<'_>| -> Result<bool> {
            ram.write(model + 80, bytes_of(&(flags | NO_MOTION)))?;
            Ok(!blend)
        };
        if op == op::BaseMotion {
            if index == 0 {
                return disabled(ram);
            }
            let base = ram.read::<u32>(model + 36)?;
            bind_motion(ram, model, base.wrapping_add(index), true, false)?;
            return Ok(true);
        }
        let offset = op == op::OffsetMotion;
        let external = matches!(op, op::ExternalMotion | op::BlendExternal);
        let bank;
        let command;
        if external || offset {
            if offset {
                if index == u32::MAX {
                    return disabled(ram);
                }
                command = id.wrapping_add(index);
                bank = id;
            } else {
                if !accepts(ram.read(id + 4)?, index) {
                    return disabled(ram);
                }
                command = ram.read(id + 4 * index)?;
                bank = id.wrapping_add(command);
            }
            let mut state: Playback = ram.read(mesh + 0x1890)?;
            state.external = 1;
            state.select(ram, bank, if offset { 2 } else { index })?;
            ram.write(mesh + 0x1890, bytes_of(&state))?;
        } else {
            if blend && index < 2 {
                return disabled(ram);
            }
            let format = ram.read::<u32>(model + 364)?;
            if !matches!(format, OLD | NEW) {
                return Ok(false);
            }
            let target = self.animation(ram, id)?;
            if target == 0 && blend {
                return Ok(false);
            }
            if format == OLD {
                if index == 0 && target == 0 {
                    return disabled(ram);
                }
                bind_motion(ram, model, target.wrapping_add(index), true, blend)?;
                if blend {
                    prepare_blend(ram, self, model, mesh)?;
                }
                return Ok(!blend);
            }
            if !blend && (target == 0 || !accepts(ram.read(target + 4)?, index)) {
                return disabled(ram);
            }
            let current = ram.read(mesh + 0x930)?;
            let mut state: Playback = ram.read(mesh + 0x1890)?;
            bank = state.bank(ram, self, current, id, target, blend)?;
            state.select(ram, bank, index)?;
            let value = ram.read::<u32>(target + index * 4)?;
            if blend {
                joint_flag(
                    ram,
                    mesh,
                    self.map,
                    1,
                    96,
                    u8::from(flags & NO_TRANSLATION == 0),
                )?;
                ram.write(model + 80, bytes_of(&(flags & !FINISHED)))?;
                state.repeat = u8::from(flags & HOLD == 0);
                command = value;
            } else {
                state.new_motion = 1;
                command = target.wrapping_add(value);
            }
            ram.write(mesh + 0x1890, bytes_of(&state))?;
        }
        ram.write(mesh + 0x930, bytes_of(&bank))?;
        bind_motion(ram, model, command, offset, blend)?;
        if blend {
            prepare_blend(ram, self, model, mesh)?;
        }
        Ok(!blend)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn final_index_reads_the_bank_but_does_not_select_a_new_clip() -> Result<()> {
        let mut bytes = vec![0; 24576];
        let mut ram = Memory(&mut bytes);
        let scene = Scene {
            resources: 128,
            files: 1024,
            ..Scene::zeroed()
        };
        let model = 4096;
        let mesh = 8192;
        let bank = 16384;
        ram.write(scene.resources + 8, bytes_of(&bank))?;
        ram.write(scene.files + 4, bytes_of(&1u32))?;
        ram.write(bank, bytes_of(&[0u32, 2, 32, 64, 96]))?;
        ram.write(model + 364, bytes_of(&NEW))?;
        ram.write(model + 384, bytes_of(&mesh))?;
        ram.write(mesh + 0x1894, bytes_of(&[13i16, 1]))?;
        assert!(scene.start(&mut ram, op::InitMotion, model, 0, 4)?);
        assert_eq!(ram.read::<u32>(model + 44)?, bank + 96);
        assert_eq!(ram.read::<[i16; 2]>(mesh + 0x1894)?, [13, 1]);
        assert!(scene.start(&mut ram, op::InitMotion, model, 0, 5)?);
        assert_ne!(ram.read::<u32>(model + 80)? & NO_MOTION, 0);
        assert!(scene.start(&mut ram, op::InitMotion, model, 0, 2)?);
        assert_eq!(ram.read::<[i16; 2]>(mesh + 0x1894)?, [0, 0]);
        assert_eq!(ram.read::<u32>(model + 80)? & NO_MOTION, 0);
        Ok(())
    }
}

//! Scene poses sample native clips without advancing an actor's action/event
//! clock. Bespoke source choreography is fitted to the native S4 hierarchy.
use super::*;
use glam::{Mat3, Mat4, Quat, Vec3};
use tenchu_assets::darkness::motions;
use tenchu_core::{game::Game, ids::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sample {
    Native(u32),
    Choreography(i16),
}

fn progress(count: i16, loops: i16, duration: i16) -> f32 {
    if duration <= 0 {
        0.
    } else if loops < 0 || (count == 0 && loops > 0) {
        1.
    } else {
        f32::from(count.saturating_sub(1).max(0)) / f32::from(duration)
    }
}

fn native_clip(action: i16, unarmed: bool, kind: u8) -> Option<u32> {
    Some(match action {
        MOT_NORMAL if unarmed => 12,
        MOT_NORMAL | MOT_ENGAGE_STANCE => 0,
        MOT_NORMAL_TURN_R | MOT_ENGAGE_TURN_R => {
            if unarmed {
                20
            } else {
                4
            }
        }
        MOT_NORMAL_TURN_L | MOT_ENGAGE_TURN_L => {
            if unarmed {
                21
            } else {
                3
            }
        }
        MOT_MOVE if unarmed => 13,
        MOT_MOVE | MOT_CHASE => 2,
        MOT_MOVE_BACK | MOT_CHASE_BACK => 8,
        MOT_MOVE_DASH_FWD | MOT_CHASE_DASH_FWD => 6,
        MOT_CHASE_DASH_BACK => 17,
        MOT_ENGAGE | MOT_STATE_DRAW => 9,
        MOT_ENGAGE_SHEATHE | MOT_STATE_SHEATHE => 10,
        MOT_ATTACK => 116,
        MOT_ATTACK_SLASH2 => {
            if matches!(kind, 2 | 86) {
                117
            } else {
                118
            }
        }
        MOT_ATTACK_SLASH3 => {
            if matches!(kind, 2 | 86) {
                118
            } else {
                120
            }
        }
        MOT_ATTACK_LUNGE => 115,
        MOT_STATE_FALL => 63,
        MOT_STATE_LAND => 70,
        MOT_STATE_LAND_HEAVY => 84,
        MOT_JUMP => 68,
        MOT_JUMP_FORWARD | MOT_JUMP_RUN => 69,
        MOT_JUMP_BACK => 71,
        MOT_JUMP_WALLKICK => 56,
        MOT_JUMP_FLIP => 81,
        MOT_SQUAT => 135,
        MOT_DAMAGE_FRONT_HEAVY => 32,
        MOT_DEAD => 47,
        MOT_DEAD_ALT => 48,
        _ => return None,
    })
}

fn sample_native(
    ram: &mut Memory<'_>,
    resources: u32,
    actor: u32,
    animation: u32,
    progress: f32,
    state: &mut Playback,
    bones: &mut [Bone],
) -> Result<bool> {
    let [index, bank, _] = actor::clip(ram, actor, false, animation)?;
    let bank = slots::animation(ram, resources, bank.into())?;
    if bank == 0 || index < 2 || u32::from(index - 2) >= ram.read::<u32>(bank + 4)? {
        return Ok(false);
    }
    let clip = Clip::read(ram, bank, i32::from(index - 2))?;
    if clip.frames <= 0 {
        return Ok(false);
    }
    state.clear_blend();
    state.time = progress.clamp(0., 1.) * f32::from(clip.frames - 1) * 0.5;
    state.frame = state.time as i16;
    state.length = clip.frames;
    state.clip = index as i16 - 2;
    state.ended = 0;
    state.repeat = 0;
    state.apply = 1;
    state.speed = 0.5;
    let mesh = ram.read(actor + 160 + 384)?;
    evaluate(ram, mesh, state, bones, Some(&clip), None)?;
    Ok(true)
}

fn skeleton(ram: &Memory<'_>, mesh: u32, bones: &[Bone]) -> Result<(motions::Rig, motions::Frame)> {
    let skeleton = ram.read::<u32>(mesh + 0x938)?;
    let mut rig = motions::Rig {
        parents: [None; 31],
        translations: [[0.; 3]; 31],
        inverse_bind: [[0.; 16]; 31],
    };
    let mut frame = motions::Frame {
        rotations: [[0., 0., 0., 1.]; 31],
        translations: [[0.; 3]; 31],
    };
    let mut ids = Vec::new();
    let mut seen = [false; 31];
    for (i, bone) in bones.iter().enumerate() {
        let d: Description = ram.read(skeleton + i as u32 * 224)?;
        let joint = d.joint as usize;
        if joint >= 31 || std::mem::replace(&mut seen[joint], true) {
            return Err("Invalid native cinematic joint identity".into());
        }
        rig.parents[joint] = if d.parent < 0 {
            None
        } else {
            Some(
                *ids.get(d.parent as usize)
                    .ok_or("Invalid native cinematic parent")?,
            )
        };
        ids.push(joint);
        rig.translations[joint] = [d.bind[3][0], -d.bind[3][1], d.bind[3][2]];
        rig.inverse_bind[joint] = bytemuck::cast(flip_y(d.inverse_bind));
        let [x, y, z, w] = bone.rotation;
        frame.rotations[joint] = [-x, y, -z, w];
        let [x, y, z] = position(bone.position);
        frame.translations[joint] = [x, -y, z];
    }
    if !seen.into_iter().all(|v| v) {
        return Err("Incomplete native cinematic skeleton".into());
    }
    Ok((rig, frame))
}

fn write_pose(ram: &mut Memory<'_>, mesh: u32, bones: &[Bone]) -> Result<()> {
    let skeleton = ram.read::<u32>(mesh + 0x938)?;
    for (i, bone) in bones.iter().enumerate() {
        let d: Description = ram.read(skeleton + i as u32 * 224)?;
        if d.palette >= 0 {
            if d.palette >= 24 {
                return Err("Invalid cinematic skin palette".into());
            }
            let palette = math::multiply(d.inverse_bind, bone.transform);
            ram.write(mesh + 0x330 + d.palette as u32 * 64, bytes_of(&palette))?;
        }
    }
    ram.write(mesh + 0x940, bytemuck::cast_slice(bones))
}

pub(crate) fn apply(
    ram: &mut Memory<'_>,
    rig: &Rig,
    resources: u32,
    actor: u32,
    source: &Game,
    source_actor: usize,
) -> Result<Sample> {
    let original = source.roster.get(source_actor);
    let source_pose = &original.motion.pose;
    let model = actor + 160;
    let mesh = ram.read::<u32>(model + 384)?;
    let mut state: Playback = ram.read(mesh + 0x1890)?;
    if state.bones != 31 {
        return Err("Unsupported native cinematic rig".into());
    }
    let mut storage: [Bone; 35] = ram.read(mesh + 0x940)?;
    let bones = &mut storage[..31];
    for bone in &mut *bones {
        bone.adjustment = [0, 0, 0, 30000];
        bone.blend = 1;
        bone.translate = 1;
    }
    let duration = original
        .motion
        .clip
        .map_or(0, |i| source.mission.clips[i].duration);
    // PlayMotion increments the source counter after sampling, and resets it
    // to zero on the last pose. A held corpse must retain that final pose.
    let progress = progress(original.motion.count, original.motion.loops, duration);
    let kind = ram.read::<u8>(ram.read::<u32>(actor + 816)?)?;
    let preferred = native_clip(
        original.motion.action,
        original.attribute & ATTR_WEAPON_DRAWN == 0,
        kind,
    );
    let mut chosen = None;
    if let Some(animation) = preferred
        && sample_native(
            ram, resources, actor, animation, progress, &mut state, bones,
        )?
    {
        chosen = Some(animation);
    }
    let mut pelvis = rig.bone(20) as usize;
    let mut target = source_pose.translation[0]
        .to_array()
        .map(|v| v as f32 / 10.);
    target[1] = bones[pelvis].transform[3][1];
    let sample = if let Some(animation) = chosen {
        Sample::Native(animation)
    } else {
        if !sample_native(ram, resources, actor, 0, 0., &mut state, bones)? {
            return Err("Missing native reference pose for scene choreography".into());
        }
        (pelvis, target[1]) = retarget_source(
            ram,
            mesh,
            bones,
            source_pose,
            &source.math,
            std::array::from_fn(|i| i),
        )?;
        Sample::Choreography(original.motion.action)
    };
    finish(ram, rig, actor, mesh, bones, pelvis, target)?;
    Ok(sample)
}

fn retarget_source(
    ram: &Memory<'_>,
    mesh: u32,
    bones: &mut [Bone],
    source_pose: &tenchu_core::motion::Pose,
    math: &tenchu_core::math::Math,
    indices: [usize; 15],
) -> Result<(usize, f32)> {
    let (native, mut frame) = skeleton(ram, mesh, bones)?;
    let matrices = source_pose.matrices(math, Default::default());
    if indices.iter().any(|&i| i >= matrices.len()) {
        return Err("Nonhuman source scene actor needs a separate replacement".into());
    }
    let pose = std::array::from_fn(|i| {
        let rows = matrices[indices[i]]
            .rotation
            .map(|r| r.map(|v| f32::from(v) / 4096.));
        Quat::from_mat3(&Mat3::from_cols_array_2d(&rows).transpose()).normalize()
    });
    let rotations = crate::retarget::local_rotations(&native, &frame, pose);
    frame.translations = native.translations;
    frame.rotations = rotations.map(|q| {
        let [x, y, z, w] = q.map(|v| f32::from(v) / 30000.);
        [-x, y, -z, w]
    });
    let worlds = crate::retarget::world_transforms(&native, &frame);
    let mut pelvis = 0;
    let skeleton = ram.read::<u32>(mesh + 0x938)?;
    for (i, bone) in bones.iter_mut().enumerate() {
        let d: Description = ram.read(skeleton + i as u32 * 224)?;
        let joint = d.joint as usize;
        if joint == 20 {
            pelvis = i;
        }
        bone.rotation = unpack(rotations[joint]);
        let [x, y, z] = frame.translations[joint];
        bone.position = [x, -y, z, 0.].map(|v| (v * 32.) as i16);
        bone.transform = flip_y(worlds[joint].to_cols_array_2d());
    }
    let height = Mat4::from_cols_array(&native.inverse_bind[20])
        .inverse()
        .w_axis
        .y;
    let source_height = f32::from(source_pose.root_height());
    if source_height == 0. {
        return Err("Source cinematic actor has no pelvis height".into());
    }
    Ok((
        pelvis,
        -(source_pose.translation[0].y as f32) * height / source_height,
    ))
}

pub(crate) fn tenchu2(
    ram: &mut Memory<'_>,
    rig: &Rig,
    resources: u32,
    actor: u32,
    pose: &tenchu_core::motion::Pose,
    math: &tenchu_core::math::Math,
) -> Result<()> {
    let mesh = ram.read::<u32>(actor + 160 + 384)?;
    let mut state: Playback = ram.read(mesh + 0x1890)?;
    if state.bones != 31 {
        return Err("Unsupported native T2 cinematic rig".into());
    }
    let mut storage: [Bone; 35] = ram.read(mesh + 0x940)?;
    let bones = &mut storage[..31];
    for bone in &mut *bones {
        bone.adjustment = [0, 0, 0, 30000];
        bone.blend = 1;
        bone.translate = 1;
    }
    if !sample_native(ram, resources, actor, 0, 0., &mut state, bones)? {
        return Err("Missing native reference pose for T2 scene".into());
    }
    let (pelvis, height) =
        retarget_source(ram, mesh, bones, pose, math, tenchu_assets::tenchu2::BONES)?;
    finish(ram, rig, actor, mesh, bones, pelvis, [0., height, 0.])
}

fn finish(
    ram: &mut Memory<'_>,
    rig: &Rig,
    actor: u32,
    mesh: u32,
    bones: &mut [Bone],
    pelvis: usize,
    target: [f32; 3],
) -> Result<()> {
    // The director owns the authored path; native clip locomotion must not
    // add a second horizontal displacement to the same scene actor.
    let delta = Vec3::from_array(target) - Vec3::from_slice(&bones[pelvis].transform[3]);
    for bone in &mut *bones {
        for (v, d) in bone.transform[3][..3].iter_mut().zip(delta.to_array()) {
            *v += d;
        }
    }
    write_pose(ram, mesh, bones)?;
    let model = actor + 160;
    let world = placement(ram.read(model + 112)?, ram.read(model + 128)?, true);
    ram.write(mesh + 16, bytes_of(&world))?;
    ram.write(model + 288, bytes_of(&step::placement(ram, model, false)?))?;
    local_pose(ram, model, mesh, rig)?;
    bounds_model(ram, model)?;
    Ok(())
}

use super::super::bounds as bounds_model;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_loop_and_hold_keep_the_last_sample_before_the_counter_wraps() -> Result<()> {
        use tenchu_assets::{
            model::Part,
            motion::{Clip, Key},
        };
        let mut motion = tenchu_core::motion::Motion::new(&[Part {
            parent: -1,
            child: 0,
            position: [0, -100, 0],
            geometry: Vec::new(),
        }])?;
        let clips = [Clip {
            id: 1,
            duration: 2,
            sweep: 0,
            forward_speed: 0,
            side_speed: 0,
            root: vec![
                Key {
                    value: [0, 4096, 0],
                    time: 0,
                },
                Key {
                    value: [0, 4096, 0],
                    time: 2,
                },
            ],
            bones: vec![
                (0..=2)
                    .map(|time| Key {
                        value: [time * 100, 0, 0],
                        time,
                    })
                    .collect(),
            ],
        }];
        motion.clip = Some(0);
        let hermite = std::array::from_fn(|i| {
            let t = i as i32;
            let square = t * t;
            let cube = square * t;
            [
                2 * cube - 96 * square + 32768,
                -2 * cube + 96 * square,
                cube - 64 * square + 1024 * t,
                cube - 32 * square,
            ]
            .map(|value| (value / 8) as i16)
        });
        for expected in [0., 0.5, 1., 0., 0.5, 1.] {
            motion.step(&clips, &hermite)?;
            assert_eq!(progress(motion.count, motion.loops, 2), expected);
            assert_eq!(f32::from(motion.pose.rotation[0][0]) / 200., expected);
        }
        motion.loops = -1;
        for _ in 0..3 {
            motion.step(&clips, &hermite)?;
            assert_eq!(progress(motion.count, motion.loops, 2), 1.);
            assert_eq!(motion.pose.rotation[0][0], 200);
        }
        Ok(())
    }
}

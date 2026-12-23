//! Actor clips can borrow the animation bank of a scene partner.
//! Their event clock restarts on the request, before the blend finishes.
use super::*;
use crate::{collision::Stage, host::op, terrain::Terrain};

const BLENDING: u32 = 4;
const ENDED: u32 = 8;
pub(super) const SHARED: u32 = 0x08000000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AnimationClock {
    pub frame: i32,
    pub event_index: i16,
    pub blending: bool,
    pub ended: bool,
    pub shared: bool,
}

impl AnimationClock {
    pub(crate) fn read(ram: &Memory<'_>, actor: u32) -> Result<Self> {
        let flags = ram.read::<u32>(actor + 796)?;
        Ok(Self {
            frame: ram.read(actor + 160 + 96)?,
            event_index: ram.read(actor + 1214)?,
            blending: flags & BLENDING != 0,
            ended: flags & ENDED != 0,
            shared: flags & SHARED != 0,
        })
    }
}

pub(crate) fn clip(ram: &Memory<'_>, actor: u32, shared: bool, index: u32) -> Result<[u16; 3]> {
    let bank = ram.read::<u32>(actor + if shared { 820 } else { 1172 })?;
    ram.read(bank.wrapping_add(index.wrapping_mul(6)))
}

fn record(
    ram: &mut Memory<'_>,
    actor: u32,
    report: u32,
    shared: bool,
    animation: u32,
    frames: i32,
) -> Result<()> {
    let [players, stage, player_changes, changes, playback, leader] =
        ram.read::<[u32; 6]>(report)?;
    let player = u32::from(ram.read::<u8>(actor + 915)?);
    if player > 2 && crate::arena::is_player(player as u8) {
        return Ok(());
    }
    let target = if player < 2 {
        player_changes + 6 * player
    } else {
        changes + 6 * u32::from(ram.read::<u16>(actor + 1220)?)
    };
    ram.write(target, &[animation as u8, frames as u8])?;
    if !shared {
        return Ok(());
    }
    if playback != 0 {
        return ram.write(target + 2, &[leader as u8]);
    }
    let partner = ram.read::<u32>(actor + 1164)?;
    for i in 0..2 {
        if ram.read::<u32>(players + 4 * i)? == partner {
            return ram.write(target + 2, &[i as u8]);
        }
    }
    for i in 0..ram.read::<i16>(stage + 704)? {
        if ram.read::<u32>(stage + i as u32 * 4)? == partner {
            let index = ram.read::<u16>(partner + 1220)?;
            return ram.write(target + 2, &[2, index as u8]);
        }
    }
    Ok(())
}

pub(super) fn play(
    ram: &mut Memory<'_>,
    mut scene: Scene,
    rig: &Rig,
    shared: bool,
    model: u32,
    animation: u32,
    report: u32,
) -> Result<()> {
    let actor = model - 160;
    let [offset, bank, _] = clip(ram, actor, shared, animation)?;
    if scene.frames == 0 {
        scene.frames = 1;
    }
    if ram.read::<u32>(actor + 1228)? & 8 != 0 {
        let flags = ram.read::<u32>(model + 80)? | NO_TRANSLATION;
        ram.write(model + 80, bytes_of(&flags))?;
    }
    ram.write(model + 96, &[0; 4])?;
    scene.start(ram, op::BlendMotion, model, bank.into(), offset.into(), rig)?;
    let mut flags = (ram.read::<u32>(actor + 796)? | BLENDING) & !(ENDED | SHARED);
    if shared {
        flags |= SHARED;
    }
    ram.write(actor + 792, bytes_of(&[animation, flags]))?;
    ram.write(actor + 1214, &[0; 2])?;
    ram.write(actor + 916, bytes_of(&10000_i32))?;
    let flags = ram.read::<u32>(model + 80)? & !0x300;
    ram.write(model + 80, bytes_of(&flags))?;
    let changes = ram.read::<u16>(actor + 1408)? | 8;
    ram.write(actor + 1408, bytes_of(&changes))?;
    if report != 0 {
        record(ram, actor, report, shared, animation, scene.frames)?;
    }
    Ok(())
}

pub(super) fn tick(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    scene: &Scene,
    rig: &Rig,
    model: u32,
    next: u32,
) -> Result<u32> {
    let actor = model - 160;
    let [animation, mut flags] = ram.read::<[u32; 2]>(actor + 792)?;
    let [offset, bank, id] = clip(ram, actor, flags & SHARED != 0, animation)?;
    let result;
    let mut initialize = false;
    if flags & BLENDING != 0 {
        let transform = step::placement(ram, model, true)?;
        ram.write(model + 288, bytes_of(&transform))?;
        result = update(ram, stage, terrain, model, scene, rig)?;
        if result & 1 != 0 {
            flags &= !BLENDING;
            initialize = true;
        }
    } else {
        result = scene.advance(ram, stage, terrain, model, rig)?;
        if result & 1 != 0 || ram.read::<i32>(model + 96)? >= ram.read::<i32>(actor + 916)? {
            flags |= ENDED;
        }
        let combat = ram.read::<u32>(actor + 1228)? & !8;
        ram.write(actor + 1228, bytes_of(&combat))?;
        let motion = ram.read::<u32>(model + 80)? & !NO_TRANSLATION;
        ram.write(model + 80, bytes_of(&motion))?;
    }
    ram.write(actor + 796, bytes_of(&flags))?;
    // Ground effects from this step run before initialization, and the
    // first frame of the new clip can create its own ground effects.
    let current = ram.read::<u16>(model + 216)?;
    let fit = if id != current || current == 2 {
        u32::from(id)
    } else {
        u32::MAX
    };
    ram.write(next, bytes_of(&[u32::from(bank), u32::from(offset), fit]))?;
    Ok((result & !1) | u32::from(initialize))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn borrowed_clip_starts_its_event_clock_and_records_the_leader() -> Result<()> {
        let mut bytes = vec![0; 32768];
        let mut ram = Memory(&mut bytes);
        let actor = 1024;
        let model = actor + 160;
        let scene = Scene {
            resources: 8192,
            ..Scene::zeroed()
        };
        ram.write(actor + 820, bytes_of(&4096_u32))?;
        ram.write(4096 + 5 * 6, bytes_of(&[12_u16, 2, 3]))?;
        ram.write(actor + 796, bytes_of(&(ENDED | 1)))?;
        ram.write(actor + 1214, bytes_of(&16_i16))?;
        ram.write(actor + 1228, bytes_of(&8_u32))?;
        ram.write(actor + 1408, bytes_of(&32_u16))?;
        ram.write(model + 364, bytes_of(&OLD))?;
        ram.write(model + 384, bytes_of(&16384_u32))?;
        ram.write(model + 40, bytes_of(&6144_u32))?;
        ram.write(model + 362, bytes_of(&1_u16))?;
        ram.write(scene.resources + 2 * slots::SIZE + 8, bytes_of(&12000_u32))?;
        ram.write(3000, bytes_of(&[0_u32, 0, 3100, 3200, 1, 1]))?;
        play(&mut ram, scene, &Rig::default(), true, model, 5, 3000)?;
        assert_eq!(ram.read::<[u8; 4]>(3100)?, [5, 1, 1, 0]);
        assert_eq!(ram.read::<u32>(actor + 796)?, SHARED | BLENDING | 1);
        assert_eq!(ram.read::<u32>(model + 44)?, 12012);
        assert_eq!(ram.read::<u32>(model + 80)?, NO_TRANSLATION);
        assert_eq!(ram.read::<f32>(6144 + 12)?, 1.);
        assert_eq!(ram.read::<i16>(actor + 1214)?, 0);
        assert_eq!(ram.read::<u16>(actor + 1408)?, 40);
        Ok(())
    }
}

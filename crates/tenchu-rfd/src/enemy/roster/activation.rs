//! Wait for the model, set up the activation pose, then register the
//! collision body before the first normal or scripted actor update.
use super::*;
use crate::{
    actors::{actions, player::commands},
    bodies::Contacts,
    enemy::area,
    model::{channels, motion},
};
use std::mem::offset_of;

const ANCHOR: u32 = 1;
const REGISTER: u32 = 2;
const ANIMATION: u32 = 3;
const EFFECTS: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SetupFrame {
    placement: placement::Scene,
    shutdown: u32,
    player: u32,
    stats: u32,
    map: u32,
    wait: u32,
    idle: u32,
    online: [u32; 2],
    bank: u32,
    manual: u32,
    model: [u32; 5],
    weapon: [u32; 9],
    owner: [u32; 2],
    clip: [u32; 2],
}

impl SetupFrame {
    fn placed(&self, ram: &Memory<'_>) -> Result<bool> {
        let s = self.placement;
        let built_in = matches!(s.stage,10..=17|19..=28);
        let placed = built_in
            || (self.bank != 0
                && s.layout != 0
                && s.index < u32::from(ram.read::<u16>(self.bank)?));
        Ok(self.manual == 0 && placed)
    }

    fn callbacks(&self, ram: &Memory<'_>) -> Result<[u32; 2]> {
        let s = self.placement;
        if self.placed(ram)? && ram.read::<u16>(s.layout + s.index * 64 + 46)? != 0 {
            Ok([self.wait; 2])
        } else if self.weapon[8] != 0 {
            Ok(self.online)
        } else {
            Ok([s.normal, s.alternate])
        }
    }
}

fn reset(ram: &mut Memory<'_>, a: u32, stats: u32) -> Result<()> {
    let profile = ram.read::<u32>(a + 816)?;
    let guard = ram.read::<i16>(profile + 100)?.wrapping_mul(8);
    // Recycled slots retain their placement, loot, script and selected
    // effects. Clear only the fields written in phase two.
    for offset in [616, 632, 680, 696, 744] {
        ram.write(a + offset, &[0; 16])?;
    }
    for offset in [
        1268, 876, 1156, 1160, 1164, 1168, 820, 1180, 804, 896, 1416, 920, 1668, 1196, 824, 828,
        832, 1292, 800, 768, 1296, 1248, 1312, 1316, 1348, 1396,
    ] {
        ram.write(a + offset, &[0; 4])?;
    }
    for offset in [
        1410, 1412, 1414, 760, 1408, 910, 1212, 1334, 1332, 1330, 1328, 1340, 1342, 1224, 844,
        1202, 1240, 1242, 1326, 1324, 1322, 1320, 1370, 1362,
    ] {
        ram.write(a + offset, &[0; 2])?;
    }
    for offset in [1375, 914, 1347, 847, 846, 1369, 1346, 933, 156, 1366] {
        ram.write(a + offset, &[0])?;
    }
    ram.write(a + 1420, bytes_of(&-1i16))?;
    ram.write(a + 1344, bytes_of(&-1i16))?;
    ram.write(a + 1200, bytes_of(&guard))?;
    ram.write(a + 1260, bytes_of(&800f32))?;
    ram.write(a + 1352, bytes_of(&100f32))?;
    items::pickup::set_funds(ram, a, stats, 0)?;
    channels::request(ram, op::PlayChannel, [a + MODEL, 0, 0, 1])?;
    channels::request(ram, op::PlayChannel, [a + MODEL, 1, 2, 1])?;
    ram.write(a + PHASE, bytes_of(&3i16))
}

fn clip(ram: &Memory<'_>, a: u32, index: u32) -> Result<[u32; 2]> {
    let table = ram.read::<u32>(a + 1172)?;
    let [id, bank] = ram.read::<[u16; 2]>(table + index * 6)?;
    Ok([bank.into(), id.into()])
}

impl<S> Host<S> {
    pub(crate) fn measure_anchor(
        &mut self,
        ram: &mut Memory<'_>,
        model: u32,
        scene: u32,
    ) -> Result<u32> {
        let actor = model - MODEL;
        let position = ram.read::<[f32; 8]>(model + 112)?;
        ram.write(model + 112, &[0; 32])?;
        let [bank, id] = clip(ram, actor, 0)?;
        let result = motion::step::request(
            ram,
            &mut self.collision,
            &self.terrain,
            &self.files.rig,
            op::InitMotion,
            [model, scene, bank, id],
        )?;
        let mut joint = model::joint_point(ram, model, 1)?;
        let center = ram.read::<[f32; 4]>(model + 112)?;
        for i in 0..4 {
            joint[i] -= center[i];
        }
        ram.write(actor + 728, bytes_of(&joint))?;
        ram.write(model + 112, bytes_of(&position))?;
        Ok(result)
    }

    fn enemy_body(&self, ram: &mut Memory<'_>, a: u32, s: &SetupFrame) -> Result<()> {
        let profile = ram.read::<u32>(a + 816)?;
        let position = ram.read::<[f32; 4]>(a + 600)?;
        let heading = ram.read::<f32>(a + 1188)?;
        ram.write(a + MODEL + 112, bytes_of(&position))?;
        ram.write(a + MODEL + 144, bytes_of(&position))?;
        ram.write(a + MODEL + 132, bytes_of(&heading))?;
        let point = ram.read(a + 600)?;
        let layer = area::layer(s.map, point, ram.read(a + 1348)?, |map| {
            self.terrain.area(point, map)
        });
        ram.write(a + 1348, bytes_of(&layer))?;
        flags(ram, a + MODEL + 80, 0, 0x80)?;
        ram.write(a + 1276, &[0; 4])?;
        ram.write(a + 1268, bytes_of(&s.player))?;
        ram.write(a + 1264, bytes_of(&10000000f32))?;
        ram.write(a + 1304, bytes_of(&[10000000f32; 2]))?;
        let rotation = ram.read::<[f32; 4]>(a + MODEL + 128)?;
        ram.write(a + 32, bytes_of(&[position, rotation]))?;
        Contacts::init_body(
            ram,
            a,
            ram.read(profile + 36)?,
            ram.read(profile + 40)?,
            ram.read(profile + 2)?,
        )?;
        if ram.read::<u16>(a + 376)? == 71 {
            ram.write(a + 156, &[1])?;
        }
        Ok(())
    }

    fn initial_animation(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        s: &SetupFrame,
        world: u32,
    ) -> Result<()> {
        ram.write(a + 136, &[2, 0])?;
        let index = ram.read::<u16>(a + INDEX)?;
        let profile = ram.read::<u32>(a + 816)?;
        let mut health = ram.read::<f32>(profile + 52)?;
        self.tools.guards.spawn(index);
        let scene = s.placement;
        if scene.layout != 0 && s.placed(ram)? {
            let placement = ram.read::<placement::Placement>(scene.layout + scene.index * 64)?;
            if placement.patrol(scene.difficulty.min(2) as u8)
                && u16::from(placement.profile[1]) == ram.read::<u16>(a + 1222)?
                && let Some(&hero) =
                    crate::campaign::Hero::ALL.get(usize::from(ram.read::<u16>(s.stats + 16)?))
            {
                self.tools.guards.assign(
                    a,
                    index,
                    crate::enemy::profiles::Profile::new(
                        placement.profile,
                        hero,
                        scene.stage as u8,
                        scene.difficulty,
                    ),
                );
            }
        }
        if let Some(challenge) = &self.tools.challenge {
            health = challenge.guard_health(index, health);
        }
        if let Some(active) = &self.tools.waves {
            health = active.health(a, health);
        }
        ram.write(a + 80, bytes_of(&[health; 2]))?;
        ram.write(a + 72, bytes_of(&health))?;
        ram.write(a + 1376, &[0; 16])?;
        ram.write(a, bytes_of(&s.callbacks(ram)?))?;
        let dog = ram.read::<u16>(a + 376)? == 71;
        if dog {
            flags(ram, a + 1232, 0, 4)?;
        }
        let animation = if dog || (9000..=9200).contains(&ram.read::<i16>(a + 132)?) {
            0
        } else {
            12u32
        };
        ram.write(a + 792, bytes_of(&animation))?;
        ram.write(
            world + offset_of!(SetupFrame, clip) as u32,
            bytes_of(&clip(ram, a, animation)?),
        )
    }

    fn initial_action(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        s: &SetupFrame,
        world: u32,
    ) -> Result<()> {
        let position = ram.read::<[f32; 4]>(a + 600)?;
        ram.write(a + MODEL + 112, bytes_of(&position))?;
        ram.write(a + MODEL + 144, bytes_of(&position))?;
        let model = ram.read::<u16>(a + 376)?;
        actions::set(ram, a, if model == 71 { 0 } else { 3 })?;
        ram.write(a + 788, &[0; 4])?;
        actions::behavior(ram, a, 6)?;
        if model == 71 {
            ram.write(a + 1224, bytes_of(&8u16))?;
            flags(ram, a + 1228, 0, 0x8000)?;
        } else if let Some([x, y, z]) = self.tools.arrivals.remove(&ram.read::<u16>(a + INDEX)?) {
            // Enter the original search routine with the last known position.
            ram.write(a + 1224, bytes_of(&2u16))?;
            flags(ram, a + 1228, 0, 0x100)?;
            ram.write(a + 696, bytes_of(&[x, y, z, 1.]))?;
        }
        ram.write(a + 776, bytes_of(&s.idle))?;
        ram.write(a + 784, bytes_of(&s.idle))?;
        ram.write(a + PHASE, &[0; 6])?;
        ram.write(a + 932, &[0])?;
        ram.write(a + 1372, &[0; 3])?;
        let profile = ram.read::<u32>(a + 816)?;
        let owner = world + offset_of!(SetupFrame, owner) as u32;
        let weapon = world + offset_of!(SetupFrame, weapon) as u32;
        self.equip_attachment(ram, a, owner, weapon)?;
        ram.write(a + FLAGS, bytes_of(&1u32))?;
        let texture = if matches!(model, 69 | 70) {
            ram.read::<u16>(a + INDEX)? % 3
        } else {
            ram.read(profile + 102)?
        };
        ram.write(a + MODEL + 222, bytes_of(&texture))
    }
    fn ready(&mut self, ram: &mut Memory<'_>, a: u32) -> Result<()> {
        ram.write(a + 1192, &[0; 8])?;
        commands::reset(ram, a + 1664, 0)?;
        let serial = self.actors.serial();
        ram.write(a + 152, bytes_of(&serial))?;
        ram.write(a + 948, bytes_of(&u32::from(serial)))?;
        ram.write(a + 1422, &[0; 2])?;
        ram.write(a + 912, &[0])?;
        let profile = ram.read::<u32>(a + 816)?;
        let combat = match ram.read::<u8>(profile)? {
            10 | 61 | 63 | 67..=70 | 79 => 0,
            60 | 76..=78 => 0x800,
            _ => 0x400,
        };
        flags(ram, a + 1228, 0, combat)?;
        if ram.read::<u16>(a + 1302)? != 0 {
            ram.write(a + 26, &[128])?;
        }
        Ok(())
    }
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn activate_enemy(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        world: u32,
        resume: u32,
    ) -> Result<u32> {
        let mut s = ram.read::<SetupFrame>(world)?;
        if resume == REGISTER {
            s.manual = (self.tools.take_spawn(ram, actor)?
                || (s.placement.stage == 21 && self.tools.waves.is_some()))
            .into();
            ram.write(
                world + std::mem::offset_of!(SetupFrame, manual) as u32,
                bytes_of(&s.manual),
            )?;
        }
        match resume {
            0 => {
                let mut phase = ram.read::<i16>(actor + PHASE)?;
                if phase == 0 {
                    if self.place_enemy(ram, actor, world)? == 0 {
                        return Ok(0);
                    }
                    phase = 1;
                    ram.write(actor + PHASE, bytes_of(&phase))?;
                }
                if phase == 1 {
                    if s.shutdown != 0 {
                        placement::reject(ram, s.placement.actors, actor, s.placement.index)?;
                        return Ok(0);
                    }
                    let profile = ram.read::<u32>(actor + 816)?;
                    let id = ram.read::<u8>(profile + 1)?;
                    let model = world + offset_of!(SetupFrame, model) as u32;
                    if model::appearance::actor(
                        self,
                        ram,
                        op::BeginAppearance,
                        [actor + MODEL, id.into(), model, 0],
                    )? == 0
                    {
                        return Ok(0);
                    }
                    phase = 2;
                    ram.write(actor + PHASE, bytes_of(&phase))?;
                }
                match phase {
                    2 => {
                        reset(ram, actor, s.stats)?;
                        Ok(0)
                    }
                    3 | 4 => {
                        ram.write(actor + PHASE, bytes_of(&4i16))?;
                        ram.write(actor + MODEL + 352, bytes_of(&[0u16, 3, 1, 2]))?;
                        ram.write(actor + MODEL + 380, &[1, 1])?;
                        ram.write(actor + 915, &[2])?;
                        let profile = ram.read::<u32>(actor + 816)?;
                        let impact = ram.read::<i16>(profile + 94)?.wrapping_mul(8);
                        ram.write(actor + 88, bytes_of(&[impact, 0]))?;
                        Ok(ANCHOR)
                    }
                    _ => Ok(0),
                }
            }
            ANCHOR => {
                self.enemy_body(ram, actor, &s)?;
                Ok(REGISTER)
            }
            REGISTER => {
                self.initial_animation(ram, actor, &s, world)?;
                Ok(ANIMATION)
            }
            ANIMATION => {
                self.initial_action(ram, actor, &s, world)?;
                Ok(EFFECTS)
            }
            EFFECTS => {
                self.ready(ram, actor)?;
                Ok(0)
            }
            _ => Err("Invalid RFD enemy setup callback".into()),
        }
    }
}

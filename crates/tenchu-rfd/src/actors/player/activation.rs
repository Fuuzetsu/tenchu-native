//! Load the player model across as many ticks as it needs. Once the body
//! is ready the mission task signals activation for each player in turn.
use super::commands;
use crate::{
    actors::{actions, visibility},
    bodies::Contacts,
    campaign,
    host::{Host, Memory, op},
    items, model,
    results::Stats,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::mem::offset_of;
use tenchu_assets::{ReadAt, Result};

const PHASE: u32 = 762;
const MODEL: u32 = 160;
const FLAGS: u32 = 796;
const ANCHOR: u32 = 1;
const CONTROLLER: u32 = 2;
const HUD: u32 = 3;
const SCATTER: u32 = 4;
const BLADE: u32 = 5;
const AURA: u32 = 6;
const MANAGERS: u32 = 7;
const NEGATIVE: u32 = 8;
const CAMERA: u32 = 9;
const PLAY: u32 = 10;
const STORM: u32 = 11;
const SNOW: u32 = 12;
const THUNDER: u32 = 13;
const HAZARDS: u32 = 14;
const HIVES: u32 = 15;
const DRIPS: u32 = 16;
const HAND: u32 = 17;
const TRAPS: u32 = 18;
const MIST: u32 = 19;
const HAZE: u32 = 20;
const SPRAY: u32 = 21;
const SPECIAL: u32 = 22;
const BUBBLES: u32 = 23;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    model: [u32; 5],
    weapon: [u32; 9],
    owner: [u32; 2],
    stage: u32,
    checkpoint: u32,
    defeat: u32,
    stats: u32,
    loadouts: u32,
    skills: u32,
    progress: u32,
    online: u32,
    remote_skills: u32,
    players: u32,
    directions: u32,
    before: u32,
    after: u32,
    idle: u32,
    bodies: u32,
    local: [u32; 2],
    remote: [u32; 2],
    views: [u32; 2],
    camera_type: u32,
}

impl Scene {
    fn split(&self) -> bool {
        self.model[4] != 0
    }
    fn effects(&self, character: u8) -> u32 {
        if self.split() || campaign::multiplayer(self.stage) {
            return SPECIAL;
        }
        match self.stage {
            0 | 16 => STORM,
            1 => SNOW,
            2 if character == 1 => THUNDER,
            3 => HAZARDS,
            4 => DRIPS,
            5 if character != 2 => HAND,
            5 | 11 => MIST,
            6 => HIVES,
            7 => TRAPS,
            8 | 9 => HAZE,
            30 => SPRAY,
            _ => BUBBLES,
        }
    }
    fn skills(&self, ram: &mut Memory<'_>, player: u32) -> Result<()> {
        let stats = ram.read::<Stats>(self.stats + player * size_of::<Stats>() as u32)?;
        let hero = u32::from(stats.character);
        let value = if hero == 2 {
            let actor = ram.read::<u32>(self.players + 4 * player)?;
            if actor == 0 {
                0
            } else {
                let profile = ram.read::<u32>(actor + 816)?;
                let id = ram.read::<u8>(profile)?;
                campaign::request(ram, op::UnlockSkills, [id.into(), 0, 0, 0])? as u16
            }
        } else if hero < 2 && self.online != 0 && !matches!(self.stage, 16 | 17 | 28) {
            ram.read(self.remote_skills + 2 * hero)?
        } else {
            campaign::request(ram, op::LoadSkills, [hero, self.stage, self.progress, 0])? as u16
        };
        ram.write(self.skills + player * 2, bytes_of(&value))
    }

    fn reset(&self, ram: &mut Memory<'_>, a: u32) -> Result<()> {
        if !self.split() {
            ram.write(self.checkpoint, bytes_of(&1u32))?;
        }
        ram.write(self.defeat, &[0; 4])?;
        ram.write(a + FLAGS, &[0; 4])?;
        ram.write(a + 912, &[0])?;
        ram.write(a + 824, &[0; 22])?;
        ram.write(a + PHASE, bytes_of(&1i16))
    }
}

fn set_start(ram: &mut Memory<'_>, a: u32, mut at: [f32; 4]) -> Result<()> {
    let yaw = at[3];
    at[3] = 1.;
    ram.write(a + MODEL + 128, bytes_of(&[0., yaw, 0., 0.]))?;
    for offset in [MODEL + 112, 600, 648, 664, 616, 32] {
        ram.write(a + offset, bytes_of(&at))?;
    }
    ram.write(a + 696, &[0; 16])?;
    ram.write(a + 1188, bytes_of(&yaw))?;
    ram.write(a + 940, &[0; 8])
}

fn register_body(ram: &mut Memory<'_>, a: u32, s: &Scene, player: u32, maximum: f32) -> Result<()> {
    let profile = ram.read::<u32>(a + 816)?;
    let character = ram.read::<u8>(profile)?;
    let directions = s.directions + 256 * player;
    ram.write(a + 1192, bytes_of(&[directions, 0]))?;
    let patterns = if matches!(character, 86 | 99 | 101) {
        2
    } else {
        1
    };
    commands::reset(ram, directions, patterns)?;
    ram.write(a + FLAGS, bytes_of(&1u32))?;
    // Leave the current status, animation, and both shot targets intact.
    for offset in [
        800, 1156, 1268, 896, 1168, 1180, 768, 804, 1348, 1288, 920, 1392, 1396, 1416, 1236, 1252,
    ] {
        ram.write(a + offset, &[0; 4])?;
    }
    for offset in [
        904, 908, 1202, 1356, 910, 1408, 1410, 1412, 1414, 1242, 1244, 1246,
    ] {
        ram.write(a + offset, &[0; 2])?;
    }
    for offset in [932, 847, 846, 933, 1366, 1369, 1375] {
        ram.write(a + offset, &[0])?;
    }
    let guard = ram.read::<i16>(profile + 100)?.wrapping_mul(8);
    ram.write(a + 1200, bytes_of(&guard))?;
    ram.write(a + 1344, bytes_of(&-1i16))?;
    ram.write(a + 1358, bytes_of(&6000i16))?;
    items::pickup::set_funds(ram, a, s.stats, 0)?;
    ram.write(a + 1404, &[0; 4])?;
    ram.write(a + 1420, bytes_of(&-1i16))?;
    let texture = ram.read::<u16>(profile + 102)?;
    ram.write(a + MODEL + 222, bytes_of(&texture))?;
    let position = ram.read::<[f32; 4]>(a + 600)?;
    let rotation = ram.read::<[f32; 4]>(a + MODEL + 128)?;
    ram.write(a + 32, bytes_of(&[position, rotation]))?;
    Contacts::init_body(
        ram,
        a,
        ram.read(profile + 36)?,
        ram.read(profile + 40)?,
        ram.read(profile + 2)?,
    )?;
    ram.write(a + 136, &[2, 0])?;
    for address in [
        s.after + 4 * player,
        s.before + 4 * player,
        a + 80,
        a + 72,
        a + 84,
    ] {
        ram.write(address, bytes_of(&maximum))?;
    }
    ram.write(a + 1228, bytes_of(&0x8000u32))?;
    ram.write(a + 784, bytes_of(&s.idle))?;
    ram.write(a + 776, bytes_of(&s.idle))?;
    ram.write(a + PHASE, bytes_of(&15i16))
}

impl<S: ReadAt> Host<S> {
    fn prepare_player(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        world: u32,
        s: &Scene,
    ) -> Result<u32> {
        let player = u32::from(ram.read::<u8>(a + 915)?);
        let profile = ram.read::<u32>(a + 816)?;
        let mut phase = ram.read::<i16>(a + PHASE)?;
        if phase == 0 {
            s.reset(ram, a)?;
            phase = 1;
        }
        if phase == 1 {
            ram.write(a + 914, &[0])?;
            let bag = items::loadout(s.loadouts, player);
            let armor = items::bridge::request(
                &mut self.tools,
                ram,
                op::RemoveItem,
                [bag, (items::BASE + 21) as u32, 0, 0],
            )?;
            ram.write(a + 914, &[armor as u8])?;
            s.skills(ram, player)?;
            phase = 2;
            ram.write(a + PHASE, bytes_of(&phase))?;
        }
        if phase == 2 {
            let id = ram.read::<u8>(profile + 1)?;
            let model = world + offset_of!(Scene, model) as u32;
            if model::appearance::actor(
                self,
                ram,
                op::BeginAppearance,
                [a + MODEL, id.into(), model, 0],
            )? == 0
            {
                return Ok(0);
            }
            phase = 3;
            ram.write(a + PHASE, bytes_of(&phase))?;
        }
        if phase == 3 {
            ram.write(a + 792, &[0; 4])?;
            return Ok(ANCHOR);
        }
        if (4..=14).contains(&phase) {
            self.finish_body(ram, a, world, s, phase)?;
        }
        Ok(0)
    }

    fn finish_body(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        world: u32,
        s: &Scene,
        phase: i16,
    ) -> Result<()> {
        if phase <= 5 {
            ram.write(a + MODEL + 380, &[1, 1])?;
        }
        if phase <= 7 {
            ram.write(a + PHASE, bytes_of(&7i16))?;
            let owner = world + offset_of!(Scene, owner) as u32;
            let weapon = world + offset_of!(Scene, weapon) as u32;
            self.equip_attachment(ram, a, owner, weapon)?;
        }
        ram.write(a + PHASE, bytes_of(&14i16))?;
        let maximum = self
            .tools
            .challenge
            .as_ref()
            .and_then(|active| active.rules.health)
            .unwrap_or(100);
        let player = u32::from(ram.read::<u8>(a + 915)?);
        register_body(ram, a, s, player, f32::from(maximum))
    }

    pub(crate) fn load_player(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        world: u32,
        resume: u32,
    ) -> Result<u32> {
        let s = ram.read::<Scene>(world)?;
        if resume == 0 && ram.read::<i16>(a + PHASE)? != 15 {
            return self.prepare_player(ram, a, world, &s);
        }
        let player = u32::from(ram.read::<u8>(a + 915)?);
        let profile = ram.read::<u32>(a + 816)?;
        let character = ram.read::<u8>(profile)?;
        let original =
            self.loading.movesets[player as usize].map_or(character, |swap| swap.original);
        match resume {
            ANCHOR => {
                let at = if s.stage == u32::from(crate::extra::STAGE) {
                    self.extra
                        .as_ref()
                        .ok_or("Missing extra-stage map")?
                        .map
                        .start
                } else {
                    self.files.objectives.starts.lookup(
                        s.stage,
                        self.tools
                            .arena
                            .as_ref()
                            .and_then(|a| a.config.mission)
                            .map_or(original, |m| m.hero as u8),
                        s.split() || campaign::multiplayer(s.stage),
                        player.min(1),
                    )?
                };
                set_start(ram, a, at)?;
                self.finish_body(ram, a, world, &s, 4)?;
                Ok(0)
            }
            0 => {
                if ram.read::<u32>(a + FLAGS)? & 2 == 0 {
                    return Ok(0);
                }
                if s.weapon[8] != 0 {
                    ram.write(a, bytes_of(&s.remote))?;
                } else {
                    ram.write(a, bytes_of(&s.local))?;
                    actions::behavior(ram, a, 6)?;
                }
                if character == 2 && s.stage == 2 {
                    ram.write(a + 768, bytes_of(&9u32))?;
                    actions::set(ram, a, 8)?;
                    // The loader overrides the helper's phase ten before registration.
                } else {
                    actions::set(ram, a, 0)?;
                }
                ram.write(a + PHASE, &[0; 2])?;
                self.bodies.set_player(player, a);
                ram.write(s.bodies + 4 * player, bytes_of(&a))?;
                let camera = if character <= 2 {
                    u32::from(character)
                } else {
                    0
                };
                ram.write(
                    world + offset_of!(Scene, camera_type) as u32,
                    bytes_of(&camera),
                )?;
                if player > 2
                    || player == 1
                        && self
                            .tools
                            .arena
                            .as_ref()
                            .is_some_and(|a| a.config.mission.is_some())
                {
                    // The caller creates the controller when this step returns.
                    set_start(ram, a, crate::arena::start(self, s.stage, player, None)?)?;
                }
                Ok(CONTROLLER)
            }
            CONTROLLER => {
                visibility(ram, a + MODEL, true, false)?;
                Ok(HUD)
            }
            HUD if s.stage == 4 && original == 2 => Ok(SCATTER),
            HUD | SCATTER => {
                items::equip_player(ram, a, items::loadout(s.loadouts, player), character)?;
                if character == 2 {
                    return Ok(AURA);
                }
                if !s.split() {
                    return Ok(BLADE);
                }
                begin_mission(ram, a, &s, player)
            }
            BLADE | AURA => begin_mission(ram, a, &s, player),
            MANAGERS => Ok(NEGATIVE),
            NEGATIVE => {
                self.tools.stances[player as usize] = Default::default();
                self.tools.wounds[player as usize]
                    .start(self.tools.tweaks.bleeding, self.rng.0 ^ player);
                ram.write(a + 1160, bytes_of(&[a, a]))?;
                let slot = if player < 2 {
                    s.views[player as usize]
                } else {
                    crate::runtime::arena_view_pointer(player)
                };
                ram.write(a + 936, bytes_of(&slot))?;
                let view = ram.read::<u32>(slot)?;
                let angle = ram.read::<f32>(view + 20)?;
                ram.write(a + 1204, bytes_of(&angle))?;
                ram.write(a + 928, &[0; 4])?;
                let serial = self.actors.serial();
                ram.write(a + 152, bytes_of(&serial))?;
                ram.write(a + 948, bytes_of(&u32::from(serial)))?;
                Ok(CAMERA)
            }
            CAMERA => {
                let impact = ram.read::<i16>(profile + 94)?.wrapping_mul(8);
                ram.write(a + 88, bytes_of(&[impact, 0]))?;
                self.actors.pauses = 0;
                self.actors.blockers = 0;
                Ok(PLAY)
            }
            PLAY => Ok(s.effects(original)),
            HAZARDS => Ok(HIVES),
            HAND | TRAPS => Ok(MIST),
            DRIPS | HAZE => Ok(SPRAY),
            STORM | SNOW | THUNDER | HIVES | MIST | SPRAY | SPECIAL => Ok(BUBBLES),
            _ => Err("Invalid RFD player activation callback".into()),
        }
    }
}

fn begin_mission(ram: &mut Memory<'_>, a: u32, s: &Scene, player: u32) -> Result<u32> {
    Stats::begin(ram, s.stats + player * size_of::<Stats>() as u32)?;
    ram.write(a + 1902, bytes_of(&1i16))?;
    ram.write(a + 1920, bytes_of(&s.local))?;
    Ok(if player == 0 { MANAGERS } else { NEGATIVE })
}

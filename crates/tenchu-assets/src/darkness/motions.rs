use super::{archive::Archive, characters, data_offset, float};
use crate::{ReadAt, Result, disc::Disc, i16_le, slice, u16_le, u32_le};
use std::collections::BTreeMap;

mod arena;
pub use arena::arena_styles;
pub mod commands;
pub mod cues;
pub mod profiles;
pub(super) mod ps2;

pub const MODEL_SLOTS: usize = 107;

/// EM12 reads beyond its seven listed rows after six failed attempts.
/// Since the press count only increases, even the last possible path
/// escapes by row 26 (row 22 for type 68) in the Xbox data layout.
pub struct Bites {
    pub bait: [[i32; 2]; 2],
    pub ordinary: [[i32; 2]; 2],
    chances: [[[i16; 4]; 27]; 2],
}

impl Bites {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut chances = [[[0; 4]; 27]; 2];
        for (table, address) in chances.iter_mut().zip([0x49b134, 0x49b234]) {
            let offset = data_offset(address)?;
            for (i, chance) in table.iter_mut().flatten().enumerate() {
                *chance = i16_le(exe, offset + 2 * i)?;
            }
        }
        let frames = |address| -> Result<[[i32; 2]; 2]> {
            let mut bait = [[0; 2]; 2];
            let offset = data_offset(address)?;
            for (i, frame) in bait.iter_mut().flatten().enumerate() {
                *frame = u32_le(exe, offset + 4 * i)? as i32;
            }
            Ok(bait)
        };
        Ok(Self {
            bait: frames(0x49b16c)?,
            ordinary: frames(0x4a65a8)?,
            chances,
        })
    }

    pub fn escape(&self, special: bool, attempt: i16) -> Result<[i16; 4]> {
        self.chances[usize::from(special)]
            .get(attempt as usize)
            .copied()
            .ok_or_else(|| format!("Invalid RFD bite attempt {attempt}"))
    }
}

/// Compact the Xbox attack windows in order, retaining frame-255
/// sentinels and skipping the padding between single records.
pub fn combo_windows(exe: &[u8]) -> Result<[u8; 100 * 6]> {
    let mut windows = [0; 100 * 6];
    let mut offset = 0;
    for (address, count) in [
        (0x4cd410, 6), // Rikimaru
        (0x4cd434, 4), // alternate
        (0x4cd44c, 3), // weapon 5
        (0x4d1560, 7), // Ayame
        (0x4d3618, 3), // Tesshu
        (0x473acc, 1), // bs08GuardFirst
        (0x473ad4, 1), // bs08GuardLater
        (0x499d24, 1), // guardFirst
        (0x499d2c, 1), // guardLater
        (0x473b94, 4), // bs08Windows
        (0x474114, 3), // bs21Windows
        (0x486488, 3), // em02Type52Windows
        (0x48649c, 3), // em02Type53Windows
        (0x488e54, 3), // em04Type98Windows
        (0x488e68, 3), // em04Type99Windows
        (0x48ca10, 3), // em07Windows
        (0x49bbfc, 3), // em29Windows
        (0x49bcc4, 3), // em30Windows
        (0x49a5bc, 4), // em03Windows
        (0x49b494, 4), // em28Windows
        (0x49aef4, 1), // em10First
        (0x49aefc, 1), // em10Second
        (0x49af04, 1), // em10Lunge
        (0x49b844, 1), // em23First
        (0x49b84c, 1), // em23Second
        (0x49b854, 1), // em23Lunge
        (0x49b85c, 1), // em23Finish
        (0x472ec4, 1), // bs01First
        (0x472ecc, 1), // bs01SecondWindow
        (0x472ed4, 1), // bs01ThirdWindow
        (0x473104, 1), // bs02OpenWindow
        (0x47310c, 1), // bs02ForwardWindow
        (0x473114, 1), // bs02SlideWindow
        (0x47311c, 1), // bs02FinishWindow
        (0x473594, 1), // bs05Window
        (0x474054, 1), // bs19ComboWindow
        (0x473954, 2), // bs18Windows
        (0x4741dc, 5), // bs22Windows
        (0x48d6d0, 3), // em08Windows
    ] {
        let end = offset + 6 * count;
        windows[offset..end].copy_from_slice(slice(exe, data_offset(address)?, 6 * count)?);
        offset = end;
    }
    // Duel windows have two bytes of padding between records.
    let first = data_offset(0x473e8c)?;
    for (index, window) in windows[offset..].chunks_exact_mut(6).enumerate() {
        window.copy_from_slice(slice(exe, first + 8 * index, 6)?);
    }
    Ok(windows)
}

/// Fixed encounter positions in comparison order. The warp search stops
/// at the first location farther away than its random starting point.
pub struct Warps {
    pub seals: [[[f32; 4]; 8]; 2],
    pub magic: [[f32; 4]; 8],
}

impl Warps {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let group = |address| -> Result<[[f32; 4]; 8]> {
            let base = data_offset(address)?;
            let mut points = [[0.; 4]; 8];
            for (i, v) in points.iter_mut().flatten().enumerate() {
                *v = float(exe, base + i * 4)?;
            }
            Ok(points)
        };
        Ok(Self {
            seals: [group(0x473710)?, group(0x473790)?],
            magic: group(0x472c70)?,
        })
    }
}

/// Layer order for the character models in the Xbox executable.
pub fn draw_priorities(exe: &[u8]) -> Result<[u16; MODEL_SLOTS]> {
    // The Xbox indexes past the 104 listed entries for the final three
    // models. Their keys come from the first six bytes of jointAxes.
    let mut priorities = [0; MODEL_SLOTS];
    let start = data_offset(0x4c1be8)?;
    for (i, value) in priorities.iter_mut().enumerate() {
        *value = u16_le(exe, start + 2 * i)?;
    }
    Ok(priorities)
}

/// Model, resource offset, contact radius, flags and two blade endpoints.
pub fn weapon_profiles(exe: &[u8]) -> Result<&[u8; 36 * 48]> {
    let at = data_offset(0x4fb480)?;
    let profiles = slice(exe, at, 36 * 48)?;
    for row in profiles.chunks_exact(48) {
        if u32_le(row, 0)? >= MODEL_SLOTS as u32 || float(row, 8)? < 0. {
            return Err("Invalid RFD weapon profile".into());
        }
        for i in (16..48).step_by(4) {
            float(row, i)?;
        }
    }
    Ok(profiles.try_into().unwrap())
}

/// Four model choices per stage for Rikimaru, Ayame and Tesshu.
pub type Disguises = [[[u16; 4]; 31]; 3];

pub fn disguises(exe: &[u8]) -> Result<Disguises> {
    let mut tables = [[[0; 4]; 31]; 3];
    for (table, address) in tables.iter_mut().zip([0x4cd318, 0x4d1468, 0x4d3520]) {
        let start = data_offset(address)?;
        for (i, model) in table.iter_mut().flatten().enumerate() {
            *model = u16_le(exe, start + 2 * i)?;
            if usize::from(*model) >= MODEL_SLOTS {
                return Err("Invalid RFD disguise model".into());
            }
        }
    }
    Ok(tables)
}

/// Player and enemy jumps, in lift, acceleration, speed and drag order.
pub fn jump_profiles(exe: &[u8]) -> Result<[[[f32; 4]; 6]; 2]> {
    let mut tables = [[[0.; 4]; 6]; 2];
    for (table, address) in tables.iter_mut().zip([0x4cf580, 0x474808]) {
        let start = data_offset(address)?;
        for (i, value) in table.iter_mut().flatten().enumerate() {
            *value = float(exe, start + 4 * i)?;
        }
    }
    Ok(tables)
}

/// Seven projectile rows, each with two animation IDs, an item ID and two sound IDs.
pub fn projectile_actions(exe: &[u8]) -> Result<[u8; 7 * 16]> {
    Ok(slice(exe, data_offset(0x474920)?, 7 * 16)?
        .try_into()
        .unwrap())
}

/// Standing and crouched backward turns. The two addresses are also
/// part of actor state, overlaid by the wall alignment fields.
#[derive(Default)]
pub struct BackwardTurn {
    pub animations: u32,
    pub actions: u32,
    pub clips: [u32; 4],
    pub exits: [u32; 4],
}

impl BackwardTurn {
    pub fn read(exe: &[u8]) -> Result<[Self; 2]> {
        let mut turns = [Self::default(), Self::default()];
        for (turn, base) in turns.iter_mut().zip([0x4748e0, 0x474900]) {
            turn.actions = base;
            turn.animations = base + 16;
            let at = data_offset(base)?;
            for i in 0..4 {
                turn.exits[i] = u32_le(exe, at + 4 * i)?;
                turn.clips[i] = u32_le(exe, at + 16 + 4 * i)?;
            }
        }
        Ok(turns)
    }
}

/// Three camera orientations, each with its own order for the two sides.
#[derive(Clone, Copy, Default)]
pub struct WallView {
    pub slide: [u32; 2],
    pub angles: [f32; 2],
    pub push: f32,
    pub center: u32,
    pub cameras: [u32; 2],
    pub items: [u32; 2],
    pub sides: [u16; 2],
}

impl WallView {
    pub fn read(exe: &[u8]) -> Result<[Self; 3]> {
        let mut views = [Self::default(); 3];
        for (i, view) in views.iter_mut().enumerate() {
            let at = data_offset(0x4d98d0)? + 60 * i;
            view.push = float(exe, at + 28)?;
            view.center = u32_le(exe, at + 32)?;
            for j in 0..2 {
                let base = at + 4 * j;
                view.slide[j] = u32_le(exe, base + 12)?;
                view.angles[j] = float(exe, base + 20)?;
                view.cameras[j] = u32_le(exe, base + 36)?;
                view.items[j] = u32_le(exe, base + 44)?;
                view.sides[j] = u32_le(exe, base + 52)? as u16;
            }
        }
        Ok(views)
    }
}

/// Rest translations used to fit clips from another character.
#[derive(Default)]
pub struct Proportions {
    player: [[f32; 3]; 31],
    enemy: [[f32; 3]; 31],
    pub axes: [[f32; 4]; 4],
    pub eyes: [[[f32; 4]; 2]; 5],
}

impl Proportions {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut tables = Self::default();
        for (address, table) in [
            (0x4c1d20, &mut tables.player),
            (0x4c1ea0, &mut tables.enemy),
        ] {
            let offset = data_offset(address)?;
            for (i, value) in table.iter_mut().flatten().enumerate() {
                *value = float(exe, offset + 4 * i)?;
            }
        }
        let eyes = data_offset(0x47ffa8)?;
        for (i, value) in tables.eyes.iter_mut().flatten().flatten().enumerate() {
            *value = float(exe, eyes + 4 * i)?;
        }
        let axes = data_offset(0x4c1cb8)?;
        for (i, value) in tables.axes.iter_mut().flatten().enumerate() {
            *value = float(exe, axes + 4 * i)?;
        }
        Ok(tables)
    }

    pub fn reference(&self, id: u16) -> Option<&[[f32; 3]; 31]> {
        match id {
            2 => Some(&self.player),
            32 => Some(&self.enemy),
            _ => None,
        }
    }
}

pub struct Rig {
    pub parents: [Option<usize>; 31],
    pub translations: [[f32; 3]; 31],
    pub inverse_bind: [[f32; 16]; 31],
}

pub struct Frame {
    pub rotations: [[f32; 4]; 31],
    pub translations: [[f32; 3]; 31],
}

pub struct Motion {
    pub action: u16,
    pub frames: Vec<Frame>,
    pub hit: Option<Hit>,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub start: i16,
    pub end: i16,
    pub power: i16,
    pub parts: u32,
    pub combo: Option<[i16; 2]>,
}

pub struct Hero {
    pub index: usize,
    pub model: String,
    pub rig: Rig,
    pub motions: Vec<Motion>,
    pub walk: f32,
    pub run: f32,
    pub turn: f32,
}

// File offsets of the player definitions, combo windows and melee event
// lists in the supported retail DEFAULT.XBE.
const DEFINITIONS: [usize; 3] = [0x4bfa40, 0x4c28b8, 0x4c4468];
const COMBOS: [usize; 3] = [0x4bd870, 0x4c19c0, 0x4c3a78];
const ATTACKS: [&[(u16, usize)]; 4] = [
    &[
        (0x74, 0x4be318),
        (0x76, 0x4be3a0),
        (0x78, 0x4be428),
        (0x73, 0x4bef38),
        (0x8d, 0x4bf130),
    ],
    &[
        (0x74, 0x4c1b60),
        (0x76, 0x4c1be8),
        (0x78, 0x4c1d10),
        (0x73, 0x4c20e0),
        (0x8d, 0x4c2230),
    ],
    &[(0x74, 0x4c3b20), (0x75, 0x4c3b90), (0x8d, 0x4c3e70)],
    // Type 24 BS01 opening, second, third and last unarmed hits.
    &[
        (0x74, 0x44f170),
        (0x75, 0x44f1e0),
        (0x76, 0x44f238),
        (0x77, 0x44f290),
    ],
];

fn bank_name(id: u16) -> Result<&'static str> {
    Ok(match id {
        2 => "pl00/pl00.v2",
        6 => "pl01/pl01.v2",
        9 => "pl02/pl02.v2",
        15 => "bs01/bs01.v2",
        84 => "comon/cmot.v2",
        85 => "comon/fnmot.v2",
        86 => "comon/mnmot.v2",
        _ => return Err(format!("Unknown RFD motion bank {id}")),
    })
}

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Hero>> {
    load_actors(disc, false)
}

pub fn combat_styles(disc: &Disc<impl ReadAt>) -> Result<Vec<Hero>> {
    load_actors(disc, true)
}

fn load_actors(disc: &Disc<impl ReadAt>, include_boss: bool) -> Result<Vec<Hero>> {
    if !disc.is_xbox() {
        return ps2::load(disc);
    }
    let executable = super::executable(disc)?;
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let mut archives = BTreeMap::new();
    let mut heroes = Vec::new();
    let boss = include_boss.then_some(data_offset(0x45f390)?);
    for (index, definition) in DEFINITIONS.into_iter().chain(boss).enumerate() {
        let definition = slice(&executable, definition, 0x50)?;
        let model = if index == 3 {
            "bs01".to_owned()
        } else {
            format!("pl0{index}")
        };
        let rig = characters::rig(&archive.read(disc, &format!("{model}/{model}.s4"))?)?;
        let table = data_offset(u32_le(definition, 0x1c)?)?;
        let mut actions = vec![0, 2, 3, 4, 6, 8, 0x87];
        actions.extend(ATTACKS[index].iter().map(|&(action, _)| action));
        let mut motions = Vec::new();
        for action in actions {
            let row = slice(&executable, table + usize::from(action) * 6, 6)?;
            let clip = usize::from(u16_le(row, 0)?);
            let bank = u16_le(row, 2)?;
            if let std::collections::btree_map::Entry::Vacant(e) = archives.entry(bank) {
                e.insert(archive.read(disc, bank_name(bank)?)?);
            }
            let bank = &archives[&bank];
            let frames = clip_frames(bank, clip, &rig, Clip::Motion)
                .map_err(|e| format!("RFD hero {index} action {action:x}: {e}"))?;
            let hit = ATTACKS[index]
                .iter()
                .position(|&(a, _)| a == action)
                .map(|i| {
                    let combo = if i + 1 < if index == 2 { 2 } else { 3 } {
                        let offset = if index == 3 {
                            data_offset([0x472ec4, 0x472ecc][i])?
                        } else {
                            COMBOS[index] + i * 6
                        };
                        let window = slice(&executable, offset, 6)?;
                        Some([(i16_le(window, 0)? + 1) / 2, (i16_le(window, 2)? - 1) / 2])
                    } else {
                        None
                    };
                    hit(&executable, ATTACKS[index][i].1, combo)
                })
                .transpose()?;
            if hit.is_some_and(|h| h.end >= frames.len() as i16) {
                return Err("RFD attack extends past its motion".into());
            }
            motions.push(Motion {
                action,
                frames,
                hit,
            });
        }
        heroes.push(Hero {
            index,
            model,
            rig,
            motions,
            walk: float(definition, 0x38)?,
            run: float(definition, 0x40)?,
            turn: float(definition, 0x48)?,
        });
    }
    Ok(heroes)
}

fn model_path(catalog: &super::layout::resources::Models, index: usize) -> Result<String> {
    let names = &catalog.names;
    let offset = *names
        .characters
        .get(index)
        .ok_or("Invalid RFD portrait slot")?;
    let bytes = names
        .strings
        .get(offset as usize..)
        .ok_or("Invalid RFD portrait path")?
        .split(|c| *c == 0)
        .next()
        .unwrap_or_default();
    Ok(std::str::from_utf8(bytes)
        .map_err(|_| "Invalid RFD portrait path")?
        .replace('\\', "/")
        .to_ascii_lowercase())
}

/// Use the actor's own rig and idle record. The mesh and movement can
/// come from different files, including the doubles and Kagura's fox.
pub fn portrait(
    disc: &Disc<impl ReadAt>,
    profiles: &profiles::Profiles,
    catalog: &super::layout::resources::Models,
    kind: u8,
) -> Result<(characters::Character, Rig, Frame)> {
    let address = profiles
        .directory
        .get(usize::from(kind))
        .ok_or("Invalid RFD portrait actor")?;
    let actor = profiles
        .actors
        .get(address)
        .ok_or("Missing RFD portrait profile")?;
    let idle = profiles
        .animations
        .get(&actor.animations)
        .ok_or("Missing RFD portrait animation")?;
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let mesh = model_path(catalog, usize::from(actor.identity[1]) * 4)?;
    let id = mesh
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".s4"))
        .ok_or("Missing RFD portrait model")?;
    let body = archive.read(disc, &mesh)?;
    let rig = characters::rig(&body)?;
    let bank = archive.read(
        disc,
        &model_path(catalog, usize::from(u16_le(idle, 2)?) * 4 + 1)?,
    )?;
    let frame = clip_frames(&bank, usize::from(u16_le(idle, 0)?), &rig, Clip::Pose)?
        .into_iter()
        .next()
        .ok_or("Empty RFD idle motion")?;
    Ok((characters::preview(id, &body)?, rig, frame))
}

enum Clip {
    Motion,
    Pose,
}

fn clip_frames(bank: &[u8], clip: usize, rig: &Rig, mode: Clip) -> Result<Vec<Frame>> {
    let count = u32_le(bank, 4)? as usize;
    if slice(bank, 0, 4)? != b"MLTt" || count > 512 || !(2..count + 2).contains(&clip) {
        return Err("Invalid RFD motion archive/index".into());
    }
    let start = u32_le(bank, clip * 4)? as usize;
    let header = slice(bank, start, 16 + 31 * 4)?;
    if &header[..4] != b"KMTv" || u16_le(header, 4)? != 31 {
        return Err("Invalid V2 motion header".into());
    }
    let ticks = u16_le(header, 6)? as usize;
    let count = ticks.div_ceil(2);
    // Still poses (e.g. EM08) have just one sample. Track offsets always
    // depend on the full length, even when only reading the first frame.
    let decoded = match mode {
        Clip::Pose if (1..=4096).contains(&ticks) => 1,
        Clip::Motion if (3..=4096).contains(&ticks) => count,
        _ => return Err("Invalid V2 motion length".into()),
    };
    let mut frames: Vec<_> = (0..decoded)
        .map(|_| Frame {
            rotations: [[0., 0., 0., 1.]; 31],
            translations: rig.translations,
        })
        .collect();
    for joint in 0..31 {
        let at = u32_le(header, 16 + 4 * joint)? as usize;
        let flags = slice(bank, at, 2)?;
        let samples = |flag| match flag {
            0 => Ok(1),
            1 => Ok(count),
            _ => Err("Invalid V2 track mode"),
        };
        let positions = samples(flags[0])?;
        let rotations = samples(flags[1])?;
        let data = slice(bank, at + 2, (positions + rotations) * 8)?;
        for (i, frame) in frames.iter_mut().enumerate() {
            // Shared clips use the selected body's rest translations for rigid joints.
            if positions > 1 {
                let pos = i * 8;
                for axis in 0..3 {
                    let v = f32::from(i16_le(data, pos + axis * 2)?) / 32.;
                    frame.translations[joint][axis] = if axis == 1 { -v } else { v };
                }
            }
            let rot = (positions + i.min(rotations - 1)) * 8;
            let mut length = 0.;
            for axis in 0..4 {
                let v = f32::from(i16_le(data, rot + axis * 2)?) / 30000.;
                frame.rotations[joint][axis] = if axis == 0 || axis == 2 { -v } else { v };
                length += v * v;
            }
            if !(0.98..=1.02).contains(&length) {
                return Err("Invalid V2 rotation".into());
            }
        }
    }
    Ok(frames)
}

/// Animation commands with no callback addresses. Scripts containing
/// callbacks require an explicit mapping to native handlers.
pub fn frame_events(exe: &[u8], address: u32, capacity: usize) -> Result<&[u8]> {
    checked_track(exe, address, capacity, None)
}

fn checked_track(
    exe: &[u8],
    address: u32,
    capacity: usize,
    callback: Option<(u16, u32)>,
) -> Result<&[u8]> {
    let start = data_offset(address)?;
    let mut previous = -1;
    for i in 0..capacity {
        let command = slice(exe, start + i * 12, 12)?;
        let frame = i16_le(command, 0)?;
        let kind = u16_le(command, 2)?;
        if frame == -1 && kind == 0xffff {
            return slice(exe, start, (i + 1) * 12);
        }
        // Defeat 48 has a late effect behind a footstep. Ayame's prayer
        // runs into the adjacent charm track, which starts at frame 10.
        // BS17 enters the grab hold from the start or directly at
        // the frame-29 unpair command following the frame-34 sounds.
        // BS01 also enters the throw at the frame-45 voice after the
        // frame-204 sound. BS11 shares a frame-70 voice after the
        // frame-157 vibration. Preserve the stored order in each case.
        let shared_tail = matches!(
            (address, i, previous, frame, kind),
            (0x4a3a7c, 3, 253, 235, 6)
                | (0x4d2224, 2, 20, 10, 1)
                | (0x45d5cc, 3, 34, 29, 22)
                | (0x45f230, 16, 204, 45, 5)
                | (0x46aec0, 10, 157, 70, 5)
        );
        let supported =
            matches!(kind,1..=17|20..=47) || callback == Some((kind, u32_le(command, 4)?));
        if frame < 0 || (frame < previous && !shared_tail) || !supported {
            return Err(format!("Invalid RFD frame event in script {address:#x}"));
        }
        previous = frame;
    }
    // EM15 has no end command. Four zero bytes follow the final
    // sound. Its destination leaves an extra zero record for lookahead.
    if address == 0x492110
        && capacity == 13
        && previous == 129
        && u32_le(exe, start + 13 * 12)? == 0
    {
        return slice(exe, start, 13 * 12);
    }
    Err(format!("Unterminated RFD frame script {address:#x}"))
}

fn hit(executable: &[u8], start: usize, combo: Option<[i16; 2]>) -> Result<Hit> {
    let mut power = 0;
    let mut hit = None;
    for i in 0..256 {
        let event = slice(executable, start + i * 12, 12)?;
        let frame = i16_le(event, 0)?;
        if frame < 0 {
            break;
        }
        match u16_le(event, 2)? {
            14 => {
                power = i16::try_from(u32_le(event, 4)?).map_err(|_| "RFD damage out of range")?
            }
            15 => {
                if hit.is_some() || power <= 0 {
                    return Err("Unsupported RFD multiple-hit event".into());
                }
                hit = Some(Hit {
                    start: (frame + 1) / 2,
                    end: 0,
                    power,
                    parts: u32_le(event, 8)?,
                    combo,
                });
            }
            16 => {
                if let Some(hit) = &mut hit {
                    hit.end = (frame + 1) / 2;
                    break;
                }
            }
            _ => {}
        }
    }
    hit.filter(|hit| hit.end > hit.start && hit.parts & 0xf0000 != 0)
        .ok_or_else(|| "Incomplete RFD melee event".into())
}

//! RFD versus and campaign actors use the same 240-entry directory as
//! the heroes. Resolve both the motion and its cue list through the actor
//! profile, since even fighters sharing a mesh can use different banks.
use super::*;
use crate::darkness::{
    arena::{FIGHTERS, Fighter},
    layout::resources::Models,
};

pub fn arena_styles(disc: &Disc<impl ReadAt>) -> Result<Vec<(&'static Fighter, Hero)>> {
    if !disc.is_xbox() {
        return Ok(Vec::new());
    }
    let executable = super::super::executable(disc)?;
    let profiles = profiles::Profiles::read(&executable)?;
    let catalog = Models::read(&executable)?;
    let archive = Archive::open(disc, "MEDIA/M.CON")?;
    let cues = cues::Cues::read(&executable)?;
    let mut banks = BTreeMap::new();
    let mut out = Vec::new();
    for fighter in FIGHTERS {
        // The heroes and BS01 are handled by combat_styles. BS00 (23)
        // only calls a scripted effect and has no weapon contact events.
        if matches!(fighter.id, 0..=2 | 23 | 24) {
            continue;
        }
        let actor = &profiles.actors[&profiles.directory[usize::from(fighter.id)]];
        let table = &profiles.animations[&actor.animations];
        let event = cues::TABLES
            .iter()
            .position(|(address, _)| *address == actor.events)
            .ok_or("Missing arena events")?;
        let mesh = match fighter.id {
            // The dog costumes play the two ninja banks.
            103 => 2,
            95 => 6,
            _ => usize::from(actor.identity[1]),
        };
        let rig = characters::rig(&archive.read(disc, &model_path(&catalog, mesh * 4)?)?)?;
        let mut read = |action: u16| -> Result<Vec<Frame>> {
            let row = usize::from(action) * 6;
            let id = usize::from(u16_le(table, row)?);
            let slot = usize::from(u16_le(table, row + 2)?);
            if id < 2 || id == usize::from(u16::MAX) {
                return Ok(Vec::new());
            }
            if let std::collections::btree_map::Entry::Vacant(e) = banks.entry(slot) {
                e.insert(archive.read(disc, &model_path(&catalog, slot * 4 + 1)?)?);
            }
            let bank = &banks[&slot];
            let header = u32_le(bank, id * 4)? as usize;
            let mode = if u16_le(bank, header + 6)? < 3 {
                Clip::Pose
            } else {
                Clip::Motion
            };
            clip_frames(bank, id, &rig, mode)
        };
        let mut motions = Vec::new();
        for action in [0, 2, 3, 4, 6, 8, 0x87] {
            let frames = read(action)?;
            if !frames.is_empty() {
                motions.push(Motion {
                    action,
                    frames,
                    hit: None,
                });
            }
        }
        // Bs11Combo has a separate windup and paired actor. Its solo
        // attack 58 instead pairs animation 123 with event list 12.
        let first = if fighter.id == 37 { 12 } else { 8 };
        let index = match fighter.id {
            95 | 101 | 104 | 54 => 1,
            25..=27 | 62 | 80 | 86..=87 | 100 | 102 => 3,
            _ => 0,
        };
        for slot in first..=first.max(10) {
            let Some(offset) = cues.tables[event][slot] else {
                continue;
            };
            let Some(mut hit) = strike(&cues.records[offset as usize..])? else {
                continue;
            };
            let frames = read(if fighter.id == 37 {
                123
            } else {
                108 + slot as u16
            })?;
            if frames.len() <= hit.start as usize {
                continue;
            }
            hit.end = hit.end.min(frames.len() as i16 - 1);
            let step = slot - first;
            hit.combo = window(&executable, fighter.id, step)?;
            let action = 0x74 + step as u16 * if index == 3 { 1 } else { 2 };
            motions.push(Motion {
                action,
                frames,
                hit: Some(hit),
            });
        }
        let stat = |offset: usize| float(&actor.stats, offset - 36);
        out.push((
            fighter,
            Hero {
                index,
                model: fighter.body.into(),
                rig,
                motions,
                walk: stat(0x38)?,
                run: stat(0x40)?,
                turn: stat(0x48)?,
            },
        ));
    }
    Ok(out)
}

// The destination supports a single contact interval. Keep the first
// interval and its power when the attack restarts contact without an off.
fn strike(bytes: &[u8]) -> Result<Option<Hit>> {
    let mut power = 0;
    let mut first: Option<Hit> = None;
    for event in bytes.chunks_exact(12).take(256) {
        let n = i16_le(event, 0)?;
        if n < 0 {
            break;
        }
        let frame = (n + 1) / 2;
        match u16_le(event, 2)? {
            14 => power = u32_le(event, 4)? as i16,
            15 | 16 if first.is_some() => {
                let mut hit = first.unwrap();
                hit.end = frame.max(hit.start);
                return Ok(Some(hit));
            }
            15 if power > 0 => {
                first = Some(Hit {
                    start: frame,
                    end: frame,
                    power,
                    parts: u32_le(event, 8)?,
                    combo: None,
                })
            }
            _ => {}
        }
    }
    Ok(first)
}

// Offsets match the per-actor tables copied by motions::combo_windows.
// Unsupported chains leave the next input to the host.
fn window(exe: &[u8], kind: u8, step: usize) -> Result<Option<[i16; 2]>> {
    if step >= 2 {
        return Ok(None);
    }
    let at = match kind {
        93 => 0x473b94 + step * 6,
        104 => 0x474114 + step * 6,
        105 => 0x4741dc + step * 6,
        52 => 0x486488 + step * 6,
        98 => 0x488e54 + step * 6,
        99 => 0x488e68 + step * 6,
        54 => 0x49a5bc + step * 6,
        101 => 0x49b494 + step * 6,
        80 | 102 => 0x49b844 + step * 8,
        86 => 0x472ec4 + step * 8,
        25..=27 | 87 => 0x473104 + step * 8,
        30 | 90 if step == 0 => 0x473594,
        96 if step == 0 => 0x474054,
        62 | 100 => 0x48d6d0 + step * 6,
        103 => 0x4cd410 + step * 6,
        95 => 0x4d1560 + step * 6,
        _ => return Ok(None),
    };
    let row = slice(exe, data_offset(at as u32)?, 6)?;
    let start = (i16_le(row, 0)? + 1) / 2;
    let end = (i16_le(row, 2)? - 1) / 2;
    Ok((end >= start).then_some([start, end]))
}

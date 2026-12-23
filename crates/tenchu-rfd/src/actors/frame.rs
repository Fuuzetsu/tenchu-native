//! Actor scripts run in table order, including the previous frame when
//! playback advances by two. Callbacks can change both frame and event index.
use super::strikes;
use crate::{
    blood::impacts,
    host::{Memory, op},
    model,
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::blood::Impacts};

pub(crate) struct Tracks(Vec<Vec<u8>>);

impl Tracks {
    pub fn read(exe: &[u8], tables: &[(u32, usize)]) -> Result<Self> {
        let mut tracks = Vec::with_capacity(tables.len());
        for &(address, count) in tables {
            tracks.push(
                tenchu_assets::darkness::motions::frame_events(exe, address, count)?.to_vec(),
            );
        }
        Ok(Self(tracks))
    }

    pub fn bind(&self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        for (i, track) in self.0.iter().enumerate() {
            let to = ram.read::<u32>(address + 4 * i as u32)?;
            ram.write(to, track)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Destinations {
    records: u32,
    capacity: u32,
    tables: [u32; 49],
    direct: [u32; 4],
    handlers: [u32; 7],
    profiles: u32,
}

pub(crate) fn bind_cues(
    ram: &mut Memory<'_>,
    address: u32,
    cues: &tenchu_assets::darkness::motions::cues::Cues,
    profiles: &tenchu_assets::darkness::motions::profiles::Profiles,
) -> Result<()> {
    let out: Destinations = ram.read(address)?;
    let size = cues.direct[0].start;
    if size > out.capacity as usize {
        return Err("RFD character events exceed storage".into());
    }
    let mut records = cues.records.clone();
    for &(offset, handler) in &cues.hits {
        records[offset..offset + 4].copy_from_slice(&out.handlers[handler].to_le_bytes());
    }
    ram.write(out.records, &records[..size])?;
    for (dest, range) in out.direct.into_iter().zip(&cues.direct) {
        ram.write(dest, &records[range.clone()])?;
    }
    for (table, slots) in out.tables.into_iter().zip(&cues.tables) {
        let mut entries = [0u32; 19];
        for (entry, offset) in entries.iter_mut().zip(slots) {
            if let Some(offset) = offset {
                *entry = out.records + offset;
            }
        }
        ram.write(table, bytemuck::cast_slice(&entries[..slots.len()]))?;
    }
    super::profiles::bind(ram, out.profiles, out.tables, profiles)
}

const INDEX: u32 = 1214;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const SUBJECT: u32 = 1160;
const IN_EVENT: u32 = 0x2000;
const BLENDING: u32 = 4;

const SOUND: u16 = 1;
const RANDOM_SOUND: u16 = 2;
const FOOTSTEP: u16 = 3;
const GLOBAL_SOUND: u16 = 4;
const VOICE: u16 = 5;
const EFFECT: u16 = 6;
const PLAY_EYES: u16 = 7;
const PLAY_MOUTH: u16 = 8;
const BLEND_EYES: u16 = 9;
const BLEND_MOUTH: u16 = 10;
const BLEND_RIGHT: u16 = 11;
const BLEND_LEFT: u16 = 12;
const VISIBILITY: u16 = 13;
const DAMAGE: u16 = 14;
const BEGIN_ATTACK: u16 = 15;
const END_ATTACK: u16 = 16;
const SHAKE: u16 = 17;
const CALLBACK: u16 = 18;
const PARAM_CALLBACK: u16 = 19;
const JOINT_EFFECT: u16 = 20;
const BREAK_APART: u16 = 21;
const UNPAIR: u16 = 22;
const VIBRATE: u16 = 23;
const SUBJECT_VIBRATE: u16 = 24;
const ORIGINAL_VIBRATE: u16 = 25;
const ENTER_EVENT: u16 = 26;
const LEAVE_EVENT: u16 = 27;
const CUT_EFFECT: u16 = 28;
const HEAL_TARGET: u16 = 29;
const MODEL_EFFECT: u16 = 30;
const BEGIN_GUARD: u16 = 31;
const END_GUARD: u16 = 32;
const NEGATIVE: u16 = 33;
const STOP_NEGATIVE: u16 = 34;
const HEART: u16 = 35;
const MODEL_SOUND: u16 = 36;
const CHOOSE_SOUND: u16 = 37;
const SET_FLAGS: u16 = 38;
const CLEAR_FLAGS: u16 = 39;
const XRAY: u16 = 40;
const CAMERA: u16 = 41;
const MATERIAL_EFFECT: u16 = 42;
const SET_STATE: u16 = 43;
const CLEAR_STATE: u16 = 44;
const CHANGE: u16 = 45;
const SUBJECT_VOICE: u16 = 46;
const POEM: u16 = 47;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Event {
    frame: i16,
    kind: u16,
    value: u32,
    param: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Call {
    event: u32,
    target: u32,
    value: u32,
    param: u32,
    vector: [f32; 4],
}

fn direction(ram: &Memory<'_>, actor: u32, subject: u32, axis: u32) -> Result<[f32; 4]> {
    let mut dir = [0., 0., 0., 1.];
    match axis {
        0 => {
            let a: [f32; 4] = ram.read(actor + 32)?;
            let b: [f32; 4] = ram.read(subject + 32)?;
            dir = std::array::from_fn(|i| a[i] - b[i]);
        }
        1 => dir[1] = -1.,
        2 => dir[0] = -1.,
        3 => dir[0] = 1.,
        4 => dir[2] = -1.,
        5 => dir[2] = 1.,
        _ => {}
    }
    Ok(dir)
}

impl Call {
    fn sound(
        &mut self,
        ram: &Memory<'_>,
        data: &Impacts,
        rng: &mut Random,
        kind: u16,
    ) -> Result<u16> {
        let model = ram.read::<u16>(self.target + 160 + 216)?;
        let global = matches!(kind, SOUND | RANDOM_SOUND)
            && (9000..=9200).contains(&ram.read::<i16>(self.target + 132)?);
        match kind {
            RANDOM_SOUND => {
                let index = (rng.next() & 3) as u32;
                self.value = if self.value == 0 && !global {
                    impacts::select(data, model, index)? as u32
                } else {
                    let group = data
                        .sounds
                        .get(self.value as usize)
                        .ok_or("Invalid RFD frame sound group")?;
                    u32::from(group[index as usize])
                };
            }
            MODEL_SOUND => self.value = impacts::select(data, model, self.value)? as u32,
            CHOOSE_SOUND if impacts::special(model) => self.value = self.param,
            _ => {}
        }
        Ok(if global { GLOBAL_SOUND } else { SOUND })
    }
}

fn advance(ram: &mut Memory<'_>, actor: u32, cursor: u32) -> Result<u32> {
    let index = ram.read::<i16>(actor + INDEX)?.wrapping_add(1);
    ram.write(actor + INDEX, bytes_of(&index))?;
    Ok(cursor.wrapping_add(size_of::<Event>() as u32))
}

pub(crate) fn play(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    sounds: &Impacts,
    threshold: Option<u32>,
    execution: Option<u16>,
    power: Option<u16>,
    [actor, events, out, poem]: [u32; 4],
) -> Result<u32> {
    let model = actor + 160;
    let previous = ram.read::<u32>(out)?;
    let mut cursor = if previous == 0 {
        let index = ram.read::<i16>(actor + INDEX)?;
        let start = events.wrapping_add_signed(i32::from(index) * size_of::<Event>() as i32);
        if ram.read::<u32>(actor + FLAGS)? & BLENDING != 0 || ram.read::<i16>(start)? == -1 {
            ram.write(actor + INDEX, bytes_of(&0i16))?;
            return Ok(0);
        }
        start
    } else {
        // Resume from the actual table entry even if the callback changed the index.
        advance(ram, actor, previous)?
    };

    loop {
        let Event {
            frame,
            kind,
            value,
            param,
        } = ram.read(cursor)?;
        let current = ram.read::<i32>(model + 96)?;
        if current != i32::from(frame) && current.wrapping_sub(1) != i32::from(frame) {
            return Ok(1);
        }
        let mut call = Call {
            event: cursor,
            target: actor,
            value,
            param,
            vector: [0.; 4],
        };
        let mut callback = 0;
        match kind {
            SOUND | RANDOM_SOUND | MODEL_SOUND | CHOOSE_SOUND => {
                callback = call.sound(ram, sounds, rng, kind)?
            }
            FOOTSTEP | GLOBAL_SOUND | VOICE | EFFECT | BEGIN_ATTACK | SHAKE | CALLBACK
            | PARAM_CALLBACK | JOINT_EFFECT | NEGATIVE | HEART | XRAY => callback = kind,
            UNPAIR => super::stealth::unpair(ram, actor)?,
            PLAY_EYES..=PLAY_MOUTH => {
                model::channels::request(
                    ram,
                    op::PlayChannel,
                    [model, u32::from(kind - PLAY_EYES), value, param],
                )?;
            }
            BLEND_EYES | BLEND_MOUTH | BLEND_RIGHT | BLEND_LEFT => {
                model::channels::request(
                    ram,
                    op::BlendChannel,
                    [
                        model,
                        u32::from(kind - BLEND_EYES),
                        value,
                        (param as f32).to_bits(),
                    ],
                )?;
            }
            VISIBILITY => strikes::visibility(ram, model, value != 0, param != 0)?,
            DAMAGE => {
                ram.write(
                    actor + 76,
                    bytes_of(&(power.map_or(value, u32::from) as f32)),
                )?;
                ram.write(actor + 90, bytes_of(&(param as i16)))?;
            }
            END_ATTACK => strikes::end(ram, actor)?,
            BREAK_APART if execution.is_none() => {
                if ram.read::<u16>(model + 216)? != 54
                    && rng.below(100) as u32 >= threshold.unwrap_or(value)
                {
                    callback = kind;
                }
            }
            VIBRATE..=ORIGINAL_VIBRATE => {
                call.target = match kind {
                    SUBJECT_VIBRATE => ram.read(actor + SUBJECT)?,
                    ORIGINAL_VIBRATE => ram.read(actor + 1268)?,
                    _ => actor,
                };
                if call.target != 0 && crate::arena::is_player(ram.read::<u8>(call.target + 915)?) {
                    callback = VIBRATE;
                }
            }
            ENTER_EVENT => strikes::flags(ram, actor + FLAGS, 0, IN_EVENT)?,
            LEAVE_EVENT => strikes::flags(ram, actor + FLAGS, IN_EVENT, 0)?,
            CUT_EFFECT => {
                call.target = ram.read(actor + SUBJECT)?;
                if call.target != 0 {
                    call.vector = direction(ram, actor, call.target, param >> 16)?;
                    call.param &= 0xffff;
                    callback = kind;
                }
            }
            HEAL_TARGET | SUBJECT_VOICE => {
                call.target = ram.read(actor + if kind == HEAL_TARGET { 1164 } else { SUBJECT })?;
                if call.target != 0 {
                    callback = if kind == HEAL_TARGET {
                        HEAL_TARGET
                    } else {
                        VOICE
                    };
                }
            }
            MODEL_EFFECT if matches!(ram.read::<u16>(model + 216)?, 16 | 17) => callback = kind,
            BEGIN_GUARD | END_GUARD => strikes::guard(ram, actor, kind == BEGIN_GUARD)?,
            STOP_NEGATIVE => {
                call.value = u32::from(ram.read::<u8>(actor + 915)? == 1);
                callback = kind;
            }
            SET_FLAGS => strikes::flags(ram, actor + FLAGS, 0, value)?,
            CLEAR_FLAGS => strikes::flags(ram, actor + FLAGS, value, 0)?,
            CAMERA => ram.write(actor + 768, bytes_of(&[value, param]))?,
            MATERIAL_EFFECT => {
                call.vector = if value == 999 {
                    ram.read(actor + 32)?
                } else {
                    model::joint_point(ram, model, value)?
                };
                callback = kind;
            }
            SET_STATE => strikes::flags(ram, actor + STATE, 0, value)?,
            CLEAR_STATE => strikes::flags(ram, actor + STATE, value, 0)?,
            CHANGE => {
                // All three rear victim scripts mark the impact, including
                // Tesshu's, which has no native neck-cut event.
                if let Some(chance) = execution
                    && chance != 0
                    && ram.read::<u32>(actor + 808)? == 39
                    && rng.below(100) < i32::from(chance)
                {
                    callback = BREAK_APART;
                }
                let change = ram.read::<u16>(actor + 1408)? | 0x20;
                ram.write(actor + 1408, bytes_of(&change))?;
            }
            POEM if poem != 0 => callback = kind,
            _ => {}
        }
        if callback != 0 {
            ram.write(out, bytes_of(&call))?;
            return Ok(1 + u32::from(callback));
        }
        cursor = advance(ram, actor, cursor)?;
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    const ACTOR: u32 = 32;
    const TABLE: u32 = 2048;
    const OUT: u32 = 2560;
    const ID: u32 = ACTOR + 160 + 216;
    const FRAME: u32 = ACTOR + 160 + 96;

    fn script(ram: &mut Memory<'_>, events: &[(i16, u16, u32, u32)]) -> Result<()> {
        let mut cursor = TABLE;
        for &(frame, kind, value, param) in events {
            ram.write(
                cursor,
                bytes_of(&Event {
                    frame,
                    kind,
                    value,
                    param,
                }),
            )?;
            cursor += 12;
        }
        ram.write(
            cursor,
            bytes_of(&Event {
                frame: -1,
                ..Event::zeroed()
            }),
        )?;
        ram.write(FRAME, bytes_of(&2i32))
    }

    fn next(ram: &mut Memory<'_>, rng: &mut Random) -> Result<u32> {
        play(
            ram,
            rng,
            &Impacts::default(),
            None,
            None,
            None,
            [ACTOR, TABLE, OUT, 0],
        )
    }

    #[test]
    fn defeat_effect_behind_the_footstep_stays_pending_in_forward_play() -> Result<()> {
        let mut ram = Memory(&mut [0; 3000]);
        let mut rng = Random(1);
        script(&mut ram, &[(253, FOOTSTEP, 7, 0), (235, EFFECT, 4, 1)])?;
        ram.write(FRAME, bytes_of(&235i32))?;
        assert_eq!(next(&mut ram, &mut rng)?, 1);
        ram.write(FRAME, bytes_of(&254i32))?;
        assert_eq!(next(&mut ram, &mut rng)?, u32::from(FOOTSTEP) + 1);
        assert_eq!(next(&mut ram, &mut rng)?, 1);
        assert_eq!(ram.read::<i16>(ACTOR + INDEX)?, 1);
        ram.write(OUT, bytes_of(&Call::zeroed()))?;
        ram.write(FRAME, bytes_of(&256i32))?;
        assert_eq!(next(&mut ram, &mut rng)?, 1);
        assert_eq!(ram.read::<i16>(ACTOR + INDEX)?, 1);
        Ok(())
    }

    #[test]
    fn callback_can_replace_the_index_and_move_to_the_next_frame() -> Result<()> {
        let mut ram = Memory(&mut [0; 3000]);
        script(
            &mut ram,
            &[
                (1, ENTER_EVENT, 0, 0),
                (2, CALLBACK, 53, 0),
                (3, CAMERA, 7, 13),
            ],
        )?;
        let mut rng = Random(1);
        assert_eq!(next(&mut ram, &mut rng)?, u32::from(CALLBACK) + 1);
        assert_eq!(ram.read::<i16>(ACTOR + INDEX)?, 1);
        assert_eq!(ram.read::<u32>(ACTOR + FLAGS)?, IN_EVENT);
        ram.write(ACTOR + INDEX, bytes_of(&i16::MAX))?;
        ram.write(ACTOR + FLAGS, bytes_of(&BLENDING))?;
        ram.write(FRAME, bytes_of(&3i32))?;
        assert_eq!(next(&mut ram, &mut rng)?, 1);
        assert_eq!(ram.read::<[u32; 2]>(ACTOR + 768)?, [7, 13]);
        assert_eq!(ram.read::<i16>(ACTOR + INDEX)?, -32767);
        ram.write(OUT, bytes_of(&Call::zeroed()))?;
        assert_eq!(next(&mut ram, &mut rng)?, 0);
        assert_eq!(ram.read::<i16>(ACTOR + INDEX)?, 0);
        Ok(())
    }

    #[test]
    fn global_sounds_use_group_zero_even_for_special_models() -> Result<()> {
        let mut ram = Memory(&mut [0; 3000]);
        let mut sounds = Impacts::default();
        sounds.sounds[0] = [31, 32, 33, 34];
        sounds.sounds[6] = [61, 62, 63, 64];
        ram.write(ID, bytes_of(&43u16))?;
        for (category, kind, sample) in [
            (8999i16, SOUND, 62),
            (9000, GLOBAL_SOUND, 32),
            (9200, GLOBAL_SOUND, 32),
            (9201, SOUND, 62),
        ] {
            ram.write(ACTOR + 132, bytes_of(&category))?;
            let mut call = Call {
                target: ACTOR,
                ..Call::zeroed()
            };
            assert_eq!(
                call.sound(&ram, &sounds, &mut Random(1), RANDOM_SOUND)?,
                kind
            );
            assert_eq!(call.value, sample);
        }
        Ok(())
    }

    #[test]
    fn exempt_model_skips_the_roll_and_missing_subject_skips_vibration() -> Result<()> {
        let mut ram = Memory(&mut [0; 3000]);
        script(
            &mut ram,
            &[
                (1, BREAK_APART, 0, 0),
                (1, SUBJECT_VIBRATE, 1, 1),
                (2, VIBRATE, 2, 3),
            ],
        )?;
        ram.write(ID, bytes_of(&54u16))?;
        let mut rng = Random(51);
        assert_eq!(next(&mut ram, &mut rng)?, u32::from(VIBRATE) + 1);
        assert_eq!(rng.0, 51);
        let call: Call = ram.read(OUT)?;
        assert_eq!((call.target, call.value, call.param), (ACTOR, 2, 3));
        Ok(())
    }
}

//! KSTv commands paired with KMTv motion entries.
use crate::{Result, i16_le, short3, slice, u16_le, u32_le};

#[derive(Debug, Clone)]
pub struct Sequence {
    pub commands: Vec<Command>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Command {
    pub frame: i16,
    pub mask: Option<u64>,
    pub event: Event,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Attack {
    pub slot: i16,
    pub shape: i16,
    pub radius: i16,
    pub height: i16,
    pub damage: i16,
    pub impact: i16,
    pub offset: [i16; 3],
    pub flags: u32,
    pub bones: [i16; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Motion {
        set: i8,
        clear: i8,
    },
    AttackOn(Attack),
    AttackOff(i32),
    Weapon(bool),
    AfterImage {
        enabled: bool,
        slot: i16,
    },
    Voice(i32),
    Sound(i32),
    CutSound(i32),
    EndOffset,
    ShowParts(u32),
    HideParts(u32),
    OffsetDamage(i32),
    Foot {
        kind: i16,
        bone: i16,
    },
    Move {
        direction: i32,
        speed: i32,
        damping: i32,
    },
    EndMove,
    Hit {
        bone: i16,
        direction: i8,
        kind: i8,
    },
    VoiceExt(i16, i16),
    EnemySound(i16, i16),
    Quake {
        player_only: bool,
        amount: [i16; 3],
        horizontal_chance: i16,
    },
    Vibration {
        player_only: bool,
        small: i16,
        large: i16,
        frames: i32,
    },
    Shock {
        radius: i32,
        height: i32,
        frames: u16,
    },
    Nop,
    Noise {
        distance: i32,
        kind: i16,
        difficulty: i16,
    },
    Xray(i16),
    Shape {
        channel: i16,
        target: i16,
        blend: i32,
    },
    AnimateShape {
        channel: i16,
        animation: i16,
    },
    Neate(i16),
    Technique(u16),
    BoneEffect {
        kind: u8,
        bone: i32,
        parameter: Option<i16>,
    },
    PauseTrim(i16),
    CutPlayer(i16, i16),
    CutEnemy(i16, i16),
    StealthCloth(bool),
    BossHit(i16, i16),
    SwordSlash(i16),
    HideWeaponOnce,
    EnemyParts {
        show: i8,
        hide: i8,
    },
    Guard {
        kind: i16,
        enabled: bool,
    },
    BehindHit,
    Dash(i32),
    Hit100,
    OffsetRelease(i8),
    StealthPause(i16),
    Hand([i16; 3]),
}

impl Sequence {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let masks = slice(data, 0, 32)?;
        let mut commands = Vec::new();
        let mut at = 32;
        let mut size = 8;
        let mut previous = -1;
        loop {
            let frame = i16_le(data, at)?;
            if frame == -1 {
                break;
            }
            if frame < 0 || frame < previous {
                return Err("Invalid Kurenai sequence frame order".into());
            }
            let op = u16_le(data, at + 2)?;
            size = match op {
                0 | 2 | 18 | 19 | 22 | 26 | 47 | 50 | 52 => 12,
                1 => 36,
                13 | 20 => 16,
                42 => 20,
                // SequenceExcute initializes the stride per call. All four such
                // commands in CHARA.BIN use eight bytes on either path.
                51 if frame == previous => size,
                _ => 8,
            };
            let raw = slice(data, at, size)?;
            let word = |i| u32_le(raw, i).map(|u| u as i32);
            let short = |i| i16_le(raw, i);
            let mask = if op <= 2 {
                match word(4)? {
                    -1 => None,
                    i @ 0..=3 => {
                        let start = i as usize * 8;
                        Some(u64::from_le_bytes(
                            masks[start..start + 8].try_into().unwrap(),
                        ))
                    }
                    _ => return Err("Invalid Kurenai sequence mask".into()),
                }
            } else {
                None
            };
            let a = short(4)?;
            let b = short(6)?;
            let value = word(4)?;
            let event = match op {
                0 => Event::Motion {
                    set: raw[8] as i8,
                    clear: raw[10] as i8,
                },
                1 => Event::AttackOn(Attack {
                    slot: short(8)?,
                    shape: short(10)?,
                    radius: short(12)?,
                    height: short(14)?,
                    damage: short(16)?,
                    impact: short(18)?,
                    offset: short3(raw, 20)?,
                    flags: (raw[26] as i8 as u32)
                        | ((raw[27] as i8 as u32) << 6)
                        | (u32_le(raw, 28)? << 12),
                    bones: [short(32)?, short(34)?],
                }),
                2 => Event::AttackOff(word(8)?),
                3 => Event::Weapon(value == 1),
                4 => Event::AfterImage {
                    enabled: a == 1,
                    slot: b,
                },
                5 => Event::Voice(value),
                6 => Event::Sound(value),
                7 => Event::CutSound(value),
                8 => Event::EndOffset,
                9 => Event::ShowParts(value as u32),
                10 => Event::HideParts(value as u32),
                11 => Event::OffsetDamage(value),
                12 => Event::Foot { kind: a, bone: b },
                13 => Event::Move {
                    direction: 0,
                    speed: word(8)?,
                    damping: word(12)?,
                },
                14 => Event::EndMove,
                15 => Event::Hit {
                    bone: a,
                    direction: raw[6] as i8,
                    kind: raw[7] as i8,
                },
                16 => Event::VoiceExt(a, b),
                17 => Event::EnemySound(a, b),
                18 | 50 => Event::Quake {
                    player_only: op == 50,
                    amount: short3(raw, 4)?,
                    horizontal_chance: short(10)?,
                },
                19 | 47 => Event::Vibration {
                    player_only: op == 19,
                    small: a,
                    large: b,
                    frames: word(8)?,
                },
                20 => Event::Shock {
                    radius: value,
                    height: word(8)?,
                    frames: u16_le(raw, 12)?,
                },
                21 => Event::Nop,
                22 => Event::Noise {
                    distance: value,
                    kind: short(8)?,
                    difficulty: short(10)?,
                },
                23 => Event::Xray(a),
                24 | 25 => Event::Shape {
                    channel: op as i16 - 24,
                    target: a,
                    blend: b.into(),
                },
                26 => Event::Shape {
                    channel: a,
                    target: b,
                    blend: word(8)?,
                },
                27 | 28 => Event::AnimateShape {
                    channel: op as i16 - 27,
                    animation: a,
                },
                29 => Event::Neate(a),
                30 => Event::Technique(a as u16),
                31 => Event::BoneEffect {
                    kind: 68,
                    bone: a.into(),
                    parameter: Some(b),
                },
                32 => Event::PauseTrim(a),
                33 => Event::CutPlayer(a, b),
                34 => Event::CutEnemy(a, b),
                35 | 36 => Event::BoneEffect {
                    kind: op as u8 + 34,
                    bone: value,
                    parameter: None,
                },
                37 => Event::StealthCloth(value != 0),
                38 => Event::BossHit(a, b),
                39 => Event::SwordSlash(a),
                40 => Event::HideWeaponOnce,
                41 => Event::EnemyParts {
                    show: raw[4] as i8,
                    hide: raw[6] as i8,
                },
                42 => Event::Move {
                    direction: word(8)?,
                    speed: word(12)?,
                    damping: word(16)?,
                },
                43 => Event::Guard {
                    kind: a,
                    enabled: b != 0,
                },
                44 => Event::BehindHit,
                45 => Event::BoneEffect {
                    kind: 63,
                    bone: value,
                    parameter: Some(0),
                },
                46 => Event::Dash(value),
                48 => Event::Hit100,
                49 => Event::OffsetRelease(raw[4] as i8),
                51 => Event::StealthPause(a),
                52 => Event::Hand(short3(raw, 4)?),
                _ => return Err(format!("Invalid Kurenai sequence opcode {op}")),
            };
            commands.push(Command { frame, mask, event });
            previous = frame;
            at += size;
        }
        Ok(Self { commands })
    }
}

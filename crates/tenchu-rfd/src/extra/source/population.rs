//! Explicit replacement choices. Source slots remain stable for event targets;
//! resource types and response IDs belong to RFD's own actor directory.
use crate::extra::{Actor, Animal, Waypoint};
use tenchu_assets::{Result, darkness::animals::Kind, stage, tenchu2};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Population {
    pub actors: Vec<Actor>,
    pub animals: Vec<Animal>,
    /// Retained source identities awaiting a special actor implementation.
    pub special: Vec<(usize, i16, String)>,
}

enum Replacement {
    Actor(u8, u8),
    Animal(Kind),
}

fn gaisen(kind: i16) -> Result<Replacement> {
    let pair = match kind {
        0 | 2 => (0, 55),
        1 | 3 => (1, 56),
        4 => (4, 2),
        5 => (5, 2),
        6 => (3, 2),
        7 | 0x10 | 0x16 => (46, 23),
        8 | 0x11 | 0x14 | 0x17 | 0x1a | 0x40 => (48, 25),
        9 | 0x12 | 0x15 | 0x18 | 0x1b | 0x33 | 0x41 | 0x52 => (47, 24),
        0x13 => (52, 29),
        0x19 | 0x42 => (49, 26),
        0x20 => (55, 32),
        0x21 => (56, 33),
        0x22 => (54, 31),
        0x30 | 0x50 => (80, 52),
        0x31 | 0x32 | 0x51 => (64, 40),
        0x60 => (61, 37),
        0x61 => (62, 38),
        0x62 | 0x63 => (71, 46),
        0x70 | 0x72 => (57, 34),
        0x71 => (58, 35),
        0x73 => (59, 36),
        0x74 => (76, 36),
        0x80 => (35, 17),
        0x81 | 0x8d => (44, 16),
        0x82 => (36, 19),
        0x83 => (30, 13),
        0x84 => (41, 14),
        0x85 => (45, 22),
        0x86 | 0x89 => (79, 51),
        0x87 | 0x8a => (27, 10),
        0x88 => (43, 6),
        0x8b => (37, 20),
        0x8c => (85, 57),
        0x8e | 0x8f => (33, 18),
        0x90 => (6, 2),
        0x91 | 0x95 => (7, 2),
        0x92 => (8, 2),
        0x93 => (11, 2),
        0x94 => (9, 2),
        0x96 => (18, 2),
        0xa0 => return Ok(Replacement::Animal(Kind::Rodent)),
        0xa1 => return Ok(Replacement::Animal(Kind::Cat)),
        0xa2 | 0xa3 => (67, 43),
        0xa4 => (68, 44),
        0xa5 => (70, 45),
        _ => return Err(format!("Unmapped Gaisen actor 0x{kind:02x}")),
    };
    Ok(Replacement::Actor(pair.0, pair.1))
}

fn tenchu2(actor: &tenchu2::registry::Actor) -> Result<Replacement> {
    tenchu2_model(&actor.model, actor.weapon)
}

fn tenchu2_model(model: &str, weapon: i16) -> Result<Replacement> {
    let weapon = weapon as u16 >> 12;
    let samurai = match weapon {
        4 => (47, 24),
        2 => (48, 25),
        _ => (46, 23),
    };
    let pair = match model {
        "rikimaru" | "rikia" | "riki2" | "rikia2" | "riki3" | "rikia3" => (0, 55),
        "ayame" | "ayamea" => (1, 56),
        "tatumaru" | "tatu2" | "tatu2_m" | "tatua" | "tatua_m" => (24, 7),
        "kei" => (5, 2),
        "busi" | "busi1" | "busi2" | "busi3" | "bannin" => samurai,
        "touzoku" | "sanzoku" => {
            if weapon == 1 {
                (49, 26)
            } else {
                samurai
            }
        }
        "chai" => {
            if weapon == 4 {
                (47, 24)
            } else {
                (64, 40)
            }
        }
        "zikei" => (52, 29),
        "hannya" | "karasu" | "mizuhebi" | "todanin" | "tengu" | "rouninja" | "hanyo" => {
            if weapon == 4 { (47, 24) } else { (55, 32) }
        }
        "yasha" | "karakuno" | "mizukuno" | "roukuno" => (54, 31),
        "tutigumo" => (80, 52),
        "kodomo17" => (8, 2),
        "jochu" | "rouba" => (7, 2),
        "eki1" => (18, 2),
        "isi" | "mati_o" => (6, 2),
        "muraa" | "mura1" => (11, 2),
        "roujin" | "oshoo" => (4, 2),
        "kuma" => (79, 51),
        "wolf" => (68, 44),
        "inu" => (67, 43),
        "cat" => return Ok(Replacement::Animal(Kind::Cat)),
        "toda" => (44, 16),
        "motohide" => (36, 19),
        "kagami" | "kagami2" => (31, 15),
        "suzaku" | "suza_m" => (27, 10),
        "genbu" => (37, 20),
        "garan" => (64, 40),
        "boron" => (79, 51),
        "tahai" => (33, 18),
        "syaohai" => (54, 31),
        "byakko" => (55, 32),
        "tora" => (29, 12),
        "motosei" => (80, 52),
        "kamadoma" => (57, 34),
        "yuki" => (71, 46),
        "namekuzi" => (70, 45),
        "kutinawa" => (61, 37),
        "kaeru" => (62, 38),
        "siun" => (49, 26),
        "urano" => (44, 16),
        "yorojyu" => (4, 2),
        _ => {
            return Err(format!("Unmapped T2 actor model {model}"));
        }
    };
    Ok(Replacement::Actor(pair.0, pair.1))
}

impl Population {
    fn insert(
        &mut self,
        slot: usize,
        source_kind: i16,
        start: [f32; 4],
        patrol: Vec<Waypoint>,
        replacement: Replacement,
    ) {
        match replacement {
            Replacement::Actor(kind, response) => self.actors.push(Actor {
                source_slot: slot,
                source_kind,
                kind,
                response,
                start,
                patrol,
            }),
            Replacement::Animal(kind) => self.animals.push(Animal {
                source_slot: slot,
                source_kind,
                kind,
                start,
            }),
        }
    }
}

fn start(position: [i32; 3], yaw: i16) -> [f32; 4] {
    let [x, y, z] = position.map(|v| v as f32 / 10.);
    [x, y, z, f32::from(yaw) * std::f32::consts::TAU / 4096.]
}

/// Scene model IDs belong to EVENT.BIN, not to the gameplay actor directory.
/// Keep unsupported props and animal rigs explicit for their separate adapters.
pub fn tenchu2_scene_population(
    resources: &tenchu2::story::Resources,
    registry: &tenchu2::registry::Registry,
) -> Result<Population> {
    let mut population = Population::default();
    for (slot, animation) in resources.script.actors.iter().enumerate() {
        let Some(model) = resources.models.get(&animation.model) else {
            population
                .special
                .push((slot, animation.model, "scene effect".into()));
            continue;
        };
        let name = model.name.to_ascii_lowercase();
        if !(0..106).contains(&animation.model)
            || model.parts.len() < 15
            || matches!(
                name.as_str(),
                "cat"
                    | "crow"
                    | "horse"
                    | "horse2"
                    | "inu"
                    | "kaeru"
                    | "kamadoma"
                    | "kuma"
                    | "kutinawa"
                    | "namekuzi"
                    | "ninken"
                    | "ninnbato"
                    | "niwatori"
                    | "onb_kiku"
                    | "same"
                    | "saru"
                    | "taka"
                    | "tora"
                    | "wolf"
                    | "yuki"
            )
        {
            population
                .special
                .push((slot, animation.model, model.name.clone()));
            continue;
        }
        let alias = match name.as_str() {
            "busi2b" => "busi2",
            "eki2" | "eki3" => "eki1",
            "genbu2" => "genbu",
            "hannya2" => "hannya",
            "kagami3" => "kagami",
            "ko_ayame" => "ayame",
            "mati_o2" | "mati_o3" => "mati_o",
            "motohid2" => "motohide",
            "mura2" | "mura3" | "murab" | "murac" => "mura1",
            "toda2" => "toda",
            "zikei2" | "zikei3" => "zikei",
            other => other,
        };
        let weapon = registry
            .actors
            .iter()
            .find(|actor| actor.model.eq_ignore_ascii_case(alias))
            .map_or(0, |actor| actor.weapon);
        let replacement = match alias {
            "jyubee" | "seki" => Replacement::Actor(4, 2),
            "kiku" => Replacement::Actor(3, 2),
            "matushin" | "matushi2" | "matushi3" => Replacement::Actor(5, 2),
            "kamisi1" | "kamisi2" => Replacement::Actor(18, 2),
            "mati_m" => Replacement::Actor(7, 2),
            _ => match tenchu2_model(alias, weapon) {
                Ok(replacement) => replacement,
                Err(_) => {
                    population
                        .special
                        .push((slot, animation.model, model.name.clone()));
                    continue;
                }
            },
        };
        let height = tenchu_core::motion::Pose::new(&model.parts)?.root_height();
        let [x, y, z] = animation.origin;
        population.insert(
            slot,
            animation.model,
            start([x, y - i32::from(height), z], 0),
            Vec::new(),
            replacement,
        );
    }
    Ok(population)
}

pub fn gaisen_population(layout: &stage::Layout) -> Result<Population> {
    let mut population = Population::default();
    for enemy in &layout.enemies {
        let patrol = enemy
            .patrol
            .iter()
            .map(|(p, _)| Waypoint {
                position: [p[0] as f32 / 10., p[2] as f32 / 10.],
                turn: 0,
                wait: 0,
            })
            .collect();
        population.insert(
            enemy.slot,
            enemy.kind,
            start(enemy.position, enemy.facing),
            patrol,
            gaisen(enemy.kind)?,
        );
    }
    Ok(population)
}

/// Story setup can reuse a layout actor or append another actor. Bind the
/// completed roster, whose IDs are independent of placement file records.
pub fn gaisen_cast(game: &tenchu_core::game::Game) -> Result<Population> {
    let mut population = Population::default();
    for &id in &game.roster.order {
        if id == game.player_id {
            continue;
        }
        let actor = game.roster.get(id);
        let kind = actor.script_kind.unwrap_or(actor.kind);
        if matches!(kind, 0xa6..=0xa8) {
            population.special.push((
                id,
                kind,
                match kind {
                    0xa6 => "S1",
                    0xa7 => "S2",
                    _ => "ARROW",
                }
                .into(),
            ));
            continue;
        }
        let patrol = actor.patrol.as_ref().map_or_else(Vec::new, |patrol| {
            patrol
                .points
                .iter()
                .take_while(|p| p.pad != 0xffff)
                .map(|p| Waypoint {
                    position: p.position.map(|v| v as f32 / 10.),
                    turn: 0,
                    wait: 0,
                })
                .collect()
        });
        let mut position = actor.position.to_array();
        if position[1] == tenchu_core::terrain::NONE && actor.health < 0 {
            // Hidden story actors may begin over no source floor. The source
            // keeps that sentinel until Activate places them. Native loading
            // needs a finite anchor, so retain the authored story height.
            position[1] = game
                .mission
                .story
                .iter()
                .find(|s| s.kind == kind)
                .ok_or("Hidden Gaisen actor has no authored placement")?
                .position[1];
        }
        population.insert(
            id,
            kind,
            start(position, actor.rotation[1]),
            patrol,
            gaisen(kind)?,
        );
    }
    Ok(population)
}

pub fn tenchu2_population(
    layout: &tenchu2::layout::Layout,
    registry: &tenchu2::registry::Registry,
) -> Result<Population> {
    let mut population = Population::default();
    for enemy in &layout.actors {
        let actor = registry
            .actors
            .iter()
            .find(|a| a.kind == enemy.kind)
            .ok_or("Missing T2 actor registration")?;
        if matches!(actor.model.as_str(), "same" | "niwatori") {
            population
                .special
                .push((enemy.slot, enemy.kind, actor.model.clone()));
            continue;
        }
        let patrol = enemy
            .route
            .iter()
            .map(|p| {
                let wait = (p.wait as i16).max(0) as u16;
                Ok(Waypoint {
                    position: [p.x as f32 / 10., p.z as f32 / 10.],
                    turn: if wait == 0 {
                        0
                    } else {
                        match p.action as i8 {
                            1 => -1,
                            2 => 1,
                            4 => 2,
                            _ => 0,
                        }
                    },
                    wait: wait
                        .checked_mul(2)
                        .filter(|v| *v <= i16::MAX as u16)
                        .ok_or("T2 patrol wait exceeds native timer")?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        population.insert(
            enemy.slot,
            enemy.kind,
            start(enemy.position, enemy.facing),
            patrol,
            tenchu2(actor)?,
        );
    }
    Ok(population)
}

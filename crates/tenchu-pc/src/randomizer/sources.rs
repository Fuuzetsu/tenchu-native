//! A game supplying content is independent of the engine running the mission.
use super::{Catalog, Document, Entry, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Game {
    T1,
    T2,
    T3,
    Kurenai,
}

impl Game {
    pub(super) const ALL: [Self; 3] = [Self::T1, Self::T2, Self::T3];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::Kurenai => "Kurenai",
        }
    }
}

pub type Selection = Option<BTreeSet<Game>>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Sources {
    pub stages: Selection,
    pub enemies: Selection,
    pub items: Selection,
}

impl Sources {
    pub(super) fn original(&self) -> bool {
        self == &Self::default()
    }
}

impl Entry {
    pub fn game(&self) -> Game {
        if self.id.starts_with("kurenai:") {
            Game::Kurenai
        } else if self.id.starts_with("tenchu2:") || self.id.starts_with("tenchu2-jp:") {
            Game::T2
        } else if self.id.starts_with("rfd:")
            || self.id.starts_with("rfd/")
            || self.id.starts_with("woh/")
        {
            Game::T3
        } else {
            Game::T1
        }
    }
}

// Keep all existing seed IDs, including 100 + Gaisen order in native T2.
// The two resource editions have distinct IDs, even on shared maps.
pub const T2_JP: usize = 200;
#[cfg(not(target_arch = "wasm32"))]
pub const T2_EU: usize = 600;
pub const RFD: usize = 1000;
#[cfg(not(target_arch = "wasm32"))]
pub const WOH: usize = 1100;

impl Source {
    pub fn game(self) -> Game {
        match self {
            Self::Gaisen => Game::T1,
            Self::Kurenai => Game::Kurenai,
            Self::Tenchu2 => Game::T2,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Darkness => Game::T3,
        }
    }

    pub fn stage_game(self, stage: usize) -> Game {
        if self == Self::Kurenai {
            Game::Kurenai
        } else if self.darkness() || stage >= RFD {
            Game::T3
        } else if stage >= T2_JP || self == Self::Tenchu2 && stage < 100 {
            Game::T2
        } else {
            Game::T1
        }
    }

    pub(super) fn default_stages(self, game: Game) -> bool {
        game == self.game() || self == Self::Tenchu2 && game == Game::T1
    }

    pub(super) fn default_enemies(self, game: Game) -> bool {
        if self == Self::Kurenai || game == Game::Kurenai {
            return self.game() == game;
        }
        self.darkness() == (game == Game::T3)
    }

    // Item numbers are local to each inventory. Only include counterparts
    // with the corresponding action, never a nearby numeric slot.
    pub(super) fn item_from(self, item: usize, game: Game) -> bool {
        use Game::*;
        // Hook, potion, shuriken, caltrops, grenade, smoke bomb, mine, both
        // rice types and fire breath are shared. Extra matches are pairwise.
        match (self.game(), game) {
            (Kurenai, _) | (_, Kurenai) => self.game() == game,
            (T1, T2) => matches!(item, 0..=10 | 17 | 19),
            (T1, T3) => matches!(item,0..=8 | 11 | 15..=17),
            (T2, T1) => matches!(item,0 | 1 | 4..=7 | 10..=12 | 17..=20),
            (T2, T3) => matches!(item,0..=2 | 4..=13 | 17),
            (T3, T1) => matches!(item, 0 | 3 | 5 | 8..=13 | 15 | 20 | 23 | 24 | 27 | 29),
            (T3, T2) => matches!(item,0 | 3..=5 | 7..=13 | 15 | 17 | 18),
            _ => true,
        }
    }
}

impl Sources {
    pub fn stage(&self, source: Source, id: usize) -> bool {
        let game = source.stage_game(id);
        self.stages
            .as_ref()
            .map_or_else(|| source.default_stages(game), |s| s.contains(&game))
    }

    pub fn enemy(&self, source: Source, entry: &Entry) -> bool {
        let game = entry.game();
        self.enemies
            .as_ref()
            .map_or_else(|| source.default_enemies(game), |s| s.contains(&game))
    }

    pub fn item(&self, source: Source, id: usize) -> bool {
        self.items
            .as_ref()
            .is_none_or(|games| games.iter().any(|&game| source.item_from(id, game)))
    }
}

impl Document {
    pub fn enemies<'a>(&self, catalog: &'a Catalog) -> Vec<&'a Entry> {
        catalog
            .actors
            .iter()
            .filter(|a| {
                a.enemy && self.sources.enemy(catalog.source, a) && self.rules.enemy_pool.allows(a)
            })
            .collect()
    }

    pub fn items(&self, source: Source) -> impl Iterator<Item = usize> + '_ {
        source.items().map(|(id, _)| id).filter(move |id| {
            self.sources.item(source, *id) && !self.rules.blocked_items.contains(id)
        })
    }
}

// Postcard has no field names or optional trailing fields. Its original bytes
// were (format, 1, seed, rules). Keep those intact for unfiltered saves.
pub(super) mod wire {
    use super::*;
    use crate::randomizer::Rules;
    use serde::{Deserializer, Serializer};

    #[derive(Serialize, Deserialize)]
    enum Payload<S, R, F> {
        Reserved,
        Original(S, R),
        Filtered(S, R, F),
    }

    pub fn serialize<S: Serializer>(doc: &Document, out: S) -> Result<S::Ok, S::Error> {
        if out.is_human_readable() {
            return doc.serialize(out);
        }
        let payload = if doc.sources.original() {
            Payload::Original(&doc.seed, &doc.rules)
        } else {
            Payload::Filtered(&doc.seed, &doc.rules, &doc.sources)
        };
        (&doc.format, payload).serialize(out)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Document, D::Error> {
        if input.is_human_readable() {
            return Document::deserialize(input);
        }
        let (format, payload) = <(String, Payload<String, Rules, Sources>)>::deserialize(input)?;
        let (seed, rules, sources) = match payload {
            Payload::Original(seed, rules) => (seed, rules, Sources::default()),
            Payload::Filtered(seed, rules, sources) => (seed, rules, sources),
            Payload::Reserved => {
                return Err(serde::de::Error::custom("Invalid randomizer version"));
            }
        };
        Ok(Document {
            format,
            version: 1,
            seed,
            rules,
            sources,
        })
    }
}

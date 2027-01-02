mod config;
#[cfg(not(target_arch = "wasm32"))]
mod darkness;
mod generate;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod imports;
pub(crate) mod kurenai;
mod menu;
pub(crate) mod random;
mod sources;
pub use sources::{Game as Origin, Sources};
#[cfg(test)]
mod tests;

pub use config::*;
pub use generate::{Plan, Run};
pub use menu::{Editor, Event};

pub struct MenuState<'a> {
    pub editor: &'a mut Editor,
    pub catalog: Option<Catalog>,
    pub active: Option<(&'a Run, &'a Plan)>,
    pub launcher: bool,
}

use crate::visuals::appearance::library::Library;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Gaisen,
    Tenchu2,
    Kurenai,
    #[cfg(not(target_arch = "wasm32"))]
    Darkness,
}

impl Source {
    pub fn darkness(self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self == Self::Darkness;
        #[cfg(target_arch = "wasm32")]
        false
    }

    fn native_patrols(self) -> bool {
        self.darkness() || self == Self::Kurenai
    }

    fn available(self, stage: usize, hero: i16) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.darkness() {
            return tenchu_rfd::campaign::Hero::ALL[hero as usize].supports(stage as u8);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = (stage, hero);
        true
    }

    fn allows_extra(self, hero: i16, code: usize) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.darkness() {
            return tenchu_rfd::campaign::Hero::ALL[hero as usize].allows_extra(code);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = (hero, code);
        self != Self::Kurenai || kurenai::allows(hero, code)
    }

    fn limits(self) -> (u16, u16) {
        if self == Self::Kurenai {
            (5, 25)
        } else if self.darkness() {
            (6, 25)
        } else {
            (20, 99)
        }
    }

    pub fn format(self) -> &'static str {
        match self {
            Self::Kurenai => "tenchu-kurenai-jp-randomizer",
            Self::Gaisen => "tenchu-randomizer",
            Self::Tenchu2 => "tenchu2-jp-randomizer",
            #[cfg(not(target_arch = "wasm32"))]
            Self::Darkness => "tenchu-rfd-randomizer",
        }
    }

    pub fn heroes(self) -> &'static [&'static str] {
        match self {
            Self::Kurenai => &["Rin", "Ayame"],
            Self::Gaisen => &["Rikimaru", "Ayame"],
            #[cfg(not(target_arch = "wasm32"))]
            Self::Darkness => &["Rikimaru", "Ayame", "Tesshu"],
            Self::Tenchu2 => &["Rikimaru", "Ayame", "Tatsumaru"],
        }
    }

    pub fn hero_model(self, hero: i16) -> String {
        match self {
            Self::Kurenai => format!("kurenai:hero:{hero}"),
            Self::Gaisen => format!("disc:{hero}"),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Darkness => format!("rfd:hero:{hero}"),
            Self::Tenchu2 => format!(
                "tenchu2-jp:{}",
                ["rikimaru", "ayame", "tatumaru"][hero as usize]
            ),
        }
    }

    pub fn item_names(self) -> &'static [&'static str] {
        match self {
            Self::Kurenai => &kurenai::ITEMS,
            Self::Gaisen => &crate::ui::ITEMS,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Darkness => &darkness::ITEMS,
            Self::Tenchu2 => &tenchu_core::tenchu2::equipment::NAMES,
        }
    }

    pub fn items(self) -> impl Iterator<Item = (usize, &'static str)> {
        self.item_names()
            .iter()
            .copied()
            .enumerate()
            .filter(move |&(id, name)| {
                (!self.native_patrols() || !name.is_empty()) && (self != Self::Tenchu2 || id != 3)
            })
    }

    pub fn consumable(self, item: usize) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.darkness() {
            return tenchu_rfd::challenge::ground_item(item);
        }
        if self == Self::Kurenai {
            return tenchu_kurenai::world::challenge::ground_item(item);
        }
        item != 0 && item != 19 && self.items().any(|(id, _)| id == item)
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Players,
    Guards,
    Bosses,
    Civilians,
    Animals,
}

impl Group {
    pub const ALL: [Self; 5] = [
        Self::Players,
        Self::Guards,
        Self::Bosses,
        Self::Civilians,
        Self::Animals,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Players => "Players",
            Self::Guards => "Guards",
            Self::Bosses => "Bosses",
            Self::Civilians => "Civilians",
            Self::Animals => "Animals",
        }
    }

    fn of(kind: i16) -> Self {
        if matches!(kind, 0 | 1) {
            return Self::Players;
        }
        match kind & 0xf0 {
            0 => Self::Civilians,
            0x80 => Self::Bosses,
            0x90 => Self::Civilians,
            0xa0 => Self::Animals,
            _ => Self::Guards,
        }
    }
}

pub struct Entry {
    pub id: String,
    pub name: String,
    pub group: Group,
    pub enemy: bool,
    pub player: bool,
}

pub struct Catalog {
    pub source: Source,
    pub actors: Vec<Entry>,
    pub stages: Vec<(usize, String)>,
}

impl Catalog {
    pub fn new(library: &Library, stages: &[tenchu_assets::game::Stage]) -> Self {
        let mut actors: Vec<_> = library
            .bodies
            .iter()
            .map(|body| Entry {
                id: body.id.clone(),
                name: body.name.clone(),
                group: body
                    .character
                    .as_ref()
                    .map_or(Group::Animals, |c| Group::of(c.kind)),
                enemy: true,
                player: true,
            })
            .collect();
        actors.sort_by(|a, b| a.id.cmp(&b.id));
        let mut stages: Vec<_> = stages
            .iter()
            .map(|s| (s.order as usize, s.name.clone()))
            .collect();
        stages.sort_by_key(|s| s.0);
        let catalog = Self {
            source: Source::Gaisen,
            actors,
            stages,
        };
        #[cfg(not(target_arch = "wasm32"))]
        let catalog = {
            let mut catalog = catalog;
            catalog.add_imports(library);
            catalog
        };
        catalog
    }

    pub fn name(&self, id: &str) -> &str {
        self.actors
            .iter()
            .find(|a| a.id == id)
            .map_or("Unknown model", |a| a.name.as_str())
    }
}

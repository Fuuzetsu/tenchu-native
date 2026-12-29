//! Kurenai's voices select a numbered sample after the exchange table.
//! Preserve the bank discriminator, including both player banks in co-op.
//! The display labels use one-based episodes and the IDs use disc indices.
use tenchu_assets::kurenai::audio::Bank;

pub const BLOCK: &str = "kurenai:shortcut:block";
pub const CLASH: &str = "kurenai:shortcut:clash";
pub const MISSION: &str = "kurenai:shortcut:mission";
pub const BOSS: &str = "kurenai:shortcut:boss";
pub const FINAL: &str = "kurenai:shortcut:final";

pub fn music(id: u8) -> String {
    format!("kurenai:music:{id:02}")
}

pub fn episode(id: u8) -> String {
    format!("kurenai:episode:{id:02}")
}

pub fn effect(bank: Bank, sample: u16) -> (String, String) {
    let (key, name) = match bank {
        Bank::Common => {
            let label = match sample {
                38 => "Block or clash finish",
                39 | 41 => "Blocked strike",
                40 => "Weapon clash",
                25 => "Pause",
                26 => "Resume",
                _ => "Common",
            };
            ("common".to_string(), label.into())
        }
        Bank::Player(hero) => (
            format!("player:{hero}"),
            if hero == 0 { "Rin" } else { "Ayame" }.into(),
        ),
        Bank::Stage { episode, offset } => (
            format!("stage:{episode}:{offset}"),
            format!("Stage {episode} · bank {offset}"),
        ),
        Bank::Cutscene { block, number } => (
            format!("scene:{block}:{number}"),
            format!("Scene {block}/{number}"),
        ),
    };
    (
        format!("kurenai:{key}:{sample}"),
        format!("Kurenai · {name} · sound {sample}"),
    )
}

pub(super) fn valid(id: &str) -> bool {
    fn number(key: &str, low: u16, high: u16) -> bool {
        key.parse::<u16>()
            .is_ok_and(|n| (low..=high).contains(&n) && n.to_string() == key)
    }
    let Some(key) = id.strip_prefix("kurenai:") else {
        return false;
    };
    if key.len() > 32 {
        return false;
    }
    let two_digits = |id: &str, max| {
        id.len() == 2
            && id.bytes().all(|c| c.is_ascii_digit())
            && id.parse::<u8>().is_ok_and(|n| n < max)
    };
    match key.split(':').collect::<Vec<_>>().as_slice() {
        ["music", id] => two_digits(id, 75),
        ["episode", id] => two_digits(id, 18),
        ["shortcut", _] => matches!(id, BLOCK | CLASH | MISSION | BOSS | FINAL),
        ["common", sample] => number(sample, 1, 87),
        ["player", "0" | "1", sample] => number(sample, 1, 999),
        ["stage", episode, "0" | "1" | "2", sample] => {
            number(episode, 0, 39) && number(sample, 1, 999)
        }
        ["scene", block, number_in_block, sample] => {
            number(block, 0, 18)
                && number(number_in_block, 0, 255)
                && number(sample, 1, 0x7fff - 4000)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_bank_and_episode_keys_cannot_alias_each_other() {
        let ids = [
            Bank::Common,
            Bank::Player(0),
            Bank::Player(1),
            Bank::Stage {
                episode: 0,
                offset: 0,
            },
            Bank::Stage {
                episode: 0,
                offset: 1,
            },
            Bank::Cutscene {
                block: 0,
                number: 0,
            },
        ]
        .map(|bank| effect(bank, 1).0);
        for (i, id) in ids.iter().enumerate() {
            assert!(crate::library::valid_id(id));
            assert!(!ids[..i].contains(id));
        }
        assert!(valid(&music(74)) && valid(&episode(17)));
        for id in [
            "music:75",
            "episode:18",
            "episode:+1",
            "common:001",
            "stage:0:3:2",
            "scene:0:0:0",
            "shortcut:invalid",
        ] {
            assert!(!valid(&format!("kurenai:{id}")));
        }
    }
}

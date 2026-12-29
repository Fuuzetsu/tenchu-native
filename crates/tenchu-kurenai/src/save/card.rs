use super::{
    BossProgress, CARD_SIZE, CharacterProgress, Grid, MissionProgress, Progress, Save, Settings,
    SurvivalProgress,
};
use std::array::from_fn;
use tenchu_assets::Result;

const VERSION: i32 = 1100;
const BODY: usize = CARD_SIZE - 4;

fn checksum(bytes: &[u8]) -> u16 {
    bytes[..BODY]
        .chunks_exact(2)
        .fold(0, |sum, word| sum ^ u16::from_le_bytes([word[0], word[1]]))
}

// Only constructed after checking the exact size of the fixed-layout image.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let (row, rest) = self.0.split_first_chunk::<N>().unwrap();
        self.0 = rest;
        *row
    }

    fn signed<const N: usize>(&mut self) -> [i8; N] {
        self.bytes().map(|v| v as i8)
    }

    fn int(&mut self) -> i32 {
        i32::from_le_bytes(self.bytes())
    }

    fn grid(&mut self) -> Grid<i32> {
        from_fn(|_| from_fn(|_| from_fn(|_| self.int())))
    }
}

impl Save {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != CARD_SIZE {
            return Err(format!(
                "Invalid Kurenai save length {} (expected {CARD_SIZE})",
                bytes.len()
            ));
        }
        if checksum(bytes) != u16::from_le_bytes(bytes[BODY + 2..].try_into().unwrap()) {
            return Err("Invalid Kurenai save checksum".into());
        }
        let mut data = Reader(&bytes[..BODY]);
        let game = Progress {
            characters: from_fn(|_| CharacterProgress {
                points: data.int(),
                selected_costume: data.int(),
                unlocks: u32::from_le_bytes(data.bytes()),
                stock: data.signed(),
                costumes: data.signed(),
            }),
            missions: from_fn(|_| MissionProgress {
                available: i16::from_le_bytes(data.bytes()),
                rank: from_fn(|_| from_fn(|_| data.signed())),
                score: data.grid(),
                time: data.grid(),
            }),
            bosses: from_fn(|_| BossProgress {
                status: data.int(),
                times: data.grid(),
            }),
            survival: from_fn(|_| SurvivalProgress {
                status: data.int(),
                scores: from_fn(|_| from_fn(|_| data.int())),
            }),
            tutorial: data.signed(),
            gallery: data.signed(),
            cutscenes: data.signed(),
            movies: data.signed(),
            reserved: data.bytes(),
            mission_completion: data.int(),
            overall_completion: data.int(),
            time: data.bytes(),
        };
        let version = data.int();
        if version != VERSION {
            return Err(format!("Unsupported Kurenai save version {version}"));
        }
        let button_mapping = data.bytes();
        let unused = data.bytes();
        let flags = data.bytes::<12>();
        let settings = Settings {
            button_mapping,
            unused,
            vibration: flags[0] != 0,
            toggle_lock: flags[1] != 0,
            auto_save: flags[2] != 0,
            effects_volume: flags[3],
            music_volume: flags[4],
            surround: flags[5] != 0,
            stealth_kills: flags[6] != 0,
            restricted_content: flags[7] != 0,
            subtitles: flags[8] != 0,
            show_initial_options: flags[9] != 0,
            show_initial_mission_select: flags[10] != 0,
            reserved: flags[11],
        };
        debug_assert!(data.0.is_empty());
        Ok(Self { game, settings })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(CARD_SIZE);
        let g = &self.game;
        for c in &g.characters {
            out.extend(c.points.to_le_bytes());
            out.extend(c.selected_costume.to_le_bytes());
            out.extend(c.unlocks.to_le_bytes());
            out.extend(c.stock.map(|v| v as u8));
            out.extend(c.costumes.map(|v| v as u8));
        }
        for m in &g.missions {
            out.extend(m.available.to_le_bytes());
            out.extend(m.rank.into_iter().flatten().flatten().map(|v| v as u8));
            for grid in [m.score, m.time] {
                out.extend(
                    grid.into_iter()
                        .flatten()
                        .flatten()
                        .flat_map(i32::to_le_bytes),
                );
            }
        }
        for b in &g.bosses {
            out.extend(b.status.to_le_bytes());
            out.extend(
                b.times
                    .into_iter()
                    .flatten()
                    .flatten()
                    .flat_map(i32::to_le_bytes),
            );
        }
        for s in &g.survival {
            out.extend(s.status.to_le_bytes());
            out.extend(s.scores.into_iter().flatten().flat_map(i32::to_le_bytes));
        }
        out.extend(g.tutorial.map(|v| v as u8));
        out.extend(g.gallery.map(|v| v as u8));
        out.extend(g.cutscenes.map(|v| v as u8));
        out.extend(g.movies.map(|v| v as u8));
        out.extend(g.reserved);
        out.extend(g.mission_completion.to_le_bytes());
        out.extend(g.overall_completion.to_le_bytes());
        out.extend(g.time);
        out.extend(VERSION.to_le_bytes());
        let s = &self.settings;
        out.extend(s.button_mapping);
        out.extend(s.unused);
        out.extend([
            s.vibration as u8,
            s.toggle_lock as u8,
            s.auto_save as u8,
            s.effects_volume,
            s.music_volume,
            s.surround as u8,
            s.stealth_kills as u8,
            s.restricted_content as u8,
            s.subtitles as u8,
            s.show_initial_options as u8,
            s.show_initial_mission_select as u8,
            s.reserved,
        ]);
        debug_assert_eq!(out.len(), BODY);
        out.extend([0, 0]);
        out.extend(checksum(&out).to_le_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_card_word_and_version_but_excludes_reserved_halfword() {
        let mut image = Save::default().encode();
        assert_eq!(&image[BODY..], &[0, 0, 0xd6, 0x60]);
        assert!(Save::decode(&image[..CARD_SIZE - 1]).is_err());
        image[BODY] = 0x10;
        assert_eq!(Save::decode(&image).unwrap(), Save::default());
        image[0x114f] ^= 1;
        assert!(Save::decode(&image).unwrap_err().contains("checksum"));
        image[0x114f] ^= 1;
        image[0x1150] = 0x4d;
        let sum = checksum(&image);
        image[BODY + 2..].copy_from_slice(&sum.to_le_bytes());
        assert!(Save::decode(&image).unwrap_err().contains("1101"));
    }

    #[test]
    fn records_and_customized_options_survive_a_round_trip() {
        let mut save = Save::default();
        save.game.characters[1].selected_costume = 3;
        save.game.characters[1].unlocks = 0x108;
        save.game.characters[1].stock[81] = 7;
        save.game.missions[17].rank[1][2][0] = 4;
        save.game.missions[9].score[0][1][2] = -990;
        save.game.bosses[8].times[1][1] = [30, 36, 78];
        save.game.survival[3].scores[0][1] = 400;
        save.game.cutscenes[43] = 0;
        save.game.movies[30] = 1;
        save.game.reserved[22] = 0x15;
        save.settings.show_initial_options = false;
        save.settings.auto_save = false;
        save.settings.effects_volume = 77;
        assert!(save.settings.remap(2, 7));
        let image = save.encode();
        assert_eq!(&image[0x1154..0x115c], &[0, 1, 7, 3, 4, 5, 6, 2]);
        assert_eq!(image[0x1167], 77);
        let mut loaded = Save::decode(&image).unwrap();
        assert_eq!(loaded, save);
        loaded.settings.restore_defaults();
        assert!(!loaded.settings.show_initial_options);
        assert!(loaded.settings.auto_save);
        assert_eq!(loaded.game, save.game);
    }
}

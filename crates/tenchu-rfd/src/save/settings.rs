//! Shared language and regional rules for the title, sound menu and in-game items.
use super::SaveData;
use crate::{
    audio::{Audio, volume_setting},
    host::{Memory, op},
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const ENGLISH: u16 = 1;
const JAPANESE: u16 = 0;
const FRENCH: u16 = 2;

pub(crate) fn default_layout(region: u32) -> bool {
    !matches!(region, 2..=6)
}

fn voice(release: u16, option: i8) -> Option<[u16; 2]> {
    let defaults = [
        [0, 0],
        [1, 1],
        [2, 0],
        [3, 1],
        [4, 1],
        [5, 5],
        [1, 1],
        [1, 1],
    ];
    let [text, default] = *defaults.get(release as usize)?;
    match option {
        0 => Some([text, default]),
        1 => Some([
            text,
            if matches!(release, JAPANESE | FRENCH) {
                ENGLISH
            } else {
                JAPANESE
            },
        ]),
        2 => Some([6, 6]),
        _ => None,
    }
}

fn regional_effects(release: u16, option: i8) -> u16 {
    if release == 7 || (release == JAPANESE && option == 0) {
        4
    } else {
        0
    }
}

pub(crate) fn settings(
    ram: &mut Memory<'_>,
    audio: &mut Audio,
    service: u32,
    [save, output, _, _]: [u32; 4],
) -> Result<u32> {
    let mut state = ram.read::<[u16; 6]>(output)?;
    if service == op::InitLanguages {
        // The supported US executable selects English. Retain the
        // regional effects word until the game applies its settings.
        state[..5].fill(ENGLISH);
        ram.write(save + std::mem::offset_of!(SaveData, voice) as u32, &[0])?;
    } else {
        let data = ram.read::<SaveData>(save)?;
        state[5] = regional_effects(state[0], data.settings[3]);
        if service == op::ApplySettings {
            audio.limit_music(
                u32::from(volume_setting(data.music_volume)),
                data.music_volume,
            );
            audio.set_effects_volume(u32::from(volume_setting(data.effects_volume)));
            if let Some(pair) = voice(state[0], data.voice) {
                state[3..5].copy_from_slice(&pair);
            }
        }
    }
    ram.write(output, bytes_of(&state))?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn french_uses_japanese_by_default_and_english_when_swapped() {
        assert_eq!(voice(FRENCH, 0), Some([2, 0]));
        assert_eq!(voice(FRENCH, 1), Some([2, 1]));
        assert_eq!(voice(ENGLISH, 1), Some([1, 0]));
        assert_eq!(voice(5, 2), Some([6, 6]));
        assert_eq!(voice(1, -1), None);
        assert!(!default_layout(6));
        assert!(default_layout(7));
    }
    #[test]
    fn censoring_depends_on_the_release_and_the_fourth_setting() {
        assert_eq!(regional_effects(0, 0), 4);
        assert_eq!(regional_effects(0, 1), 0);
        assert_eq!(regional_effects(1, 0), 0);
        assert_eq!(regional_effects(7, 1), 4);
    }
}

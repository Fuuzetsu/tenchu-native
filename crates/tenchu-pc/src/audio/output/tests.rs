use super::*;
use tenchu_assets::audio::{
    adpcm::Sample,
    bank::{Program, Tone},
    voice::{CombatSound, Sourced},
};

fn bank() -> Arc<Bank> {
    Arc::new(Bank {
        volume: 127,
        pan: 64,
        programs: vec![Some(Program {
            volume: 127,
            pan: 64,
            tones: vec![
                Tone {
                    mode: 4,
                    volume: 127,
                    pan: 64,
                    center: 36,
                    fine: 0,
                    adsr: [0x000f, 0x1fc0],
                    sample: 0
                };
                16
            ],
        })],
        samples: vec![Sample {
            frames: vec![4000; 4410],
            loop_start: None,
        }],
    })
}

#[test]
fn combat_replacement_commands_preserve_unmarked_effects_and_original_fallback() {
    let source = bank();
    let block = Arc::new(Clip {
        rate: 8000,
        frames: vec![[8000, -2000]; 800],
    });
    let clash = Arc::new(Clip {
        rate: 96000,
        frames: vec![[-4000, 6000]; 9600],
    });
    for native in [false, true] {
        for marker in [None, Some(CombatSound::Block), Some(CombatSound::Clash)] {
            for enabled in [false, true] {
                let (sender, receiver) = mpsc::channel();
                let mut playback = Playback::new(48000, receiver);
                let mut expected = Mixer::new(48000);
                sender.send(Command::Bank(source.clone())).unwrap();
                if enabled {
                    sender
                        .send(Command::CombatSounds([
                            Some(block.clone()),
                            Some(clash.clone()),
                        ]))
                        .unwrap();
                }
                let clip = enabled
                    .then(|| match marker {
                        Some(CombatSound::Block) => Some(block.clone()),
                        Some(CombatSound::Clash) => Some(clash.clone()),
                        None => None,
                    })
                    .flatten();
                if native {
                    sender
                        .send(Command::Tenchu2Effect(Sourced {
                            sound: tenchu_core::tenchu2::audio::Sound {
                                id: 3,
                                slot: 7,
                                note: 36,
                                volume: [30, 90],
                            },
                            bank: Some(source.clone()),
                            combat: marker,
                        }))
                        .unwrap();
                    if let Some(clip) = clip {
                        expected.replace_effect_stereo(7, clip, [30, 90]);
                    } else {
                        expected.play_at_from(&source, 7, 3, [30, 90], 36);
                    }
                } else {
                    sender
                        .send(Command::Effect(Sourced {
                            sound: Sound {
                                id: 3,
                                volume: 90,
                                pan: 20,
                            },
                            bank: Some(source.clone()),
                            combat: marker,
                        }))
                        .unwrap();
                    if let Some(clip) = clip {
                        expected.replace_effect(clip, 90, 20);
                    } else {
                        expected.play_from(&source, 3, 90, 20);
                    }
                }
                playback.update();
                for _ in 0..500 {
                    assert_eq!(playback.mixer.frame(), expected.frame());
                }
                // Restoring disc sounds applies to the next event, including after a bank restore.
                sender.send(Command::CombatSounds([None, None])).unwrap();
                sender.send(Command::Bank(source.clone())).unwrap();
                sender
                    .send(Command::Effect(Sourced {
                        sound: Sound::local(3),
                        bank: None,
                        combat: marker,
                    }))
                    .unwrap();
                expected.set_bank(source.clone());
                expected.play(3, 126, 64);
                playback.update();
                for _ in 0..500 {
                    assert_eq!(playback.mixer.frame(), expected.frame());
                }
            }
        }
    }
}

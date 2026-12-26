use super::*;
use tenchu_assets::audio::{
    adpcm::Sample,
    bank::{Program, Tone},
};

#[test]
fn music_replacements_loop_and_end_at_the_source_window_across_rates_and_restores() {
    for rate in [44_100, 48_000] {
        for (clip_rate, length) in [(8000, 31), (96_000, 9600)] {
            let clip = Arc::new(Clip {
                rate: clip_rate,
                frames: (0..length).map(|i| [1000 + i as i16, -2000]).collect(),
            });
            let frames = rate / 20;
            let mut mixer = Mixer::new(rate);
            mixer.volume = 1.0;
            mixer.music_volume = 0.5;
            mixer.music_window(clip.clone(), 0.05);
            for frame in 0..frames {
                if frame == 73 {
                    mixer.paused = true;
                    for _ in 0..197 {
                        assert_eq!(mixer.frame(), [0.0; 2]);
                    }
                    assert_eq!(mixer.music_seconds(), Some(73.0 / f64::from(rate)));
                    mixer.music_while_paused = true;
                }
                if frame == 251 {
                    let seconds = mixer.music_seconds().unwrap();
                    mixer.music_window(clip.clone(), 0.05);
                    mixer.seek_music(seconds);
                }
                let position = f64::from(frame) * f64::from(clip_rate) / f64::from(rate);
                let index = position as usize % length;
                let fraction = position.fract() as f32;
                let a = f32::from(clip.frames[index][0]);
                let b = f32::from(clip.frames[(index + 1) % length][0]);
                let actual = mixer.frame();
                assert!((actual[0] - (a + (b - a) * fraction) / 65536.0).abs() < 0.000001);
                assert_eq!(actual[1], -2000.0 / 65536.0);
            }
            assert!(mixer.music_seconds().is_none());
            assert_eq!(mixer.frame(), [0.0; 2]);
            mixer.music_window(clip.clone(), 0.05);
            mixer.seek_music(0.05);
            assert_eq!(mixer.frame(), [0.0; 2]);
            mixer.music_window(clip, 0.05);
            mixer.seek_music(0.08);
            assert_eq!(mixer.frame(), [0.0; 2]);
        }
    }
}

#[test]
fn background_music_loops_yields_to_authored_audio_and_obeys_pause_preview_and_seek() {
    let background = Arc::new(Clip {
        rate: 8000,
        frames: vec![[1000, -1000], [2000, -2000], [3000, -3000]],
    });
    let source = Arc::new(Clip {
        rate: 8000,
        frames: vec![[4000; 2], [5000; 2]],
    });
    let mut mixer = Mixer::new(8000);
    mixer.volume = 1.0;
    mixer.music_volume = 0.5;
    mixer.effects_volume = 0.0;
    mixer.background_music(Some(background.clone()));
    assert_eq!(mixer.frame(), [0.0; 2]);
    mixer.background_active(true, Some(1.0 / 8000.0));
    let scaled = |values: [i16; 2]| values.map(|n| f32::from(n) / 65536.0);
    assert_eq!(mixer.frame(), scaled([2000, -2000]));
    mixer.music(Some(source.clone()), false);
    assert_eq!(mixer.frame(), scaled([4000; 2]));
    assert_eq!(mixer.frame(), scaled([5000; 2]));
    assert_eq!(mixer.frame(), scaled([2000, -2000]));
    mixer.paused = true;
    let time = mixer.background_seconds;
    for _ in 0..8000 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    assert_eq!(mixer.background_seconds, time);
    mixer.music_while_paused = true;
    assert_eq!(mixer.frame(), scaled([3000, -3000]));
    mixer.preview(Some(source));
    assert_eq!(mixer.frame(), scaled([4000; 2]));
    assert_eq!(mixer.frame(), scaled([5000; 2]));
    assert_eq!(mixer.frame(), scaled([3000, -3000]));
    mixer.clear_effects();
    assert_eq!(mixer.frame(), [0.0; 2]);
    mixer.background_active(true, Some(0.0));
    assert_eq!(mixer.frame(), scaled([1000, -1000]));
    // Re-importing preferences or removing/reinstalling the file keeps the
    // presentation clock rather than restarting the background after an edit.
    mixer.background_music(None);
    assert_eq!(mixer.frame(), [0.0; 2]);
    mixer.background_music(Some(background));
    assert_eq!(mixer.frame(), scaled([3000, -3000]));
    mixer.background_active(true, Some(1.0));
    mixer.stereo = false;
    assert_eq!(mixer.frame(), [0.0; 2]);
    mixer.background_active(true, Some(f64::INFINITY));
    mixer.stereo = true;
    assert_eq!(mixer.frame(), scaled([1000, -1000]));
}

#[test]
fn disabled_background_music_preserves_source_pcm_at_both_device_rates() {
    for rate in [44100, 48000] {
        let mut original = Mixer::new(rate);
        let mut configured = Mixer::new(rate);
        let bank = bank(Some(14));
        let clip = Arc::new(Clip {
            rate: 37800,
            frames: vec![[2000, -4000]; 1000],
        });
        configured.background_music(Some(clip.clone()));
        for mixer in [&mut original, &mut configured] {
            mixer.set_bank(bank.clone());
            mixer.play(0, 70, 95);
            mixer.music(Some(clip.clone()), true);
        }
        for frame in 0..rate {
            for mixer in [&mut original, &mut configured] {
                mixer.paused = (100..700).contains(&frame);
            }
            assert_eq!(configured.frame(), original.frame());
        }
    }
}

fn bank(loop_start: Option<usize>) -> Arc<Bank> {
    Arc::new(Bank {
        volume: 127,
        pan: 64,
        programs: vec![Some(Program {
            volume: 127,
            pan: 64,
            tones: vec![Tone {
                mode: 4,
                volume: 127,
                pan: 64,
                center: 36,
                fine: 0,
                adsr: [0x000f, 0x1fc0],
                sample: 0,
            }],
        })],
        samples: vec![Sample {
            frames: (0..200).map(|i| (i * 127 - 12000) as i16).collect(),
            loop_start,
        }],
    })
}

#[test]
fn source_voice_clips_preserve_pitch_envelope_and_gains_with_finite_loop_limits() {
    for loop_start in [None, Some(0), Some(70)] {
        for (center, fine, adsr) in [(36, 0, [0x000f, 0x1fc0]), (43, 71, [0x820f, 0x4000])] {
            let mut bank = bank(loop_start);
            let source = Arc::get_mut(&mut bank).unwrap();
            source.volume = 93;
            let program = source.programs[0].as_mut().unwrap();
            program.volume = 104;
            let tone = &mut program.tones[0];
            tone.volume = 99;
            tone.center = center;
            tone.fine = fine;
            tone.adsr = adsr;
            let clip = voice_clip(&bank, 0, 900).unwrap();
            assert!(clip.frames.len() <= 900);
            let mut mixer = Mixer::new(44_100);
            mixer.volume = 1.0;
            mixer.play_at_from(&bank, 0, 0, [127; 2], 36);
            for frame in &clip.frames {
                for (actual, expected) in frame.iter().zip(mixer.frame()) {
                    assert!((f32::from(*actual) / 32768.0 - expected).abs() <= 0.5 / 32768.0);
                }
            }
            if clip.frames.len() < 900 {
                assert_eq!(mixer.frame(), [0.0; 2]);
            }
        }
    }
    let mut source = bank(None);
    assert!(voice_clip(&source, 16, 900).is_none());
    assert_eq!(voice_clip(&source, 0, 1).unwrap().frames.len(), 200);
    assert!(voice_clip(&bank(Some(0)), 0, 0).is_none());
    assert!(voice_clip(&bank(Some(0)), 0, 44_100 * 31).is_none());
    let mut excessive = bank(None);
    Arc::get_mut(&mut excessive).unwrap().programs[0]
        .as_mut()
        .unwrap()
        .tones[0]
        .center = 255;
    assert!(voice_clip(&excessive, 0, 900).is_none());
    Arc::get_mut(&mut source).unwrap().programs[0]
        .as_mut()
        .unwrap()
        .tones[0]
        .volume = 0;
    assert!(voice_clip(&source, 0, 900).is_none());
}

#[test]
fn replacement_effects_share_source_slots_and_keep_pause_spatial_levels_and_lifetimes() {
    let clip = Arc::new(Clip {
        rate: 8000,
        frames: vec![[8192, -4096]; 800],
    });
    for rate in [44100, 48000] {
        let mut mixer = Mixer::new(rate);
        mixer.set_bank(bank(Some(0)));
        mixer.volume = 0.8;
        mixer.effects_volume = 0.5;
        mixer.replace_effect(clip.clone(), 127, 0);
        assert_eq!(mixer.frame(), [0.1, 0.0]);
        mixer.paused = true;
        for _ in 0..rate {
            assert_eq!(mixer.frame(), [0.0; 2]);
        }
        mixer.paused = false;
        assert_eq!(mixer.frame(), [0.1, 0.0]);
        // Twenty-three effects keep the replacement; the next source event reuses its slot.
        for _ in 0..23 {
            mixer.play(0, 0, 64);
        }
        assert_eq!(mixer.frame(), [0.1, 0.0]);
        mixer.play(0, 0, 64);
        assert_eq!(mixer.frame(), [0.0; 2]);
        mixer.clear_effects();
        mixer.play_at(7, 0, [127; 2], 36);
        mixer.replace_effect_stereo(7, clip.clone(), [0, 127]);
        assert_eq!(mixer.frame(), [0.0, -0.05]);
        mixer.stereo = false;
        assert_eq!(mixer.frame(), [-0.025; 2]);
        mixer.play_at(7, 0, [0; 2], 36);
        assert_eq!(mixer.frame(), [0.0; 2]);
        mixer.replace_effect_stereo(7, clip.clone(), [127; 2]);
        for _ in 0..rate / 10 - 1 {
            mixer.frame();
        }
        assert_ne!(mixer.frame(), [0.0; 2]);
        // A resampling rounding boundary may retain at most one final frame.
        mixer.frame();
        assert_eq!(mixer.frame(), [0.0; 2]);
        mixer.replace_effect_stereo(7, clip.clone(), [127; 2]);
        mixer.clear_effects();
        assert_eq!(mixer.frame(), [0.0; 2]);
        assert_eq!(Arc::strong_count(&clip), 1);
    }
}

#[test]
fn imported_voices_keep_their_samples_without_replacing_the_mission_bank() {
    for rate in [44100, 48000] {
        let host = bank(Some(14));
        let mut imported = bank(Some(0));
        Arc::get_mut(&mut imported).unwrap().samples[0].frames = vec![8000; 17];
        let weak = Arc::downgrade(&imported);
        let mut mixer = Mixer::new(rate);
        mixer.set_bank(host.clone());
        mixer.play(0, 80, 0);
        mixer.play_from(&imported, 0, 60, 127);
        let mut left = Mixer::new(rate);
        left.set_bank(host.clone());
        left.play(0, 80, 0);
        let mut right = Mixer::new(rate);
        right.set_bank(imported.clone());
        right.play(0, 60, 127);
        drop(imported);
        for _ in 0..500 {
            mixer.paused = true;
            assert_eq!(mixer.frame(), [0.0; 2]);
            mixer.paused = false;
            assert_eq!(mixer.frame(), [left.frame()[0], right.frame()[1]]);
        }
        drop(right);
        assert!(weak.upgrade().is_some());
        mixer.clear_effects();
        assert!(weak.upgrade().is_none());
        left.clear_effects();
        mixer.play(0, 100, 64);
        left.play(0, 100, 64);
        for _ in 0..500 {
            assert_eq!(mixer.frame(), left.frame());
        }
    }
}

#[test]
fn source_banks_share_voice_slots_and_work_without_a_default_bank() {
    let mut host = Mixer::new(48000);
    let bank = bank(Some(0));
    host.set_bank(bank.clone());
    let mut imported = Mixer::new(48000);
    host.play_at(4, 0, [17, 91], 48);
    imported.play_at_from(&bank, 4, 0, [17, 91], 48);
    for _ in 0..500 {
        assert_eq!(host.frame(), imported.frame());
    }
    imported.set_bank(bank.clone());
    imported.play_at_from(&bank, 4, 0, [127, 127], 36);
    imported.play_at(4, 0, [0, 0], 36);
    for _ in 0..500 {
        assert_eq!(imported.frame(), [0.0; 2]);
    }
}

#[test]
fn source_audition_plays_while_paused_without_advancing_or_replacing_game_voices() {
    let host = bank(Some(14));
    let mut source = bank(Some(0));
    Arc::get_mut(&mut source).unwrap().samples[0].frames = vec![8000; 17];
    let mut mixer = Mixer::new(48000);
    let mut expected = Mixer::new(48000);
    for m in [&mut mixer, &mut expected] {
        m.set_bank(host.clone());
        m.play(0, 80, 64);
    }
    mixer.paused = true;
    mixer.preview_from(&source, 0, 70, 0);
    let mut audition = Mixer::new(48000);
    audition.set_bank(source);
    audition.play(0, 70, 0);
    for _ in 0..300 {
        assert_eq!(mixer.frame(), audition.frame());
    }
    mixer.preview(None);
    mixer.paused = false;
    for _ in 0..300 {
        assert_eq!(mixer.frame(), expected.frame());
    }
}

#[test]
fn fixed_voice_replacement_keeps_independent_stereo_levels() {
    for rate in [44100, 48000] {
        let mut mixer = Mixer::new(rate);
        mixer.set_bank(bank(Some(0)));
        mixer.play_at(3, 0, [0, 127], 36);
        let mut frames = [[0.0; 2]; 100];
        mixer.render(&mut frames);
        assert!(frames.iter().all(|v| v[0] == 0.0));
        assert!(frames.iter().any(|v| v[1].abs() > 0.01));
        mixer.play_at(3, 0, [127, 0], 36);
        mixer.render(&mut frames);
        assert!(frames.iter().all(|v| v[1] == 0.0));
        assert!(frames.iter().any(|v| v[0].abs() > 0.01));
        mixer.paused = true;
        mixer.render(&mut frames);
        assert!(frames.iter().all(|v| *v == [0.0; 2]));
    }
}

#[test]
fn stage_ambience_keeps_reserved_voices_and_follows_pause_and_effect_volume() {
    let mut source = bank(Some(0));
    let bank = Arc::get_mut(&mut source).unwrap();
    let program = bank.programs[0].as_mut().unwrap();
    program.tones.resize(16, program.tones[0].clone());
    let source = tenchu_assets::tenchu2::music::Ambience {
        bank: source,
        interval: 142,
        ticks_per_second: 30,
        ship_variants: false,
    };
    for rate in [44100, 48000] {
        let setup = || {
            let mut mixer = Mixer::new(rate);
            mixer.set_bank(source.bank.clone());
            mixer.tenchu2_ambience(source.clone());
            mixer
        };
        let mut expected = vec![[0.0; 2]; rate as usize * 6];
        setup().render(&mut expected);
        assert!(expected.iter().flatten().any(|v| v.abs() > 0.01));
        let mut actual = setup();
        let mut offset = 0;
        while offset < expected.len() {
            let count = 347.min(expected.len() - offset);
            let mut frames = vec![[0.0; 2]; count];
            actual.paused = true;
            actual.render(&mut frames);
            assert!(frames.iter().all(|&s| s == [0.0; 2]));
            actual.paused = false;
            actual.render(&mut frames);
            assert_eq!(frames, expected[offset..offset + count]);
            // Exhausting effect voices cannot overwrite the stage's reserved voices.
            for _ in 0..48 {
                actual.play(0, 0, 64);
            }
            offset += count;
        }
        actual.effects_volume = 0.0;
        assert_eq!(actual.frame(), [0.0; 2]);
        actual.effects_volume = 1.0;
        actual.clear_effects();
        assert_eq!(actual.frame(), [0.0; 2]);
        actual.tenchu2_ambience(source.clone());
        let mut frames = vec![[0.0; 2]; 100];
        actual.render(&mut frames);
        assert!(frames.iter().flatten().any(|v| v.abs() > 0.01));
    }
}

#[test]
fn seeking_restores_stream_position_across_resampling_pause_and_looping() {
    for rate in [44100, 48000] {
        for repeat in [false, true] {
            for elapsed in [37, 223, 1971] {
                let setup = || {
                    let mut mixer = Mixer::new(rate);
                    mixer.music(
                        Some(Arc::new(Clip {
                            rate: 37800,
                            frames: (0..351).map(|i| [i * 31 - 1200, 4800 - i * 47]).collect(),
                        })),
                        repeat,
                    );
                    mixer
                };
                let mut uninterrupted = setup();
                for _ in 0..elapsed {
                    uninterrupted.frame();
                }
                let mut resumed = setup();
                resumed.seek_music(f64::from(elapsed) / f64::from(rate));
                resumed.paused = true;
                assert_eq!(resumed.frame(), [0.0; 2]);
                resumed.paused = false;
                for _ in 0..1000 {
                    let expected = uninterrupted.frame();
                    let actual = resumed.frame();
                    for channel in 0..2 {
                        assert!((expected[channel] - actual[channel]).abs() < 0.00001);
                    }
                }
            }
        }
    }
}

#[test]
fn audio_buffers_and_pauses_do_not_change_sample_order() {
    let setup = || {
        let mut mixer = Mixer::new(48000);
        mixer.set_bank(bank(Some(14)));
        mixer.play(0, 126, 21);
        mixer.music(
            Some(Arc::new(Clip {
                rate: 37800,
                frames: (0..351).map(|i| [i * 31 - 1200, 4800 - i * 47]).collect(),
            })),
            true,
        );
        mixer
    };
    let mut expected = vec![[0.0; 2]; 48000];
    setup().render(&mut expected);
    let mut mixer = setup();
    let mut actual = Vec::new();
    for size in [1, 101, 480, 63, 4096, 43259] {
        let mut buffer = vec![[0.0; 2]; size];
        mixer.paused = true;
        mixer.render(&mut buffer);
        assert!(buffer.iter().all(|&frame| frame == [0.0; 2]));
        mixer.paused = false;
        mixer.render(&mut buffer);
        actual.extend(buffer);
    }
    assert_eq!(actual, expected);
    assert!(actual.iter().flatten().any(|v| v.abs() > 0.1));
}

#[test]
fn pause_chimes_finish_without_advancing_game_sounds_or_music() {
    for rate in [44100, 48000] {
        let setup = || {
            let mut mixer = Mixer::new(rate);
            mixer.set_bank(bank(None));
            mixer.play(0, 126, 0);
            mixer.music(
                Some(Arc::new(Clip {
                    rate: 37800,
                    frames: (0..351).map(|i| [i * 31 - 1200, 4800 - i * 47]).collect(),
                })),
                true,
            );
            mixer.render(&mut [[0.0; 2]; 31]);
            mixer
        };
        let mut expected = [[0.0; 2]; 150];
        setup().render(&mut expected);
        let mut mixer = setup();
        mixer.paused = true;
        mixer.play_ui(0, 126, 127);
        let mut paused = [[0.0; 2]; 512];
        mixer.render(&mut paused);
        assert!(paused.iter().all(|frame| frame[0] == 0.0));
        assert!(paused.iter().any(|frame| frame[1].abs() > 0.1));
        assert!(paused[300..].iter().all(|&frame| frame == [0.0; 2]));
        mixer.paused = false;
        let mut actual = [[0.0; 2]; 150];
        mixer.render(&mut actual);
        assert_eq!(actual, expected);
    }
}

#[test]
fn sound_previews_keep_the_campaign_playhead_and_work_during_pause() {
    for rate in [44100, 48000] {
        for (paused, music_while_paused) in [(false, false), (true, false), (true, true)] {
            let setup = || {
                let mut mixer = Mixer::new(rate);
                mixer.music(
                    Some(Arc::new(Clip {
                        rate: 37800,
                        frames: (0..351).map(|i| [i * 31 - 1200, 4800 - i * 47]).collect(),
                    })),
                    true,
                );
                mixer.render(&mut [[0.0; 2]; 37]);
                mixer.paused = paused;
                mixer.music_while_paused = music_while_paused;
                mixer
            };
            let clip = Arc::new(Clip {
                rate: 37800,
                frames: vec![[8000, -4000]; 239],
            });
            let mut actual = setup();
            let mut expected = setup();
            actual.preview(Some(clip.clone()));
            let preview_frames = (239_u64 * u64::from(rate)).div_ceil(37800);
            for tick in 0..500 {
                let campaign = expected.frame();
                let frame = actual.frame();
                assert_eq!(
                    frame,
                    if tick < preview_frames {
                        [8000.0, -4000.0].map(|s| s / 65536.0)
                    } else {
                        campaign
                    }
                );
            }
            actual.preview(Some(clip));
            for _ in 0..23 {
                actual.frame();
                expected.frame();
            }
            actual.preview(None);
            actual.paused = false;
            expected.paused = false;
            for _ in 0..500 {
                assert_eq!(actual.frame(), expected.frame());
            }
            actual.preview(Some(Arc::new(Clip {
                rate,
                frames: vec![[1234; 2]; 100],
            })));
            actual.clear_effects();
            assert_eq!(
                actual.frame(),
                expected.frame(),
                "scene change must stop a preview"
            );
        }
    }
}

#[test]
fn scenery_previews_stop_without_consuming_game_effect_voices() {
    let setup = || {
        let mut mixer = Mixer::new(48000);
        mixer.set_bank(bank(Some(14)));
        mixer.play(0, 126, 0);
        mixer.render(&mut [[0.0; 2]; 37]);
        mixer
    };
    let mut actual = setup();
    let mut expected = setup();
    actual.paused = true;
    actual.preview_effect(0);
    let mut preview = [[0.0; 2]; 512];
    actual.render(&mut preview);
    assert!(preview.iter().flatten().any(|v| v.abs() > 0.1));
    actual.preview(None);
    assert_eq!(actual.frame(), [0.0; 2]);
    actual.paused = false;
    for _ in 0..1000 {
        assert_eq!(actual.frame(), expected.frame());
    }
}

#[test]
fn optional_pause_music_keeps_playing_while_effects_stay_frozen() {
    let mut mixer = Mixer::new(48000);
    mixer.set_bank(bank(Some(14)));
    mixer.play(0, 126, 0);
    let clip = Arc::new(Clip {
        rate: 37800,
        frames: (0..351).map(|i| [i * 31 - 1200, 4800 - i * 47]).collect(),
    });
    mixer.music(Some(clip.clone()), true);
    mixer.paused = true;
    mixer.music_while_paused = true;
    let mut music_only = Mixer::new(48000);
    music_only.music(Some(clip), true);
    for _ in 0..3 {
        let mut actual = [[0.0; 2]; 701];
        let mut expected = [[0.0; 2]; 701];
        mixer.render(&mut actual);
        music_only.render(&mut expected);
        assert_eq!(actual, expected);
        mixer.music_while_paused = false;
        mixer.render(&mut actual);
        assert!(actual.iter().all(|&frame| frame == [0.0; 2]));
        mixer.music_while_paused = true;
    }
    mixer.music(None, false);
    mixer.paused = false;
    let mut effects_only = Mixer::new(48000);
    effects_only.set_bank(bank(Some(14)));
    effects_only.play(0, 126, 0);
    for _ in 0..1000 {
        assert_eq!(mixer.frame(), effects_only.frame());
    }
}

#[test]
fn effects_end_loop_pan_and_replace_the_oldest_of_twenty_four_voices() {
    let mut mixer = Mixer::new(44100);
    mixer.set_bank(bank(None));
    mixer.play(0, 126, 0);
    let mut frames = [[0.0; 2]; 210];
    mixer.render(&mut frames);
    assert!(frames.iter().all(|frame| frame[1] == 0.0));
    assert!(frames[200..].iter().all(|&frame| frame == [0.0; 2]));
    assert!(mixer.voices.iter().all(Option::is_none));
    mixer.set_bank(bank(Some(20)));
    for _ in 0..24 {
        mixer.play(0, 126, 64);
    }
    assert_eq!(mixer.voices.iter().flatten().count(), 24);
    mixer.render(&mut frames);
    assert_eq!(mixer.voices.iter().flatten().count(), 24);
    mixer.play(0, 126, 64);
    assert_eq!(
        mixer
            .voices
            .iter()
            .flatten()
            .filter(|v| matches!(v, Effect::Source(voice) if voice.position == 0.0))
            .count(),
        1
    );
    mixer.set_bank(bank(None));
    assert!(mixer.voices.iter().all(Option::is_none));
    mixer.music(
        Some(Arc::new(Clip {
            rate: 44100,
            frames: vec![[12000, -12000]; 10],
        })),
        false,
    );
    mixer.render(&mut frames);
    assert!(
        frames[..10]
            .iter()
            .all(|frame| frame[0] > 0.0 && frame[1] < 0.0)
    );
    assert!(frames[10..].iter().all(|&frame| frame == [0.0; 2]));
}

#[test]
fn movie_voice_pitch_and_independent_music_effects_balance() {
    let make = |note, music_volume, effects_volume, stereo| {
        let mut mixer = Mixer::new(44100);
        mixer.set_bank(bank(None));
        mixer.play_note(0, 126, 0, note);
        mixer.music(
            Some(Arc::new(Clip {
                rate: 44100,
                frames: vec![[6000, 12000]; 250],
            })),
            false,
        );
        mixer.music_volume = music_volume;
        mixer.effects_volume = effects_volume;
        mixer.stereo = stereo;
        let mut frames = [[0.0; 2]; 250];
        mixer.render(&mut frames);
        frames
    };
    let normal = make(36, 0.0, 1.0, true);
    let high = make(48, 0.0, 1.0, true);
    assert!(normal[100..200].iter().any(|v| v[0] != 0.0));
    assert!(high[100..].iter().all(|v| v[0] == 0.0));
    let music = make(48, 1.0, 0.0, true);
    let mixed = make(48, 0.25, 0.75, true);
    let mono = make(48, 0.25, 0.75, false);
    for i in 0..250 {
        for channel in 0..2 {
            assert!(
                (mixed[i][channel] - (high[i][channel] * 0.75 + music[i][channel] * 0.25)).abs()
                    < 1e-6
            );
        }
        assert_eq!(mono[i], [(mixed[i][0] + mixed[i][1]) * 0.5; 2]);
    }
}
#[test]
fn custom_clips_overlap_pan_pause_and_clear_without_replacing_music() {
    use std::sync::Arc;
    use tenchu_assets::audio::stream::Clip;
    let clip = Arc::new(Clip {
        rate: 8000,
        frames: vec![[4096; 2]; 4],
    });
    let mut mixer = super::Mixer::new(8000);
    mixer.volume = 1.0;
    mixer.music(Some(clip.clone()), true);
    mixer.play_clip(clip.clone(), 127, 0, false);
    mixer.play_clip(clip.clone(), 127, 127, false);
    assert_eq!(mixer.frame(), [0.25, 0.25]);
    mixer.paused = true;
    assert_eq!(mixer.frame(), [0.0, 0.0]);
    mixer.play_clip(clip.clone(), 127, 0, true);
    assert_eq!(mixer.frame(), [0.125, 0.0]);
    mixer.preview(None);
    assert_eq!(mixer.frame(), [0.0, 0.0]);
    mixer.paused = false;
    assert_eq!(mixer.frame(), [0.25, 0.25]);
    mixer.clear_effects();
    assert_eq!(mixer.frame(), [0.125, 0.125]);
    mixer.music(None, false);
    mixer.play_clip(clip, 127, 64, false);
    for _ in 0..4 {
        assert_eq!(mixer.frame(), [0.125, 0.125]);
    }
    assert_eq!(mixer.frame(), [0.0, 0.0]);
}

#[test]
fn console_blocks_follow_the_scalar_bank_across_loops_pause_and_pitch_changes() {
    for adsr in [
        [0x000f, 0x1fc0],
        [0x80ff, 0xdfff],
        [0x800f, 0x4300],
        [0x00ff, 0x9f80],
    ] {
        for start in [None, Some(0), Some(70)] {
            let mut source = bank(start);
            let tone = &mut Arc::get_mut(&mut source).unwrap().programs[0]
                .as_mut()
                .unwrap()
                .tones[0];
            tone.fine = 23;
            tone.adsr = adsr;
            let mut scalar = Mixer::new(48000);
            let mut blocks = Mixer::new(48000);
            for m in [&mut scalar, &mut blocks] {
                m.set_bank(source.clone());
                m.play_note(0, 99, 41, 39);
            }
            for n in [113, 193, 11, 1600, 4096] {
                for m in [&mut scalar, &mut blocks] {
                    m.paused = n == 193;
                    if n == 11 {
                        m.play_note(0, 75, 86, 27);
                    }
                }
                let mut frames = vec![[0.0; 2]; n];
                blocks.render_bank(&mut frames);
                for frame in frames {
                    for (actual, expected) in frame.into_iter().zip(scalar.frame()) {
                        assert!((actual - expected).abs() < 1.0 / 32768.0);
                    }
                }
            }
        }
    }
}

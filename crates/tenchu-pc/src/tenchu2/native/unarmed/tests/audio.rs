use super::*;
use crate::sheathing::tests::audio::assert_impact;
use tenchu_core::tenchu2::world::controls::{Event, EventSource, Events};

fn voice(session: &mut Session, id: u8) -> SoundRequest {
    let listener = session.world.listener();
    let index = session.world.player;
    let mut output = Output {
        player: index,
        feedback: &mut session.feedback,
        bank: Some(&session.bank),
        voice: session.models.voice.as_ref(),
        death_voice_hero: session.models.death_voice_hero(),
        weapon_voice: session.models.weapon_voice.as_ref(),
        actor_voices: &session.actor_voices,
        listener,
        requests: Vec::new(),
        wounds: Vec::new(),
        melee_hits: Default::default(),
        gunshots: Vec::new(),
        music: None,
        pending: &mut session.pending,
    };
    output
        .emit(
            EventSource {
                listener,
                voice: session.world.instances[index].voice,
                index,
                actor: &session.world.actors[index].actor,
                rig: &session.world.instances[index].rig,
                scene: &mut session.world.scene,
            },
            Event::Voice(id),
            &mut session.world.random,
        )
        .unwrap();
    output.requests.pop().unwrap()
}

#[test]
#[ignore = "requires both discs; native fists ignore equipped-weapon voices, retain source armed cues and recover missing resources in older checkpoints"]
fn native_unarmed_impacts_preserve_weapon_choices_and_saved_styles() {
    let gaisen = gaisen();
    let impacts = Arc::new(tenchu_assets::tenchu2::audio::sound_bank(&disc(), 2, 0).unwrap());
    let sword = Arc::new(
        VoiceSet::extract(
            &tenchu_assets::tenchu2::audio::sound_bank(&disc(), 1, 0).unwrap(),
            4,
            Dialect::Tenchu2,
        )
        .unwrap(),
    );
    for hero in 0..3 {
        let mut s = ready(hero);
        let original = s.capture_state().unwrap();
        for style in UnarmedStyle::ALL {
            let settings = configure(&mut s, &gaisen, style);
            weapon(&mut s, false);
            s.step(ATTACK).unwrap();
            assert!(s.world.actors[s.world.player].actor.unarmed_attack());
            for selected in [None, Some(sword.clone())] {
                s.models.weapon_voice = selected.clone();
                let saved = s.capture_state().unwrap();
                s.restore_state(&saved).unwrap();
                assert_eq!(s.capture_state().unwrap(), saved);
                let world = postcard::to_allocvec(&s.world).unwrap();
                for cue in [2, 4, 5] {
                    let (bank, id) = voice(&mut s, cue).source.unwrap();
                    assert_impact(&bank, i16::from(id), &impacts, i16::from(0x40 | cue));
                }
                let swish = voice(&mut s, 3).source;
                assert_eq!(swish.is_some(), selected.is_some());
                if let Some((bank, _)) = swish {
                    assert!(Arc::ptr_eq(
                        &bank,
                        &s.models.weapon_voice.as_ref().unwrap().bank
                    ));
                }
                assert!(
                    voice(&mut s, 13).source.is_none(),
                    "fists replaced spoken voice"
                );
                assert_eq!(postcard::to_allocvec(&s.world).unwrap(), world);
            }
            // Upgrade older impact-only banks without touching the running attack.
            Arc::make_mut(&mut s.bank).programs[UNARMED_IMPACT_PROGRAM]
                .as_mut()
                .unwrap()
                .tones[2]
                .volume = 0;
            let world = postcard::to_allocvec(&s.world).unwrap();
            s.configure_t2_unarmed(&disc(), settings).unwrap();
            assert_eq!(postcard::to_allocvec(&s.world).unwrap(), world);
            let (bank, cue) = voice(&mut s, 2).source.unwrap();
            assert_impact(&bank, i16::from(cue), &impacts, 0x42);
            // Legacy states have the same positional schema but no added impact program.
            Arc::make_mut(&mut s.bank)
                .programs
                .truncate(UNARMED_IMPACT_PROGRAM);
            let legacy = s.capture_state().unwrap();
            s.restore_state(&legacy).unwrap();
            let (old_bank, _) = voice(&mut s, 4).source.unwrap();
            assert!(Arc::ptr_eq(
                &old_bank,
                &s.models.weapon_voice.as_ref().unwrap().bank
            ));
            let world = postcard::to_allocvec(&s.world).unwrap();
            s.configure_t2_unarmed(&disc(), settings).unwrap();
            assert_eq!(postcard::to_allocvec(&s.world).unwrap(), world);
            let (bank, cue) = voice(&mut s, 4).source.unwrap();
            assert_impact(&bank, i16::from(cue), &impacts, 0x44);
            for _ in 0..100 {
                s.step(0).unwrap();
            }
            weapon(&mut s, true);
            assert!(!s.world.actors[s.world.player].actor.unarmed_attack());
            for selected in [None, Some(sword.clone())] {
                s.models.weapon_voice = selected.clone();
                for cue in [2, 4, 5] {
                    let request = voice(&mut s, cue);
                    if let Some(expected) = &selected {
                        let (bank, id) = request.source.unwrap();
                        assert!(Arc::ptr_eq(&bank, &expected.bank));
                        assert_eq!(id, cue);
                    } else {
                        assert!(request.source.is_none());
                        assert_eq!(request.id, 0x40 | cue);
                    }
                }
            }
        }
        s.restore_state(&original).unwrap();
        assert_eq!(s.bank.programs.len(), 128);
        assert!(voice(&mut s, 4).source.is_none());
    }
}

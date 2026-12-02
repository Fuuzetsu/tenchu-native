use super::*;

#[derive(Default)]
struct Capture(Vec<Event>);
impl environment::Events for Capture {
    fn emit(&mut self, _: environment::Event, _: &mut Random) -> Result<()> {
        Ok(())
    }
}
impl Events for Capture {
    fn emit(&mut self, _: EventSource<'_>, event: Event, _: &mut Random) -> Result<()> {
        self.0.push(event);
        Ok(())
    }
}

fn request(s: &mut Session, index: usize, event: Event) -> SoundRequest {
    let listener = s.world.listener();
    let mut output = Output {
        player: s.world.player,
        feedback: &mut s.feedback,
        bank: Some(&s.bank),
        voice: s.models.voice.as_ref(),
        death_voice_hero: s.models.death_voice_hero(),
        weapon_voice: s.models.weapon_voice.as_ref(),
        actor_voices: &s.actor_voices,
        listener,
        requests: Vec::new(),
        wounds: Vec::new(),
        melee_hits: Default::default(),
        gunshots: Vec::new(),
        music: None,
        pending: &mut s.pending,
    };
    output
        .emit(
            EventSource {
                listener,
                voice: s.world.instances[index].voice,
                index,
                actor: &s.world.actors[index].actor,
                rig: &s.world.instances[index].rig,
                scene: &mut s.world.scene,
            },
            event,
            &mut s.world.random,
        )
        .unwrap();
    output.requests.pop().unwrap()
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; real player/NPC blocks retain source cue parameters, selected banks and slot allocation while bow events remain original"]
fn native_combat_sound_replacements_match_only_blocks_and_clashes() {
    for player_blocks in [false, true] {
        let (mut s, [first, _]) = fixture(0);
        let player = s.world.player;
        let (attacker, victim) = if player_blocks {
            (first, player)
        } else {
            (player, first)
        };
        s.world.actors[attacker].actor.position = Position::ZERO;
        s.world.actors[attacker].actor.previous = Position::ZERO;
        let weapon = swing(&mut s, attacker, 0);
        place(&mut s, victim, weapon, true);
        for id in 0..s.world.actors.len() {
            if id != victim
                && let Some(slot) = s
                    .world
                    .collision
                    .get_mut(s.world.instances[id].rig.joints[0])
            {
                slot.flags |= DISABLED;
            }
        }
        compute(&mut s);
        s.world.random = Random::new(1);
        let mut events = Capture::default();
        assert!(resolve_with(&mut s, victim, &mut events));
        assert_eq!(s.world.actors[victim].actor.health, 30000);
        assert!(events.0.contains(&Event::BlockedStrike));
        let imported = Arc::new(VoiceSet::extract(&s.bank, 4, Dialect::Tenchu2).unwrap());
        for selected in [None, Some(imported)] {
            if player_blocks {
                s.models.weapon_voice = selected.clone();
            } else if let Some(selected) = &selected {
                s.actor_voices.insert(victim, Some(selected.clone()));
            }
            let before = postcard::to_allocvec(&s.world).unwrap();
            let block = request(&mut s, victim, Event::BlockedStrike);
            let bow = request(&mut s, victim, Event::Voice(3));
            assert_eq!(block.combat, Some(CombatSound::Block));
            assert_eq!(bow.combat, None);
            assert_eq!(
                (block.id, block.position, block.volume),
                (bow.id, bow.position, bow.volume)
            );
            assert_eq!(block.source.is_some(), selected.is_some());
            if let Some((bank, id)) = block.source {
                let (original, original_id) = bow.source.unwrap();
                assert!(Arc::ptr_eq(&bank, &original));
                assert_eq!(id, original_id);
            }
            let clash = request(&mut s, victim, Event::Combat(CombatCue::Voice(31)));
            assert_eq!(clash.id, 31);
            assert_eq!(clash.combat, Some(CombatSound::Clash));
            assert!(clash.source.is_none());
            assert_eq!(request(&mut s, victim, Event::Voice(31)).combat, None);
            assert_eq!(request(&mut s, victim, Event::Voice(4)).combat, None);
            assert_eq!(postcard::to_allocvec(&s.world).unwrap(), before);
            let mut original_audio = s.world.audio.clone();
            let mut replaced_audio = s.world.audio.clone();
            for _ in 0..50 {
                let a =
                    original_audio.play(bow.id, 300, 85, s.world.tick, &s.assets.resources.math);
                let b =
                    replaced_audio.play(block.id, 300, 85, s.world.tick, &s.assets.resources.math);
                assert_eq!(a, b);
            }
            assert_eq!(
                postcard::to_allocvec(&original_audio).unwrap(),
                postcard::to_allocvec(&replaced_audio).unwrap()
            );
        }
    }
}

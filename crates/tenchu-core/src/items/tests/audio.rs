use super::*;
use crate::audio::SoundContext;

#[test]
#[ignore = "requires TENCHU_DISC; actual item emissions and the complete disguise expiry lifecycle"]
fn shared_item_recordings_have_distinct_context_and_disguise_expiry_has_no_cast_cue() {
    let mut game = oracle::game(0, 0);
    oracle::flat_ground(&mut game);
    let player = game.player_id;
    with_items(&mut game, |items, ctx, actors| {
        let mut intelligence = crate::ai::Intelligence::default();
        for (processor, kind, context) in [
            (Processor::Smoke, Kind::SmokeBomb, SoundContext::SmokeBomb),
            (Processor::Decoy, Kind::Decoy, SoundContext::Decoy),
        ] {
            items.initialize(
                1,
                behavior(processor, Some(player), 0),
                kind,
                actors.get(player).position,
                ctx,
            );
            items.slots[1].rolling.status = RollingStatus::Settled;
            items.slots[1].count = 1;
            ctx.effects.sounds.clear();
            items
                .process(1, actors, &mut intelligence, player, 0, ctx)
                .unwrap();
            let sound = ctx.effects.sounds.iter().find(|s| s.1 == 0x23).unwrap();
            assert_eq!(sound.2, Some(context));
            items.dispose(1, actors, ctx).unwrap();
        }
        items.initialize(
            1,
            behavior(Processor::Disguise, Some(player), 0),
            Kind::Disguise,
            actors.get(player).position,
            ctx,
        );
        ctx.effects.sounds.clear();
        items
            .process(1, actors, &mut intelligence, player, 0, ctx)
            .unwrap();
        assert!(
            ctx.effects
                .sounds
                .iter()
                .any(|s| s.1 == 0x4c && s.2 == Some(SoundContext::Disguise))
        );
        actors.get_mut(player).motion.count = 0;
        actors.get_mut(player).motion.loops = 1;
        items
            .process(1, actors, &mut intelligence, player, 0, ctx)
            .unwrap();
        items
            .process(1, actors, &mut intelligence, player, 0, ctx)
            .unwrap();
        assert_eq!(actors.get(player).active_item, 11);
        ctx.effects.sounds.clear();
        for _ in 0..600 {
            items
                .process(1, actors, &mut intelligence, player, 0, ctx)
                .unwrap();
        }
        assert_eq!(actors.get(player).active_item, 0);
        assert!(ctx.effects.sounds.is_empty());
    });
}

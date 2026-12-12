use super::*;

#[test]
fn euler_retarget_keeps_rotations_continuous() {
    let mut previous = Vec3::ZERO;
    for angle in (-200..=200).map(|a| a as f32 / 100.) {
        let original = Quat::from_euler(EulerRot::YXZ, angle * 2., angle, -angle);
        let (y, x, z) = original.to_euler(EulerRot::YXZ);
        let result = continuous(Vec3::new(x, y, z), previous);
        let rebuilt = Quat::from_euler(EulerRot::YXZ, result.y, result.x, result.z);
        assert!(original.dot(rebuilt).abs() > 0.99999);
        previous = result;
    }
}

#[test]
#[ignore = "requires TENCHU_WOH_DISC; validates all supported hero motions and authored melee event windows"]
fn wrath_motion_archives() {
    let path = std::env::var_os("TENCHU_WOH_DISC").unwrap();
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    let heroes = motions::load(&disc).unwrap();
    assert_eq!(heroes.len(), 3);
    for hero in &heroes {
        let idle = &hero
            .motions
            .iter()
            .find(|motion| motion.action == 0)
            .unwrap()
            .frames[0];
        let joints = world_transforms(&hero.rig, idle);
        assert!(
            (joints[24].w_axis.y - joints[29].w_axis.y).abs() < 10.,
            "{} idle feet disagree; quaternion handedness",
            NAMES[hero.index]
        );
        let style = convert(hero).unwrap();
        assert_eq!(style.clips.len(), if hero.index == 2 { 13 } else { 15 });
        for (source, clip) in hero.motions.iter().zip(&style.clips) {
            assert!(clip.duration > 0);
            assert_eq!(clip.bones.len(), 15);
            assert_eq!(clip.root.len(), clip.duration as usize + 1);
            assert!(clip.root.iter().all(|key| key.value[1] > 0));
            for keys in &clip.bones {
                assert_eq!(keys.len(), clip.root.len());
                for pair in keys.windows(2) {
                    assert!(
                        pair[0]
                            .value
                            .iter()
                            .zip(pair[1].value)
                            .all(|(&a, b)| (i32::from(a) - i32::from(b)).abs() <= 2048)
                    );
                }
            }
            eprintln!(
                "{} action {:02x}: {} host ticks, hit {:?}",
                NAMES[hero.index], source.action, clip.duration, source.hit
            );
        }
        let hit = hero
            .motions
            .iter()
            .find(|m| m.action == 0x74)
            .unwrap()
            .hit
            .unwrap();
        assert_eq!(
            (hit.start, hit.end, hit.power),
            [(7, 8, 7), (6, 8, 5), (7, 10, 7)][hero.index]
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU_WOH_DISC; imported combos hit guards on both host heroes, preserve rules and survive checkpoints"]
fn wrath_combos_hit_t1_guards() {
    use tenchu_core::{ids::ATTR_WEAPON_DRAWN, input::SQUARE};
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&assets).unwrap();
    assert_eq!(library.extra_movesets.len(), 3);
    for hero in 0..2 {
        for (index, body) in library.extra_movesets.iter().enumerate() {
            let mut game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            for _ in 0..30 {
                game.step(0).unwrap();
            }
            let source = body.imported_moveset.as_ref().unwrap();
            assert!(source.clips.iter().all(|c| {
                !game
                    .mission
                    .clips
                    .iter()
                    .any(|existing| existing.id == c.id)
            }));
            game.set_imported_player_moveset(source, Default::default())
                .unwrap();
            let position = game.player().position;
            let yaw = game.player().rotation[1];
            let forward = game
                .math
                .velocity(yaw, if index == 2 { 650 } else { 1000 }, 0);
            let definition = game
                .mission
                .characters
                .iter()
                .position(|c| c.kind == 0x10)
                .unwrap();
            let target = game
                .place_actor(
                    tenchu_assets::stage::imports::Actor {
                        definition,
                        model: 0x10,
                    },
                    Default::default(),
                    position.wrapping_add(forward.map(i32::from).into()),
                    yaw.wrapping_add(2048),
                    true,
                )
                .unwrap();
            let enemy = game.roster.get_mut(target);
            enemy.attribute |= ATTR_WEAPON_DRAWN;
            enemy.health = 30000;
            enemy.max_health = 30000;
            game.roster.get_mut(game.player_id).invulnerable = true;
            let mut actions = std::collections::BTreeSet::new();
            game.step(SQUARE).unwrap();
            for tick in 0..120 {
                actions.insert(game.player().motion.action);
                game.step(if tick % 2 == 0 { SQUARE } else { 0 }).unwrap();
            }
            assert!(
                actions.contains(&MOT_ATTACK_SLASH2),
                "{} on {hero}: {actions:?}",
                body.id
            );
            if index < 2 {
                assert!(
                    actions.contains(&MOT_ATTACK_SLASH3),
                    "{} on {hero}: {actions:?}",
                    body.id
                );
            }
            assert!(
                game.roster.get(target).health < 30000,
                "{} on {hero} missed",
                body.id
            );
            assert_eq!(game.player().kind, hero);
            let mut restored: tenchu_core::game::Game =
                postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
            for _ in 0..30 {
                game.step(0).unwrap();
                restored.step(0).unwrap();
            }
            assert_eq!(
                postcard::to_allocvec(&game).unwrap(),
                postcard::to_allocvec(&restored).unwrap()
            );
            game.set_player_moveset(None, &[], Default::default())
                .unwrap();
            for &part in &game.player().parts[1..] {
                assert!(game.scene.models[part].conflict.is_none());
            }
        }
    }
}

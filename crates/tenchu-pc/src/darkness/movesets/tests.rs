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
#[ignore = "requires TENCHU_RFD_DISC or TENCHU_WOH_DISC; validates all supported hero motions and authored melee event windows"]
fn darkness_motion_archives() {
    let path = crate::darkness::path().unwrap();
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
        let style = convert(hero, crate::darkness::Edition::of(&disc)).unwrap();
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
#[ignore = "requires TENCHU_DISC and a resource disc; imported combos hit guards on both host heroes, preserve rules and survive checkpoints"]
fn darkness_combos_hit_t1_guards() {
    use tenchu_core::{ids::ATTR_WEAPON_DRAWN, input::SQUARE};
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&assets).unwrap();
    let styles = library
        .extra_movesets
        .iter()
        .filter(|b| b.id.starts_with("rfd:") || b.id.starts_with("woh:"))
        .collect::<Vec<_>>();
    assert!(matches!(styles.len(), 3 | 4 | 7));
    for hero in 0..2 {
        for body in &styles {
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
            let mut walking: tenchu_core::game::Game =
                postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
            let stride = source
                .clips
                .iter()
                .find(|c| c.id == source.character.kind + 2)
                .unwrap();
            for _ in 0..(stride.duration + 6).max(30) {
                walking.step(tenchu_core::input::UP).unwrap();
            }
            let motion = &walking.player().motion;
            let stride = &walking.mission.clips[motion.clip.unwrap()];
            assert_eq!(stride.id, source.character.kind + 2);
            assert!(motion.loops >= 1);
            assert_ne!(walking.player().position, game.player().position);
            let position = game.player().position;
            let yaw = game.player().rotation[1];
            let forward = game.math.velocity(
                yaw,
                if source.character.weapon == kind::FIST {
                    650
                } else {
                    1000
                },
                0,
            );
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
            if !body.id.ends_with(":tesshu") {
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

#[test]
#[ignore = "requires TENCHU_RFD_DISC or TENCHU_WOH_DISC; checks foot travel through the compressed 15-joint rig, including the loop seam"]
fn darkness_foot_travel() {
    let path = crate::darkness::path().unwrap();
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    for hero in motions::load(&disc).unwrap() {
        let rest = hero
            .rig
            .inverse_bind
            .map(|m| Mat4::from_cols_array(&m).inverse().w_axis.truncate() * SCALE);
        for motion in hero
            .motions
            .iter()
            .filter(|m| matches!(m.action, 2 | 6 | 8))
        {
            let clip = retarget(&hero, motion).unwrap();
            let speed = f32::from(clip.forward_speed);
            let mut feet = Vec::new();
            for (time, root) in clip.root.iter().enumerate() {
                let rotation = |i: usize| {
                    let [x, y, z] = clip.bones[i][time]
                        .value
                        .map(|n| f32::from(n) * std::f32::consts::TAU / 4096.);
                    Quat::from_euler(EulerRot::YXZ, y, x, z)
                };
                feet.push([7, 10].map(|hip| {
                    let mut z = f32::from(root.value[2]);
                    let mut orientation = rotation(0);
                    for i in hip..hip + 3 {
                        let parent = PARENTS[i].unwrap();
                        z += (orientation * (rest[ANCHORS[i]] - rest[ANCHORS[parent]])).z;
                        orientation *= rotation(i);
                    }
                    let ankle = ANCHORS[hip + 2];
                    z + (orientation * (rest[ankle + 1] - rest[ankle])).z * 0.5
                }));
            }
            let mut error = 0.;
            for (i, foot) in feet.iter().enumerate() {
                let next = feet[(i + 1) % feet.len()];
                let drift = [0, 1].map(|j| (next[j] - foot[j] - speed).abs());
                error += drift[0].min(drift[1]);
            }
            error /= feet.len() as f32 * speed.abs();
            eprintln!(
                "{} action {}: {} ticks, support drift {:.2}%",
                NAMES[hero.index],
                motion.action,
                feet.len(),
                error * 100.
            );
            let limit = if motion.action == 6 { 0.12 } else { 0.05 };
            assert!(error < limit, "excessive longitudinal foot drift: {error}");
        }
    }
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn tatsumaru_tracks_and_bs01_hit_windows() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU_RFD_DISC").unwrap().as_ref()).unwrap();
    let styles = load(&disc).unwrap();
    let boss = styles.iter().find(|s| s.index == 3).unwrap();
    assert_eq!(for_body("pack:rfd/bs01"), Some("rfd:tatsumaru"));
    let hits = boss
        .hits
        .iter()
        .filter(|(id, _)| *id < 0xf0)
        .map(|(id, h)| (*id, h.start, h.end, h.power, h.combo))
        .collect::<Vec<_>>();
    assert_eq!(
        hits,
        vec![
            (0x74, 5, 7, 5, Some([7, 11])),
            (0x75, 5, 15, 6, Some([8, 17])),
            (0x76, 10, 13, 10, None),
            (0x77, 12, 15, 13, None),
        ]
    );
    assert!(
        boss.clips
            .iter()
            .all(|c| c.duration > 0 && c.bones.len() == 15)
    );
}

#[test]
#[ignore = "needs connected Gaisen, Kurenai and Taizen discs"]
fn connected_combat_styles_do_not_alias_and_can_attack() -> Result<()> {
    use tenchu_core::input::SQUARE;
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref())?;
    let library = Library::load(&assets)?;
    for key in ["pack:kurenai/0", "pack:kurenai/9", "pack:taizen/32"] {
        assert!(library.style(key).is_some(), "missing style for {key}");
    }
    if library.style("rfd:rikimaru").is_some() {
        for actor in tenchu_assets::darkness::arena::FIGHTERS {
            if matches!(actor.id, 0..=2 | 23 | 24) {
                continue;
            }
            assert!(
                library.style(actor.name).is_some(),
                "Missing arena fighter {}",
                actor.name
            );
        }
    }
    let mut clips = std::collections::BTreeMap::new();
    let mut initial = crate::session::Options::default().load(&assets)?;
    initial.events = Default::default();
    for _ in 0..30 {
        initial.step(0)?;
    }
    let snapshot = postcard::to_allocvec(&initial).unwrap();
    for body in &library.extra_movesets {
        let source = body.imported_moveset.as_ref().unwrap();
        for clip in &source.clips {
            assert!(
                clips.insert(clip.id, &body.id).is_none(),
                "duplicate {} for {}",
                clip.id,
                body.id
            );
        }
        let mut game: tenchu_core::game::Game = postcard::from_bytes(&snapshot).unwrap();
        game.set_imported_player_moveset(source, Default::default())
            .map_err(|e| format!("{}: {e}", body.id))?;
        game.step(SQUARE)?;
        let opening = game.mission.clips[game.player().motion.clip.unwrap()].id;
        assert!(
            source
                .attacks
                .iter()
                .any(|(atk, _)| atk.clip == opening && atk.power > 0),
            "{} {opening:#x}",
            body.id
        );
        for _ in 0..80 {
            game.step(0)?;
        }
    }
    Ok(())
}

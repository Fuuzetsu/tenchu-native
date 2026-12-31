pub(crate) mod fatal_shadows;
pub(crate) mod models;
pub mod save;

use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    kurenai::{
        character::{Motion, SELECTORS},
        motion::SLOTS,
        player::Hero,
    },
};
use tenchu_kurenai::{Assets, ground::Ground};

#[derive(Default, Debug)]
struct ArchiveCounts {
    rigs: usize,
    clips: usize,
    sequences: usize,
    commands: usize,
    definitions: usize,
    actor_motions: usize,
    unresolved: Vec<(u16, usize, Motion)>,
}

fn check_archive(assets: &Assets<impl ReadAt>) -> Result<ArchiveCounts> {
    let mut counts = ArchiveCounts::default();
    let mut models = [false; SLOTS as usize];
    let mut lengths = [0; SLOTS as usize];
    for slot in 0..SLOTS {
        let rigs = assets
            .rigs(slot)
            .map_err(|error| format!("Character model {slot}: {error}"))?
            .iter()
            .flatten()
            .count();
        models[slot as usize] = rigs != 0;
        counts.rigs += rigs;
        if let Some(bank) = assets
            .motions(slot)
            .map_err(|error| format!("Motion bank {slot}: {error}"))?
        {
            lengths[slot as usize] = bank.clips.len();
            counts.clips += bank.clips.len();
            for sequence in bank.clips.iter().filter_map(|clip| clip.sequence.as_ref()) {
                counts.sequences += 1;
                counts.commands += sequence.commands.len();
            }
        }
    }
    let has_model = |id: u16| models.get(id as usize).copied().unwrap_or(false);
    let has_clip = |motion: Motion| {
        motion.id >= 2
            && lengths
                .get(motion.resource as usize)
                .is_some_and(|&n| usize::from(motion.id) - 2 < n)
    };
    for hero in [Hero::Rin, Hero::Ayame] {
        for &motion in assets.player(hero)?.all_motions() {
            if !has_clip(motion) || !has_model(motion.sole) {
                return Err(format!("Invalid {hero:?} motion {motion:?}"));
            }
        }
    }
    for selector in 0..SELECTORS {
        let actor = assets.character(selector)?;
        if actor.id != selector {
            continue;
        }
        counts.definitions += 1;
        if !has_model(actor.model) {
            return Err(format!(
                "Missing model {} for Kurenai character {selector}",
                actor.model
            ));
        }
        if selector < 2 {
            continue;
        }
        for (index, &entry) in actor.motions.iter().enumerate() {
            let Some(motion) = entry else {
                continue;
            };
            counts.actor_motions += 1;
            if !has_model(motion.sole) {
                return Err(format!(
                    "Missing Kurenai sole model {} for character {selector}",
                    motion.sole
                ));
            }
            if !has_clip(motion) {
                counts.unresolved.push((selector, index, motion));
            }
        }
    }
    Ok(counts)
}

#[derive(Default)]
struct StoryCounts {
    scenes: usize,
    branches: usize,
    cuts: usize,
    frames: usize,
    lines: usize,
    animations: usize,
    samples: usize,
    system: usize,
    characters: usize,
}

fn check_scenes(assets: &Assets<impl ReadAt>) -> Result<StoryCounts> {
    let mut counts = StoryCounts::default();
    for episode in 0..18 {
        let program = assets.cutscenes(episode)?;
        for scene in program.scenes {
            counts.scenes += 1;
            counts.branches += usize::from(scene.branching);
            counts.lines += scene.captions.len();
            counts.cuts += scene.cuts.len();
            for (i, cut) in scene.cuts.iter().enumerate() {
                if scene.track(i, 0)?.is_empty() {
                    return Err(format!(
                        "Missing Kurenai system track for episode {episode} scene {} cut {i}",
                        scene.definition.id
                    ));
                }
                counts.frames += cut.duration as usize;
                counts.system += cut.tracks[0].len();
                counts.characters += cut.tracks[1..].iter().map(Vec::len).sum::<usize>();
                for command in cut.tracks.iter().flatten() {
                    use tenchu_assets::kurenai::cutscene::Payload;
                    match &command.payload {
                        Payload::Motion { .. } => counts.animations += 1,
                        Payload::Camera(samples) => counts.samples += samples.len(),
                        Payload::Words(_) => (),
                    }
                }
            }
        }
    }
    Ok(counts)
}

pub fn audit(disc: Disc<impl ReadAt>) -> Result<()> {
    let assets = Assets::open(disc)?;
    println!("Tenchu Kurenai SLPS-25384 (Japan) — verified executable");
    let input = assets.input_tables()?;
    let jumps = assets.jumps()?;
    println!(
        "{} pad codes, {} command rules, {} jumps",
        input.cheats.len(),
        input.commands.iter().map(Vec::len).sum::<usize>(),
        jumps.len()
    );
    let story = check_scenes(&assets)?;
    println!(
        "{} story scenes, {} branching, {} cuts, {} frames, {} subtitle lines",
        story.scenes, story.branches, story.cuts, story.frames, story.lines
    );
    println!(
        "{} system commands, {} actor commands, {} embedded animations, {} camera samples",
        story.system, story.characters, story.animations, story.samples
    );
    let archive = check_archive(&assets)?;
    println!(
        "Character slots contain {} rigs, {} motion entries, {} sequences, {} timed commands",
        archive.rigs, archive.clips, archive.sequences, archive.commands
    );
    println!(
        "{} character definitions, {} non-player motion references",
        archive.definitions, archive.actor_motions
    );
    for (id, index, motion) in &archive.unresolved {
        println!(
            "Character {id} motion {index} refers to unavailable clip {} in bank {}",
            motion.id, motion.resource
        );
    }
    for hero in [Hero::Rin, Hero::Ayame] {
        let data = assets.player(hero)?;
        println!(
            "{hero:?}  model {}, weapon {}, {} motions",
            data.model,
            data.weapon,
            data.motions.iter().flatten().count()
        );
    }
    for episode in (0..=17).chain(19..=39) {
        let stage = assets
            .stage(episode)
            .map_err(|error| format!("Episode {episode}: {error}"))?;
        let start = stage.start.position;
        let height = Ground::new(&stage).height(start.into());
        let mut actors = [(0, 0); 3];
        for (pattern, counts) in actors.iter_mut().enumerate() {
            let layout = assets.enemy_layout(episode, pattern as u8)?;
            *counts = (layout.initial, layout.placements.len());
        }
        let events: Vec<_> = stage.events.iter().map(|grid| grid.raw(start)).collect();
        println!(
            "Episode {episode:02}  {}  {} initial blocks, {} ground banks, {} collision groups, start {start:?}, floor {}, events {events:?}, enemy tasks and placement rows {actors:?}",
            stage.background,
            stage.initial.len(),
            stage.ground.len(),
            stage.groups.len(),
            height.y
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use tenchu_kurenai::ground::{Diagonal, Trace};

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_gallery_scene_chain() -> Result<()> {
        use tenchu_kurenai::{
            audio::{Event, Music},
            save::Save,
            world::Playhouse,
        };
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        for i in 0..42 {
            let entry = assets.playhouse(i)?;
            assert!(entry.episode < 18);
            assert_eq!(entry.next.is_some(), i == 13);
        }
        assert!(assets.playhouse(42).is_err());
        let mut p = Playhouse::load(&assets, &Save::default(), 13, 0, Default::default())?;
        let mut scenes = Vec::new();
        let mut audio = Vec::new();
        let mut loading = 0;
        let art = assets.messages(7)?;
        for _ in 0..15000 {
            if p.tick(&assets, &Default::default(), &mut || 7)? {
                assert_eq!(scenes, [(7, 2), (7, 6)]);
                // The fade and first five models hold cut 48. Installing
                // the sixth model releases the wait for the next tick.
                assert_eq!(loading, 6);
                // Opcode 0x72 keeps the first voice bank for the next scene.
                assert_eq!(
                    audio,
                    [
                        Event::Cutscene {
                            block: 7,
                            number: 3
                        },
                        Event::Music(Music::Once(40)),
                        Event::Music(Music::Once(44)),
                    ]
                );
                assert_eq!(p.world.mission.stage_ticks, 0);
                return Ok(());
            }
            let w = &p.world;
            audio.extend(
                w.mission
                    .game
                    .requests
                    .iter()
                    .copied()
                    .map(Event::from)
                    .filter(|event| {
                        matches!(event, Event::Cutscene { .. } | Event::Music(Music::Once(_)))
                    }),
            );
            let s = &w.story.as_ref().unwrap().director;
            let scene = (w.stage.episode, s.scene);
            if w.mission.game.stage_read_status == 4 {
                assert_eq!((s.playback.cut, s.playback.frame), (48, 0));
                assert_eq!(w.mission.game.stage_events & 0x80, 0);
                let board = tenchu_kurenai::messages::prompts(w, &art)
                    .iter()
                    .any(|q| q.page == tenchu_assets::kurenai::ui::SOLID);
                assert_eq!(board, loading != 0);
                loading += 1;
            }
            if s.scene == 2 && (s.playback.cut, s.playback.frame) == (48, 1) {
                assert_eq!(w.streaming.resident.block(6), Some(7));
                assert_eq!(w.streaming.resident.block(4), Some(8));
                assert_eq!(w.streaming.resident.file(16), Some(6));
            }
            if w.mission.game.fade.models_hidden() {
                assert_eq!(w.background_mask([0.; 3]), 0);
                continue;
            }
            if !w.mission.game.hidden && scenes.last() != Some(&scene) {
                assert!(
                    w.streaming
                        .layout
                        .visible_models(&w.streaming.resident, w.background_mask([0.; 3]))
                        .next()
                        .is_some()
                );
                scenes.push(scene);
            }
        }
        panic!("Kurenai gallery chain did not finish");
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_cutscenes() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let c = check_scenes(&assets).unwrap();
        assert_eq!(
            (c.scenes, c.branches, c.cuts, c.frames, c.lines),
            (66, 2, 963, 292126, 1119)
        );
        assert_eq!(
            (c.animations, c.samples, c.system, c.characters),
            (1770, 144025, 4079, 8551)
        );
        for ep in [16, 17] {
            let program = assets.cutscenes(ep).unwrap();
            let track = program.scenes[3].track(0, 9).unwrap();
            let overlap = track
                .iter()
                .filter(|c| c.frame == 202)
                .map(|c| c.opcode())
                .collect::<Vec<_>>();
            assert_eq!(overlap, [0x12, 0x56]);
        }
        let program = assets.cutscenes(7).unwrap();
        let scene = &program.scenes[2];
        assert!(scene.branching);
        assert_eq!(
            (scene.definition.next, scene.skip_cut, scene.ends),
            (6, 49, [48, 48])
        );
        assert!(scene.track(49, 15).is_ok());
        assert!(scene.track(50, 0).is_err());
        assert!(scene.track(0, 16).is_err());
        let program = assets.cutscenes(14).unwrap();
        assert!(program.scenes[3..].iter().all(|s| s.captions.is_empty()));
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_effects() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let effects = assets.effects().unwrap();
        assert_eq!(effects.len(), 355);
        assert_eq!(effects.iter().map(|e| e.count).sum::<usize>(), 2982);
        assert_eq!(effects.iter().filter(|e| e.rotating).count(), 136);
        let flame = &effects[174];
        assert_eq!(
            (flame.count, flame.duration, flame.material_duration),
            (6, [70, 70], 16)
        );
        assert_eq!(
            (flame.texture.uv, flame.texture.extent),
            ([0, 96], [32, 32])
        );
        assert_eq!(effects[270].duration, [80, 80]);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_stages() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let mut maps = std::collections::BTreeSet::new();
        for episode in 0..=39 {
            let result = assets.stage(episode);
            if episode == 18 {
                assert!(matches!(result,Err(message) if message.contains("No stage")));
                continue;
            }
            let stage = result.unwrap();
            assert!(!stage.initial.is_empty());
            let plan = assets.streaming(&stage).unwrap();
            match episode {
                0 => {
                    assert_eq!(plan.dynamic.len(), 8);
                    assert_eq!(plan.completion[5], [3, 5]);
                    assert_eq!(plan.routes[1].warp.position, [5718., -1802., -11320.]);
                }
                3 | 7 | 11 | 15 => assert_eq!(plan.completion, [[0, 0]]),
                8 => {
                    assert_eq!(plan.stage03_gate.len(), 1);
                    assert_eq!(plan.routes.len(), 10);
                    assert_eq!(plan.dynamic.len(), 14);
                }
                17 => {
                    assert_eq!(plan.routes.len(), 15);
                    let route = &plan.routes[14];
                    assert_eq!((route.minimum_height, route.directions), (-610., 4));
                }
                21..=31 => assert!(plan.dynamic.is_empty()),
                32 => {
                    assert_eq!(plan.routes.len(), 8);
                    assert_eq!(plan.routes[6].blocks[0].bank, 2);
                }
                _ => (),
            }
            assert_eq!(stage.groups.is_empty(), episode == 19);
            let ground = Ground::new(&stage);
            let start = Vec3::from(stage.start.position);
            let height = ground.height(start);
            let altitude = ground.player_altitude(start);
            assert_eq!(altitude.height.attribute.is_some(), episode != 19);
            if episode == 19 {
                assert_eq!(height.attribute, None);
            } else if episode == 32 {
                assert_eq!(start, Vec3::ZERO);
                assert_eq!(height.attribute, Some(0));
            } else {
                assert!(
                    (height.y - start.y).abs() <= 25.0,
                    "episode {episode}: {height:?}"
                );
                let Trace::Hit { position, normal } = ground.trace(
                    start - Vec3::Y * 50.0,
                    start + Vec3::Y * 50.0,
                    Diagonal::Adaptive,
                ) else {
                    panic!("No ground hit at start of episode {episode}");
                };
                assert!((position.y - height.y).abs() < 1.0 && normal.y < 0.0);
            }
            if episode == 0 {
                assert_eq!(stage.start.position, [2730.0, -1509.0, -7698.0]);
                assert_eq!(height.y, -1508.0);
                assert_eq!(altitude.height.y, -1508.0);
                assert_eq!(
                    tenchu_kurenai::collision::player_hit_point(&stage, start, 30.0),
                    Some(-1.0)
                );
                assert_eq!(height.attribute, Some(1));
            }
            if episode == 16 {
                assert_eq!(height.attribute, Some(5));
                assert_eq!(stage.events[1].raw(start.into()), 70);
                assert_eq!(stage.ground.len(), 3);
            }
            if matches!(episode, 5 | 11 | 15) {
                let degenerates = stage
                    .groups
                    .iter()
                    .flat_map(|g| &g.faces)
                    .filter(|face| face.normal_squared.is_nan())
                    .count();
                assert_eq!(
                    degenerates,
                    match episode {
                        5 => 2,
                        11 => 10,
                        _ => 16,
                    }
                );
            }
            maps.insert(stage.background);
        }
        assert_eq!(maps.len(), 17);
        assert_eq!(assets.start(99).unwrap(), assets.start(19).unwrap());
    }
    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_patrols() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let mut totals = [0; 4];
        let mut active = [0; 3];
        for episode in (0..=17).chain(20..=39) {
            for pattern in 0..if episode < 18 { 3 } else { 1 } {
                let layout = assets.enemy_layout(episode, pattern).unwrap();
                totals[0] += 1;
                totals[1] += layout.placements.len();
                assert!(layout.initial <= layout.placements.len());
                for p in &layout.placements {
                    totals[2] += p.routes.len();
                    totals[3] += p.routes.iter().map(|r| r.declared).sum::<usize>();
                    for (level, count) in active.iter_mut().enumerate() {
                        *count += usize::from(p.enabled(level as u8));
                    }
                }
            }
        }
        assert_eq!(totals, [74, 1087, 876, 12918]);
        assert_eq!(active, [941, 996, 1067]);
        let start = assets.enemy_layout(0, 0).unwrap();
        assert_eq!(start.initial, 14);
        let guard = &start.placements[1];
        assert_eq!(
            (guard.selector, guard.guard_mode, guard.flags()),
            (24, 26, 0x140007)
        );
        assert_eq!(guard.position, [2590., -1499., -8710., 1.]);
        let route = &guard.routes[0].commands;
        assert_eq!(route.len(), 13);
        assert_eq!(
            (route[0].code, route[0].x, route[0].z, route[0].frames),
            (5, 183, -877, 60)
        );
        assert_eq!((route[12].code, route[12].flags), (38, 2));
        for (episode, count, rows) in [
            (19, 1, 0),
            (20, 1, 29),
            (32, 0, 10),
            (33, 0, 16),
            (34, 2, 26),
        ] {
            let layout = assets.enemy_layout(episode, 0).unwrap();
            assert_eq!((layout.initial, layout.placements.len()), (count, rows));
        }
        assert!(assets.enemy_layout(1, 3).is_err());
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_character_selectors() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        // The selector on the disc labels model 0 凛 and model 5 彩女.
        for (hero, id, model, weapon) in [(Hero::Rin, 0, 0, 1), (Hero::Ayame, 1, 5, 2)] {
            let definition = assets.player(hero).unwrap();
            assert_eq!(
                (definition.id, definition.model, definition.weapon),
                (id, model, weapon)
            );
        }
        for id in 0..SELECTORS {
            let d = assets.character(id).unwrap();
            assert_eq!(d.id, if matches!(id,42..=48|50..=54) { 15 } else { id });
            assert_eq!(d.motions.len(), if id < 2 { 263 } else { 264 });
            assert_eq!(d.weights.is_some(), id >= 2);
            assert_eq!(d.attack_actions.is_some(), id >= 2);
        }
        assert!(assets.character(58).is_err());
        let bs00 = assets.character(2).unwrap();
        assert_eq!(
            (bs00.model, bs00.weapon, bs00.life, bs00.kill_range),
            (10, 15, 150., 340.)
        );
        assert_eq!(bs00.ranges, [150., 360., 500.]);
        assert_eq!(assets.guard_weights(1).unwrap(), bs00.weights);
        assert_eq!(
            assets.guard_weights(12).unwrap(),
            assets.character(11).unwrap().weights
        );
        assert_eq!(assets.guard_weights(0).unwrap(), None);
        assert!(assets.guard_weights(53).is_err());
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_motion_banks() {
        use tenchu_assets::kurenai::sequence::Event;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let counts = check_archive(&assets).unwrap();
        assert_eq!(
            (counts.rigs, counts.clips, counts.sequences, counts.commands),
            (129, 1841, 1808, 9289)
        );
        assert_eq!((counts.definitions, counts.actor_motions), (46, 8028));
        let missing = counts
            .unresolved
            .iter()
            .map(|(id, index, m)| (*id, *index, m.resource, m.id))
            .collect::<Vec<_>>();
        assert_eq!(
            missing,
            [
                (5, 148, 23, 24),
                (5, 149, 23, 24),
                (11, 131, 71, 54),
                (13, 131, 71, 54),
                (14, 131, 71, 54)
            ]
        );
        for (hero, end, footstep, root) in [
            (Hero::Rin, 30, 9, [0, -2898, -126, 32]),
            (Hero::Ayame, 26, 3, [-59, -2992, -65, 32]),
        ] {
            let definition = assets.player(hero).unwrap();
            let rig = assets.rigs(definition.model).unwrap()[0].take().unwrap();
            assert_eq!(rig.parents[2], Some(23));
            let run = definition.motions[1].unwrap();
            let bank = assets.motions(run.resource).unwrap().unwrap();
            let clip = bank.clip(run.id).unwrap();
            assert_eq!(clip.end, end);
            assert_eq!(clip.frames[0][2], root);
            let mut model = tenchu_kurenai::motion::Model::new(&rig);
            model.select(clip, Vec3::ZERO, Vec3::ZERO, 0);
            let mut flags = 0;
            let mut feet = Vec::new();
            for tick in 0..2 * end {
                for command in model.commands(clip, &mut flags) {
                    if let Event::Foot { bone, .. } = command.event {
                        feet.push((tick, bone));
                    }
                }
                let complete = model.tick(clip, false);
                if complete {
                    flags |= 4;
                }
                assert_eq!(complete, (tick + 1) % end == 0);
                model.finish_pose(true);
                assert!(model.bone_position(2).is_finite() && model.bone_position(3).is_finite());
            }
            let second = if hero == Hero::Rin { 22 } else { 15 };
            let first = footstep as u16;
            assert_eq!(
                feet,
                [(first, 3), (second, 2), (first + end, 3), (second + end, 2)]
            );
            let events = &clip.sequence.as_ref().unwrap().commands;
            let step = events
                .iter()
                .find(|cmd| matches!(cmd.event, Event::Foot { .. }))
                .unwrap();
            assert_eq!(
                (step.frame, step.event),
                (footstep, Event::Foot { kind: 1, bone: 3 })
            );
        }
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_poses() {
        use tenchu_kurenai::motion::Model;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        // Motion-only banks share the character hierarchy. Exercise their
        // key streams on the first rig without assuming a costume or actor.
        let base = assets.rigs(0).unwrap()[0].take().unwrap();
        let mut ticks = 0;
        for slot in 0..SLOTS {
            let Some(bank) = assets.motions(slot).unwrap() else {
                continue;
            };
            let rigs = assets.rigs(slot).unwrap();
            let rig = rigs.iter().flatten().next().unwrap_or(&base);
            for (i, clip) in bank.clips.iter().enumerate() {
                let mut model = Model::new(rig);
                model.select(clip, Vec3::ZERO, Vec3::ZERO, 0);
                let duration = clip.end.max(1);
                for tick in 0..duration {
                    assert_eq!(model.tick(clip, false), tick + 1 == duration);
                    assert!(
                        (0..29).all(|j| model.bone(j).is_finite()),
                        "slot {slot}, motion {}, tick {tick}",
                        i + 2
                    );
                    ticks += 1;
                }
            }
        }
        assert_eq!(ticks, 170151);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_standing() {
        use tenchu_kurenai::character::Character;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        for episode in (0..=17).chain(20..=39) {
            let stage = assets.stage(episode).unwrap();
            let hero = Hero::for_episode(episode).unwrap_or(Hero::Rin);
            let definition = assets.player(hero).unwrap();
            let mut player = Character::player(stage.start, &definition);
            player.move_on_ground(&stage);
            assert_eq!(player.action, 1, "episode {episode}");
            assert_eq!(player.action_flags & 1, 0);
            assert!(player.background_hit.line.is_none());
            if episode == 11 {
                assert_eq!(player.contact_position.y, -250.0);
                assert_eq!(player.position.y, -264.2);
                for y in [-253.40001, -250.0] {
                    player.previous_stage_position = player.stage_position;
                    player.move_on_ground(&stage);
                    assert!((player.position.y - y).abs() < 0.0001);
                }
            }
            assert_eq!(player.position, player.contact_position);
            if episode == 16 {
                assert_eq!(player.ground_type, 5);
            }
        }
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_wall() {
        use tenchu_kurenai::collision::{Query, Search};
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let groups = assets.collision(0).unwrap();
        assert_eq!(groups.len(), 306);
        assert_eq!(groups.iter().map(|g| g.faces.len()).sum::<usize>(), 3461);
        let query = Query {
            mask: 0x40000,
            exclude: 0,
            player: true,
        };
        let start = Vec3::new(520.0, -2090.0, -9775.0);
        let hit = query.search(
            &groups,
            start,
            Vec3::Z * 5.0,
            Search::Nearest { radius: 10.0 },
        );
        let contact = hit.line.unwrap();
        assert_eq!(hit.near, Some(contact));
        assert_eq!((contact.group, contact.face), (0, 0));
        assert_eq!(contact.distance, 3.2919922);
        assert_eq!(contact.position.z, -9772.708);
        assert!((contact.normal(&groups) + Vec3::Z).length() < 1e-6);
        assert_eq!(contact.surface(&groups).flags, 0x740030);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_controls() {
        use tenchu_kurenai::input::{
            CommandHistory, Context, DOWN, Pad, Pads, PlayerInput, SQUARE, START, UP,
        };
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let tables = assets.input_tables().unwrap();
        for hero in [Hero::Rin, Hero::Ayame] {
            let definition = assets.player(hero).unwrap();
            assert!(definition.actions[0x35]);
            let run = definition.motions[1].unwrap();
            assert_eq!(
                (run.id, run.resource),
                match hero {
                    Hero::Rin => (61, 70),
                    Hero::Ayame => (2, 65),
                }
            );
            assert!(definition.motions[2].is_none());
            assert!(definition.run > definition.walk);
            assert_eq!(definition.life, 100.0);
        }
        let jumps = assets.jumps().unwrap();
        assert_eq!(jumps[1].horizontal_speed, 6.0);
        assert_eq!(jumps[6].flight, jumps[2].flight);

        let mut pads = Pads::default();
        let mut player = PlayerInput::default();
        let mut history = CommandHistory::default();
        let mut sample = |y, buttons| {
            let pad = Pad {
                left: [127, y],
                buttons,
                ..Pad::default()
            };
            pads.read([Some(pad), None], Some(Context::Gameplay), &tables);
            let port = &pads.ports[0];
            player.update(port, Default::default(), Default::default());
            history.recognize(&tables, &player, port.angle, 0.0, 0.0, false)
        };
        for _ in 0..58 {
            sample(127, 0);
        }
        sample(0, 0);
        sample(127, 0);
        // The second direction lands on the history wrap. Recognition looks
        // back from the next tick while Square is still buffered.
        assert_eq!(sample(0, SQUARE), 0);
        assert_eq!(sample(0, 0), 4);
        let mut pads = Pads::default();
        let mut code = 0;
        for buttons in [SQUARE, SQUARE, DOWN, DOWN, UP, UP] {
            let first = Some(Pad::default());
            pads.read([first, first], Some(Context::Paused), &tables);
            code = pads.read(
                [
                    first,
                    Some(Pad {
                        buttons,
                        ..Pad::default()
                    }),
                ],
                Some(Context::Paused),
                &tables,
            );
        }
        assert_eq!(code, 0x10);
        assert!(pads.show_score);
        assert_eq!(pads.ports[0].digital.pressed, START);
        assert_eq!(pads.ports[0].digital.buffered, 0);
    }
}

#[cfg(test)]
#[path = "kurenai/player_tests.rs"]
pub(crate) mod player_tests;

#[cfg(test)]
#[path = "kurenai/item_tests.rs"]
mod item_tests;

#[cfg(test)]
#[path = "kurenai/enemy_tests.rs"]
mod enemy_tests;

#[cfg(test)]
#[path = "kurenai/coop_tests.rs"]
pub(crate) mod coop_tests;

#[cfg(test)]
#[path = "kurenai/stealth_tests.rs"]
mod stealth_tests;

#[cfg(test)]
#[path = "kurenai/cutscene_tests.rs"]
mod cutscene_tests;

#[cfg(test)]
#[path = "kurenai/scenery_tests.rs"]
mod scenery_tests;

#[cfg(test)]
#[path = "kurenai/audio_tests.rs"]
mod audio_tests;
#[cfg(test)]
#[path = "kurenai/skin_tests.rs"]
mod skin_tests;

#[cfg(test)]
#[path = "kurenai/movie_tests.rs"]
mod movie_tests;

#[cfg(test)]
#[path = "kurenai/message_tests.rs"]
mod message_tests;

#[cfg(test)]
#[path = "kurenai/tutorial_tests.rs"]
mod tutorial_tests;

#[cfg(test)]
#[path = "kurenai/checkpoint_tests.rs"]
mod checkpoint_tests;

#[cfg(test)]
#[path = "kurenai/animal_tests.rs"]
mod animal_tests;

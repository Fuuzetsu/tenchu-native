#[path = "tutorial_tests/held.rs"]
mod held;
#[path = "tutorial_tests/reset.rs"]
mod reset;
use super::Assets;
use tenchu_assets::kurenai::{player::Hero, tutorial::COMMON};
use tenchu_kurenai::{
    audio::Event,
    combat::{Hit, Opponent},
    game::Request,
    input::{CIRCLE, CROSS, DOWN, Port, SELECT, START},
    items::Rack,
    messages,
    mission::{GameMode, HitEvent, Mission},
    save::Progress,
    world::World,
};

fn step(world: &mut World, buttons: u16) {
    let mut port = Port::default();
    port.digital.pressed = buttons;
    port.menu_repeat = buttons;
    world.tick(&port, Default::default(), &mut || 7).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_areas_and_progress() {
    areas_and_progress(false);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_coop_lessons_and_rewards() {
    areas_and_progress(true);
}

fn areas_and_progress(coop: bool) {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let messages = assets.messages(32).unwrap();
    let tables = assets.tutorial().unwrap();
    let textures = assets.scene_textures(32).unwrap();
    assert_eq!(tables.lessons.map(|l| l.pages), [7, 10, 5, 15, 8, 4, 8, 4]);
    assert_eq!(tables.lessons.map(|l| l.lines), [8, 9, 7, 8, 7, 8, 6, 5]);
    assert_eq!(tables.target, [910., -1290., -3757.]);
    for lesson in tables.lessons {
        for page in 0..=lesson.pages {
            let slot = (lesson.first + page) as i32;
            let tex = textures.iter().find(|t| t.slot == slot).unwrap();
            let width = if page == lesson.pages { 256 } else { 512 };
            assert_eq!(tex.image.size, [width, 256]);
            assert!(tex.image.rgba.chunks_exact(4).any(|p| p[3] > 0));
        }
    }
    let mut mission = Mission::new(32, 1);
    mission.mode = GameMode::Tutorial;
    let mut progress = Progress::default();
    let mut world = World::load(
        &assets,
        Hero::Rin,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    if coop {
        world.enable_coop(&assets, 0).unwrap();
    }
    world.tutorial.as_mut().unwrap().configure(&progress);
    let has_page = |world: &World, page| {
        world
            .tutorial
            .as_ref()
            .unwrap()
            .quads()
            .iter()
            .any(|q| q.page == page)
    };
    for _ in 0..48 {
        step(&mut world, 0);
    }
    assert!(has_page(&world, COMMON + 6));
    assert!(!world.show_hud);
    assert!(!world.tutorial.as_ref().unwrap().apply(&mut progress));
    for (index, lesson) in tables.lessons.into_iter().enumerate() {
        if index > 0 {
            step(&mut world, DOWN);
        }
        assert_eq!(world.tutorial.as_ref().unwrap().lesson(), index);
        step(&mut world, CIRCLE);
        assert!(
            world
                .mission
                .game
                .requests
                .contains(&Request::Audio(Event::Voice(22, 2)))
        );
        for _ in 0..64 {
            step(&mut world, 0);
        }
        assert!(has_page(&world, lesson.first));
        assert!(world.partner.as_ref().is_none_or(|p| !p.visible));
        if index == 0 {
            step(&mut world, CIRCLE);
            assert!(has_page(&world, lesson.first + 1));
            step(&mut world, CROSS);
            assert!(has_page(&world, lesson.first));
        }
        let help = |w: &World, settings: &tenchu_kurenai::save::Settings| {
            tenchu_kurenai::menu::Guide::game(
                w,
                &Default::default(),
                None,
                false,
                false,
                settings.controls(),
                |_| None,
            )
            .unwrap()
        };
        if index == 0 {
            let mut settings = tenchu_kurenai::save::Settings::default();
            assert!(settings.remap(0, 3));
            let guide = help(&world, &settings);
            assert!(guide.objective.unwrap().contains("Square to jump"));
            assert!(guide.controls.contains(&"Cross  Back"));
        }
        if index == 1 && coop {
            step(&mut world, START);
        } else {
            for page in 0..lesson.pages {
                assert!(has_page(&world, lesson.first + page));
                let guide = help(&world, &Default::default());
                assert!(guide.selection.ends_with(&format!(
                    "Page {} of {}",
                    page + 1,
                    lesson.pages
                )));
                assert!(guide.objective.is_some(), "lesson {index} page {page}");
                step(&mut world, CIRCLE);
            }
        }
        let strip = lesson.first + lesson.pages;
        for _ in 0..300 {
            step(&mut world, 0);
            if has_page(&world, strip) {
                break;
            }
        }
        assert!(
            has_page(&world, strip),
            "missing lesson {index} prompt, step {}, read {}, actors {}",
            world.mission.game.judgment,
            world.mission.game.stage_read_status,
            world.roster.active_count()
        );
        let prompts = messages::prompts(&world, &messages);
        if let Some(p) = world.partner.as_ref() {
            assert!(p.visible && p.separate_view(&world.mission));
            let separation = p
                .player
                .actor
                .position
                .distance(world.player.actor.position);
            assert!(
                (90.0..=160.0).contains(&separation),
                "lesson {index} separation {separation}"
            );
            assert_eq!(p.player.actor.abilities, 0);
            assert_eq!(p.player.actor.can_carry, !matches!(index, 3 | 4));
            assert_eq!(
                p.player.actor.inventory.active(),
                world.player.actor.inventory.active()
            );
        }
        if coop && index == 1 {
            let markers = |w: &World, view| {
                messages::prompts_for(w, &messages, view)
                    .into_iter()
                    .filter(|q| q.uv[0] == [350., 244.])
                    .map(|q| q.xy[0])
                    .collect::<Vec<_>>()
            };
            let lead = markers(&world, 0);
            let partner = markers(&world, 1);
            assert_eq!((lead.len(), partner.len()), (2, 2));
            assert_ne!(lead, partner);
            world.partner.as_mut().unwrap().player.actor.action_flags |= 0x40000;
            assert!(markers(&world, 1).is_empty());
            assert_eq!(markers(&world, 0), lead);
            world.partner.as_mut().unwrap().player.actor.action_flags &= !0x40000;
        } else {
            assert_eq!(prompts, world.tutorial.as_ref().unwrap().quads());
        }
        let guide = help(&world, &Default::default());
        assert!(guide.controls.contains(&"Start  Finish lesson"));
        assert_eq!(guide.controls.contains(&"Select  Reset guards"), index == 3);
        assert_eq!(world.mission.game.judgment, index as i16 + 1);
        assert_eq!(world.mission.game.flags & 9, 0);
        assert_eq!(world.mission.game.stage_read_status, 1);
        assert!(world.show_hud);
        assert_eq!(world.roster.active_count(), [0, 0, 0, 6, 2, 0, 0, 2][index]);
        let route = &world.streaming.plan.routes[lesson.area];
        let first = route.blocks[0];
        assert_eq!(
            world.streaming.resident.block(first.bank),
            Some(first.block)
        );
        if index == 0 {
            for _ in 0..256 {
                step(&mut world, 0);
            }
            let lines: Vec<_> = world
                .tutorial
                .as_ref()
                .unwrap()
                .quads()
                .iter()
                .filter(|q| q.page == strip)
                .collect();
            assert_eq!(lines.len(), 2);
            assert_eq!((lines[0].xy[0], lines[1].xy[0]), ([256., 31.], [512., 31.]));
        }
        if index == 2 {
            if let Some(p) = &mut world.partner {
                assert!(p.player.actor.inventory.scatter(10003));
                p.player.actor.life = 27.;
                step(&mut world, 0);
                let p = world.partner.as_ref().unwrap();
                assert_eq!(p.player.actor.life, p.player.actor.maximum_life);
                assert_eq!(p.player.actor.inventory.count(10003), 14);
            }
            assert_eq!(world.player.actor.inventory.count(10003), 15);
            let mut item = Opponent {
                id: 0x4321,
                category: 10003,
                position: tables.target.into(),
                item_flags: 0x80000,
                ..Default::default()
            };
            item.strike.hits[0] = Hit::Sphere {
                center: item.position,
                radius: 2.,
            };
            world.mission.combat.targets.push(item);
            step(&mut world, 0);
            let q = world
                .tutorial
                .as_ref()
                .unwrap()
                .quads()
                .iter()
                .find(|q| q.xy[0] == [216., 44.])
                .unwrap();
            assert_eq!(q.color[0][3], 0);
            world.mission.combat.targets.retain(|b| b.id != item.id);
            held::hit_target(&mut world, tables.target).unwrap();
            let marker = world
                .tutorial
                .as_ref()
                .unwrap()
                .quads()
                .iter()
                .find(|q| q.xy[0] == [216., 44.])
                .unwrap();
            assert_eq!(marker.color[0][3], 128);
        }
        if index == 3 {
            if let Some(p) = world.partner.as_mut() {
                // The exit check precedes the lesson's health refill.
                p.player.actor.life = 0.;
                step(&mut world, START);
                assert!(world.tutorial.as_ref().unwrap().playing());
                assert_eq!(world.mission.game.flags & 1, 0);
                assert!(world.partner.as_ref().unwrap().player.actor.life > 0.);
            }
            step(&mut world, SELECT);
            assert!(
                tenchu_kurenai::menu::Guide::game(
                    &world,
                    &Default::default(),
                    None,
                    false,
                    false,
                    Default::default(),
                    |_| None,
                )
                .is_none()
            );
            assert_ne!(world.mission.game.flags & 1, 0);
            for _ in 0..300 {
                step(&mut world, 0);
                if world.mission.game.flags & 1 == 0 {
                    break;
                }
            }
            assert_eq!(world.mission.game.flags & 1, 0);
            assert_eq!(world.roster.active_count(), 6);
        }
        if index == 4 {
            assert!(!world.player.actor.can_carry);
            world.roster.get_mut(0).unwrap().unit.actor.action_flags |= 0x20;
            step(&mut world, 0);
            assert!(
                world
                    .mission
                    .hit_events
                    .iter()
                    .any(|ev| matches!(ev, HitEvent::PositionSound(62, _)))
            );
            for _ in 0..64 {
                step(&mut world, 0);
                if world
                    .roster
                    .get(0)
                    .is_some_and(|e| e.state.removal_flags == 0)
                {
                    break;
                }
            }
            let replacement = world.roster.get(0).unwrap();
            assert_eq!(
                (replacement.state.placement, replacement.state.removal_flags),
                (6, 0)
            );
        }
        if index == 6 {
            let sensor = |w: &World, u| {
                let visible =
                    |q: &tenchu_assets::kurenai::ui::Quad| q.page == 2 && q.uv[0] == [u, 192.5];
                w.display
                    .hud
                    .quads(&w.mission, &w.player)
                    .iter()
                    .any(visible)
                    && w.partner
                        .as_ref()
                        .is_none_or(|p| p.hud_quads().iter().any(visible))
            };
            step(&mut world, 0);
            assert!(sensor(&world, 0.5));
            world.mission.master.noises[3].kind = 1;
            step(&mut world, 0);
            world.mission.master.noises[3].kind = 0;
            for _ in 0..180 {
                step(&mut world, 0);
                assert!(sensor(&world, 48.5));
            }
            step(&mut world, 0);
            assert!(sensor(&world, 0.5));
        }
        step(&mut world, START);
        for _ in 0..300 {
            step(&mut world, 0);
            if !world.show_hud && has_page(&world, COMMON + 2) {
                break;
            }
        }
        assert!(!world.show_hud, "lesson {index}");
        assert_eq!(world.roster.active_count(), 0);
        assert!(world.player.actor.can_carry);
        if let Some(p) = &world.partner {
            assert!(p.player.actor.can_carry && !p.visible);
        }
        assert!(world.tutorial.as_ref().unwrap().apply(&mut progress));
        assert_eq!(progress.tutorial[index], 1);
    }
    for player in &progress.characters {
        assert_eq!(player.stock[36], 1);
    }
    step(&mut world, CROSS);
    step(&mut world, CROSS);
    step(&mut world, 0);
    assert!(world.tutorial.as_ref().unwrap().finished());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_ayame_repeat_and_cancel() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut mission = Mission::new(32, 1);
    mission.mode = GameMode::Tutorial;
    let mut progress = Progress::default();
    progress.complete_lesson(0);
    let mut world = World::load(
        &assets,
        Hero::Ayame,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    world.tutorial.as_mut().unwrap().configure(&progress);
    let wait = |w: &mut World| {
        for _ in 0..48 {
            step(w, 0);
        }
    };
    wait(&mut world);
    step(&mut world, CIRCLE | CROSS);
    wait(&mut world);
    step(&mut world, CROSS);
    wait(&mut world);
    assert!(!world.show_hud);
    step(&mut world, CIRCLE);
    wait(&mut world);
    step(&mut world, START);
    wait(&mut world);
    assert!(world.show_hud);
    world.player.input.lock_on = true;
    world.player.actor.action_flags2 |= 0x1000000000;
    step(&mut world, START);
    wait(&mut world);
    assert!(!world.player.input.lock_on);
    assert_eq!(world.player.actor.action_flags2 & 0x1000000000, 0);
    step(&mut world, CROSS);
    step(&mut world, 0);
    let tutorial = world.tutorial.as_ref().unwrap();
    assert!(tutorial.finished());
    assert!(!tutorial.apply(&mut progress));
    assert_eq!(progress.tutorial, [1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(progress.characters[0].stock[36], -1);
}

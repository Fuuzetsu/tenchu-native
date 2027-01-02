//! Focused state fixtures, separate from ordinary-play replay comparisons.
//! The optional tests read the two original, uncompressed UMDs in place.
use super::*;
use retail::field;
use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
};
use tenchu_assets::{ReadAt, disc::Disc};

struct Iso(RefCell<File>);
impl ReadAt for Iso {
    fn byte_len(&self) -> u64 {
        self.0.borrow().metadata().unwrap().len()
    }
    fn read_exact_at(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let mut f = self.0.borrow_mut();
        f.seek(SeekFrom::Start(offset))
            .and_then(|_| f.read_exact(out))
            .map_err(|e| e.to_string())
    }
}
fn disc(var: &str) -> Disc<Iso> {
    let path = std::env::var_os(var).expect(var);
    Disc::detect(Iso(RefCell::new(File::open(path).unwrap()))).unwrap()
}
fn assets() -> Assets {
    let mut a = Assets::open(disc("TAIZEN_ISO")).unwrap();
    a.connect(Localization::open(disc("ASSASSINS_ISO")).unwrap());
    a
}
const START: u16 = 8;
const OK: u16 = 0x2000;
const BACK: u16 = 0x4000;
const UP: u16 = 0x10;
const DOWN: u16 = 0x40;

fn title_choice(assets: &Assets, choice: i32) -> Game {
    let mut g = Game::new(assets.clone(), Language::English).unwrap();
    g.quick_title().unwrap();
    g.put_i32(data::profileData + field::SaveProfile_visitedOptions, 1);
    g.put_i8(data::profileData + field::SaveProfile_storyStarted, 1);
    g.tick(Input {
        buttons: START,
        ..Default::default()
    })
    .unwrap();
    let title = g.task(data::updateTitle).unwrap();
    g.put_i32(title + field::Title_selection, choice);
    g.tick(Input {
        buttons: OK,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..160 {
        g.tick(Input::default()).unwrap();
    }
    g
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn title_destinations() {
    let a = assets();
    for (choice, callback) in [
        data::updateMissionMenu,
        data::updateMissionMenu,
        data::updateConstruction,
        data::updateNetworkMenu,
        data::updateTitleHelp,
        data::updateExtras,
        data::updateOptions,
    ]
    .into_iter()
    .enumerate()
    {
        let g = title_choice(&a, choice as i32);
        assert!(g.task(callback).is_some(), "title choice {choice}");
        assert_eq!(g.task(data::updateTitle), None);
    }
}
#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn initial_profile_save_and_reload() {
    let a = assets();
    let mut g = Game::new(a.clone(), Language::English).unwrap();
    g.quick_title().unwrap();
    g.tick(Input {
        buttons: START,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..120 {
        g.tick(Input::default()).unwrap();
    }
    let menu = g.task(data::updateOptions).unwrap();
    assert_eq!(g.i32(menu + field::OptionsMenu_step), 207);
    let profile = data::profileData;
    assert_eq!(g.u16(profile + field::SaveProfile_nameLength), 3);
    for buttons in [BACK, 0, BACK, 0, 0] {
        g.tick(Input {
            buttons,
            ..Default::default()
        })
        .unwrap();
    }
    if g.save_request().is_some() {
        g.select_save(Some(0));
    }
    assert!(g.saves_changed());
    let mut next = Game::new(a, Language::English).unwrap();
    next.load_saves(g.saves().clone()).unwrap();
    next.quick_title().unwrap();
    assert_eq!(next.i32(profile + field::SaveProfile_visitedOptions), 1);
    assert_eq!(next.u16(profile + field::SaveProfile_nameLength), 3);
    assert!(!next.saves_changed());
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn builder_save_load_and_terrain() {
    let a = assets();
    let mut g = title_choice(&a, 2);
    g.tick(Input {
        buttons: OK,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..90 {
        g.tick(Input::default()).unwrap();
    }
    let menu = g.task(data::updateInitialSetup).unwrap();
    assert_eq!(g.i32(menu + field::InitialSetup_step), 200);
    g.put_i32(menu + field::InitialSetup_selection, 4);
    g.tick(Input {
        buttons: OK,
        ..Default::default()
    })
    .unwrap();
    g.tick(Input::default()).unwrap();
    let request = g.save_request().unwrap();
    assert!(request.saving());
    assert_eq!(request.slots(), 1..17);
    g.select_save(Some(16));
    assert!(g.saves().occupied(16));
    let mut next = Game::new(a, Language::English).unwrap();
    next.load_saves(g.saves().clone()).unwrap();
    let result = next.locals(16);
    next.startSaveTask(5, 0, result.at(0));
    next.select_save(Some(16));
    assert_eq!(next.i32(result.at(0)), 1);
    let limit = data::currentStage + field::MissionStage_timeLimit;
    assert_eq!(next.i32(limit), 54000);
    next.startSaveTask(7, 0, result.at(0));
    next.select_save(None);
    assert!(next.saves().occupied(16));
    next.startSaveTask(7, 0, result.at(0));
    next.select_save(Some(16));
    assert!(!next.saves().occupied(16));
    g.tick(Input::default()).unwrap();
    g.tick(Input {
        buttons: START,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..180 {
        g.tick(Input::default()).unwrap();
    }
    assert!(g.task(data::updateMapEditor).is_some());
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn all_missions() {
    let a = assets();
    for language in Language::ALL {
        for id in 0..50 {
            let mut g = Game::new(a.clone(), language).unwrap();
            g.quick_mission(id, Game::story_character(id)).unwrap();
            let mut frames = 0;
            for _ in 0..600 {
                let start = g.briefing_ready() || (g.in_scene() && g.frame().is_multiple_of(12));
                g.tick(Input {
                    buttons: if start { START } else { 0 },
                    ..Default::default()
                })
                .unwrap();
                if g.playing() {
                    frames += 1;
                }
                if frames == 15 {
                    break;
                }
            }
            assert_eq!(frames, 15, "mission {id} in {language:?}");
        }
    }
}

fn player_positions(g: &Game) -> [glam::Vec3; 2] {
    [0, 4].map(|offset| g.vec3(g.i32(data::players + offset) + field::Actor_position))
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn two_local_consoles_exchange_controls() {
    let a = assets();
    let mut host = Game::new(a.clone(), Language::English).unwrap();
    let mut guest = Game::new(a, Language::English).unwrap();
    Game::link_local(&mut host, &mut guest);
    host.quick_multiplayer().unwrap();
    guest.quick_multiplayer().unwrap();
    let mut joining = false;
    let mut equipped = [false; 2];
    let mut accepted = [false; 2];
    let mut stage_confirm = false;
    for tick in 0..700 {
        for (i, g) in [&mut host, &mut guest].into_iter().enumerate() {
            let mut buttons = 0;
            if tick % 16 == 0
                && let Some(t) = g.task(data::updateNetworkMenu)
            {
                let step = g.i32(t + field::NetworkMenu_step);
                let page = g.i32(t + field::NetworkMenu_page);
                equipped[i] |= page == 7;
                buttons = match (i, page, step) {
                    (1, 2, 1001) if !joining => {
                        joining = true;
                        DOWN
                    }
                    (1, 2, 1101) if g.hasLobbyPeer(0) == 0 => 0,
                    (0, 5, 1301) if !stage_confirm => {
                        stage_confirm = true;
                        UP
                    }
                    (0, 4, 1702) | (1, 3, 1000 | 1001) if !accepted[i] && equipped[i] => {
                        accepted[i] = true;
                        UP
                    }
                    _ if g.briefing_ready() => START,
                    _ => OK,
                };
            }
            g.tick(Input {
                buttons,
                ..Default::default()
            })
            .unwrap();
        }
        if host.playing() && guest.playing() {
            break;
        }
    }
    assert!(host.playing() && guest.playing());
    let initial = player_positions(&host);
    let mut previous = None;
    let mut compared = 0;
    for tick in 0..280 {
        host.tick(Input {
            x: if (70..120).contains(&tick) { 255 } else { 128 },
            ..Default::default()
        })
        .unwrap();
        guest
            .tick(Input {
                y: if (130..200).contains(&tick) { 0 } else { 128 },
                ..Default::default()
            })
            .unwrap();
        // The guest can be one input ahead. Compare matching input sequence numbers.
        let sequence = |g: &Game| g.u16(data::inputSync + field::InputSync_nextInputFrame);
        if let Some((frame, positions)) = previous
            && sequence(&host) == frame
        {
            assert_eq!(player_positions(&host), positions);
            compared += 1;
        }
        previous = Some((sequence(&guest), player_positions(&guest)));
    }
    assert!(compared > 250);
    for (before, after) in initial.into_iter().zip(player_positions(&host)) {
        assert_ne!(before, after);
    }
    let id = host.player_character().unwrap();
    let style = host.fighter(id).unwrap();
    for game in [&mut host, &mut guest] {
        game.set_moveset(id, style.clips.clone()).unwrap();
        let first = game.i32(data::players);
        let second = game.i32(data::players + 4);
        game.playMotion(first, 0, 0);
        let model = first + field::Actor_model;
        let clip = game.i32(model + field::ActorModel_clip);
        assert!(game.player_clip(model, clip).is_some());
        assert!(
            game.player_clip(second + field::Actor_model, clip)
                .is_none()
        );
    }
}

#[test]
#[ignore = "needs TAIZEN_ISO"]
fn presentation_and_costumes_are_independent_of_tasks() {
    let a = Assets::open(disc("TAIZEN_ISO")).unwrap();
    assert!(Game::new(a.clone(), Language::English).is_err());
    let mut left = Game::new(a.clone(), Language::Japanese).unwrap();
    let mut right = Game::new(a, Language::Japanese).unwrap();
    for g in [&mut left, &mut right] {
        g.quick_mission(16, 2).unwrap();
    }
    let mut audible = false;
    for tick in 0..380 {
        let input = Input {
            buttons: if left.briefing_ready() { START } else { 0 },
            ..Default::default()
        };
        left.tick(input).unwrap();
        if tick % 60 == 0 {
            left.render();
        }
        right.tick(input).unwrap();
        audible |= left.audio().iter().any(|v| v[0] != 0.);
    }
    assert!(left.playing());
    assert_eq!(left.render(), right.render());
    assert_eq!(left.rng.get(), right.rng.get());
    assert!(audible);
    let original = left.render();
    let images = left.artwork();
    assert!(!images.is_empty());
    assert_eq!(original, left.render_with(&images));
    for id in 0..33 {
        let c = left.character(id).unwrap();
        assert!(!c.mesh.triangles.is_empty());
        assert!(!c.textures.is_empty());
        if id == 0 {
            left.set_imported_character(Some(c));
        }
        left.set_wardrobe(Wardrobe {
            player: Some(id),
            others: None,
        })
        .unwrap();
        left.tick(Input::default()).unwrap();
        right.tick(Input::default()).unwrap();
        if id == 0 {
            assert_ne!(left.render(), right.render());
            left.set_imported_character(None);
        }
        assert_eq!(player_positions(&left)[0], player_positions(&right)[0]);
    }
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn reject_the_other_edition() {
    assert!(Assets::open(disc("ASSASSINS_ISO")).is_err());
    assert!(Localization::open(disc("TAIZEN_ISO")).is_err());
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn finish_transition_to_results() {
    let a = assets();
    for mission in [0, 7, 39, 42] {
        let mut g = Game::new(a.clone(), Language::English).unwrap();
        g.quick_mission(mission, Game::story_character(mission))
            .unwrap();
        for _ in 0..600 {
            let start = g.briefing_ready() || (g.in_scene() && g.frame().is_multiple_of(12));
            g.tick(Input {
                buttons: if start { START } else { 0 },
                ..Default::default()
            })
            .unwrap();
            if g.playing() && !g.in_scene() {
                break;
            }
        }
        let controller = g.task(data::updateMissionController).unwrap();
        // The FINISH state exercises the outro and screen transition
        // independently of the objectives that normally request it.
        g.put_i32(controller + field::MissionController_step, 12);
        let mut seen = false;
        for n in 0..1200 {
            if g.task(data::updateResults).is_some() {
                seen = true;
            } else if seen {
                break;
            }
            if g.save_request().is_some() {
                g.select_save(Some(0));
            }
            let buttons = if n % 16 != 0 {
                0
            } else if g.in_scene() || n % 32 == 0 {
                START
            } else {
                OK
            };
            g.tick(Input {
                buttons,
                ..Default::default()
            })
            .unwrap();
        }
        assert!(seen, "mission {mission}");
        assert!(g.task(data::updateResults).is_none());
        assert!(g.saves_changed() && g.saves().occupied(0));
    }
}

#[test]
#[ignore = "needs TAIZEN_ISO"]
fn selectable_characters_enter_the_mission() {
    let assets = Assets::open(disc("TAIZEN_ISO")).unwrap();
    for id in 0..33 {
        let mut g = Game::new(assets.clone(), Language::Japanese).unwrap();
        g.quick_mission(16, id).unwrap();
        for _ in 0..530 {
            let ready = g.briefing_ready() || (g.in_scene() && g.frame().is_multiple_of(12));
            g.tick(Input {
                buttons: if ready { START } else { 0 },
                ..Default::default()
            })
            .unwrap();
            if g.playing() && !g.in_scene() {
                break;
            }
        }
        assert!(g.playing(), "character {id}");
        let player = g.i32(data::primaryPlayer);
        let before = g.vec3(player + field::Actor_position);
        for tick in 0..110 {
            g.tick(Input {
                y: if tick < 80 { 0 } else { 128 },
                buttons: if tick == 86 { 0x8000 } else { 0 },
                ..Default::default()
            })
            .unwrap();
        }
        let after = g.vec3(player + field::Actor_position);
        assert!(
            after.is_finite() && before != after,
            "character {id} {before} {after}"
        );
        g.render();
    }
}

#[test]
#[ignore = "requires TAIZEN_ISO"]
fn practice_camera_matches_the_game_view() -> Result<()> {
    use glam::Vec3;
    let mut g = Game::new(Assets::open(disc("TAIZEN_ISO"))?, Language::Japanese)?;
    g.quick_mission(16, 2)?;
    for _ in 0..600 {
        g.tick(Input {
            buttons: if g.briefing_ready() || g.in_scene() && g.frame().is_multiple_of(12) {
                8
            } else {
                0
            },
            ..Default::default()
        })?;
        g.take_movie();
        if !g.menu_controls() {
            break;
        }
    }
    for _ in 0..25 {
        g.tick(Input::default())?;
    }
    let view = g.view();
    let slot = g
        .actors()
        .find(|a| a.slot > 0 && a.health > 0.)
        .unwrap()
        .slot;
    let near = g.actor(0).unwrap().position - Vec3::Z * 210.;
    assert!(view.matrix().abs_diff_eq(
        g.matrix(data::projectionMatrix) * g.matrix(data::viewMatrix),
        0.001
    ));
    g.move_actor(slot, near, true)?;
    g.tick(Input::default())?;
    let mut camera = g.view();
    let a = g.actor(slot).unwrap();
    assert!(a.position.distance(near) < 50.);
    camera.focus = a.center;
    camera.eye = camera.focus - (view.focus - view.eye).normalize() * 360.;
    g.defeat(slot)?;
    for _ in 0..30 {
        g.tick(Input::default())?;
    }
    let mut scenery = 0;
    g.render_frame(
        &render::Artwork::new(),
        render::Options {
            camera: Some(camera.matrix()),
            ..Default::default()
        },
        |f| {
            scenery = f.scenery.iter().filter(|b| **b).count();
        },
    );
    assert!(scenery > 1000);
    Ok(())
}

#[test]
#[ignore = "needs TAIZEN_ISO"]
fn title_navigation_repeats_only_after_the_retail_delay() -> Result<()> {
    let mut g = Game::new(Assets::open(disc("TAIZEN_ISO"))?, Language::Japanese)?;
    g.quick_title()?;
    g.put_i32(data::profileData + field::SaveProfile_visitedOptions, 1);
    g.tick(Input {
        buttons: START,
        ..Default::default()
    })?;
    let menu = g.task(data::updateTitle).unwrap() + field::Title_selection;
    assert_eq!(g.i32(menu), 0);
    for tick in 0..21 {
        g.tick(Input {
            buttons: DOWN,
            ..Default::default()
        })?;
        assert_eq!(
            g.i32(menu),
            match tick {
                0..=15 => 1,
                16..=19 => 2,
                _ => 3,
            },
            "held tick {tick}"
        );
    }
    g.tick(Input::default())?;
    for _ in 0..3 {
        g.tick(Input {
            buttons: UP,
            ..Default::default()
        })?;
        assert_eq!(g.i32(menu), 2);
    }
    g.tick(Input::default())?;
    for _ in 0..3 {
        g.tick(Input {
            y: 0,
            ..Default::default()
        })?;
        assert_eq!(g.i32(menu), 1);
    }
    Ok(())
}
#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn confirm_opens_controls_once_and_back_returns_to_options() -> Result<()> {
    let mut g = title_choice(&assets(), 6);
    let step = g.task(data::updateOptions).unwrap() + field::OptionsMenu_step;
    assert_eq!(g.i32(step), 200);
    let prompt = |cross| {
        let frame = g.render_frame(
            &render::Artwork::new(),
            render::Options {
                cross_confirm: Some(cross),
                ..Default::default()
            },
            |_| {},
        );
        let center = |x: usize| frame[(256 * 480 + x) * 4];
        [center(80), center(208)]
    };
    let [circle, cross] = prompt(false);
    assert!(circle < cross);
    assert_eq!(prompt(true), [cross, circle]);
    for tick in 0..5 {
        g.tick(Input {
            buttons: OK,
            x: 0,
            y: 255,
        })?;
        assert_eq!(g.i32(step), 202);
        assert_eq!(
            g.u32(data::buttonsPressed),
            if tick == 0 { u32::from(OK) } else { 0 }
        );
        assert_eq!(g.u16(data::stickPosition), 0x701);
    }
    g.tick(Input::default())?;
    assert_eq!(g.u32(data::buttonsReleased), u32::from(OK));
    g.tick(Input {
        buttons: BACK,
        ..Default::default()
    })?;
    assert_eq!(g.i32(step), 200);
    Ok(())
}
#[test]
#[ignore = "needs TAIZEN_ISO"]
fn bouncing_projectile_keeps_its_hitbox_and_updates_the_motion_vector() -> Result<()> {
    let g = Game::new(Assets::open(disc("TAIZEN_ISO"))?, Language::Japanese)?;
    let object = g.locals(1024);
    let p = object.at(0);
    g.memset(p, 0, 1024);
    g.put_f32(p + field::HeldObject_bounceSpeed, -13.25);
    g.bounceToss(p, 1.);
    assert_eq!(g.vec4(p + 48), glam::Vec4::ZERO);
    // The fourth vector shares storage with the grappling hook step.
    assert_eq!(
        g.vec4(p + field::HeldObject_volley + field::HeldObject_hookStep),
        glam::Vec4::Y * -13.25
    );
    Ok(())
}
#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn clear_view_extends_geometry_without_changing_the_original_frame() -> Result<()> {
    let g = mission_with_guards(false)?;
    let before = g.memory.borrow().clone();
    let count = |fog, distance| {
        let mut covered = 0;
        g.render_frame(
            &render::Artwork::new(),
            render::Options {
                fog,
                distance,
                ..Default::default()
            },
            |f| {
                covered = f.depth.iter().filter(|&&value| value < 1.).count();
            },
        );
        covered
    };
    let original = count(true, 1.);
    let extended = count(true, 2.);
    let clear = count(false, 1.);
    assert!(
        original < extended && extended <= clear,
        "{original} {extended} {clear}"
    );
    assert!(clear - original > 4000);
    assert_eq!(original, count(true, 1.));
    assert!(*g.memory.borrow() == before);
    Ok(())
}

fn mission_with_guards(active: bool) -> Result<Game> {
    let mut g = Game::new(assets(), Language::English)?;
    g.set_practice(practice::Practice {
        active,
        ..Default::default()
    });
    g.quick_mission(16, 2)?;
    for _ in 0..600 {
        g.tick(Input {
            buttons: if g.briefing_ready() || g.in_scene() && g.frame().is_multiple_of(12) {
                8
            } else {
                0
            },
            ..Default::default()
        })?;
        g.take_movie();
        if !g.menu_controls() {
            break;
        }
    }
    for _ in 0..25 {
        g.tick(Input::default())?;
    }
    Ok(g)
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn free_camera_sees_active_guards_beyond_the_original_view() -> Result<()> {
    use glam::Vec3;
    let g = mission_with_guards(true)?;
    let artwork = render::Artwork::new();
    let stock = g.render();
    let tags = g.display.models.borrow().clone();
    let normal = tags
        .iter()
        .copied()
        .filter(|t| !g.display.rejected.borrow().contains(&(t.2, t.3)))
        .collect::<Vec<_>>();
    let before = g.memory.borrow().clone();
    let view = g.view();
    let a = g.actor(1).unwrap();
    let model = g.actor_ptr(1).unwrap() + field::Actor_model;
    assert!(g.display.rejected.borrow().contains(&(model, false)));
    assert!(a.center.distance(view.eye) > g.f32(data::mapDrawDistance));
    let mut camera = view;
    camera.focus = a.center;
    camera.eye = camera.focus + Vec3::new(0., -60., -350.);
    for fog in [false, true] {
        let options = render::Options {
            camera: Some(g.display_view(camera, fog, 1.).matrix()),
            free_camera: true,
            fog,
            hud: false,
            ..Default::default()
        };
        let draw = || g.render_frame(&artwork, options.clone(), |_| {});
        let vertices = || {
            g.render_batches(&artwork, options.clone())
                .unwrap()
                .vertices
                .len()
        };
        let now = draw();
        let count = vertices();
        g.display.models.replace(normal.clone());
        let old = draw();
        let previous = vertices();
        assert!(stock == g.render());
        g.display.models.replace(tags.clone());
        let diff = old
            .chunks_exact(4)
            .zip(now.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(diff > 8000, "fog {fog}, changed {diff} pixels");
        assert!(count > previous);
    }
    assert!(*g.memory.borrow() == before);
    Ok(())
}

#[test]
#[ignore = "needs TAIZEN_ISO and ASSASSINS_ISO"]
fn all_outfits_have_source_motions() -> Result<()> {
    let g = Game::new(assets(), Language::Japanese)?;
    for id in 0..33 {
        let f = g.fighter(id)?;
        let strike = f
            .strike()
            .ok_or_else(|| format!("missing melee for {id}"))?;
        assert_eq!(
            strike,
            match id {
                8 => 85,
                31 => 92,
                _ => 84,
            }
        );
        let clip = &f.clips[&strike];
        let (start, end, damage, _) = tenchu_assets::kurenai::motion::style::contact(clip).unwrap();
        assert!(
            start > 0 && end >= start && end <= clip.end as i16 && damage > 0,
            "{id}: {start}..{end} of {}",
            clip.end
        );
        if id == 0 {
            assert_eq!((start, damage), (7, 5));
        }
        for (joint, parent) in f.rig.parents.iter().enumerate() {
            let mut up = *parent;
            for _ in 0..f.rig.parents.len() {
                let Some(index) = up else { break };
                up = f.rig.parents[index];
            }
            assert!(up.is_none(), "cycle at {id}/{joint}");
        }
        assert!(f.clips.contains_key(&0));
    }
    Ok(())
}

#[test]
#[ignore = "requires TAIZEN_ISO and ASSASSINS_ISO"]
fn moveset_only_changes_primary_player_clips_and_power() -> Result<()> {
    use tenchu_assets::kurenai::sequence::Event;
    let mut g = mission_with_guards(true)?;
    let player = g.i32(data::primaryPlayer);
    let id = g.player_character().unwrap();
    let other = g.actor_ptr(1).unwrap();
    let mut profile = g.fighter(id)?;
    let first = profile.clips.get_mut(&84).unwrap();
    for cmd in &mut first.sequence.as_mut().unwrap().commands {
        if let Event::AttackOn(ref mut a) = cmd.event {
            a.damage = 47;
        }
    }
    g.playMotion(player, 84, 0);
    let model = player + field::Actor_model;
    let clip = g.i32(model + field::ActorModel_clip);
    g.set_moveset(id, profile.clips)?;
    assert_eq!(g.player_power(player, 5), 47);
    assert_eq!(g.player_power(player, 0), 0);
    assert_eq!(g.player_power(other, 5), 5);
    assert!(g.player_clip(model, clip).is_some());
    assert!(g.player_clip(other + field::Actor_model, clip).is_none());
    g.set_moveset(id, Default::default())?;
    assert_eq!(g.player_power(player, 5), 5);
    Ok(())
}

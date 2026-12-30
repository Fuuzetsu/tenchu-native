//! A Survival record stays pending through a failed retry until selector exit.
use super::*;
use tenchu_assets::kurenai::menu::GalleryPage;
use tenchu_kurenai::{
    input::{Pad, RIGHT, UP},
    results::RoundStatus,
};

fn reset_chord() -> Option<Pad> {
    Some(Pad {
        buttons: 0x90f,
        ..Default::default()
    })
}

fn return_to_survival(c: &mut Campaign) -> Result<()> {
    advance(c, CIRCLE, 1)?;
    for _ in 0..230 {
        advance(c, 0, 1)?;
        if c.process.page() == Some(Page::AutoSave) {
            break;
        }
    }
    commit_save(c)?;
    assert_eq!(c.process.page(), Some(Page::Survival));
    assert!(!c.round_dirty);
    Ok(())
}

fn fighting(c: &mut Campaign) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..1200 {
        c.tick(&mut ports, &mut || 7)?;
        if c.world().unwrap().round.as_ref().unwrap().status == RoundStatus::Fighting {
            return Ok(());
        }
    }
    panic!("Survival failed to start")
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_retry_keeps_last_stage_and_unlocks_bosses() -> Result<()> {
    let disc = assets()?;
    let mut original = Save::default();
    // Clear one layout-zero path in each mission on Normal. Only the
    // sixth regular Survival stage still needs a clear.
    for (i, mission) in original.game.missions.iter_mut().enumerate() {
        mission.available = 1;
        let hero = Hero::for_episode(i as u8).unwrap();
        mission.rank[hero as usize][0][1] = 2;
    }
    original.game.check_gallery(&disc.save_tables()?);
    for stage in &mut original.game.survival[1..6] {
        stage.status = 1;
    }
    let before = &original.game.survival;
    assert_eq!(before[0].status, -1);
    assert_eq!(before[6].status, 0);

    for coop in [false, true] {
        let root =
            std::env::temp_dir().join(format!("tenchu-krn-survival-{coop}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join(CARD_FILE), original.encode()).unwrap();
        let open = || {
            Campaign::with_disc(
                Arc::clone(&disc),
                Storage::at(root.join(CARD_FILE)),
                None,
                coop,
            )
        };
        let mut c = open()?;
        open_title(&mut c, 4)?;
        assert_eq!(c.process.page(), Some(Page::Gallery(GalleryPage::Menu)));
        advance(&mut c, 0, 110)?;
        advance(&mut c, UP | CIRCLE, 71)?;
        assert_eq!(c.process.page(), Some(Page::Survival));

        // Choose Ayame. The boss option still rejects OK.
        for buttons in [RIGHT, CIRCLE, LEFT, CIRCLE] {
            advance(&mut c, buttons, 1)?;
        }
        assert_eq!(c.events, [menu::Event::Sound(24, 2)]);
        advance(&mut c, LEFT, 1)?;
        advance(&mut c, CIRCLE, 84)?;
        wait_for_world(&mut c)?;
        fighting(&mut c)?;
        let w = c.world_mut().unwrap();
        assert_eq!(w.mission.episode, 39);
        assert_eq!(w.data.definition.hero, Hero::Ayame);
        w.mission.game.mode_timer.start(1);
        // Hold the reset chord from Time Up into the score display.
        // The record must survive until the selector offers to save.
        advance(&mut c, 0, 140)?;
        let mut pads = Pads::default();
        for _ in 0..40 {
            c.read(&mut pads, [reset_chord(), None]);
            c.tick(&mut pads.ports, &mut || 7)?;
        }
        assert!(c.round_dirty);
        advance(&mut c, 0, 180)?;
        let Process::Game(run) = &c.process else {
            unreachable!()
        };
        let result = run.result.as_ref().unwrap();
        assert_eq!(result.rank, (!coop).then_some(0));
        assert_eq!(result.total, if coop { 4500 } else { 2250 });
        let mut expected = before[6];
        expected.status = 1;
        if !coop {
            expected.scores[1] = [2250, 10, 5];
        }
        assert_eq!(c.save.game.survival[6], expected);
        assert!(c.round_dirty);
        assert_eq!(c.storage.load()?.unwrap().game.survival, *before);

        advance(&mut c, START, 1)?;
        for _ in 0..150 {
            advance(&mut c, 0, 1)?;
            if let Process::Game(run) = &c.process
                && run.result.is_none()
            {
                break;
            }
        }
        // Priority 7000 has just returned Retry. Priority 150 reads the
        // choice next field, including across a restored save state.
        assert_eq!(c.world().unwrap().mission.game.episode_step, 700);
        let pending = c.checkpoint(
            &Pads::default(),
            &Default::default(),
            &mut Default::default(),
        )?;
        c.restore(pending.decode()?, false, false)?;
        advance(&mut c, 0, 1)?;
        assert_eq!(c.world().unwrap().mission.game.episode_step, 501);
        assert!(c.round_dirty);
        fighting(&mut c)?;
        let w = c.world_mut().unwrap();
        let target = w.partner.as_mut().map_or(&mut w.player, |p| &mut p.player);
        target.actor.life = 0.;
        advance(&mut c, 0, 230)?;
        assert_eq!(
            c.world().unwrap().round.as_ref().unwrap().status,
            RoundStatus::Defeated
        );
        return_to_survival(&mut c)?;
        let Process::Menu(menu) = &c.process else {
            unreachable!()
        };
        assert_eq!((menu.request.hero, menu.request.episode), (Hero::Ayame, 39));
        let mut resumed = open()?;
        open_title(&mut resumed, 4)?;
        assert_eq!(resumed.save.game.survival[0].status, 0);
        assert_eq!(resumed.save.game.survival[6], expected);
        fs::remove_dir_all(root).unwrap();
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_equal_scores_and_autosave() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-tie-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let disc = assets()?;
    let open = || {
        Campaign::with_disc(
            Arc::clone(&disc),
            Storage::at(root.join(CARD_FILE)),
            None,
            false,
        )
    };
    let mut initial = Save::default();
    initial.game.survival[6].status = 1;
    initial.game.survival[6].scores[1] = [2250, 2250, 5];
    Storage::at(root.join(CARD_FILE)).write(&mut initial)?;
    let request = Request::quick(39, 0, Some(Hero::Ayame))?;
    for rank in [Some(2), None] {
        let mut c = open()?;
        c.start(request, c.save.loadout(request.hero))?;
        fighting(&mut c)?;
        c.world_mut().unwrap().mission.game.mode_timer.start(1);
        advance(&mut c, 0, 360)?;
        let Process::Game(run) = &c.process else {
            unreachable!()
        };
        let result = run.result.as_ref().unwrap();
        assert_eq!((result.rank, result.total), (rank, 2250));
        assert_eq!(c.round_dirty, rank.is_some());
        if rank.is_some() {
            return_to_survival(&mut c)?;
        } else {
            advance(&mut c, CIRCLE, 230)?;
            assert_eq!(c.process.page(), Some(Page::Survival));
        }
        let saved = c.storage.load()?.unwrap();
        assert_eq!(saved.game.survival[6].scores[1], [2250; 3]);
        assert_eq!(
            saved.game.survival[6].scores[0],
            initial.game.survival[6].scores[0]
        );
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_timeout_input_and_reset() -> Result<()> {
    let disc = assets()?;
    let start = Some(Pad {
        buttons: START,
        ..Default::default()
    });
    let idle = Some(Pad::default());
    for coop in [false, true] {
        let mut c =
            Campaign::with_disc(Arc::clone(&disc), Storage::volatile(), Some((33, 0)), coop)?;
        let mut pads = Pads::default();
        fighting(&mut c)?;
        c.world_mut().unwrap().mission.game.mode_timer.start(1);
        advance(&mut c, 0, 6)?;
        // EP33 switches application state a field before SetMapPlayerCtrl.
        let g = &c.world().unwrap().mission.game;
        assert_eq!(g.episode_step, 100);
        assert_eq!(g.flags & 1, 0);
        c.read(&mut pads, if coop { [None; 2] } else { [start, None] });
        c.tick(&mut pads.ports, &mut || 7)?;
        let g = &c.world().unwrap().mission.game;
        assert!(!g.paused);
        assert_eq!(g.episode_step, 700);
        for _ in 0..225 {
            c.read(&mut pads, [None; 2]);
            c.tick(&mut pads.ports, &mut || 7)?;
        }
        assert_eq!(
            c.world().unwrap().round.as_ref().unwrap().status,
            RoundStatus::Timeout
        );

        let hint = c.menu_guide(false).unwrap();
        assert_eq!(hint.selection, "Time up");
        assert!(
            c.menu_guide(true)
                .unwrap()
                .controls
                .contains(&"Circle  Lobby")
        );
        assert!(hint.controls.contains(&"Start  Retry"));
        // Reconnect on the loss prompt. Its Start retries. Both the
        // automatic pause and Start resume are live in the new fight.
        c.read(&mut pads, [start, None]);
        c.tick(&mut pads.ports, &mut || 7)?;
        fighting(&mut c)?;
        c.read(&mut pads, [None; 2]);
        c.tick(&mut pads.ports, &mut || 7)?;
        assert!(c.world().unwrap().mission.game.paused);
        c.read(&mut pads, [start, idle]);
        c.tick(&mut pads.ports, &mut || 7)?;
        assert!(!c.world().unwrap().mission.game.paused);

        for field in 1..=32 {
            c.read(&mut pads, [reset_chord(), idle]);
            c.tick(&mut pads.ports, &mut || 7)?;
            assert_eq!(c.at_title(), field == 32);
        }
        for _ in 0..40 {
            c.read(&mut pads, [None; 2]);
            c.tick(&mut pads.ports, &mut || 7)?;
        }
        assert!(c.at_title());
        c.read(&mut pads, [idle; 2]);
        c.tick(&mut pads.ports, &mut || 7)?;
        open_title(&mut c, 4)?;
        assert_eq!(c.process.page(), Some(Page::Gallery(GalleryPage::Menu)));
    }
    Ok(())
}

// Enter at group 10 before CreateSurvBoss. Only this encounter decides
// admission to the final pair. Leave the attack and death tasks running.
fn decide_bonus(c: &mut Campaign, elapsed: u32) -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::{input::SQUARE, math::wrap, world::ActorEdit};
    for _ in 0..450 {
        advance(c, 0, 1)?;
        if c.world().unwrap().mission.game.episode_step == 1 {
            break;
        }
    }
    let w = c.world_mut().unwrap();
    assert_eq!(w.mission.game.episode_step, 1);
    w.round.as_mut().unwrap().boss_index = 10;
    fighting(c)?;
    let w = c.world_mut().unwrap();
    let boss = &mut w.roster.get_mut(0).unwrap().unit;
    let yaw = wrap(boss.model.angles.y + std::f32::consts::PI);
    let (x, z) = yaw.sin_cos();
    let pos = boss.actor.position + Vec3::new(x, 0., z) * 64.;
    boss.actor.life = 1.2;
    boss.actor.guard.enabled = false;
    let owner = usize::from(w.partner.is_some());
    w.edit_actor(owner, ActorEdit::Move(pos))?;
    let hero = w.partner.as_mut().map_or(&mut w.player, |p| &mut p.player);
    hero.actor.rotation.y = yaw;
    hero.model.set_direction(hero.actor.rotation);
    let mut ports = [Port::default(), Port::default()];
    for field in 0..40 {
        ports[owner].update(Pad {
            buttons: if field == 0 { SQUARE } else { 0 },
            ..Default::default()
        });
        c.tick(&mut ports, &mut || 7)?;
        if c.world().unwrap().roster.get(0).unwrap().unit.actor.life <= 0. {
            break;
        }
    }
    let w = c.world_mut().unwrap();
    assert_eq!(w.mission.game.episode_step, 16);
    let time = &mut w.mission.game.mode_timer;
    time.frames = 5;
    time.elapsed = elapsed;
    time.tenths = 11 * 1800 - elapsed;
    // KillCheckSurvivalAllEnemy precedes SurvivalTimeCalc. This field
    // would otherwise turn 5999 into 6000 and skip the last encounter.
    advance(c, 0, 1)?;
    let g = &c.world().unwrap().mission.game;
    assert_eq!(g.episode_step, 17);
    assert_eq!((g.mode_timer.frames, g.mode_timer.elapsed), (5, elapsed));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_survival_bonus_cutoff() -> Result<()> {
    let disc = assets()?;
    for coop in [false, true] {
        let root =
            std::env::temp_dir().join(format!("tenchu-krn-bonus-{coop}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut c = Campaign::with_disc(
            Arc::clone(&disc),
            Storage::at(root.join(CARD_FILE)),
            None,
            coop,
        )?;
        let request = Request::quick(33, 0, Some(Hero::Ayame))?;
        c.start(request, c.save.loadout(request.hero))?;
        let scores = c.save.game.survival[0].scores;
        for elapsed in [6000, 5999] {
            decide_bonus(&mut c, elapsed)?;
            let bonus = elapsed < 6000;
            if bonus {
                fighting(&mut c)?;
                let w = c.world_mut().unwrap();
                assert_eq!(w.round.as_ref().unwrap().boss_index, 11);
                assert!(w.mission.game.mode_timer.elapsed >= 6000);
                for slot in 0..2 {
                    let boss = &mut w.roster.get_mut(slot).unwrap().unit.actor;
                    boss.life = 0.;
                    boss.change_action(0x20);
                }
            }
            advance(&mut c, 0, 380)?;
            let Process::Game(run) = &c.process else {
                unreachable!()
            };
            let result = run.result.as_ref().unwrap();
            assert_eq!(result.rank, (!coop).then_some(0));
            assert_eq!(result.score, if bonus { 18820 } else { 5620 });
            assert_eq!(
                &c.save.game.characters[1].costumes[2..],
                if bonus { &[0, 0] } else { &[-1, -1] }
            );
            if !bonus {
                assert_eq!(c.round_dirty, !coop);
                advance(&mut c, START, 1)?;
            }
        }
        assert!(c.round_dirty);
        return_to_survival(&mut c)?;
        let saved = c.storage.load()?.unwrap().game;
        assert_eq!(&saved.characters[1].costumes[2..], &[0, 0]);
        if coop {
            assert_eq!(saved.survival[0].scores, scores);
        } else {
            assert_eq!(&saved.survival[0].scores[1][..2], &[31980, 12180]);
        }
        fs::remove_dir_all(root).unwrap();
    }
    Ok(())
}

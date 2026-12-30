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
        advance(&mut c, 0, 70)?;
        advance(&mut c, UP | CIRCLE, 35)?;
        assert_eq!(c.process.page(), Some(Page::Survival));

        // Choose Ayame. The boss option still rejects OK.
        for buttons in [RIGHT, CIRCLE, LEFT, CIRCLE] {
            advance(&mut c, buttons, 1)?;
        }
        assert_eq!(c.events, [menu::Event::Sound(24, 2)]);
        advance(&mut c, LEFT, 1)?;
        advance(&mut c, CIRCLE, 80)?;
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
        advance(&mut c, CIRCLE, 1)?;
        for _ in 0..230 {
            advance(&mut c, 0, 1)?;
            if c.process.page() == Some(Page::AutoSave) {
                break;
            }
        }
        commit_save(&mut c)?;
        assert_eq!(c.process.page(), Some(Page::Survival));
        assert!(!c.round_dirty);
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

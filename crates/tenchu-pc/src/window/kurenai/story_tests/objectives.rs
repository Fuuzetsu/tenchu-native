//! JP episode objectives with an isolated boss defeat and actor placements.
//! Leave the story task, patrols, pickups, exit regions and results running.
use super::*;
use glam::Vec3;
use tenchu_kurenai::{
    input::{Pad, SQUARE},
    world::ActorEdit,
};

fn enter(c: &mut Campaign, episode: u8, difficulty: i16) -> Result<()> {
    let hero = hero(episode)?;
    let mut bag = c.save.loadout(hero);
    bag.add_partner(&c.save.loadout(hero.other()));
    c.start(
        Request {
            episode,
            hero,
            difficulty,
            ..Default::default()
        },
        bag,
    )?;
    let mut ports = [Port::default(), Port::default()];
    for field in 0..120 {
        ports[0].update(Pad {
            buttons: if field == 30 { START } else { 0 },
            ..Default::default()
        });
        c.tick(&mut ports, &mut || 7)?;
        let w = c.world().unwrap();
        if field > 30 && w.mission.game.flags & 1 == 0 && w.partner.as_ref().unwrap().visible {
            assert_eq!(w.mission.game.judgment, 1);
            return Ok(());
        }
    }
    panic!("Opening did not release both players")
}

fn collect_scroll(c: &mut Campaign) -> Result<()> {
    let w = c.world_mut().unwrap();
    let guard = &w.roster.get(1).unwrap().unit.actor;
    let pos = guard.position + Vec3::Z * 70.;
    let angle = guard.rotation.y;
    w.edit_actor(1, ActorEdit::Move(pos))?;
    let player = &mut w.partner.as_mut().unwrap().player;
    player.actor.rotation.y = angle;
    player.model.set_direction(player.actor.rotation);
    let mut ports = [Port::default(), Port::default()];
    for field in 0..450 {
        ports[1].update(Pad {
            buttons: if field == 8 { SQUARE } else { 0 },
            ..Default::default()
        });
        c.tick(&mut ports, &mut || 7)?;
    }
    let w = c.world_mut().unwrap();
    assert_eq!(w.mission.score.stealth_kills, 1);
    let scroll = w
        .mission
        .items
        .items
        .iter()
        .find(|i| i.code == 0x277a)
        .unwrap();
    w.edit_actor(1, ActorEdit::Move(scroll.body.position))?;
    for _ in 0..80 {
        c.tick(&mut ports, &mut || 7)?;
    }
    let w = c.world().unwrap();
    assert_eq!(w.partner.as_ref().unwrap().player.actor.kaiden_points, 2);
    assert_eq!(w.player.actor.kaiden_points, 0);
    assert_eq!(w.mission.score.scrolls, [0, 1, 0, 0, 0]);
    assert!(w.mission.score.undetected);
    Ok(())
}

fn alert(c: &mut Campaign, slot: usize, distance: f32) -> Result<()> {
    let w = c.world_mut().unwrap();
    let pos = w.roster.get(slot).unwrap().unit.actor.position - Vec3::Z * distance;
    w.edit_actor(1, ActorEdit::Move(pos))?;
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..60 {
        c.tick(&mut ports, &mut || 7)?;
        let w = c.world().unwrap();
        if !w.mission.score.undetected {
            assert_eq!(w.roster.get(slot).unwrap().unit.actor.target, Some(1));
            assert_eq!(w.mission.score.detections, 1);
            return Ok(());
        }
    }
    panic!("Guard failed to see P2")
}

fn disclosure_failure(c: &mut Campaign) -> Result<()> {
    // Disclosure bypasses the Easy continue prompt even with both heroes alive.
    enter(c, 8, 0)?;
    let mut ports = [Port::default(), Port::default()];
    let w = c.world().unwrap();
    assert_eq!(w.player.actor.abilities, 0);
    assert_eq!(w.partner.as_ref().unwrap().player.actor.abilities, 1 << 14);
    alert(c, 2, 350.)?;
    c.tick(&mut ports, &mut || 7)?;
    let w = c.world().unwrap();
    assert!(w.mission.game.special_end);
    assert_eq!(w.mission.game.step, 100);
    assert!(w.player.actor.life > 0. && w.partner.as_ref().unwrap().player.actor.life > 0.);
    for _ in 0..260 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[1].digital.pressed = START;
    c.tick(&mut ports, &mut || 7)?;
    let game = &c.world().unwrap().mission.game;
    assert_eq!((game.screen, game.step), (Screen::GameOver, 106));
    ports[1] = Port::default();
    ports[0].digital.pressed = START;
    c.tick(&mut ports, &mut || 7)?;
    ports[0] = Port::default();
    for _ in 0..160 {
        c.tick(&mut ports, &mut || 7)?;
        if c.process.page() == Some(Page::Items) {
            break;
        }
    }
    assert_eq!(c.process.page(), Some(Page::Items));
    assert_eq!(c.save.game.missions[8].available, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_objective_stealth_and_disclosure() -> Result<()> {
    let assets = assets()?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-objectives-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for next in [7, 8] {
        let card = root.join(next.to_string()).join(CARD_FILE);
        let open =
            || Campaign::with_disc(Arc::clone(&assets), Storage::at(card.clone()), None, true);
        let mut c = open()?;
        // Ayame needs two points to earn her first ability, bit 6 in the save.
        c.save.game.characters[Hero::Ayame as usize].points = 8;
        enter(&mut c, 6, 1)?;
        c.world_mut()
            .unwrap()
            .edit_actor(0x100, ActorEdit::Defeat)?;
        let mut ports = [Port::default(), Port::default()];
        for _ in 0..360 {
            c.tick(&mut ports, &mut || 7)?;
            if c.world().unwrap().mission.game.episode_step == 4 {
                break;
            }
        }
        assert_eq!(c.world().unwrap().mission.game.judgment, 2);
        let goal = Vec3::new(600., -500., -7800.);
        if next == 8 {
            collect_scroll(&mut c)?;
            // Both heroes contribute to the score. Only P1 advances the exit.
            c.world_mut()
                .unwrap()
                .edit_actor(1, ActorEdit::Move(goal + Vec3::Z * 100.))?;
            c.tick(&mut ports, &mut || 7)?;
            let w = c.world().unwrap();
            let p2 = &w.partner.as_ref().unwrap().player.actor;
            assert_eq!(w.stage.events[1].lookup(p2.position.into()), b'F');
            assert_eq!(w.mission.game.judgment, 2);
        } else {
            alert(&mut c, 1, 145.)?;
        }
        let w = c.world_mut().unwrap();
        assert_eq!(w.stage.events[1].lookup(goal.into()), b'F');
        w.edit_actor(0, ActorEdit::Move(goal))?;
        c.tick(&mut ports, &mut || 7)?;
        assert_eq!(c.world().unwrap().mission.game.judgment, 3);
        record(&mut c, next)?;
        let mut reload = open()?;
        assert_eq!(reload.save, c.save);
        let progress = &reload.save.game;
        let rin = &progress.characters[Hero::Rin as usize];
        let ayame = &progress.characters[Hero::Ayame as usize];
        assert_eq!((rin.points, rin.unlocks), (0, 0));
        assert_eq!(progress.missions[usize::from(next)].available, 0);
        if next == 7 {
            assert_eq!((ayame.points, ayame.unlocks), (8, 0));
            continue;
        }
        assert_eq!((ayame.points, ayame.unlocks), (10, 1 << 6));
        disclosure_failure(&mut reload)?;
        assert_eq!(reload.storage.load()?.unwrap(), c.save);
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

fn pursuit_opening(c: &mut Campaign) -> Result<usize> {
    let hero = hero(3)?;
    let mut bag = c.save.loadout(hero);
    if c.coop {
        bag.add_partner(&c.save.loadout(hero.other()));
    }
    c.start(
        Request {
            episode: 3,
            hero,
            ..Default::default()
        },
        bag,
    )?;
    advance(c, 0, 40)?;
    let w = c.world_mut().unwrap();
    w.edit_actor(0, ActorEdit::Move(Vec3::new(12155., -1600., -10850.)))?;
    w.player.actor.rotation.y = std::f32::consts::FRAC_PI_2;
    w.player.model.set_direction(w.player.actor.rotation);
    let mut ports = [Port::default(), Port::default()];
    // The first scene waits for its BGM pre-roll before accepting Start.
    for _ in 0..225 {
        let scene = &c.world().unwrap().story.as_ref().unwrap().director;
        ports[0].update(Pad {
            buttons: if scene.phase == tenchu_kurenai::cutscene::Phase::Playing {
                START
            } else {
                0
            },
            ..Pad::default()
        });
        c.tick(&mut ports, &mut || 7)?;
    }
    let w = c.world_mut().unwrap();
    assert_eq!(w.mission.game.episode_step, 4);
    Ok(w.mission.game.targets[1].unwrap())
}

fn pursuit(c: &mut Campaign) -> Result<usize> {
    let slot = pursuit_opening(c)?;
    let w = c.world_mut().unwrap();
    let id = w.roster.get(slot).unwrap().unit.actor.id;
    // Place the two actors outside the event. Let the target's own
    // movement carry him over the near edge of the rectangle.
    w.edit_actor(0, ActorEdit::Move(Vec3::new(4300., -1150., -5500.)))?;
    w.edit_actor(id, ActorEdit::Move(Vec3::new(4300., -1150., -6331.)))?;
    for _ in 0..20 {
        advance(c, 0, 1)?;
        let w = c.world().unwrap();
        if w.roster.get(slot).unwrap().unit.actor.stage_position.z <= -6340. {
            assert_eq!(w.mission.game.episode_step, 4);
            return Ok(slot);
        }
    }
    panic!("Pursuit target did not reach the event")
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_paused_pursuit() -> Result<()> {
    let disc = assets()?;
    for (coop, line) in [
        (false, None),
        (false, Some(0)),
        (false, Some(1)),
        (false, Some(2)),
        (true, Some(0)),
    ] {
        let mut c = Campaign::with_disc(Arc::clone(&disc), Storage::volatile(), None, coop)?;
        let slot = pursuit(&mut c)?;
        if let Some(line) = line {
            let w = c.world().unwrap();
            let view = w.camera.view();
            let focal = w.camera.focal();
            let guard = w.roster.get(slot).unwrap().unit.actor.position;
            advance(&mut c, START, 16)?;
            let w = c.world().unwrap();
            let g = &w.mission.game;
            assert!(g.paused && g.event_active && w.camera.scripted());
            assert_eq!((g.episode_step, g.judgment), (6, 1));
            assert_eq!(w.camera.view().eye, view.eye);
            assert_eq!(w.camera.view().target, view.target);
            assert_eq!(w.camera.focal(), focal);
            assert_eq!(w.roster.get(slot).unwrap().unit.actor.position, guard);
            if let Some(p) = &w.partner {
                assert!(p.visible && p.camera.scripted());
            }
            for _ in 0..line {
                advance(&mut c, DOWN, 2)?;
            }
            advance(&mut c, CIRCLE, 2)?;
            if line != 0 {
                advance(&mut c, CIRCLE, 2)?;
            }
        } else {
            advance(&mut c, 0, 2)?;
        }
        // Event camera 0 occupies the same fields when resuming, retrying
        // or returning to item select as in the uninterrupted mission.
        let w = c.world().unwrap();
        assert!(!w.mission.game.paused && w.camera.scripted());
        advance(&mut c, 0, 120)?;
        assert!(c.world().unwrap().camera.scripted());
        advance(&mut c, 0, 1)?;
        let w = c.world().unwrap();
        assert!(!w.camera.scripted() && w.mission.game.event_active);
        advance(&mut c, 0, 2)?;
        let w = c.world().unwrap();
        let g = &w.mission.game;
        assert_eq!((g.episode_step, g.judgment), (8, 2));
        assert!(!g.event_active && g.event_slot.is_none());
        assert_eq!(
            w.roster.get(slot).unwrap().unit.actor.position,
            Vec3::new(4351., -1010., -5945.3)
        );
        advance(&mut c, 0, 19)?;
        match line {
            Some(1) => {
                assert!(matches!(c.process, Process::Loading(_)));
                wait_for_world(&mut c)?;
                let m = &c.world().unwrap().mission;
                assert_eq!((m.episode, m.game.judgment), (3, 0));
            }
            Some(2) => assert_eq!(c.process.page(), Some(Page::Items)),
            _ => {
                let g = &c.world().unwrap().mission.game;
                assert_eq!(g.screen, Screen::Playing);
                assert_eq!(g.flags & 1, 0);
            }
        }
    }
    Ok(())
}

impl Campaign {
    /// Set up the final EP3 patrol turn and wait for the lead's distance
    /// alarm to fire on the first field of episode step 6.
    pub(in crate::window::kurenai) fn lose_pursuit_during_camera(&mut self) -> Result<()> {
        let slot = pursuit_opening(self)?;
        let w = self.world_mut().unwrap();
        w.edit_actor(0, ActorEdit::Move(Vec3::new(5710., -1000., -6930.)))?;
        if w.partner.is_some() {
            w.edit_actor(1, ActorEdit::Move(Vec3::new(4640., -1000., -7030.)))?;
        }
        let id = w.roster.get(slot).unwrap().unit.actor.id;
        w.edit_actor(id, ActorEdit::Move(Vec3::new(4330., -1000., -6930.)))?;
        // Layout 0 commands 43–45 wait at the corner, turn and walk to
        // the doorway. Leave the timeout counter and both players idle.
        let patrol = &mut w.roster.get_mut(slot).unwrap().state.patrol;
        patrol.index = 43;
        patrol.flags &= !0x80000000;
        advance(self, 0, 301)?;
        let w = self.world().unwrap();
        let target = &w.roster.get(slot).unwrap().unit.actor;
        assert_eq!(target.stage_position.z, -6480.);
        assert_eq!(target.status_time, 301);
        assert!(!w.mission.game.special_end);
        if let Some(p) = &w.partner {
            assert!(p.visible && p.player.actor.position.distance(target.stage_position) < 700.);
        }
        advance(self, 0, 3)?;
        let w = self.world().unwrap();
        let g = &w.mission.game;
        assert!(g.event_active && g.special_end && w.camera.scripted());
        assert_eq!((g.episode_step, g.step), (6, 100));
        advance(self, 0, 245)?;
        let w = self.world().unwrap();
        let g = &w.mission.game;
        assert!(!w.camera.scripted() && g.event_active);
        assert_eq!((g.screen, g.step), (Screen::GameOver, 106));
        Ok(())
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_lost_pursuit() -> Result<()> {
    let disc = assets()?;
    for (button, page) in [(START, Page::Items), (CROSS, Page::Title)] {
        let mut c = Campaign::with_disc(Arc::clone(&disc), Storage::volatile(), None, true)?;
        c.lose_pursuit_during_camera()?;
        let before = c.save.game.missions[3];
        advance(&mut c, button, 2)?;
        for _ in 0..420 {
            advance(&mut c, 0, 1)?;
            if c.process.page() == Some(page) {
                break;
            }
        }
        assert_eq!(c.process.page(), Some(page));
        assert_eq!(c.save.game.missions[3], before);
        assert_eq!(
            c.movie.as_ref().map(|m| m.part),
            (page == Page::Title).then_some(Part::Title)
        );
    }
    Ok(())
}

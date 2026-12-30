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

use super::*;
use tenchu_kurenai::game::{Exit, Screen};

pub(super) fn running(episode: u8) -> World {
    let mut w = load(episode);
    for _ in 0..4 {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    }
    w
}

fn next(w: &World) -> u8 {
    w.mission.next_episode(&w.roster, &w.player.actor).unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_routes() {
    let mut w = running(0);
    assert_eq!(next(&w), 1);
    for i in 0..w.roster.slot_count() {
        if let Some(e) = w.roster.get_mut(i)
            && e.unit.actor.model_resource != 16
        {
            e.unit.actor.life = 0.;
        }
    }
    assert_eq!(next(&w), 2);
    w.mission.game.end = Some(Exit::Results);
    w.tick(&Default::default(), Default::default(), &mut || 7)
        .unwrap();
    assert_eq!(w.mission.game.screen, Screen::Leaving(Exit::Results));
    assert_eq!(w.mission.game.next_episode, Some(2));

    let mut w = running(6);
    w.mission.score.undetected = false;
    assert_eq!(next(&w), 7);
    w.mission.score.undetected = true;
    assert_eq!(next(&w), 8);
    for id in [7, 8] {
        let mut w = running(id);
        assert_eq!(next(&w), 9);
        assert!(w.player.actor.inventory.add(0x277e, 1));
        assert_eq!(next(&w), 10);
    }
    for (id, alive, dead) in [(12, 14, 13), (15, 16, 17)] {
        let mut w = running(id);
        let slot = if id == 12 {
            0
        } else {
            (0..w.roster.slot_count())
                .find(|&i| {
                    w.roster
                        .get(i)
                        .is_some_and(|e| e.unit.actor.model_resource == 13)
                })
                .unwrap()
        };
        w.roster.get_mut(slot).unwrap().unit.actor.life = 0.;
        assert_eq!(next(&w), alive);
        w.roster.get_mut(slot).unwrap().unit.actor.action_flags |= 0x20;
        assert_eq!(next(&w), dead);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_continue() {
    let mut w = running(15);
    let slot = (0..w.roster.slot_count())
        .find(|&i| {
            w.roster
                .get(i)
                .is_some_and(|e| e.unit.actor.model_resource == 13)
        })
        .unwrap();
    let e = w.roster.get_mut(slot).unwrap();
    let c = &mut e.unit.actor;
    let point = tenchu_assets::kurenai::Start {
        position: c.position.into(),
        yaw: e.unit.model.angles.y,
    };
    let health = c.life;
    assert_ne!(health, w.player.actor.life);
    let m = &mut w.mission;
    m.difficulty = 0;
    m.game.cutscene_status = 4;
    m.game.save(0, w.player.actor.id, w.stage.start);
    m.game.save(1, c.id, point);
    c.life = 2.;
    c.position.x += 500.;
    e.state.think_time = 37;
    e.state.sleep = true;
    w.player.actor.life = 0.;
    w.player.actor.flags |= 0x10000000;
    m.tick_story_control(&w.stage, &w.data, &mut w.player, &Default::default())
        .unwrap();
    m.game.step = 50;
    m.game.fade.remaining = -1;
    w.tick(&Default::default(), Default::default(), &mut || 7)
        .unwrap();
    let e = w.roster.get(slot).unwrap();
    assert_eq!(e.unit.actor.life, health);
    assert_eq!(e.unit.actor.position.to_array(), point.position);
    assert_eq!(e.state.think_time, 0);
    assert_eq!(w.mission.score.continues, 1);
    assert!(!w.mission.game.slots[1].active);
}

use super::*;
use tenchu_kurenai::{
    enemy::Roster,
    mission::{GameMode, Mission},
    player::{Player, Resources},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_creation() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let layout = assets.enemy_layout(0, 2).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(0, 0);
    let mut p = Player::new(&data, stage.start).unwrap();
    m.register_player(&mut p.actor);
    let mut calls = 0;
    let mut roster = Roster::make(layout, &mut m, &mut || {
        calls += 1;
        u16::MAX
    })
    .unwrap();
    assert_eq!((calls, m.enemies.alive), (19, 19));
    roster
        .initialize(&data, &stage, &mut m, |model| model != 16, &mut || 0)
        .unwrap();
    assert_eq!(m.enemies.alive, 12);
    assert!(m.combat.targets.is_empty());
    assert_eq!(roster.add(9, &mut m, &mut || 0).unwrap(), Some(3));
    roster
        .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
        .unwrap();
    assert_eq!(m.combat.targets.len(), 11);
    assert_eq!(
        m.combat.targets[0].id,
        roster.get(18).unwrap().unit.actor.id
    );
    assert!(roster.get(0).is_none());
    roster
        .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
        .unwrap();
    assert_eq!(m.combat.targets.len(), 13);
    assert_eq!(m.combat.poses.len(), 13);
    assert_eq!(m.score.enemies, 12);
    let boss = &roster.get(0).unwrap().unit;
    assert_eq!(boss.actor.status_delay, 49);
    assert_eq!(boss.actor.life, 100.0);
    assert_eq!(boss.weapons.restore, 1);
    let secret = boss.actor.inventory.active()[0];
    assert_eq!((secret.item, secret.count), (10091, 0));
    let guard = roster.get(3).unwrap();
    assert_eq!(guard.state.placement, 9);
    let c = &guard.unit.actor;
    assert_eq!(c.target, Some(p.actor.id));
    assert_eq!(m.combat.targets[11].id, c.id);
    assert_eq!(guard.unit.weapons.flags, 1);
    assert_eq!(
        (c.motion, c.action, c.life, c.inventory.active()[0].item),
        (8, 5, 35.0, 10063)
    );
    assert_eq!(c.inventory.active()[1].count, 4);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_population() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut total = 0;
    let mut dead = 0;
    let mut falling = 0;
    for episode in (0..=17).chain(20..=39) {
        let stage = assets.stage(episode).unwrap();
        for pattern in 0..if episode < 18 { 3 } else { 1 } {
            let layout = assets.enemy_layout(episode, pattern).unwrap();
            data.load_enemies(&assets, &layout).unwrap();
            let mut m = Mission::new(i16::from(episode), 2);
            if episode >= 34 {
                m.mode = GameMode::Survival;
            }
            let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
            for i in roster.layout.initial..roster.layout.placements.len() {
                roster.add(i, &mut m, &mut || 0).unwrap();
            }
            for _ in 0..2 {
                roster
                    .initialize(&data, &stage, &mut m, |_| true, &mut || 1)
                    .unwrap();
            }
            assert_eq!(m.combat.targets.len(), m.enemies.alive as usize);
            for i in 0..roster.slot_count() {
                let Some(e) = roster.get(i) else {
                    continue;
                };
                let c = &e.unit.actor;
                total += 1;
                if c.guard.mode == 53 {
                    assert_eq!((c.life, c.action), (0.0, 0x21));
                    assert!(c.maximum_life > 0.0);
                    dead += 1;
                }
                if episode >= 34 {
                    assert_eq!(c.action == 0x19, i >= roster.layout.initial);
                    if c.action == 0x19 {
                        falling += 1;
                    }
                    if c.definition == 15 {
                        assert_eq!(c.life, 17.5);
                    }
                }
                if c.guard.mode == 45 {
                    assert!(e.state.ignore_rice && m.enemy_control & 0x40 != 0);
                }
                assert!(m.combat.poses[&c.id].bones.iter().all(|b| b.is_finite()));
            }
        }
    }
    assert_eq!((total, dead, falling), (1067, 2, 126));
}

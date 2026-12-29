use super::{Hero, Vec3, assets};
use tenchu_kurenai::{
    combat::Hit,
    items::Rack,
    mission::{HitEvent, Mission},
    player::Control,
    world::World,
};

fn corpse(weapon: u16) -> World {
    let mut w = World::load(
        &assets(),
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.mission = Mission::new(0, 1);
    w.data.definition.base.weapon = weapon;
    w.player.weapons.equip(weapon).unwrap();
    let c = &mut w.player.actor;
    c.definition = 0xb;
    c.life = 0.;
    c.change_action(0x20);
    w
}

fn tick(w: &mut World, draws: &mut usize) {
    let m = &mut w.mission;
    m.hit_events.clear();
    w.player
        .tick(
            &w.data,
            &w.stage,
            &Default::default(),
            Control {
                port: 1,
                ..Default::default()
            },
            m,
            &mut || 0,
        )
        .unwrap();
    m.tick_items(&w.stage, &w.data, &mut w.player, &mut || {
        *draws += 1;
        0
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scroll_drop() {
    let mut w = corpse(0);
    w.player.actor.kaiden_points = 7;
    w.player.actor.inventory.add(0x2713, 1);
    w.player.actor.inventory.add(0x2714, 1);
    let mut release = vec![];
    let mut draws = 0;
    let mut scroll = None;
    for frame in 0..220 {
        tick(&mut w, &mut draws);
        let m = &w.mission;
        for &event in &m.hit_events {
            match event {
                HitEvent::Drop { item, .. } => {
                    release.push((frame, item));
                    let newest = m.items.items.last().unwrap();
                    assert_eq!(newest.mode, 5);
                    assert_eq!(newest.body.position, w.player.model.bone_position(1));
                }
                HitEvent::ItemEffect { kind: 0x85, item } => {
                    assert!(scroll.replace((frame, item)).is_none());
                    let a = m.items.item(item).unwrap();
                    assert_eq!((a.code, a.stored_count, a.frames), (0x277d, 7, 3600));
                    assert_eq!(a.body.flags & 0x80044, 0x80044);
                }
                _ => (),
            }
        }
    }
    let t = release[0].0;
    assert_eq!(release, [(t, 0x277d), (t + 1, 0x2713), (t + 2, 0x2714)]);
    assert_eq!(draws, 3);
    let m = &mut w.mission;
    let (frame, id) = scroll.unwrap();
    let a = m.items.item(id).unwrap();
    assert_eq!(a.frames, 3600 - (219 - frame) as i16);
    let pos = a.body.position;
    let chest = m.items.items.iter().find(|a| a.code == 0x2774).unwrap();
    assert_eq!((chest.stored_code, chest.stored_count), (0x2714, 1));
    assert!(m.items.items.iter().all(|a| a.body.flags & 4 != 0));
    let models = w
        .item_models(pos - Vec3::Y * 200., pos)
        .map(|m| (m.slot, m.index))
        .collect::<Vec<_>>();
    assert!(models.contains(&(78, 109)));
    assert!(models.contains(&(78, 100)));
    let m = &mut w.mission;
    m.items.item_mut(id).unwrap().frames = 0;
    m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
    assert!(m.combat.object(Some(id)).is_none());
    for _ in 0..44 {
        m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
    }
    assert!(m.items.item(id).is_none());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_drop() {
    for (weapon, code, take) in [(20, 0x2765, true), (19, 0x2766, false), (25, 0x2767, true)] {
        let mut w = corpse(weapon);
        w.player.actor.id = 0x101;
        let mut draws = 0;
        for _ in 0..220 {
            tick(&mut w, &mut draws);
            if w.mission
                .hit_events
                .iter()
                .any(|e| matches!(e,HitEvent::DropWeapon{item,..} if *item==code))
            {
                break;
            }
        }
        let m = &mut w.mission;
        let a = m.items.items.iter().find(|a| a.code == code).unwrap();
        assert_eq!(a.body.flags & 0x46, 0x46);
        assert!(!a.visible);
        let id = a.id;
        let mut active = 0;
        for _ in 0..8 {
            m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
            if let Hit::Cylinder {
                center,
                radius,
                height,
                ..
            } = m.combat.object(Some(id)).unwrap().body
            {
                assert_eq!(
                    (center, radius, height),
                    (w.player.actor.stage_position, 20., 10.)
                );
                active += 1;
            }
        }
        assert_eq!(active, 2);
        if take {
            let mut start = w.stage.start;
            start.position = w.player.actor.stage_position.into();
            let mut taker = tenchu_kurenai::player::Player::new(&w.data, start).unwrap();
            m.register_player(&mut taker.actor);
            for _ in 0..70 {
                m.combat.contacts(0);
                taker
                    .tick(
                        &w.data,
                        &w.stage,
                        &Default::default(),
                        Control::default(),
                        m,
                        &mut || 0,
                    )
                    .unwrap();
                m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
            }
            assert_eq!(
                taker.actor.inventory.count(code),
                if code == 0x2765 { 3 } else { 1 }
            );
        } else {
            w.player.actor.life = 1.;
        }
        m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
        assert!(m.items.item(id).is_none());
        assert!(m.combat.object(Some(id)).is_none());
        assert_eq!(w.player.weapons.primary.kind, if take { 0 } else { weapon });
        assert_eq!(w.player.actor.flags & 0x400000 != 0, take);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_take_scroll() {
    use tenchu_kurenai::player::Player;
    let mut w = corpse(0);
    w.player.actor.id = 0x101;
    w.player.actor.kaiden_points = 4;
    let mut draws = 0;
    for _ in 0..180 {
        tick(&mut w, &mut draws);
    }
    assert_eq!(draws, 1);
    let m = &mut w.mission;
    let scroll = m.items.items.first().unwrap();
    assert_eq!(scroll.code, 0x277c);
    let mut start = w.stage.start;
    start.position = scroll.body.position.into();
    let mut taker = Player::new(&w.data, start).unwrap();
    m.register_player(&mut taker.actor);
    let mut effect = 0;
    for _ in 0..75 {
        m.hit_events.clear();
        m.combat.contacts(0);
        taker
            .tick(
                &w.data,
                &w.stage,
                &Default::default(),
                Control::default(),
                m,
                &mut || 0,
            )
            .unwrap();
        effect += usize::from(m.hit_events.contains(&HitEvent::SimpleEffect(0x35)));
        m.tick_items(&w.stage, &w.data, &mut taker, &mut || 0);
    }
    assert_eq!(effect, 1);
    assert_eq!(taker.actor.kaiden_points, 4);
    assert_eq!(m.score.scrolls, [0, 0, 0, 1, 0]);
    assert!(m.items.items.is_empty());
}

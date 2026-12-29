use super::*;
use tenchu_kurenai::input::TRIANGLE;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_caltrop_scatter_heading() {
    fixture(|stage, data, _, control| {
        let launch = |count, choice| {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.change_action(0x61);
            player.item.code = 0x2714;
            for tick in 0..40 {
                player
                    .tick(data, stage, &Port::default(), control, &mut m, &mut || 0)
                    .unwrap();
                if tick == 0 {
                    let mut expected = m.random;
                    assert_eq!(expected.integer(3, count), choice);
                    let mut reads = 0;
                    m.tick_items(stage, data, &mut player, &mut || {
                        reads += 1;
                        count
                    });
                    assert_eq!(reads, 1);
                    assert_eq!(m.random, expected);
                } else {
                    m.tick_items(stage, data, &mut player, &mut || 0);
                }
                if m.combat.spikes.len() == 4 {
                    let velocities: [Vec3; 4] = std::array::from_fn(|i| {
                        m.items.item(m.combat.spikes[i].id).unwrap().body.velocity
                    });
                    if velocities.iter().all(|v| v.with_y(0.).length() > 1.) {
                        return velocities;
                    }
                }
            }
            panic!("Caltrops did not launch");
        };

        let normal = launch(0, 0);
        assert_eq!(launch(0x8000, 1), normal);
        assert_eq!(launch(0xffff, 2), normal);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_caltrops() {
    fixture(|stage, data, mut player, control| {
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        player.actor.inventory.add(0x2714, 1);
        let mut port = Port::default();
        let mut first = None;
        let mut settled = None;
        let mut pulses = Vec::new();
        for tick in 0..139 {
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            if m.items.items.iter().any(|i| i.body.flags & 0x100 != 0) {
                first.get_or_insert(tick);
            }
            if let Some(cluster) = m.combat.targets.first() {
                settled.get_or_insert(tick);
                if let Hit::Cylinder { radius, .. } = cluster.strike.hits[0] {
                    pulses.push((tick, radius));
                }
            }
        }
        let ayame = i32::from(data.definition.hero == Hero::Ayame);
        assert_eq!(first, Some(27 + 2 * ayame));
        assert_eq!(settled, Some(64 + 4 * ayame));
        let radius = if ayame == 0 { 50.382248 } else { 58.329468 };
        assert_eq!(
            pulses,
            (66 + 4 * ayame..139)
                .step_by(4)
                .map(|t| (t, radius))
                .collect::<Vec<_>>()
        );
        assert_eq!(m.combat.attack_id, 6);
        assert_eq!(m.combat.spikes.len(), 4);
        let spike = m.combat.spikes[0];
        let cluster = m.combat.targets[0];
        for (p, hit) in [
            (cluster.position + Vec3::Z * 30., None),
            (spike.position, Some(spike.id)),
        ] {
            let object = m.combat.players[0].as_mut().unwrap();
            object.position = p;
            object.body = Hit::Cylinder {
                center: p,
                offset: Vec3::ZERO,
                radius: 1.,
                height: -30.,
            };
            assert!(cluster.strike.hits[0].intersects(object.body));
            m.combat.contacts(0);
            assert_eq!(m.combat.players[0].unwrap().last_hit, hit);
        }
        player.actor.read_contact(&mut m.combat, true);
        m.damage_hit(
            &mut player.actor,
            &mut player.model,
            stage,
            0,
            &data.rates,
            &mut || 0,
        );
        for _ in 0..3 {
            m.tick_items(stage, data, &mut player, &mut || 0);
        }
        assert!(m.combat.object(Some(spike.id)).is_none());
        assert_eq!(m.combat.spikes.len(), 3);
        assert_eq!(m.combat.targets[0].strike.id, 7);
        assert_eq!(m.combat.targets[0].spikes[0], None);
        assert!(m.combat.targets[0].radius < radius);
        m.items.delete_all = true;
        for _ in 0..2 {
            m.tick_items(stage, data, &mut player, &mut || 0);
        }
        assert!(m.combat.targets.is_empty());
        assert!(m.combat.spikes.is_empty());
        assert!(m.items.items.is_empty());
    });
}

use super::{
    Hero, Pad, Port, Vec3, World, party,
    traps::{actor, advance},
};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{SQUARE, TRIANGLE},
    player::unlocked_abilities,
    world::ActorEdit,
};

fn courtyard(hero: Hero, owner: usize, coop: bool) -> Result<(World, usize)> {
    let first = if owner == 0 { hero } else { hero.other() };
    let mut w = party(0, false, 0, first, coop);
    let idle = Port::default();
    for _ in 0..6 {
        advance(&mut w, owner, &idle)?;
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control |= 1;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    let start = Vec3::new(3470., -1300., -1270.);
    w.edit_actor(owner, ActorEdit::Move(start))?;
    if coop {
        w.edit_actor(1 - owner, ActorEdit::Move(start + Vec3::X * 350.))?;
    }
    let placement = w
        .actor_templates()
        .find_map(|(i, d)| (1000..5100).contains(&d.category).then_some(i))
        .unwrap();
    let pos = start - Vec3::new(0.866, 0., -0.5) * 105.;
    let id = w.spawn_actor(placement, pos, 0, &mut || 7)?;
    let guard = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
    guard.flags |= 0x8000;
    guard.guard.enabled = false;
    guard.change_action(1);
    guard.update_contact(&mut w.mission.combat, false);
    for _ in 0..68 {
        advance(&mut w, owner, &idle)?;
    }
    let p = if owner == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    p.actor.rotation.y = std::f32::consts::PI;
    p.model.set_direction(p.actor.rotation);
    p.actor.abilities = unlocked_abilities(hero, 2);
    Ok((w, id))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_turn_attack_spikes() -> Result<()> {
    for hero in [Hero::Rin, Hero::Ayame] {
        for (owner, coop) in [(0, false), (0, true), (1, true)] {
            let (mut w, guard) = courtyard(hero, owner, coop)?;
            let mut port = Port::default();
            let circle = [[127, 0], [255, 127], [127, 255], [0, 127]];
            for field in 0..39 {
                port.update(Pad {
                    left: circle.get(field).copied().unwrap_or([127; 2]),
                    buttons: if field == 4 { SQUARE } else { 0 },
                    ..Pad::default()
                });
                advance(&mut w, owner, &port)?;
                let p = actor(&w, owner).0;
                if field == 4 {
                    assert_eq!((p.matched_commands, p.actor.action), (1, 0x35));
                }
                if p.actor.strike.hit_object.is_some() {
                    assert_eq!(p.actor.strike.hit_object, Some(guard));
                }
            }
            assert_eq!(actor(&w, owner).0.model.index, 32);
            let start = world_state(&w)?;
            // Player_Turn_Attack only accepts Triangle before motion index 33.
            for press in [40, 39] {
                if press == 39 {
                    w.restore(start.decode()?)?;
                }
                let mut port = Port::default();
                let follow = if hero == Hero::Rin { 107 } else { 104 };
                for field in 39..=follow {
                    port.update(Pad {
                        buttons: if field == press {
                            TRIANGLE
                        } else if field >= 100 {
                            SQUARE
                        } else {
                            0
                        },
                        ..Pad::default()
                    });
                    advance(&mut w, owner, &port)?;
                    let p = actor(&w, owner).0;
                    if press == 40 {
                        assert_ne!(p.actor.action, 0x61);
                    } else if field == 73 {
                        assert_eq!((p.item.code, p.actor.step), (0x273a, 3));
                        let shot = w.mission.items.item(p.item.held.unwrap()).unwrap();
                        assert_eq!(shot.owner, Some(owner));
                        assert!(shot.rope.is_some());
                    } else if field == follow {
                        assert_eq!((p.actor.action, p.actor.step), (0x33, 0));
                        assert!(w.mission.score.no_items);
                    }
                }
            }
        }
    }
    Ok(())
}

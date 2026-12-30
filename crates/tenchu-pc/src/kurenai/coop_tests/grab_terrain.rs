use super::super::load;
use super::{Control, Hero, Pad, Port, Vec3, World, arena_players, place_hero};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;
use tenchu_kurenai::{
    collision::{Query, Search},
    input::R1,
    world::ActorEdit,
};

// Queue the attack in the decision task. Enemy_OffsetCheck must still
// evaluate the receiver, reach, facing, height and collision on this field.
fn grab_command(w: &mut World, slot: usize, victim: usize, distance: f32) {
    let enemy = w.roster.get_mut(slot).unwrap();
    let c = &mut enemy.unit.actor;
    c.flags = (c.flags | 0x80008000) & !0x30000;
    c.target = Some(victim);
    c.target_distance = distance;
    c.behavior_state = 17;
    c.change_action(1);
    c.think(0);
    c.step = 4;
    c.behavior_step = 60;
    enemy.state.behavior_time = 50;
    enemy.state.movement_buttons = 0x20;
    w.mission.enemy_control &= !1;
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_grab_on_ledge() -> Result<()> {
    // Move the same grab ten units at a time towards the arena's drop.
    for coop in [false, true] {
        let victim = usize::from(coop);
        for (z, recovery) in [(-8330, 372), (-8320, 94), (-8310, 59)] {
            let mut w = arena_players(29, Hero::Ayame, coop);
            let tick = |w: &mut World| w.tick(&Port::default(), Control::default(), &mut || 7);
            let point = w.floor_below(Vec3::new(20702., -2230., z as f32)).unwrap();
            w.edit_actor(0x100, ActorEdit::Move(point))?;
            place_hero(
                &mut w,
                victim,
                Vec3::new(point.x, -2200., point.z - 56.),
                PI,
            );
            let boss = &mut w.roster.get_mut(0).unwrap().unit;
            boss.actor.rotation.y = 0.;
            boss.model.set_direction(boss.actor.rotation);
            boss.actor.update_contact(&mut w.mission.combat, false);
            w.mission.enemy_control |= 1;
            tick(&mut w)?;
            grab_command(&mut w, 0, victim, 56.);
            for field in 0..=recovery {
                tick(&mut w)?;
                w.mission.enemy_control |= 1;
                let boss = &w.roster.get(0).unwrap().unit;
                let player = w.partner.as_ref().map_or(&w.player, |p| &p.player);
                let pair = (boss.actor.action, player.actor.action);
                let links = (boss.actor.offset_partner, player.actor.offset_partner);
                match (field, z) {
                    (0, _) => assert_eq!(pair, (0x42, 0x43)),
                    (1, _) => assert_eq!(links, (Some(victim), Some(0x100))),
                    (3, -8310) => assert_eq!(pair, (0x19, 0x49)),
                    (37, -8320) => {
                        assert_eq!(pair, (0x42, 0x43));
                        assert!(boss.model.translation.y - player.model.translation.y > 60.);
                    }
                    (38, -8320) => assert_eq!(pair, (0x49, 0x49)),
                    _ => (),
                }
                if field == recovery {
                    assert_eq!(pair, (1, 1));
                    assert_eq!(links, (None, None));
                    assert_eq!(player.actor.life < 100., z == -8330);
                    if coop {
                        assert_eq!(w.player.actor.life, 100.);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_grab_at_door() -> Result<()> {
    for victim in 0..2 {
        for open in [false, true] {
            let mut w = load(7, false);
            let tick = |w: &mut World| w.tick(&Port::default(), Control::default(), &mut || 7);
            for _ in 0..8 {
                tick(&mut w)?;
            }
            w.mission.game.flags = 0;
            w.mission.game.judgment = 2;
            w.mission.enemy_control |= 1;
            let player = Vec3::new(13640., -2000., -970.);
            let other = player + Vec3::X * 85.;
            w.edit_actor(victim, ActorEdit::Move(player))?;
            place_hero(
                &mut w,
                victim,
                player,
                if open { -FRAC_PI_2 } else { FRAC_PI_2 },
            );
            // Use the stage's BS08 template while the story actor sleeps.
            let slot = w.spawn_actor(0, other, 90, &mut || 7)? - 0x100;
            for _ in 0..2 {
                tick(&mut w)?;
            }
            let mut pads = [Port::default(), Port::default()];
            for field in 0..=15 {
                if field == 7 {
                    // Turn after crouching for a peek. Turning on approach
                    // opens the door. Both poses match at the grab check.
                    place_hero(&mut w, victim, player, -FRAC_PI_2);
                }
                if field == 15 {
                    grab_command(&mut w, slot, victim, 85.);
                }
                pads[victim].update(Pad {
                    buttons: R1,
                    ..Default::default()
                });
                w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
            }
            let boss = &w.roster.get(slot).unwrap().unit.actor;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let query = Query {
                mask: 0x840000,
                exclude: 0,
                player: false,
            };
            let trace = query.search(
                &w.stage.groups,
                player - Vec3::Y * 60.,
                other - player,
                Search::Nearest {
                    radius: boss.radius,
                },
            );
            assert_eq!(trace.line.is_none(), open);
            assert_eq!(boss.target, Some(victim));
            assert_eq!(boss.action == 0x42, open);
            assert_eq!(heroes[victim].action, if open { 0x43 } else { 8 });
            assert_ne!(heroes[1 - victim].action, 0x43);
        }
    }
    Ok(())
}

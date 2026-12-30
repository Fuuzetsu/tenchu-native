use super::{
    Control, Hero, Pad, Port, R2, Vec3, World, party,
    traps::{actor, advance, face},
};
use crate::kurenai::checkpoint_tests::world_state;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{Mapping, SQUARE, TRIANGLE},
    world::ActorEdit,
};

fn door(owner: usize) -> Result<World> {
    let hero = if owner == 0 { Hero::Rin } else { Hero::Ayame };
    let mut w = party(7, false, 0, hero, owner == 1);
    for _ in 0..8 {
        advance(&mut w, owner, &Port::default())?;
    }
    w.mission.enemy_control = 1;
    w.mission.game.flags = 0;
    let p = if owner == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    let bag = &mut p.actor.inventory;
    assert!(bag.add(0x2748, 1));
    bag.selected = bag.active().iter().position(|i| i.item == 0x2748).unwrap() as i8;
    bag.last_cursor = bag.selected;
    face(&mut w, owner, -FRAC_PI_2);
    w.edit_actor(owner, ActorEdit::Move(Vec3::new(13570., -2000., -970.)))?;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_snare_on_door_closure() -> Result<()> {
    for (owner, toggle) in [(0, false), (0, true), (1, true)] {
        let mut w = door(owner)?;
        let mut ctrl = Control::default();
        let (lock, throw) = if toggle {
            ctrl.pad.toggle_lock = true;
            ctrl.pad.mapping = Mapping::new([0, 1, 5, 3, 4, 2, 6, 7]).unwrap();
            (TRIANGLE, R2)
        } else {
            (R2, TRIANGLE)
        };
        let tick = |w: &mut World, port: &Port| {
            if owner == 0 {
                w.tick(port, ctrl, &mut || 7)
            } else {
                w.tick_coop(
                    [&Port::default(), port],
                    [Control::default(), ctrl],
                    &mut || 7,
                )
            }
        };
        // Walk up to the door and back out with R2. Switch out of lock
        // while spending the last snare and keep it drawn.
        let mut pad = Port::default();
        for t in 0..73 {
            let locking = if toggle { matches!(t, 0 | 48) } else { t < 48 };
            pad.update(Pad {
                buttons: (if locking { lock } else { 0 }) | if t >= 48 { throw } else { 0 },
                left: match t {
                    0..=15 => [127, 0],
                    23..=43 => [127, 255],
                    _ => [127; 2],
                },
                ..Pad::default()
            });
            tick(&mut w, &pad)?;
            assert_eq!(w.stage.groups[0].flags & 0x10 != 0, t >= 9);
            assert_eq!(actor(&w, owner).0.input.lock_on, toggle && t < 48);
        }
        let p = actor(&w, owner).0;
        let slot = p.item.held.unwrap();
        assert_eq!((p.actor.step, p.camera_action), (3, 0x25));
        assert_eq!(p.actor.inventory.count(0x2748), 0);
        let drawn = world_state(&w)?;
        let mut cancel = pad.clone();
        cancel.update(Pad {
            buttons: throw | SQUARE,
            ..Pad::default()
        });
        tick(&mut w, &cancel)?;
        let p = actor(&w, owner).0;
        assert_eq!((p.actor.step, p.actor.inventory.count(0x2748)), (9, 1));
        cancel.update(Pad::default());
        tick(&mut w, &cancel)?;
        assert!(w.mission.items.item(slot).is_none());

        for release in [74, 75, 76] {
            w.restore(drawn.decode()?)?;
            let mut input = pad.clone();
            let launch = release + 16;
            for t in 73..=release + 88 {
                input.update(Pad {
                    buttons: if t < release { throw } else { 0 },
                    ..Pad::default()
                });
                tick(&mut w, &input)?;
                assert_eq!(w.stage.groups[0].flags & 0x10 != 0, t < 91);
                if t == launch {
                    let item = w.mission.items.item(slot).unwrap();
                    let point = item.aim_point.unwrap();
                    // The item callback follows the door update even
                    // on field 91, which starts with the door open.
                    assert_eq!(point.x.round(), if t < 91 { 13998. } else { 13670. });
                    let vy = if t < 91 { 11.09 } else { 4.66 };
                    assert!((item.body.velocity.y - vy).abs() < 0.01);
                } else if t == launch + 2 {
                    let item = w.mission.items.item(slot).unwrap();
                    assert_ne!(item.body.flags & 0x400, 0);
                    assert_eq!(
                        item.body.position.y.round(),
                        if launch < 91 { -2086. } else { -2105. }
                    );
                } else if t == launch + 3 {
                    assert_eq!(actor(&w, owner).0.actor.step, 8);
                }
            }
            let c = &actor(&w, owner).0.actor;
            assert_eq!((c.action, c.step, c.inventory.count(0x2748)), (1, 0, 0));
            assert!(w.mission.items.item(slot).is_none());
        }
    }
    Ok(())
}

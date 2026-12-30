//! Team Continue at the destination selected by the story hero.
use super::{
    Hero, Pad, Port, Vec3, World, party, place_hero,
    traps::{actor, advance},
};
use tenchu_assets::Result;
use tenchu_kurenai::{
    game::Screen,
    input::{CIRCLE, R1},
    world::ActorEdit,
};

const POOL: Vec3 = Vec3::new(4225., -960., -3078.);

fn start(episode: u8, coop: bool) -> Result<World> {
    let mut w = party(episode, false, 0, Hero::Rin, coop);
    for _ in 0..20 {
        advance(&mut w, 0, &Port::default())?;
    }
    w.mission.difficulty = 0;
    w.mission.game.flags = 0;
    w.mission.practice.stealth = true;
    w.mission.enemy_control |= 1;
    Ok(w)
}

fn snorkel(w: &mut World, owner: usize) -> Result<()> {
    let mut pad = Port::default();
    for t in 0..130 {
        pad.update(Pad {
            buttons: if t >= 90 { R1 } else { 0 },
            ..Default::default()
        });
        advance(w, owner, &pad)?;
    }
    let c = &actor(w, owner).0.actor;
    assert_eq!((c.action, c.step, c.motion), (0x5b, 4, 0xc8));
    assert!(c.deep_water(&w.stage));
    Ok(())
}

fn accept(w: &mut World) -> Result<()> {
    let mut pad = Port::default();
    for _ in 0..500 {
        let g = &w.mission.game;
        let accept = g.screen == Screen::Continue && g.prompt_alpha >= 128. && g.step == 2;
        pad.update(Pad {
            buttons: if accept { CIRCLE } else { 0 },
            ..Default::default()
        });
        advance(w, 0, &pad)?;
        if w.mission.score.continues == 1 {
            return Ok(());
        }
    }
    Err("Continue did not restore the checkpoint".into())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_continue_swimmer_after_pit() -> Result<()> {
    for swimmer in [0, 1] {
        let mut w = start(5, true)?;
        w.edit_actor(swimmer, ActorEdit::Move(POOL))?;
        snorkel(&mut w, swimmer)?;
        if swimmer == 1 {
            w.edit_actor(0, ActorEdit::Move(Vec3::new(6625., -1000., -4525.)))?;
            w.mission.game.record_position(&w.stage, &w.player);
        }
        w.edit_actor(
            1 - swimmer,
            ActorEdit::Move(Vec3::new(6750., -1599., -4650.)),
        )?;
        accept(&mut w)?;
        let c = &actor(&w, swimmer).0.actor;
        assert_eq!(c.action, if swimmer == 0 { 0x5b } else { 1 });
        for _ in 0..130 {
            advance(&mut w, 0, &Port::default())?;
        }
        assert_eq!(w.mission.game.screen, Screen::Playing);
        for i in 0..2 {
            let c = &actor(&w, i).0.actor;
            assert_eq!(c.life, c.maximum_life);
            assert_eq!(c.deep_water(&w.stage), swimmer == 0);
            assert_eq!(c.action, if swimmer == 0 { 0x5b } else { 1 });
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_continue_water_depth() -> Result<()> {
    for (episode, coop) in [(5, false), (5, true), (7, true)] {
        let mut w = start(episode, coop)?;
        let bank = episode == 7;
        if coop {
            let pond = if bank {
                Vec3::new(3975., -938., -7250.)
            } else {
                POOL
            };
            w.edit_actor(1, ActorEdit::Move(pond))?;
        }
        let at = if bank {
            Vec3::new(4038., -938., -7088.)
        } else {
            POOL + Vec3::X * 100.
        };
        w.edit_actor(0, ActorEdit::Move(at))?;
        if bank {
            place_hero(&mut w, 0, at, -std::f32::consts::FRAC_PI_2);
        }
        snorkel(&mut w, usize::from(coop))?;
        assert!(w.player.actor.deep_water(&w.stage));
        w.player.actor.life = 0.;
        w.player.actor.change_action(0x5e);
        accept(&mut w)?;
        assert_eq!(w.player.actor.action, 0x5b);
        if let Some(p) = &w.partner {
            let c = &p.player.actor;
            if bank {
                // Material 15 also covers the sloped bank. Its four heights
                // differ by 62, outside Player_DeepWaterCheck's five-unit range.
                let quad = tenchu_kurenai::ground::Ground::new(&w.stage)
                    .quad(c.position)
                    .unwrap();
                assert_eq!(w.stage.attributes[quad.attribute as u8 as usize], 15);
                assert_eq!(c.action, 1);
            } else {
                assert_eq!((c.action, c.step, c.motion), (0x5b, 2, 0xc5));
            }
        }
        for _ in 0..100 {
            advance(&mut w, 0, &Port::default())?;
        }
        assert!(w.player.actor.deep_water(&w.stage));
        assert_eq!(w.player.actor.action, 0x5b);
        if coop {
            let c = &actor(&w, 1).0.actor;
            assert!(c.deep_water(&w.stage));
            assert_eq!(c.action, 0x5b);
        }
    }
    Ok(())
}

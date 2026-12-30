//! Minimap checkpoints at actual route and camera handoffs.
use super::{Control, Hero, Pad, Port, Vec3, World, party, place_hero};
use tenchu_assets::Result;
use tenchu_kurenai::input::{SELECT, START};

fn advance(w: &mut World, fields: usize, buttons: impl Fn(usize) -> [u16; 2]) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    for i in 0..fields {
        for (port, buttons) in ports.iter_mut().zip(buttons(i)) {
            port.update(Pad {
                buttons,
                ..Default::default()
            });
        }
        if w.partner.is_some() {
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        } else {
            w.tick(&ports[0], Control::default(), &mut || 7)?;
        }
    }
    Ok(())
}

fn skip(field: usize) -> [u16; 2] {
    [if field % 4 == 1 { START } else { 0 }, 0]
}

fn open(w: &mut World) -> Result<()> {
    advance(w, 40, |i| [if i == 2 { SELECT } else { 0 }; 2])
}

pub(super) fn opening(episode: u8, coop: bool) -> Result<World> {
    let mut w = party(episode, true, 0, Hero::for_episode(episode).unwrap(), coop);
    advance(&mut w, 63, skip)?;
    w.mission.enemy_control = 1;
    Ok(w)
}

fn pursuit(w: &mut World) -> Result<()> {
    use std::f32::consts::FRAC_PI_2;
    place_hero(w, 0, Vec3::new(12155., -1600., -10850.), FRAC_PI_2);
    advance(w, 96, skip)?;
    assert_eq!(
        (w.mission.game.episode_step, w.mission.game.judgment),
        (4, 1)
    );
    // Isolate the last approach. The task still runs the JP event camera,
    // retires the pursued NPC and releases the controls itself.
    let slot = w.mission.game.targets[1].unwrap();
    let target = &mut w.roster.get_mut(slot).unwrap().unit;
    let point = Vec3::new(4145., -1010., -6340.);
    target.model.set_position(point);
    target.actor.position = point;
    target.actor.stage_position = point;
    place_hero(w, 0, point - Vec3::Z * 220., 0.);
    advance(w, 168, |_| [0; 2])?;
    assert!(w.roster.get(slot).unwrap().state.sleep);
    assert_eq!(
        (w.mission.game.episode_step, w.mission.game.judgment),
        (8, 2)
    );
    Ok(())
}

pub(crate) fn route_map(episode: u8, coop: bool) -> Result<World> {
    let mut w = opening(episode, coop)?;
    if episode == 3 {
        pursuit(&mut w)?;
    } else if episode == 10 && coop {
        // Reaching H on P2 changes the visible floor only.
        place_hero(&mut w, 1, Vec3::new(2350., -999., -2800.), 0.);
    }
    open(&mut w)?;
    Ok(w)
}

fn check_map(w: &World, i: usize, pieces: &[u8], goal: Option<[f32; 2]>) {
    let quads = w.minimap_quads(i, false);
    let alpha = if w.mission.game.paused { 64 } else { 128 };
    let pages = quads
        .iter()
        .filter(|q| q.page >= tenchu_assets::kurenai::ui::RELOADED);
    assert_eq!(pages.map(|q| q.color[0][3]).collect::<Vec<_>>(), pieces);
    let mut icons = quads
        .iter()
        .filter(|q| q.page == 4 && matches!(q.uv[0], [224., 32.] | [160., 96.]));
    if let Some(point) = goal {
        let icon = icons.next().unwrap();
        assert_eq!(icon.xy[0], point);
        let (uv, color) = if point == H {
            ([160., 96.], [96, 16, 16, alpha])
        } else {
            ([224., 32.], [128, 128, 128, alpha])
        };
        assert_eq!((icon.uv[0], icon.color[0]), (uv, color));
    }
    assert!(icons.next().is_none());
}

// Top left of each goal sprite after the Japanese map's fixed-point conversion.
const H: [f32; 2] = [176.75, 111.4375];
const BELL_EXIT: [f32; 2] = [381.3125, 61.9375];

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mission_map_goals() -> Result<()> {
    for coop in [false, true] {
        for ep in [3, 4, 9] {
            let mut w = opening(ep, coop)?;
            let pages = if ep == 9 {
                [16, 64, 64, 16, 64]
            } else {
                [64; 5]
            };
            open(&mut w)?;
            for i in 0..=usize::from(coop) {
                check_map(&w, i, &pages, None);
            }
            let exit = if ep == 3 {
                pursuit(&mut w)?;
                open(&mut w)?;
                [93.3125, 79.5]
            } else {
                w.mission.difficulty = 0;
                if ep == 4 {
                    [93.4375, 58.3125]
                } else {
                    BELL_EXIT
                }
            };
            for i in 0..=usize::from(coop) {
                check_map(&w, i, &pages, Some(exit));
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mission_map_bell_annex() -> Result<()> {
    use crate::kurenai::checkpoint_tests::{compare, world_state};
    for coop in [false, true] {
        let mut w = route_map(10, coop)?;
        assert_eq!(
            (w.mission.game.episode_step, w.mission.game.judgment),
            (2, 1)
        );
        check_map(&w, 0, &[16, 64, 64, 16, 64], Some(H));
        if let Some(p) = &w.partner {
            assert_eq!(
                w.stage.events[1].lookup(p.player.actor.stage_position.into()),
                72
            );
            check_map(&w, 1, &[64, 16, 16, 64, 16], Some(H));
        }
        w.mission.game.paused = true;
        advance(&mut w, 2, |_| [SELECT; 2])?;
        check_map(&w, 0, &[8, 32, 32, 8, 32], Some(H));
        w.mission.game.paused = false;

        // The lead has to enter H. The shared scene closes both maps, so
        // the next Select reopens either one with the annex removed.
        place_hero(&mut w, 0, Vec3::new(2260., -999., -2800.), 0.);
        advance(&mut w, 14, |_| [0; 2])?;
        check_map(&w, 0, &[64, 16, 16, 64, 16], Some(H));
        let before = world_state(&w)?;
        let cross = |w: &mut World| -> Result<()> {
            place_hero(w, 0, Vec3::new(2350., -999., -2800.), 0.);
            advance(w, 96, skip)?;
            assert_eq!(
                (w.mission.game.episode_step, w.mission.game.judgment),
                (2, 2)
            );
            for i in 0..=usize::from(coop) {
                assert!(w.minimap_quads(i, false).is_empty());
            }
            open(w)?;
            for i in 0..=usize::from(coop) {
                check_map(w, i, &[64, 16, 16], Some(BELL_EXIT));
            }
            Ok(())
        };
        cross(&mut w)?;
        let after = world_state(&w)?;
        w.restore(before.decode()?)?;
        cross(&mut w)?;
        compare(&w, &after, 10, 136)?;
    }
    Ok(())
}

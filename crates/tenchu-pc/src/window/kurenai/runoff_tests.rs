use super::{
    Control, Result, UNITS,
    screen_tests::{changed, check_views, coop, draw, draw_tracks},
    weather_tests::{checkpoint, step},
};
use crate::{
    settings::{Blood, BloodStyle},
    window::kurenai::tracks::Tracks,
};
use glam::Vec3;
use tenchu_kurenai::{
    particles::render::{spray_segments, stains},
    player::View,
    world::ActorEdit,
};

pub(in crate::window::kurenai) fn hit(w: &mut super::World, start: Vec3) -> Result<()> {
    w.edit_actor(w.player.actor.id, ActorEdit::Move(start))?;
    w.tick_coop([&Default::default(); 2], [Control::default(); 2], &mut || 7)?;
    let guard = &w.roster.get(6).unwrap().unit.actor;
    let c = &mut w.player.actor;
    c.life = 5.;
    c.change_action(0x20);
    c.damage.flags = 1;
    c.damage.source = Some(guard.id);
    c.damage.owner = Some(guard.id);
    c.damage.category = guard.category;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_blood_runoff() -> Result<()> {
    for (wall, start) in [
        (true, Vec3::new(17226., -1000., -8800.)),
        (false, Vec3::new(17125., -1075., -8260.)),
    ] {
        let (mut g, assets, mut w) = coop()?;
        hit(&mut w, start)?;
        let b = Blood {
            runoff: true,
            retain_original: true,
            ground: if wall {
                BloodStyle::Original
            } else {
                BloodStyle::Modern
            },
            ..Blood::default()
        };
        let mut wet = Tracks::default();
        let mut dry = Tracks::default();
        let mut restored = None::<Tracks>;
        let mut crossed = false;
        let mut slope = false;
        for field in 0..128 {
            step(&mut w)?;
            if field == 30 {
                let before = postcard::to_allocvec(&wet).unwrap();
                w.mission.game.paused = true;
                wet.stains.advance(&w, &b);
                w.mission.game.paused = false;
                assert_eq!(postcard::to_allocvec(&wet).unwrap(), before);
            }
            wet.stains.advance(&w, &b);
            dry.stains.advance(&w, &Blood { runoff: false, ..b });
            crossed |= spray_segments(&w).any(|[a, b]| a.x < 17245. && b.x >= 17245.);
            slope |= stains(&w).any(|p| p.normal().y.abs() < 0.8);
            if let Some(ref mut restored) = restored {
                restored.stains.advance(&w, &b);
            }
            if field == 30 {
                let sample = postcard::to_allocvec(&wet).unwrap();
                restored = Some(postcard::from_bytes(&sample).unwrap());
                wet.stains.advance(&w, &b);
                assert_eq!(postcard::to_allocvec(&wet).unwrap(), sample);
            }
        }
        let trails = wet.stains.trails(&b).map(|(t, _)| t).collect::<Vec<_>>();
        assert_eq!(
            postcard::to_allocvec(&wet).unwrap(),
            postcard::to_allocvec(&restored.unwrap()).unwrap()
        );
        assert_eq!(dry.stains.trails(&b).count(), 0);
        assert_eq!(crossed, wall);
        assert_eq!(slope, !wall);
        let first = trails.last().unwrap();
        let last = trails.iter().find(|p| p.seed == first.seed).unwrap();
        // The first track runs down the gate or across the approach,
        // depending on where the JP hit effect was delivered.
        assert!(last.position.y > first.position.y + 10. * UNITS);
        if wall {
            assert_eq!(first.position.x, 17245. * UNITS);
            assert_eq!(last.position.x, first.position.x);
        } else {
            assert!(
                first
                    .normal
                    .abs_diff_eq(Vec3::new(-1., -1., 0.).normalize(), 0.001)
            );
            assert!(last.position.x < first.position.x - 10. * UNITS);
        }
        assert!(last.radius < first.radius);
        let target = if wall {
            Vec3::new(17245., -1030., -8789.)
        } else {
            Vec3::new(17105., -1080., -8260.)
        };
        w.edit_actor(
            w.player.actor.id,
            ActorEdit::Move(Vec3::new(16840., -1000., -8800.)),
        )?;
        g.options.cinematic = [-1., 1.].map(|side| {
            Some((
                View {
                    eye: target
                        + Vec3::new(
                            if wall { -148. } else { -105. },
                            if wall { -16. } else { -115. },
                            side * 35.,
                        ),
                    target,
                    ..Default::default()
                },
                450.,
            ))
        });
        g.options.hud = false;
        g.options.blood = b;
        let state = checkpoint(&w)?.bytes()?;
        let surface = g.gpu.capture_target([1280, 480]);
        let name = if wall { "wall" } else { "slope" };
        let plain = draw_tracks(
            &mut g,
            &assets,
            &w,
            &surface,
            &format!("runoff-{name}-before"),
            Some(&dry),
        )?;
        let marked = draw_tracks(
            &mut g,
            &assets,
            &w,
            &surface,
            &format!("runoff-{name}-after"),
            Some(&wet),
        )?;
        let pixels = changed(&plain, &marked);
        assert!(
            pixels.into_iter().all(|n| (50..15000).contains(&n)),
            "{name} {pixels:?}"
        );
        check_views(&mut g, &assets, &w, &wet, &marked)?;
        g.options.blood = Blood::default();
        assert!(
            draw_tracks(&mut g, &assets, &w, &surface, "", Some(&wet))?
                == draw(&mut g, &assets, &w, &surface, "")?
        );
        assert!(state == checkpoint(&w)?.bytes()?);
    }
    Ok(())
}

use super::{
    Assets, GameMode, Hero, Mission, Rack, Result, World, WorldSnapshot, compare, world_state,
};
use glam::Vec3;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_background_cloth() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (ep, panels) in [
        (0, &[43, 11][..]),
        (7, &[84, 36, 44, 16]),
        (11, &[4, 4]),
        (13, &[16, 48]),
        (15, &[3, 7, 24, 16, 3]),
        (19, &[43]),
    ] {
        let env = assets.environment(&assets.stage(ep)?)?;
        assert_eq!(env.cloth.len(), panels.len());
        for (row, &n) in env.cloth.iter().zip(panels) {
            assert_eq!(row.texture.size, [256, 256]);
            assert_eq!(row.cloth.panels.len(), n);
            assert_eq!(row.visibility.count_ones(), 1);
        }
    }

    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut w = World::load(
        &assets,
        Hero::Ayame,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let step = |w: &mut World| w.tick(&Default::default(), Default::default(), &mut || 7);
    let pose = |w: &World| {
        let mut triangles = Vec::new();
        w.objects
            .cloth
            .draw(&w.display.environment.cloth, |entry, mat, tri| {
                assert_eq!(entry, 0);
                assert_eq!(mat.texture, Some(0));
                assert!(mat.lit && mat.blend && !mat.cull);
                assert!(tri.iter().all(|v| v.normal.is_finite()));
                triangles.push(tri.map(|v| (v.position, v.uv)));
            });
        triangles
    };
    step(&mut w)?;
    step(&mut w)?;
    assert!(pose(&w).is_empty());
    step(&mut w)?;
    let start = pose(&w);
    assert_eq!(start.len(), 43 * 14);
    assert_eq!(
        start[0][0],
        (
            Vec3::new(2990.5, -1823.5, -7750.),
            [4088. / 4096., 7. / 4096.]
        )
    );
    assert_eq!(start.last().unwrap()[2].1, [4088. / 4096., 2040. / 4096.]);
    let point = world_state(&w)?;
    for _ in 3..20 {
        step(&mut w)?;
        assert_eq!(pose(&w)[0][0], start[0][0]);
    }
    let final_pose = pose(&w);
    assert!(
        final_pose.last().unwrap()[2]
            .0
            .distance(start.last().unwrap()[2].0)
            > 20.
    );
    let end = world_state(&w)?;
    w.restore(point.decode::<WorldSnapshot>()?)?;
    for _ in 3..20 {
        step(&mut w)?;
    }
    assert_eq!(pose(&w), final_pose);
    compare(&w, &end, 0, 20)?;
    // One active entry stores 43 pairs of eight positions and eight
    // velocities. Neither its texture nor hidden panels enter the state.
    let bytes = postcard::to_allocvec(&w.objects.cloth).unwrap();
    assert!((16_512..17_000).contains(&bytes.len()));
    Ok(())
}

use super::{
    screen_tests::{changed, check_views, coop, draw_tracks},
    weather_tests::{checkpoint, step},
    *,
};
use crate::window::kurenai::tracks::Tracks;
use glam::Vec3;
use tenchu_kurenai::{
    particles::render::blood_contacts,
    player::{Actor, View},
    world::ActorEdit,
};

fn focus(victim: &Actor, distance: f32) -> Option<(View, f32)> {
    let target = victim.model.bone_position(8);
    let eye = target - Vec3::new(1., 0.05, 0.) * distance;
    Some((
        View {
            eye,
            target,
            ..Default::default()
        },
        390.,
    ))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_body_stains() -> Result<()> {
    let (mut g, assets, mut w) = coop()?;
    w.edit_actor(
        w.partner.as_ref().unwrap().player.actor.id,
        ActorEdit::Move(Vec3::new(16950., -1000., -8650.)),
    )?;
    let p = &w.player.actor;
    let guard = &w.roster.get(6).unwrap().unit.actor;
    let hits = [
        (guard.id, guard.category),
        (guard.id, guard.category),
        (p.id, p.category),
    ];
    // Simultaneous regular reactions, each with a fresh task-2 spray.
    for (victim, (owner, category)) in [
        &mut w.player.actor,
        &mut w.partner.as_mut().unwrap().player.actor,
        &mut w.roster.get_mut(6).unwrap().unit.actor,
    ]
    .into_iter()
    .zip(hits)
    {
        victim.life = 5.;
        victim.change_action(0x20);
        victim.damage.flags = 1;
        victim.damage.category = category;
        victim.damage.source = Some(owner);
        victim.damage.owner = Some(owner);
    }
    step(&mut w)?;
    assert_eq!(blood_contacts(&w).count(), 3);
    let target = g.gpu.capture_target([1280, 480]);
    let show = |g: &mut Graphics, w: &World, tracks: Option<&Tracks>, name| {
        draw_tracks(g, &assets, w, &target, name, tracks)
    };
    g.options.hud = false;
    let heroes = |w: &World| {
        [
            focus(&w.player, 180.),
            focus(&w.partner.as_ref().unwrap().player, 180.),
        ]
    };
    g.options.cinematic = heroes(&w);
    let mut tracks = Tracks::default();
    let mut active = g.options.blood;
    active.model_stains = true;
    let before = checkpoint(&w)?.bytes()?;
    tracks.spray.advance(&w, &active, &Default::default());
    assert!(!tracks.spray.bodies.empty());
    assert!(tracks.spray.blades.empty());
    let saved = postcard::to_allocvec(&tracks).unwrap();
    assert!(saved.len() < 2048, "{} bytes", saved.len());
    let restored: Tracks = postcard::from_bytes(&saved).unwrap();
    let original = show(&mut g, &w, None, "body-clean")?;
    assert!(original == show(&mut g, &w, Some(&tracks), "")?);
    g.options.blood = active;
    let wounded = show(&mut g, &w, Some(&tracks), "body-stains")?;
    let diff = changed(&original, &wounded);
    assert!(diff.iter().all(|&d| d > 500), "{diff:?}");
    assert!(wounded == show(&mut g, &w, Some(&restored), "")?);
    g.options.blood.amount = 0;
    assert!(original == show(&mut g, &w, Some(&tracks), "")?);
    g.options.blood = active;
    check_views(&mut g, &assets, &w, &tracks, &wounded)?;
    let mut costume = super::super::wardrobe::Wardrobe::default();
    let looks = crate::settings::Settings {
        kurenai_bodies: [Some(1), Some(7)],
        ..Default::default()
    };
    costume.fit(&assets, &w, &looks)?;
    g.poses.dress(&costume, 1.);
    let base = show(&mut g, &w, Some(&tracks), "")?;
    let mut alternate = Tracks::default();
    alternate.spray.advance(&w, &active, &costume);
    let stained = show(&mut g, &w, Some(&alternate), "body-stains-outfits")?;
    let diff = changed(&base, &stained);
    assert!(diff.iter().all(|&d| d > 100), "{diff:?}");
    g.poses.dress(&Default::default(), 1.);
    // Limit to the newest contact. Both cameras see guard 6, with
    // independent levels of detail for the same injury.
    let mut limited = Tracks::default();
    let mut s = active;
    s.marks = 1;
    limited.spray.advance(&w, &s, &Default::default());
    assert!(original == show(&mut g, &w, Some(&limited), "")?);
    let unit = &w.roster.get(6).unwrap().unit;
    g.options.cinematic = [190., 620.].map(|d| focus(unit, d));
    let mut levels = Vec::new();
    for (view, focal) in g.options.cinematic.into_iter().flatten() {
        let id = w.display.archive(unit.actor.model_resource);
        skin::draw_with_body(
            &w.display.skins[&id],
            &unit.model,
            view.eye,
            focal,
            Default::default(),
            |body, _| {
                levels.push(body.lod);
                true
            },
            |_, _| {},
        );
    }
    assert_eq!(levels, [1, 2]);
    // Guard 8 wears the same uniform directly between the farther
    // camera and guard 6. The stain must neither leak nor transfer.
    let hidden = show(&mut g, &w, None, "")?;
    let diff = changed(&hidden, &show(&mut g, &w, Some(&limited), "")?);
    assert!(diff[0] > 500 && diff[1] == 0, "{diff:?}");
    g.options.cinematic[1].as_mut().unwrap().0.eye.z += 150.;
    let clean = show(&mut g, &w, None, "body-lod-clean")?;
    let retained = show(&mut g, &w, Some(&limited), "body-lod-stains")?;
    let diff = changed(&clean, &retained);
    assert!(diff[0] > 500 && diff[1] > 30, "{diff:?}");
    assert!(before == checkpoint(&w)?.bytes()?);
    w.mission.game.paused = true;
    tracks.spray.advance(&w, &active, &Default::default());
    assert_eq!(saved, postcard::to_allocvec(&tracks).unwrap());
    w.mission.game.paused = false;
    for _ in 0..16 {
        step(&mut w)?;
        tracks.spray.advance(&w, &active, &Default::default());
    }
    // Reuse the bind point with a new pose, MSAA and refined surfaces.
    g.options.detail.heroes = true;
    g.options.detail.surfaces = 1;
    g.options.samples = 4;
    g.options.cinematic = [focus(&w.roster.get(6).unwrap().unit, 190.), heroes(&w)[1]];
    let clean = show(&mut g, &w, None, "body-refined-clean")?;
    let marked = show(&mut g, &w, Some(&tracks), "body-refined-stains")?;
    let diff = changed(&clean, &marked);
    assert!(diff.iter().all(|&d| d > 200), "{diff:?}");
    w.mission.particles.kill_practice_blood();
    limited.spray.advance(&w, &active, &Default::default());
    assert!(limited.spray.empty());
    tracks.spray.clear();
    assert!(tracks.spray.empty());
    assert!(clean == show(&mut g, &w, Some(&tracks), "")?);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_body_stain_coverage() -> Result<()> {
    use tenchu_assets::{kurenai::scenery::AlphaTest, pixels::Image};
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let texture = gpu.upload(&[Image {
        size: [2, 1],
        rgba: vec![255, 255, 255, 0, 255, 255, 255, 255],
    }]);
    let target = gpu.capture_target([8, 2]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    mesh.scenery_batch(
        0,
        &material_tests::quad(0.2, 1., [32; 3]),
        0x44,
        Vec3::ZERO,
        true,
    );
    let mut body = material_tests::quad(0.6, 1., [255; 3]);
    body.test = AlphaTest::Greater(64);
    body.texture = Some(0);
    mesh.scenery_batch(texture, &body, 0x44, Vec3::ZERO, true);
    mesh.scenery_batch(
        0,
        &material_tests::quad(0.8, 0., [0, 255, 0]),
        0x44,
        Vec3::ZERO,
        true,
    );
    let cover = body
        .indices
        .iter()
        .map(|&i| {
            let [x, y, z] = body.vertices[i as usize].position;
            geometry::Vertex::wound([x, y, z, 1.], Vec3::ZERO, Vec3::X)
        })
        .collect::<Vec<_>>();
    mesh.wounds(&cover);
    mesh.upload(&gpu);
    gpu.draw(&target, &view, [0., 0., 8., 2.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..mesh.batches.len());
    });
    // The left fragment failed skin alpha. The bottom was occluded
    // before the matching depth test. Only top-right receives a mark.
    let image = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let pixel = |i: usize| &image[i * 4..][..4];
    assert_eq!(pixel(1), [32, 32, 32, 255]);
    assert_eq!(pixel(9), [0, 255, 0, 255]);
    assert_eq!(pixel(14), [0, 255, 0, 255]);
    let red = pixel(6);
    assert!(
        red[0] == 255 && red[1] < 24 && red[1] == red[2] && red[3] == 255,
        "{red:?}"
    );
    Ok(())
}

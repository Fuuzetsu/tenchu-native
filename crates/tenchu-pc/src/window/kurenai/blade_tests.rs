use super::{
    actors,
    screen_tests::{changed, coop, draw},
    weather_tests::checkpoint,
    *,
};
use crate::settings::{
    Settings,
    presets::{MODERN_HIGH, MODERN_ULTRA},
};
use glam::Vec3;
use tenchu_kurenai::{combat::weapon::Mount, player::View};

#[test]
fn kurenai_blade_presets() {
    let mut s = Settings::default();
    for (preset, amount) in [(MODERN_HIGH, 65), (MODERN_ULTRA, 100), (0, 0)] {
        s.graphics.set_preset(preset);
        let g = &s.rendering().graphics;
        assert_eq!(g.weapon_reflections, amount);
        assert!(g.shading && g.textures);
        s.retro = true;
        assert_eq!(s.rendering().graphics.weapon_reflections, 0);
        s.retro = false;
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_blade_materials() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut catalog = Vec::new();
    let mut total = 0;
    for (kind, definition) in assets.weapons()?.iter().enumerate() {
        assert_eq!(definition.model, kind as i32);
        let kind = kind as u16;
        let Some(skin) = assets.weapon_skin(kind)? else {
            assert!(matches!(kind, 0 | 5 | 6 | 16 | 37));
            continue;
        };
        let mut count = 0;
        let mut bounds = [Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)];
        skin::draw_weapon(&skin, glam::Mat4::IDENTITY, |mat, tri| {
            if actors::blade(kind, mat.texture) {
                assert!(mat.lit && mat.cull && mat.blend && !mat.equal_depth);
                assert_eq!(mat.alpha_test, 2);
                // The isolated blade strips occupy the lower half of
                // this page. Gloves and fittings also bind the page.
                for v in tri {
                    assert!(v.uv[1] * 256. >= 134.);
                    bounds[0] = bounds[0].min(v.position);
                    bounds[1] = bounds[1].max(v.position);
                }
                count += 1;
            }
        });
        if count > 0 {
            assert!((bounds[1] - bounds[0]).length() > 10., "kind {kind}");
            catalog.push((kind, count));
            total += count;
        }
    }
    assert_eq!(catalog[..2], [(1, 63), (2, 47)]);
    assert_eq!((catalog.len(), total), (19, 982));
    assert!(catalog.contains(&(34, 35)));
    Ok(())
}

// Aim at the actual disc attachment in its current pose.
fn side(mount: &Mount, center: f32, distance: f32) -> Option<(View, f32)> {
    assert!(mount.visible);
    let target = mount.matrix.transform_point3(Vec3::Z * center);
    let eye = target + mount.matrix.y_axis.truncate() * distance;
    Some((
        View {
            eye,
            target,
            ..Default::default()
        },
        390.,
    ))
}

fn draw_swords(w: &mut World) -> Result<()> {
    w.edit_actor(
        w.partner.as_ref().unwrap().player.actor.id,
        tenchu_kurenai::world::ActorEdit::Move(Vec3::new(16950., -1000., -8650.)),
    )?;
    super::weather_tests::step(w)?;
    for unit in [
        &mut w.player,
        &mut w.partner.as_mut().unwrap().player,
        &mut w.roster.get_mut(6).unwrap().unit,
    ] {
        unit.weapons.event(
            tenchu_assets::kurenai::sequence::Event::Weapon(true),
            &unit.actor,
            &mut unit.model,
        );
        unit.weapons
            .update(&unit.model, &w.data.weapons, w.mission.total_count);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_blade_choices() -> Result<()> {
    let (mut g, assets, mut w) = coop()?;
    draw_swords(&mut w)?;
    let target = g.gpu.capture_target([1280, 480]);
    let view = |g: &mut Graphics, w: &World, name| draw(g, &assets, w, &target, name);
    let before = checkpoint(&w)?.bytes()?;
    let ayame = &w.player.weapons;
    let rin = &w.partner.as_ref().unwrap().player.weapons;
    g.options.hud = false;
    g.options.cinematic = [
        side(&ayame.primary, 17., -85.),
        side(&rin.primary, -30., -120.),
    ];
    let original = view(&mut g, &w, "blade-equipped")?;
    g.options.weapon_models = [Some(1), Some(2)];
    assert!(original == view(&mut g, &w, "")?);
    g.options.weapon_models = [Some(2), Some(1)];
    let swapped = view(&mut g, &w, "blade-swapped")?;
    let diff = changed(&original, &swapped);
    assert!(diff.iter().all(|&v| v > 400), "{diff:?}");
    screen_tests::check_views(&mut g, &assets, &w, &Default::default(), &swapped)?;
    g.options.weapon_models = [Some(0), Some(0)];
    let hidden = view(&mut g, &w, "blade-hidden")?;
    for (choice, _) in crate::settings::menu::KURENAI_WEAPONS {
        let Some(kind @ 1..) = choice else { continue };
        let d = &w.data.weapons[kind as usize];
        assert_eq!(d.start, [0.; 3]);
        assert_eq!(&d.end[..2], &[0.; 2]);
        assert!(d.end[2].abs() >= 30.);
        g.options.weapon_models = [choice; 2];
        let diff = changed(&hidden, &view(&mut g, &w, "")?);
        assert!(diff.iter().all(|&v| v > 400), "{kind}: {diff:?}");
    }
    let guard = &w.roster.get(6).unwrap().unit.weapons;
    g.options.cinematic = [
        side(&guard.primary, -20., -95.),
        side(ayame.secondary.as_ref().unwrap(), 17., 85.),
    ];
    g.options.weapon_models = [None; 2];
    let original = view(&mut g, &w, "")?;
    g.options.weapon_models = [None, Some(33)];
    let diff = changed(&original, &view(&mut g, &w, "blade-offhand")?);
    assert!(diff[0] == 0 && diff[1] > 400, "{diff:?}");
    assert!(before == checkpoint(&w)?.bytes()?);

    // A temporary spear has priority over the cosmetic choice.
    w.player.weapons.equip(19)?;
    w.player
        .weapons
        .update(&w.player.model, &w.data.weapons, w.mission.total_count);
    g.options.cinematic[0] = side(&w.player.weapons.primary, -130., -135.);
    g.options.weapon_models = [None; 2];
    let spear = view(&mut g, &w, "")?;
    g.options.weapon_models[1] = Some(0);
    assert!(spear == view(&mut g, &w, "")?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_blade_views() -> Result<()> {
    let (mut g, assets, mut w) = coop()?;
    draw_swords(&mut w)?;
    let target = g.gpu.capture_target([1280, 480]);
    let view = |g: &mut Graphics, w: &World, name| draw(g, &assets, w, &target, name);
    g.options.hud = false;
    let ayame = &w.player.weapons;
    let rin = &w.partner.as_ref().unwrap().player.weapons;
    assert_eq!((ayame.primary.kind, rin.primary.kind), (2, 1));
    g.options.cinematic = [
        side(&ayame.primary, 17., -85.),
        side(&rin.primary, -30., -120.),
    ];
    let before = checkpoint(&w)?;
    let original = view(&mut g, &w, "blade-original")?;
    g.options.weapon_reflections = 100;
    let metal = view(&mut g, &w, "blade-static")?;
    let diff = changed(&original, &metal);
    assert!(diff.iter().all(|&v| (100..25000).contains(&v)), "{diff:?}");
    g.options.weapon_reflections = 0;
    assert!(view(&mut g, &w, "")? == original);
    g.options.sky.enabled = true;
    g.options.sky.time = 12 * 60;
    g.options.lighting.enabled = true;
    let noon = view(&mut g, &w, "blade-noon")?;
    g.options.weapon_reflections = 100;
    let bright = view(&mut g, &w, "blade-sky")?;
    let changed_sky = changed(&noon, &bright);
    assert!(
        changed_sky.iter().all(|&v| (100..25000).contains(&v)),
        "{changed_sky:?}"
    );
    assert!(bright == view(&mut g, &w, "")?);
    assert!(checkpoint(&w)?.bytes()? == before.bytes()?);

    let guard = &w.roster.get(6).unwrap().unit.weapons.primary;
    assert_eq!(guard.kind, 34);
    // A guard's blade and the secondary sword both use the same material
    // path, even though the skin requests come from different tasks.
    g.options.cinematic = [
        side(guard, -20., -95.),
        side(ayame.secondary.as_ref().unwrap(), 17., 85.),
    ];
    let glint = view(&mut g, &w, "blade-guard")?;
    g.options.weapon_reflections = 0;
    let plain = view(&mut g, &w, "blade-guard-original")?;
    let guard_changed = changed(&glint, &plain);
    assert!(guard_changed.iter().all(|&v| v > 100), "{guard_changed:?}");
    g.options.shading = false;
    let unlit = view(&mut g, &w, "")?;
    g.options.weapon_reflections = 200;
    assert!(unlit == view(&mut g, &w, "")?);
    g.options.shading = true;
    g.options.textures = false;
    let bare = view(&mut g, &w, "")?;
    g.options.weapon_reflections = 0;
    assert!(bare == view(&mut g, &w, "")?);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_blade_shelter_and_shadows() -> Result<()> {
    use crate::{capture, renderer::shelter::Points, settings::Lighting};
    use glam::{Mat4, Vec4};
    use tenchu_assets::{kurenai::scenery::AlphaTest, pixels::Image};
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    // A blade under a roof with a cutout across the path of the lamp.
    // Unlike the sun and lamp maps, static cover uses the solid BOH.
    let corners = [[-1., 1.], [1., 1.], [-1., -1.], [1., -1.]];
    let roof = [0, 1, 2, 2, 1, 3].map(|i| {
        let [x, z] = corners[i];
        [x * 5000., 500., z * 5000.]
    });
    let mut surface = gpu::WeatherSurface::new(&gpu, &roof);
    let page = gpu.upload(&[Image {
        size: [2, 1],
        rgba: vec![255, 255, 255, 255, 255, 255, 255, 0],
    }]);
    let mut mesh = Mesh::default();
    for y in [100., 50.] {
        let mut tile = material_tests::quad(1., 1., [48; 3]);
        for vertex in &mut tile.vertices {
            let [x, z, _] = vertex.position;
            vertex.position = [x * 100., y, z * 100.];
        }
        if y == 50. {
            tile.texture = Some(0);
            tile.test = AlphaTest::Greater(63);
        } else {
            tile.indices.reverse();
        }
        mesh.scenery_batch(page, &tile, 0x44, Vec3::ZERO, true);
    }
    mesh.batches[0].mode = gpu::Mode::Weapon;
    mesh.batches[0].finish = geometry::Finish::Blade;
    mesh.upload(&gpu);
    let mut casters = gpu::Casters::new(&gpu, &mesh, &[0..1, 1..2], |_| false);
    let target = gpu.capture_target([128, 64]);
    let mut view = gpu::SCREEN;
    let clip = Mat4::from_cols(Vec4::X / 25., Vec4::Z / 200., Vec4::Y / 25., Vec4::W);
    view[..4].copy_from_slice(&clip.to_cols_array_2d());
    view[4] = [0.6, 0.7, 0.8, 0.];
    view[5][1] = 1.;
    view[13][3] = -1.;
    view[17][0] = 1.;
    let mut draw = |shelter, lamp, sun, shadows| -> Result<[u8; 2]> {
        let mut settings = Lighting {
            enabled: lamp || sun,
            shadows,
            count: 1,
            shadow_count: u16::from(shadows),
            resolution: 256,
            ..Default::default()
        };
        settings.directional.elevation = 89;
        settings.directional.intensity = if sun { 400 } else { 0 };
        settings.directional.resolution = 512;
        let lights = [crate::lighting::Light {
            flame: false,
            emission_radius: 0.,
            position: Vec3::ZERO,
            color: [1.; 3],
            radius: 6000.,
        }];
        let faces = surface.prepare(
            &gpu,
            Mat4::IDENTITY,
            None,
            Default::default(),
            &Default::default(),
            Some(Points {
                settings: &settings,
                lights: if lamp { &lights } else { &[] },
                daylight: None,
                shelter,
                time: 0.,
                clip: (clip * Mat4::from_scale(Vec3::splat(0.1)), None),
            }),
        );
        casters.draw(&gpu, &mesh, vec![1], &faces);
        view[17][2] = f32::from(!sun && !lamp);
        gpu.draw(&target, &view, [0., 0., 128., 64.], true, |gpu, pass| {
            mesh.bind(pass);
            gpu.actor_batch(pass, &mesh, 0..1, Some(&surface));
        });
        let image = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
        Ok([46, 82].map(|x| image[(32 * 128 + x) * 4]))
    };
    let open = draw(false, false, false, false)?;
    let covered = draw(true, false, false, false)?;
    let lamp = draw(true, true, false, false)?;
    let blocked = draw(true, true, false, true)?;
    let sky = draw(true, false, true, false)?;
    let window = draw(true, false, true, true)?;
    assert!(
        open[0] > covered[0] + 15 && covered[0] > 20,
        "{open:?} {covered:?}"
    );
    assert!(lamp.iter().all(|&v| v > covered[0] + 15), "{lamp:?}");
    assert!(blocked[0] < blocked[1] - 15, "{blocked:?}");
    assert_eq!(sky, covered);
    assert!(window[0] < window[1] - 15, "{window:?}");
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_weapon_blood() -> Result<()> {
    use crate::window::kurenai::tracks::Tracks;
    use tenchu_assets::kurenai::sequence::Event;
    use tenchu_kurenai::{particles::render::blood_contacts, world::ActorEdit};
    let (mut g, assets, mut w) = coop()?;
    w.edit_actor(
        w.partner.as_ref().unwrap().player.actor.id,
        ActorEdit::Move(Vec3::new(16950., -1000., -8650.)),
    )?;
    let sources = [
        &mut w.player,
        &mut w.partner.as_mut().unwrap().player,
        &mut w.roster.get_mut(6).unwrap().unit,
    ]
    .map(|unit| {
        unit.weapons
            .event(Event::Weapon(true), &unit.actor, &mut unit.model);
        (unit.actor.id, unit.actor.category)
    });
    // Isolate three direct strikes on the same field. Each victim
    // creates its normal lead spray, with an independent attacker.
    for (slot, (owner, category)) in [2, 4, 8].into_iter().zip(sources) {
        let c = &mut w.roster.get_mut(slot).unwrap().unit.actor;
        c.life = 0.;
        c.change_action(0x20);
        c.damage.source = Some(owner);
        c.damage.owner = Some(owner);
        c.damage.category = category;
        c.damage.flags = 1;
    }
    super::weather_tests::step(&mut w)?;
    assert_eq!(blood_contacts(&w).count(), 3);
    let target = g.gpu.capture_target([1280, 480]);
    let draw = |g: &mut Graphics, w: &World, t: Option<&Tracks>, name| {
        screen_tests::draw_tracks(g, &assets, w, &target, name, t)
    };
    g.options.hud = false;
    let ayame = &w.player.weapons;
    let rin = &w.partner.as_ref().unwrap().player.weapons;
    g.options.cinematic = [
        side(&ayame.primary, 17., -85.),
        side(&rin.primary, -30., -120.),
    ];
    let mut tracks = Tracks::default();
    let mut blood = g.options.blood;
    blood.weapons = true;
    blood.weapon_metal_only = true;
    blood.weapon_coverage = 130;
    blood.weapon_flow = 150;
    tracks.spray.advance(&w, &blood, &Default::default());
    let before = checkpoint(&w)?.bytes()?;
    let saved = postcard::to_allocvec(&tracks).unwrap();
    let restored: Tracks = postcard::from_bytes(&saved).unwrap();
    assert!(!tracks.spray.blades.empty());
    assert!(saved.len() < 4096, "{} bytes", saved.len());
    let plain = draw(&mut g, &w, None, "weapon-dry")?;
    assert!(plain == draw(&mut g, &w, Some(&tracks), "")?);
    g.options.blood = blood;
    let coated = draw(&mut g, &w, Some(&tracks), "weapon-coated")?;
    let n = changed(&plain, &coated);
    assert!(n.iter().all(|&v| v > 150), "{n:?}");
    assert!(coated == draw(&mut g, &w, Some(&restored), "")?);
    screen_tests::check_views(&mut g, &assets, &w, &tracks, &coated)?;
    g.options.blood.weapon_coverage = 0;
    assert!(plain == draw(&mut g, &w, Some(&tracks), "")?);
    g.options.blood = blood;
    g.options.blood.weapon_metal_only = false;
    let handles = draw(&mut g, &w, Some(&tracks), "weapon-hilt")?;
    let h = changed(&coated, &handles);
    assert!(h.iter().all(|&n| n > 100), "{h:?}");
    g.options.blood = blood;
    g.options.sky.enabled = true;
    g.options.sky.time = 12 * 60;
    g.options.weapon_reflections = 100;
    g.options.samples = 4;
    g.options.cinematic = [
        side(&w.roster.get(6).unwrap().unit.weapons.primary, -20., -95.),
        side(ayame.secondary.as_ref().unwrap(), 17., 85.),
    ];
    let plain = draw(&mut g, &w, None, "weapon-guard-dry")?;
    let guard = draw(&mut g, &w, Some(&tracks), "weapon-guard-painted")?;
    let diff = changed(&plain, &guard);
    assert!(diff.iter().all(|&n| n > 150), "{diff:?}");
    assert!(before == checkpoint(&w)?.bytes()?);
    assert_eq!(saved, postcard::to_allocvec(&tracks).unwrap());
    // A paused display must neither age a streak nor consume a spray twice.
    w.mission.game.paused = true;
    tracks.spray.advance(&w, &blood, &Default::default());
    assert_eq!(saved, postcard::to_allocvec(&tracks).unwrap());
    w.mission.game.paused = false;
    for unit in [
        &mut w.player,
        &mut w.partner.as_mut().unwrap().player,
        &mut w.roster.get_mut(6).unwrap().unit,
    ] {
        unit.weapons
            .event(Event::Weapon(false), &unit.actor, &mut unit.model);
        unit.weapons
            .update(&unit.model, &w.data.weapons, w.mission.total_count);
    }
    // The sheathed meshes are character skin parts, never coating receivers.
    assert!(draw(&mut g, &w, Some(&tracks), "")? == draw(&mut g, &w, None, "")?);
    Ok(())
}

use super::Assets;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_layouts() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut maps = std::collections::BTreeMap::new();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let layout = assets.scenery_layout(&stage).unwrap();
        let mut resident = layout.initial();
        for request in &stage.initial {
            assert_eq!(resident.block(request.bank), Some(request.block));
            assert_eq!(resident.file(request.bank), Some(request.file));
        }
        maps.insert(
            stage.background,
            (0..24).filter(|&i| layout.contains(i)).count(),
        );
        match episode {
            0 => {
                assert_eq!(resident.block(8), Some(100));
                assert_eq!(resident.block(9), Some(110));
                assert!(!resident.load(&layout, 2, 0, 0, u32::MAX));
                assert_eq!(resident, layout.initial());
                let extra = (1 << 8) | (1 << 9) | (1 << 10);
                assert!(resident.load(&layout, 2, 3, 3, extra));
                assert_eq!(resident.block(10), Some(123));
                assert!(resident.load(&layout, 2, 7, 7, extra));
                assert_eq!(resident.block(10), None);
                assert_eq!(resident.block(8), Some(107));
                assert_eq!(resident.block(6), Some(101));
            }
            3 => {
                let entries = layout.entries(3);
                assert_eq!(entries.len(), 4);
                assert_eq!(entries[2].model, 12);
                assert_eq!(entries[3].model, 12);
                resident.install(&entries[2]);
                assert_ne!(resident, layout.initial());
                resident.install(&entries[3]);
                assert_eq!(resident, layout.initial());
            }
            16 => {
                assert!(resident.load(&layout, 0, 12, 12, 0));
                assert!(!resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(12));
                resident.evict(1);
                assert!(resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(13));
            }
            _ => {}
        }
    }
    assert_eq!(maps.len(), 17);
    assert_eq!(maps.values().sum::<usize>(), 79);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_geometry() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    use tenchu_assets::kurenai::scenery::AlphaTest::*;
    use tenchu_kurenai::scenery::{Animation, Animations};
    let mut tests = std::collections::BTreeMap::<_, (usize, usize)>::new();
    let mut animated = [0; 4];
    let mut counts = [0; 5];
    let mut strip_count = 0;
    let mut maps = std::collections::BTreeSet::new();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let textures = assets.scene_textures(episode).unwrap();
        let map = assets.minimap(episode).unwrap();
        assert_eq!(map.is_some(), episode < 18 || episode == 32);
        if let Some(map) = map {
            for piece in &map.pieces {
                let size = textures
                    .iter()
                    .find(|tex| tex.slot == piece.slot as i32)
                    .unwrap()
                    .image
                    .size;
                assert!(
                    piece.uv[2] < size[0] as f32 && piece.uv[3] < size[1] as f32,
                    "episode {episode} slot {} {:?} {size:?}",
                    piece.slot,
                    piece.uv
                );
            }
            if episode == 0 {
                assert_eq!(map.transform.project([0., 0.]), [76., -69.]);
                assert_eq!(map.pieces[2].offset, [135., -256.]);
                assert_eq!(map.cursor[3], [0., -12.]);
            }
        }
        let sky = textures.iter().find(|texture| texture.slot == 0).unwrap();
        assert_eq!(sky.page, 17);
        assert_eq!(sky.image.size, [256, 256]);
        if !maps.insert(stage.background.clone()) {
            continue;
        }
        let scene = assets.scenery(&stage).unwrap();
        // Check all VU packet boundaries against the independently decoded
        // material triangles. The final eight V3-16 positions are exact.
        let mut start = 0;
        let mut vertices = scene
            .chunks
            .iter()
            .flat_map(|c| &c.batches)
            .flat_map(|batch| {
                batch
                    .indices
                    .iter()
                    .map(|&i| batch.vertices[i as usize].position)
            });
        for strip in &scene.strips {
            assert_eq!(strip.indices.start, start);
            let mut low = [f32::INFINITY; 3];
            let mut high = [f32::NEG_INFINITY; 3];
            for _ in strip.indices.clone() {
                let p = vertices.next().unwrap();
                for i in 0..3 {
                    low[i] = low[i].min(p[i]);
                    high[i] = high[i].max(p[i]);
                }
            }
            assert_eq!(strip.bounds, [low, high]);
            start = strip.indices.end;
        }
        assert!(vertices.next().is_none());
        strip_count += scene.strips.len();
        let resident = scene.initial();
        let player = stage.start.position;
        let visible: Vec<_> = scene
            .visible(&resident, &stage, player, 0)
            .map(|i| scene.chunks[i].model)
            .collect();
        assert!(!visible.is_empty(), "no scenery for episode {episode}");
        assert!(
            scene
                .visible(&resident, &stage, player, 0x10)
                .next()
                .is_none()
        );
        if episode == 0 {
            assert_eq!(visible, [1, 2, 6, 8, 9]);
            let mut animation = Animations::default();
            let mask = scene.visibility(&stage, player, 0, 0, 0).background;
            let mut draws = 0;
            animation.tick(&scene.layout, &resident, mask, false, |_| {
                draws += 1;
                0
            });
            assert_eq!(draws, 454);
            assert_eq!(animation.water(8).len(), 112);
            assert_eq!(animation.get(9).phase, 1.);
            animation.tick(&scene.layout, &resident, mask, true, |_| {
                draws += 1;
                0
            });
            assert_eq!(draws, 908);
            assert_eq!(animation.get(9).phase, 1.);
            animation.tick(&scene.layout, &resident, 0, false, |_| {
                panic!("hidden water")
            });
            assert!(animation.water(8).is_empty());
            let entry = scene
                .layout
                .entries(0)
                .iter()
                .find(|m| m.model == 9)
                .unwrap();
            animation.install(entry);
            assert_eq!(animation.get(9).phase, 0.);
            let first = &scene.chunks[0].batches[0];
            assert_eq!(first.texture, Some(0));
            assert!(!first.translucent);
            assert_eq!(&first.indices[..6], &[0, 1, 2, 0, 2, 3]);
            assert_eq!(first.vertices[1].position, [1353., -1500., -8407.]);
            assert_eq!(first.vertices[1].uv, [1., 0.984375]);
            assert_eq!(first.vertices[1].color, [0.1875, 0.1875, 0.1875, 1.]);
            assert_eq!(scene.texture_names[0], "02iwa2");
            assert_eq!(
                &scene.textures[0].rgba[..8],
                &[93, 93, 93, 255, 122, 122, 121, 255]
            );
        }
        if episode == 15 {
            for (episode, judgment) in [(16, 5), (17, 4)] {
                let stage = assets.stage(episode).unwrap();
                let before = scene.visibility(&stage, stage.start.position, 1, judgment, 2);
                let after = scene.visibility(&stage, stage.start.position, 1, judgment, 3);
                assert_eq!((before.background, before.areas), (0x103, 0x1000));
                assert_eq!((after.background, after.areas), (0xc483c, 0xc00));
                let regular = scene.visibility(&stage, stage.start.position, 0, judgment, 3);
                assert_eq!((regular.background, regular.areas), (0x4090f, 0x60));
            }
        }
        counts[0] += scene.chunks.len();
        counts[1] += scene.textures.len();
        counts[2] += scene
            .textures
            .iter()
            .map(|t| t.rgba.len() / 4)
            .sum::<usize>();
        for chunk in &scene.chunks {
            if chunk.flags & 0x80000000 != 0 {
                animated[3] += 1;
            }
            if (8..=15).contains(&chunk.material) {
                let page = chunk.batches[0].texture.unwrap();
                assert!(chunk.batches.iter().all(|b| b.texture == Some(page)));
                let size = scene.textures[page].size;
                let state = Animation {
                    frame: 5,
                    phase: 1.,
                };
                let quads = state.quads(chunk, size);
                if chunk.material >= 12 {
                    animated[2] += 1;
                    let [tw, th] = chunk.pattern;
                    assert_eq!(quads.len(), 1 + ((size[0] / tw) * (size[1] / th)) as usize);
                    if episode == 0 {
                        assert_eq!(quads[1].uv[0], [128.5, 0.]);
                        assert_eq!(quads[4].uv[0], [0.5, 0.]);
                    }
                } else if chunk.flags & 0x40000000 != 0 {
                    animated[1] += 1;
                    assert_eq!(quads[2].uv[0][1], 1.);
                } else {
                    animated[0] += 1;
                    assert_eq!(quads[0].uv[0][1], size[1] as f32 - 1.);
                    assert_eq!(quads[1].uv[0][1], 0.25);
                }
            }
            let mut previous = None;
            for batch in &chunk.batches {
                let coverage = tests.entry(batch.test).or_default();
                coverage.0 += usize::from(previous != batch.texture);
                coverage.1 += batch.indices.len() / 3;
                previous = batch.texture;
                if batch.test == FramebufferOnly {
                    assert!(batch.translucent);
                }
                if matches!(batch.test, RgbOnly(_)) {
                    assert!(matches!(chunk.alpha, 0x44 | 0x48));
                }
                assert!(batch.texture.is_some_and(|i| i < scene.textures.len()));
                assert!(batch.indices.len().is_multiple_of(3));
                assert!(
                    batch
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < batch.vertices.len())
                );
                counts[3] += batch.indices.len() / 3;
                if batch.translucent {
                    counts[4] += batch.indices.len() / 3;
                }
            }
        }
    }
    assert_eq!(
        tests,
        [
            (Greater(0), (2487, 905199)),
            (Greater(8), (41, 21454)),
            (Greater(16), (21, 5719)),
            (Greater(64), (466, 191615)),
            (Greater(80), (28, 24580)),
            (FramebufferOnly, (123, 41910)),
            (RgbOnly(96), (290, 84016)),
        ]
        .into()
    );
    assert_eq!(strip_count, 33893);
    assert_eq!(animated, [50, 3, 13, 5]);
    assert_eq!(counts, [245, 3456, 42862880, 1274493, 205905]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_environment() {
    use tenchu_assets::kurenai::scenery::Light;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let layout = assets.scenery_layout(&stage).unwrap();
        let env = assets
            .environment(&stage)
            .unwrap_or_else(|e| panic!("episode {episode}: {e}"));
        let start = stage.start.position;
        let visibility = layout.visibility(&stage, start, 0, 0, 0);
        let lights = env.lights(start, visibility.areas);
        assert!(lights.len() <= 102);
        assert!(!env.check_darkness(start));
        if episode == 0 {
            assert_eq!(lights.len(), 28);
            assert_eq!(lights[0].position, [2584.5, -1947., -11111.]);
            assert_eq!(lights[0].flags, 0x8000);
            let p = lights[0].position;
            assert_eq!(Light::nearest(&lights, p), Some((0, 1.)));
            let outer = env.fog(start, None);
            assert_eq!(outer.color, [4, 8, 11]);
            assert_eq!((outer.depth, outer.rate), (50_000_000., 72));
            let inner = [4000., -1000., -10500.];
            assert_eq!(env.fog(inner, None).color, [14, 13, 8]);
            assert_eq!(env.fog(inner, Some(0)), outer);
            let mut fog = tenchu_kurenai::scenery::FogState::new(&env);
            fog.tick(&env, inner, None);
            assert_eq!(fog.current.rate, 70);
            for _ in 1..60 {
                fog.tick(&env, start, None);
            }
            assert_eq!(fog.current, env.fog(inner, None));
            fog.tick(&env, start, None);
            assert_ne!(fog.current, env.fog(inner, None));
            assert_eq!(env.fog([3200., -1000., -10500.], None), outer);
            assert_eq!(env.lighting(start).ambient, [0.255, 0.271, 0.255]);
            assert_eq!(env.lighting(inner).ambient, [0.35, 0.28, 0.28]);
            assert_eq!(
                env.lighting([4000., 6., -10500.]).ambient,
                env.lighting(start).ambient
            );
        }
        if episode == 3 {
            assert_eq!(env.lights(start, u32::MAX).len(), 102);
        }
        if episode == 32 {
            assert_eq!(env.fog(start, Some(2)).color, [134, 189, 252]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_sky() {
    use glam::{Vec2, Vec3};
    use tenchu_kurenai::{
        player::View,
        scenery::{SkyState, project_sky},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut counts = [0; 3];
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let environment = assets.environment(&stage).unwrap();
        let eye = Vec3::new(1350., 0., -5820.);
        let target = eye + Vec3::Z;
        let view = View {
            eye,
            target,
            ..Default::default()
        };
        if let Some(sky) = environment.sky {
            let textures = assets.scene_textures(episode).unwrap();
            let clouds = textures.iter().find(|t| t.slot == 0).unwrap();
            assert_eq!((clouds.page, clouds.image.size), (17, [256; 2]));
            assert_eq!(
                SkyState::default().layers(&sky).overlay.is_some(),
                matches!(episode, 3 | 4 | 22 | 33 | 34),
                "sky layers for episode {episode}"
            );
            match sky.mesh.indices.len() / 3 {
                728 => counts[0] += 1,
                340 => counts[1] += 1,
                n => panic!("unexpected sky triangle count {n}"),
            }
            let frame = project_sky(&sky, view, Vec2::splat(2048.), 0.);
            assert!(!frame.indices.is_empty(), "episode {episode}");
            for v in &frame.vertices {
                let [x, y, z] = v.position;
                assert_eq!(z, 1.);
                assert_eq!((x * 16.).fract(), 0.);
                assert_eq!((y * 16.).fract(), 0.);
            }
            if episode == 0 {
                assert_eq!(sky.mesh.vertices[3].uv, [3.75; 2]);
                assert!(
                    sky.mesh
                        .vertices
                        .iter()
                        .any(|v| v.color == [86. / 128., 1., 1., 1.])
                );
                assert_eq!(sky.alpha, 0x44);
            }
            if episode == 3 {
                let mut state = SkyState::default();
                state.tick(&sky);
                assert_eq!(state.layers(&sky).overlay, Some([1., 1., 0.0005, 0.5]));
                assert_eq!(sky.alpha, 0x48);
            }
            if episode == 5 {
                assert!(!sky.visible([3350., 0., -5820.]));
                assert!(sky.visible([3349., 0., -5820.]));
                assert_eq!(sky.mesh.vertices[640].position, [0., -494., 0.]);
                assert_eq!(sky.mesh.vertices[640].uv, [8. / 256., 0.]);
            }
        }
        if let Some(land) = environment.landscape {
            counts[2] += 1;
            let quads: Vec<_> = land.quads(eye.into(), target.into(), 2048.).collect();
            assert!(quads.iter().all(|q| q.slot == 1));
            if episode == 1 {
                assert_eq!(quads[0].rect, [0., 92., 500., 284.]);
                assert!(!land.visible(eye.into(), 0., 3));
                assert!(land.visible(eye.into(), 0., 4));
            }
            if episode == 11 {
                assert!(!land.visible(eye.into(), 1.56, 0));
                assert!(land.visible(eye.into(), std::f32::consts::FRAC_PI_2, 0));
            }
            if episode == 12 {
                assert!(!land.visible(eye.into(), 0., 0));
                assert!(land.visible([0., -590., 0.], 0., 0));
            }
        }
    }
    assert_eq!(counts, [27, 6, 21]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_cockpit() {
    use tenchu_assets::kurenai::{hud::HudData, player::Hero};
    use tenchu_kurenai::{
        hud::Hud,
        mission::Mission,
        player::{Player, Resources},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut hud = Hud::load(&assets, 100.).unwrap();
    let textures = assets.scene_textures(0).unwrap();
    for (page, id) in [(0, 78), (2, 15), (3, 16), (4, 1), (5, 2)] {
        let texture = HudData::texture(&textures, page).unwrap();
        assert_eq!(texture.id, id);
        assert_eq!(texture.image.size, [256; 2]);
    }
    assert_eq!(hud.data.lock_point, [0., -180., 0., 1.]);
    assert_eq!(hud.data.icon(10001), Some([64., 0., 95., 31.]));
    let resources = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut player = Player::new(&resources, assets.stage(0).unwrap().start).unwrap();
    let mut m = Mission::new(0, 0);
    m.player_life.maximum = 100.;
    m.player_life.current = 100.;
    m.master.distance = 180.;
    m.master.status = 2;
    assert!(player.actor.inventory.add(10000, 1));
    assert!(player.actor.inventory.add(10001, 4));
    for repeat in [0x8000, 0, 0, 0] {
        hud.tick_items(&mut m, &mut player, &resources.items, true, repeat)
            .unwrap();
        hud.tick(&mut m, true, &mut || panic!("no fire"));
    }
    assert_eq!(player.actor.inventory.selected, 1);
    assert_eq!(player.actor.inventory.slots[1].radius, 24);
    let draw = hud.quads(&m, &player);
    assert_eq!(draw[1].xy[0], [413., 184.]);
    assert_eq!(draw[1].uv[3], [95., 31.]);
    assert!(draw.iter().any(|q| q.page == 2 && q.xy[0] == [16., 181.]));
    let digits = draw
        .iter()
        .filter(|q| q.page == 0 && q.xy[0][1] == 200.)
        .map(|q| q.uv[0])
        .collect::<Vec<_>>();
    assert_eq!(digits, [[19., 208.], [0., 208.], [0., 208.]]);
    m.game.paused = true;
    m.master.status = 16;
    hud.tick_items(&mut m, &mut player, &resources.items, true, 0x2000)
        .unwrap();
    hud.tick(&mut m, true, &mut || panic!("paused"));
    assert_eq!(hud.quads(&m, &player), draw);
    m.game.paused = false;
    m.game.cutscene_status = 1;
    hud.tick_items(&mut m, &mut player, &resources.items, true, 0)
        .unwrap();
    hud.tick(&mut m, true, &mut || panic!("fire waits a tick"));
    assert!(hud.quads(&m, &player).is_empty());
    assert!(!m.score.undetected);
}

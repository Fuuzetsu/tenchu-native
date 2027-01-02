use super::{
    weather_tests::{checkpoint, step},
    *,
};
use crate::{capture, settings::Motion};
use glam::Vec3;
use tenchu_assets::kurenai::{motion::SLOTS, skin::Geometry};
use tenchu_kurenai::{
    items::Rack,
    motion::Model,
    player::View,
    skin::{self, SecondaryMotion},
};

#[test]
fn kurenai_secondary_motion_options() {
    use crate::settings::{
        Settings,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    };
    let mut settings = Settings::default();
    let runtime = Runtime::Kurenai;
    assert!(runtime.pages().contains(&Page::SecondaryMotion));
    let rows = rows_for(
        runtime,
        Page::SecondaryMotion,
        &settings,
        &Default::default(),
        false,
    );
    for item in [
        Item::HairMotion,
        Item::BodyMotion,
        Item::ClothMotion,
        Item::EquipmentMotion,
        Item::MotionStrength,
        Item::MotionResponse,
        Item::MotionWind,
    ] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.graphics.set_preset(preset);
        let m = &settings.rendering().graphics.motion;
        assert!(m.hair && m.cloth && m.equipment && m.body);
        assert!(m.wind > 0 && m.strength > 0);
        settings.retro = true;
        assert!(!settings.rendering().graphics.motion.actors());
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert!(!settings.rendering().graphics.motion.actors());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_secondary_rigs() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut counts = [0; 4];
    for slot in 0..SLOTS {
        let Some(s) = assets.skin(slot)? else {
            continue;
        };
        let Geometry::Character(c) = &s.geometry else {
            continue;
        };
        let rigs = c.attachments.iter().flatten().count();
        if rigs == 0 && c.cloth.is_none() {
            continue;
        }
        let mut model = Model::new(&c.level(0).unwrap().rig);
        model.parts |= 0x1000;
        let mut random = Default::default();
        for field in 0..8 {
            model.set_position(Vec3::X * (field as f32 * 0.6));
            model.finish_pose(true);
            model.flags |= 0x40000000;
            skin::advance(
                &s,
                &mut model,
                Vec3::Z * 100.,
                450.,
                Vec3::Z,
                &mut random,
                &mut || 4,
            );
        }
        let draw = |model: &Model, extra| {
            let mut v = Vec::new();
            skin::draw_with_motion(&s, model, Vec3::Z * 100., 450., extra, |_, tri| {
                v.extend(tri.map(|v| (v.position, v.normal)));
            });
            v
        };
        let native = draw(&model, SecondaryMotion::default());
        let mut all = SecondaryMotion {
            hair: true,
            cloth: true,
            equipment: true,
            response: 0.5,
            strength: 0.,
            breeze: Vec3::new(0.03, 0., -0.06),
        };
        assert!(draw(&model, all) == native);
        all.strength = 1.;
        let enhanced = draw(&model, all);
        assert!(!enhanced.is_empty());
        assert!(enhanced.iter().all(|(v, n)| v.is_finite() && n.is_finite()));
        let mut touched = vec![false; native.len()];
        let mut changed = 0;
        for (channel, count) in counts.iter_mut().take(3).enumerate() {
            let mode = SecondaryMotion {
                hair: channel == 0,
                cloth: channel == 1,
                equipment: channel == 2,
                ..all
            };
            let samples = draw(&model, mode);
            if samples != native {
                *count += 1;
                changed += 1;
            }
            for (i, &v) in samples.iter().enumerate() {
                if v != native[i] {
                    assert!(!touched[i]);
                    assert_eq!(v, enhanced[i]);
                    touched[i] = true;
                }
            }
        }
        assert_eq!(
            changed,
            rigs + usize::from(c.cloth.is_some()),
            "archive {slot}"
        );
        if let Some(cloth) = &c.cloth {
            counts[3] += 1;
            // KCLo emits 14 triangles per panel, with the first two
            // vertices pinned to the animated bones.
            for offset in 1..=cloth.panels.len() {
                let i = native.len() - offset * 42;
                assert_eq!(native[i].0, enhanced[i].0);
                assert_eq!(native[i + 1].0, enhanced[i + 1].0);
                for triangle in 0..14 {
                    let start = i + 3 * triangle;
                    let old = start + (triangle & 1);
                    let length = |v: &[(Vec3, Vec3)]| v[old].0.distance(v[start + 2].0);
                    assert!((length(&native) - length(&enhanced)).abs() < 0.0001);
                }
            }
        }
        model.parts &= !0x1000;
        if c.cloth.is_none() {
            assert!(draw(&model, all) == draw(&model, SecondaryMotion::default()));
        }
    }
    assert_eq!(counts, [22, 12, 2, 7]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_secondary_cameras() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let setup = |costume| -> Result<World> {
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            Mission::new(0, 1),
            costume,
            &Rack::from_save([-1; 100]),
        )?;
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        w.enable_coop(&assets, 3)?;
        for _ in 0..20 {
            step(&mut w)?;
        }
        w.mission.game.fade.alpha = 0.;
        Ok(w)
    };
    let mut w = setup(1)?;
    let before = checkpoint(&w)?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    g.options.widescreen = true;
    g.options.hud = false;
    g.options.cinematic = [&w.player, &w.partner.as_ref().unwrap().player].map(|p| {
        let target = p.model.bone_position(11) + Vec3::Y * 6.;
        Some((
            View {
                eye: target + Vec3::new(82., -20., 57.),
                target,
                ..Default::default()
            },
            420.,
        ))
    });
    let draw = |g: &mut Graphics, world: &World, name: &str| -> Result<Vec<u8>> {
        let width = if g.options.network_view.is_some() {
            640
        } else {
            1280
        };
        let target = g.gpu.capture_target([width, 360]);
        g.draw(&assets, world, &target)?;
        if !name.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &Path::new(&dir).join(format!("kurenai-motion-{name}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let diff = |a: &[u8], b: &[u8]| {
        let mut pixels = [0; 2];
        for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            pixels[i % 1280 / 640] += usize::from(p[..3] != q[..3]);
        }
        pixels
    };
    let native = draw(&mut g, &w, "native")?;
    g.options.motion = Motion {
        hair: true,
        ..Default::default()
    };
    let inertial = draw(&mut g, &w, "inertial")?;
    g.options.motion.wind = 100;
    let hair = draw(&mut g, &w, "hair")?;
    g.options.motion.hair = false;
    g.options.motion.cloth = true;
    let cloth = draw(&mut g, &w, "cloth")?;
    g.options.motion.hair = true;
    let both = draw(&mut g, &w, "both")?;
    g.options.motion.response = 95;
    let stiff = draw(&mut g, &w, "stiff")?;
    for (a, b) in [
        (&native, &inertial),
        (&inertial, &hair),
        (&hair, &both),
        (&cloth, &both),
        (&both, &stiff),
    ] {
        let changed = diff(a, b);
        assert!(changed.iter().all(|n| *n > 20), "{changed:?}");
    }
    assert!(draw(&mut g, &w, "")? == stiff);
    for index in 0..2 {
        g.options.network_view = Some(index);
        let peer = draw(&mut g, &w, "")?;
        let error = peer
            .chunks_exact(2560)
            .zip(stiff.chunks_exact(5120))
            .flat_map(|(a, b)| a.iter().zip(&b[index * 2560..][..2560]))
            .map(|(x, y)| usize::from(x.abs_diff(*y)))
            .sum::<usize>();
        assert!(error < peer.len(), "camera {index} error {error}");
    }
    g.options.network_view = None;
    g.options.motion.strength = 0;
    assert!(draw(&mut g, &w, "")? == native);
    assert!(before.bytes()? == checkpoint(&w)?.bytes()?);
    for _ in 0..8 {
        step(&mut w)?;
    }
    g.options.motion.strength = 100;
    assert!(draw(&mut g, &w, "")? != stiff);
    w.restore(before.decode::<tenchu_kurenai::checkpoint::WorldSnapshot>()?)?;
    assert!(draw(&mut g, &w, "")? == stiff);
    let w = setup(2)?;
    let target = w.player.model.bone_position(11);
    g.options.cinematic[0] = Some((
        View {
            eye: target - Vec3::new(56., 10., 36.),
            target,
            ..Default::default()
        },
        420.,
    ));
    g.options.motion = Motion {
        wind: 100,
        ..Default::default()
    };
    let hood = draw(&mut g, &w, "hood")?;
    g.options.motion.equipment = true;
    let ties = draw(&mut g, &w, "ties")?;
    let [a, b] = diff(&hood, &ties);
    assert!(a > 20 && b == 0, "{a} {b}");
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pack_motion() -> Result<()> {
    use super::super::{
        artwork::Library,
        campaign::{Campaign, Disc},
        pack_motion::Springs,
    };
    use crate::{kurenai::save::Storage, settings::Settings};
    use tenchu_kurenai::input::{Pad, Port};

    let example = include_str!("../../../../../docs/kurenai-artwork.md")
        .split_once("## Secondary motion")
        .unwrap()
        .1
        .split_once("```json")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let root = std::env::temp_dir().join(format!("kurenai-motion-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let file = root.join("pack.json");
    std::fs::write(&file, example).unwrap();
    let mut artwork = Library::default();
    let mut settings = Settings::default();
    settings.graphics.motion.body = true;
    artwork.load(Some(&root))?;
    let pack = artwork.active(&settings).unwrap();
    assert!(pack.textures.is_empty());
    for invalid in [
        "kurenai/81/20",
        "kurenai/5/29",
        "kurenai/8",
        "kurenai/-1/20",
    ] {
        std::fs::write(&file, example.replace("kurenai/0/20", invalid)).unwrap();
        assert!(artwork.load(Some(&root)).is_err());
        assert!(std::sync::Arc::ptr_eq(
            &artwork.active(&settings).unwrap(),
            &pack
        ));
    }
    std::fs::remove_dir_all(root).unwrap();
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(disc, Storage::volatile(), Some((0, 0)), true)?;
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut springs = Springs::default();
    let mut port = Port::default();
    for t in 0..36 {
        port.update(Pad {
            left: if t < 30 { [127, 0] } else { [0, 127] },
            ..Pad::default()
        });
        c.world_mut()
            .unwrap()
            .tick_coop([&port; 2], [Control::default(); 2], &mut || 7)?;
        springs.advance(&c, &settings, Some(&pack), &Default::default());
    }
    c.world_mut().unwrap().mission.game.fade.alpha = 0.;
    let world = c.world().unwrap();
    let before = checkpoint(world)?.bytes()?;
    let mut g = super::screen_tests::graphics()?;
    g.artwork = Some(pack.clone());
    g.options.motion = settings.graphics.motion.clone();
    g.options.widescreen = true;
    g.options.hud = false;
    let rin = world.partner.as_ref().unwrap();
    assert_eq!(rin.archive(), 0);
    let target = rin.player.model.bone_position(20);
    g.options.cinematic = [-58., 58.].map(|x| {
        Some((
            View {
                eye: target + Vec3::new(x, -8., 70.),
                target,
                ..Default::default()
            },
            460.,
        ))
    });
    let texture = g.gpu.capture_target([1280, 360]);
    let draw = |g: &mut Graphics, name: &str| -> Result<Vec<u8>> {
        c.draw(g, &texture)?;
        if !name.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &texture,
                &Path::new(&dir).join(format!("kurenai-pack-{name}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &texture)
    };
    for heroes in [false, true] {
        g.options.detail.heroes = heroes;
        g.poses.springs = Default::default();
        let fixed = draw(&mut g, if heroes { "" } else { "fixed" })?;
        g.poses.springs = springs.sample(&c, &settings, Some(&pack), 1.);
        let moved = draw(&mut g, if heroes { "" } else { "moved" })?;
        let mut changed = [0; 2];
        for (i, (a, b)) in fixed.chunks_exact(4).zip(moved.chunks_exact(4)).enumerate() {
            changed[i % 1280 / 640] += usize::from(a != b);
        }
        assert!(
            changed.iter().all(|n| *n > 20),
            "heroes {heroes}, changed {changed:?}"
        );
        springs.advance(&c, &settings, Some(&pack), &Default::default());
        g.poses.springs = springs.sample(&c, &settings, Some(&pack), 1.);
        assert!(draw(&mut g, "")? == moved);
        settings.retro = true;
        g.poses.springs = springs.sample(&c, &settings, Some(&pack), 1.);
        assert!(draw(&mut g, "")? == fixed);
        settings.retro = false;
    }
    assert!(before == checkpoint(world)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "needs Kurenai and Taizen discs"]
fn kurenai_borrowed_moves_only_pose_the_selected_hero() -> Result<()> {
    use super::weather_tests::load;
    use crate::{startup::Destination, window::roster::Roster};
    let disc = Assets::open(crate::source::open_disc(
        &Destination::Kurenai.connected()?.unwrap(),
    )?)?;
    let point = Vec3::new(4000., -5000., -10500.);
    let mut original = load(&disc, 0, point)?;
    let mut borrowed = load(&disc, 0, point)?;
    let mut library = Roster::default();
    let roster = library
        .load(Destination::Kurenai, true)
        .ok_or("Missing disc library")?;
    let style = roster.style("taizen/2", disc.fighter(borrowed.data.definition.hero)?)?;
    borrowed.data.set_moveset("taizen/2".into(), style);
    for _ in 0..8 {
        step(&mut original)?;
        step(&mut borrowed)?;
    }
    assert_ne!(
        original.player.model.bone(14),
        borrowed.player.model.bone(14)
    );
    assert_eq!(
        original.player.actor.position,
        borrowed.player.actor.position
    );
    assert_eq!(
        original.partner.as_ref().unwrap().player.model.bone(14),
        borrowed.partner.as_ref().unwrap().player.model.bone(14)
    );
    borrowed.data.set_moveset(String::new(), Default::default());
    for _ in 0..10 {
        step(&mut original)?;
        step(&mut borrowed)?;
    }
    assert_eq!(
        original.player.model.bone(14),
        borrowed.player.model.bone(14)
    );
    Ok(())
}

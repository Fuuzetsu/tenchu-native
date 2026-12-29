use super::super::{Disc, Players, Storage, Store};
use super::*;
use crate::{
    randomizer::{Document, Run, Source},
    rewind::Recorder,
    settings::{library::Manager, overlay::Edit},
};

fn campaign() -> Result<Campaign> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    Campaign::open(disc, Storage::volatile(), Some((3, 0)), true)
}

fn state(s: &Session) -> Result<Vec<u8>> {
    s.campaign
        .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?
        .bytes()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_benchmark_scenes_remain_in_play_at_max_duration() -> Result<()> {
    let campaign = campaign()?;
    for (episode, layout) in CLIPS {
        let mut scene = Scene::load(&campaign, episode, layout)?;
        for frame in 0..120 * 60 {
            tick(&mut scene.game, &mut scene.pads)?;
            let w = scene.game.world().unwrap();
            assert!(
                w.gameplay() && !w.mission.game.hidden,
                "episode {episode}, frame {frame}"
            );
            assert_eq!(w.stage.episode, episode);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_benchmark_isolates_campaign_and_seeded_cancellation() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-benchmark-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut s = Session::with_campaign(
        campaign()?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        Manager::new(root.join("presets.json")),
    );
    for _ in 0..120 {
        tick(&mut s.campaign, &mut s.pads)?;
    }
    let adapter =
        pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default())).unwrap();
    let mut graphics =
        pollster::block_on(Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let size = [384, 320];
    let target = graphics.gpu.capture_target(size);
    let pixels = |g: &Graphics| crate::capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target);
    let samples = crate::settings::edit::supported_samples(graphics.gpu.sample_counts(), 4);
    s.settings.graphics.samples = 4;
    s.settings.graphics.set_filtering(4);
    s.settings.graphics.magnification = 1;
    graphics.options = s.options();
    let before = state(&s)?;
    s.campaign.draw(&mut graphics, &target)?;
    let normal = pixels(&graphics)?;
    s.edit(Edit::Benchmark);
    assert!(s.benchmarks.active() && s.menu_active());
    let opts = shared::Options {
        seconds: 2,
        ..Default::default()
    };
    s.benchmarks.ui.pending = Some(opts.clone());
    s.benchmarks
        .start(&s.settings, &graphics, &adapter.get_info(), size);
    let measured_gpu = graphics
        .gpu
        .device
        .features()
        .contains(crate::renderer::timing::FEATURES);
    let mut frames = 0;
    loop {
        let mut timing = CpuFrame::default();
        if !s.benchmarks.advance(&s.campaign, &mut timing)? {
            break;
        }
        s.benchmarks.draw(&target, &mut timing)?;
        let run = s.benchmarks.ui.run.as_ref().unwrap();
        if matches!(run.frame, 1 | 61 | 120) {
            let frame = pixels(&graphics)?;
            let colors = frame
                .chunks_exact(4)
                .collect::<std::collections::HashSet<_>>();
            assert!(
                colors.len() > 1000,
                "{} has {} colors",
                run.title,
                colors.len()
            );
            if let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                let image = std::path::Path::new(&path)
                    .join(format!("kurenai-benchmark-{}-{}.png", run.scene, run.frame));
                crate::capture::read_image(
                    &graphics.gpu.device,
                    &graphics.gpu.queue,
                    &target,
                    &image,
                )?;
            }
        }
        graphics.gpu.device.poll(wgpu::Maintain::Wait);
        s.benchmarks.record(timing);
        frames += 1;
    }
    assert_eq!(frames, 480);
    s.finish_benchmark(None)?;
    s.advance()?;
    assert_eq!(state(&s)?, before);
    s.campaign.draw(&mut graphics, &target)?;
    assert!(pixels(&graphics)? == normal);
    let report = serde_json::to_value(s.benchmarks.ui.report.take().unwrap()).unwrap();
    assert_eq!(
        report["sample_counts"],
        serde_json::json!(graphics.gpu.sample_counts())
    );
    assert_eq!(report["graphics"]["samples"], samples);
    assert_eq!(report["graphics"]["anisotropy"], 4);
    assert_eq!(report["graphics"]["magnification"], 1);
    let scenes = report["scenes"].as_array().unwrap();
    assert_eq!(scenes.len(), CLIPS.len());
    for (row, (episode, layout)) in scenes.iter().zip(CLIPS) {
        assert_eq!(row["id"], format!("kurenai-{episode}-{}", layout + 1));
        assert_eq!(row["frames"], 120);
        assert_eq!(row["frame"]["samples"], 60);
        assert!(row["simulation_audio"]["mean_ms"].as_f64().unwrap() > 0.);
        if measured_gpu {
            assert!(row["gpu"]["samples"].as_u64().unwrap() > 0);
            assert_eq!(row["gpu_passes"][1]["samples"], row["gpu"]["samples"]);
            assert_eq!(row["gpu_passes"][0]["samples"], 0);
        }
    }
    s.key(winit::keyboard::KeyCode::Escape, true);
    assert!(!s.benchmarks.active());
    let run = Run::new(Document::for_source(Source::Kurenai));
    let seed = run.kurenai(&s.campaign.randomizer_catalog()?)?;
    s.campaign = s.campaign.for_challenge(seed)?;
    let seeded = state(&s)?;
    s.edit(Edit::Benchmark);
    s.benchmarks.ui.pending = Some(shared::Options {
        auto_target: Some(120),
        ..opts
    });
    s.benchmarks
        .start(&s.settings, &graphics, &adapter.get_info(), size);
    assert!(
        s.benchmarks
            .advance(&s.campaign, &mut CpuFrame::default())?
    );
    s.key(winit::keyboard::KeyCode::Escape, true);
    let cancel = s
        .benchmarks
        .advance(&s.campaign, &mut CpuFrame::default())
        .unwrap_err();
    s.finish_benchmark(Some(cancel))?;
    let report = serde_json::to_value(s.benchmarks.ui.report.take().unwrap()).unwrap();
    assert!(report["recommendation"].is_null() && report["cancelled"].is_string());
    assert_eq!(state(&s)?, seeded);
    assert!(!s.store.path.exists() && !root.join("presets.json").exists());
    std::fs::remove_dir(root).map_err(|e| e.to_string())
}

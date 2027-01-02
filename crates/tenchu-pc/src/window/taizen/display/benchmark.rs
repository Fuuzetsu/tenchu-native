use super::*;

pub(crate) fn benchmark_command(
    assets: Assets,
    options: crate::window::benchmark::Options,
) -> Result<()> {
    use crate::window::benchmark::{Benchmarks, Run};
    let gpu = pollster::block_on(egui_wgpu::RenderState::create(
        &Default::default(),
        &wgpu::Instance::default(),
        None,
        None,
        1,
        false,
    ))
    .map_err(|e| e.to_string())?;
    let mut settings = settings::Store::new()?.load_for(settings::runtime::Runtime::Taizen)?;
    let art = artwork::load(None)?;
    let window = options.size.unwrap_or([WIDTH as u32, HEIGHT as u32]);
    settings.retro = false;
    if options.size.is_some() {
        settings.taizen.resolution = 0;
    }
    let size = Viewport {
        window: window.map(|n| n as usize),
        limit: gpu.device.limits().max_texture_dimension_2d as usize,
    }
    .size(&settings, false);
    let mut suite = Benchmarks::new(None);
    let missions = [16, 4, 25];
    suite.run = Some(Run::new(
        (),
        options,
        &settings,
        &gpu.device,
        &[1],
        &gpu.adapter.get_info(),
        size.map(|n| n as u32),
        None, // Taizen renders into its own scene texture.
        art.status(),
        missions.len(),
    ));
    let run = suite.run.as_mut().unwrap();
    run.artwork = if run.settings.graphics.asset_pack {
        art.status()
    } else {
        "Disc artwork".into()
    };
    for (i, mission) in missions.into_iter().enumerate() {
        run.scene = i;
        run.title = format!("Shinobi Taizen · Mission {mission}");
        let mut game = boot(
            assets.clone(),
            Language::Japanese,
            Saves::default(),
            Some(mission),
            Some(2),
            false,
        )?;
        for _ in 0..600 {
            game.tick(Input {
                buttons: if game.briefing_ready()
                    || game.in_scene() && game.frame().is_multiple_of(12)
                {
                    8
                } else {
                    0
                },
                ..Default::default()
            })?;
            game.take_movie();
            if !game.menu_controls() {
                break;
            }
        }
        if game.menu_controls() {
            return Err(format!("Could not start {}", run.title));
        }
        let mut world = World::default();
        let mut renderer = gpu::Renderer::new(&gpu.device);
        let mut previous = Instant::now();
        for frame in 1..=run.frames() {
            run.frame = frame;
            let now = Instant::now();
            let mut timing = CpuFrame {
                interval: now.duration_since(previous).as_secs_f32() * 1000.,
                ..Default::default()
            };
            previous = now;
            if frame % 2 == 1 {
                game.tick(Input::default())?;
                world.tick(&game, &run.settings.graphics);
            }
            if run.settings.graphics.interpolation && world.animation.poses.ready(&game) {
                world.animation.phase = Some(if frame % 2 == 1 { 0. } else { 0.5 });
            }
            timing.simulation = now.elapsed().as_secs_f32() * 1000.;
            let now = Instant::now();
            let scene = Scene {
                game: &game,
                world: &world,
                camera: None,
                photo: false,
                movable: None,
            };
            let (batches, env) = scene
                .batches(&gpu, &run.settings, &art, size)
                .ok_or("Taizen GPU rendering unavailable")?;
            timing.prepare = now.elapsed().as_secs_f32() * 1000.;
            let now = Instant::now();
            renderer.render(
                &gpu.device,
                &gpu.queue,
                &batches,
                size.map(|n| n as u32),
                env.as_ref(),
            );
            timing.draw.submit = now.elapsed().as_secs_f32() * 1000.;
            let now = Instant::now();
            run.wait(&gpu.device, &gpu.queue);
            timing.draw.wait = now.elapsed().as_secs_f32() * 1000.;
            run.record(timing, None);
        }
        if !run.finish_scene(&format!("taizen-{mission}")) {
            return Err(format!("No frames were measured for {}", run.title));
        }
    }
    suite.finish(None).unwrap().export
}

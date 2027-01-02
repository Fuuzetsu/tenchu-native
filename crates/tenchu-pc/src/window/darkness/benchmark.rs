use super::*;
use crate::{
    debug::{camera::Camera, inspection::Scene as _},
    window::benchmark as shared,
};
use glam::{Mat4, Vec3};
use tenchu_rfd::{
    Pad,
    campaign::{Hero, Mission, stage_name},
};

const CLIPS: [(Hero, u8); 4] = [
    (Hero::Rikimaru, 3),
    (Hero::Ayame, 1),
    (Hero::Tesshu, 4),
    (Hero::Rikimaru, 7),
];

pub(super) struct Benchmarks {
    pub ui: shared::Benchmarks<()>,
    pub scene: Option<Box<Scene>>,
    cancelled: Option<String>,
    last: Option<Instant>,
}

impl Default for Benchmarks {
    fn default() -> Self {
        let mut ui = shared::Benchmarks::new(None);
        ui.description = "Run four fixed camera paths in Return from Darkness with the current artwork and weather. The benchmark measures frame times and CPU work. Your campaign or randomized run stays paused.";
        Self {
            ui,
            scene: None,
            cancelled: None,
            last: None,
        }
    }
}

pub(super) struct Scene {
    pub game: Game,
    pub environment: weather::Environment,
    pub debug: Debug,
    start: Camera,
}

impl Scene {
    fn load(path: &Path, hero: Hero, stage: u8) -> Result<Box<Self>> {
        let mut game = Game::open(
            crate::source::open_disc(path)?,
            None,
            Box::<tenchu_rfd::Xmv>::default(),
        )?;
        game.advance_to_title()?;
        game.start_mission(Mission {
            hero,
            stage,
            ..Default::default()
        })?;
        for i in 0..2300 {
            let state = game.state();
            if state.playing() && state.mission_time >= 45 {
                let start = game.camera().ok_or("No initial RFD camera")?;
                return Ok(Box::new(Self {
                    game,
                    start,
                    environment: Default::default(),
                    debug: Default::default(),
                }));
            }
            let skip = state.mode == 5 && i % 10 == 0;
            let buttons = if !skip {
                0
            } else if state.mission_flags & 0x20 != 0 {
                Pad::A
            } else {
                Pad::START
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        Err(format!("Could not enter {}", stage_name(stage)))
    }

    pub fn camera(&self, run: &shared::Run<()>) -> Option<Mat4> {
        let mut camera = self.start;
        let t = run.frame as f32 / run.frames() as f32;
        let target = Vec3::from(self.game.state().players[0].position) - Vec3::Y * 100.;
        let distance = camera.position.distance(target);
        camera.yaw += (t - 0.5) * 0.32;
        camera.position = target - camera.forward() * distance;
        inspection::projection(&self.game, camera)
    }
}

fn artwork(settings: &Settings) -> String {
    if settings.graphics.asset_pack {
        "Return from Darkness · replacement artwork enabled, disc fallback"
    } else {
        "Return from Darkness · disc artwork"
    }
    .into()
}

impl Benchmarks {
    pub fn active(&self) -> bool {
        self.ui.open || self.running()
    }

    pub fn running(&self) -> bool {
        self.ui.run.is_some() || self.ui.pending.is_some()
    }

    pub fn cancel(&mut self, reason: &str) {
        if self.running() {
            self.cancelled = Some(reason.into());
        } else {
            self.ui.open = false;
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if self.ui.show(ctx) {
            self.cancel("Cancelled by user");
        }
    }

    pub fn start(
        &mut self,
        settings: &Settings,
        device: &wgpu::Device,
        samples: &[u32],
        adapter: &wgpu::AdapterInfo,
        size: [u32; 2],
        format: wgpu::TextureFormat,
    ) {
        let Some(options) = self.ui.pending.take() else {
            return;
        };
        self.ui.run = Some(shared::Run::new(
            (),
            options,
            settings,
            device,
            samples,
            adapter,
            size,
            Some(format),
            artwork(settings),
            CLIPS.len(),
        ));
        self.ui.open = false;
    }

    pub(super) fn advance(
        &mut self,
        path: &Path,
        textures: &artwork::Textures,
        timing: &mut CpuFrame,
    ) -> Result<bool> {
        if let Some(reason) = self.cancelled.take() {
            return Err(reason);
        }
        let run = self.ui.run.as_mut().unwrap();
        if run.frame >= run.frames() {
            let (hero, stage) = CLIPS[run.scene];
            if !run.finish_scene(&format!("rfd-{}-{stage}", hero.name())) {
                return Err("No benchmark frames were measured".into());
            }
            run.scene += 1;
            if run.scene == CLIPS.len() {
                if !run.next_trial() {
                    return Ok(false);
                }
                run.scene = 0;
            }
            self.scene = None;
        }
        if self.scene.is_none() {
            let (hero, stage) = CLIPS[run.scene];
            run.frame = 0;
            run.title = format!("{} · {}", hero.name(), stage_name(stage));
            run.artwork = artwork(&run.settings);
            self.scene = Some(Scene::load(path, hero, stage)?);
            self.last = None;
        }
        let scene = self.scene.as_mut().unwrap();
        let start = Instant::now();
        timing.interval = self.last.replace(start).map_or(0., ms);
        run.frame += 1;
        scene.game.tick([Some(Pad::default()), None, None, None])?;
        timing.simulation = ms(start);
        let start = Instant::now();
        scene
            .environment
            .advance(&scene.game, &run.settings, textures);
        timing.prepare = ms(start);
        Ok(true)
    }
}

impl Session {
    pub(super) fn advance_benchmark(&mut self, timing: &mut CpuFrame) {
        let cancelled = match self.benchmarks.advance(&self.path, &self.artwork, timing) {
            Ok(true) => return,
            Ok(false) => None,
            Err(error) => Some(error),
        };
        self.benchmarks.scene = None;
        self.reset_input();
        if let Some(result) = self.benchmarks.ui.finish(cancelled) {
            if let Err(error) = result.export {
                self.notice(error);
            }
            if let Some(auto) = result.recommendation {
                match self.presets.save_auto(auto.clone()) {
                    Ok(_) => {
                        auto.visual.apply(&mut self.settings);
                        self.save_settings();
                    }
                    Err(error) => self.notice(error),
                }
            }
        }
        self.reset_drawing = true;
    }
}

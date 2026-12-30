//! Optional stage weather. The active weather tasks and wind still run
//! on the original schedule. Neither the camera nor F1 advances the field.
#[path = "leaves.rs"]
mod leaves;
use super::{
    Aspect, Mesh, Options, Projection, World,
    geometry::StageDraw,
    gpu::{Gpu, WeatherSurface},
};
use crate::{
    render_mesh,
    settings::Weather as Settings,
    visuals::{
        surfaces::{GridFace, Surfaces},
        weather::{Accumulation, Runoff},
    },
    window::kurenai::tracks::{Tracks, climate},
};
use glam::{Mat4, Vec3};
use tenchu_kurenai::ground::Ground;

/// Weather works in millimetres, the Kurenai map in centimetres.
pub(in crate::window::kurenai) const UNITS: f32 = 10.;

#[derive(Default)]
pub(super) struct Atmosphere {
    shelter: Option<Surfaces>,
    groves: Option<leaves::Groves>,
    accumulation: Accumulation,
    roofs: [Option<Roofs>; 2],
    surface: Option<WeatherSurface>,
    pub(super) lights: Vec<crate::lighting::Light>,
    active: bool,
    blades: bool,
    fields: u32,
    snow: f32,
    haze: bool,
}

struct Roofs {
    visible: Vec<usize>,
    preview: bool,
    runoff: Runoff,
    water: Option<Surfaces>,
    soles: soles::Soles,
    patches: super::floor_marks::Patches,
}

impl Roofs {
    fn current<'a>(slot: &'a mut Option<Self>, stage: &StageDraw<'_>) -> &'a mut Self {
        if slot
            .as_ref()
            .is_some_and(|r| r.visible != stage.visible || r.preview != stage.preview)
        {
            *slot = None;
        }
        slot.get_or_insert_with(|| Self {
            visible: stage.visible.to_vec(),
            preview: stage.preview,
            runoff: Runoff::new(stage.roofs()),
            water: None,
            soles: Default::default(),
            patches: Default::default(),
        })
    }
}

fn cover_faces(stage: &tenchu_assets::kurenai::Stage) -> impl Iterator<Item = [Vec3; 3]> {
    // Only fixed BOH groups can be cached across doors and object
    // replacements. Use the projectile floor and wall mask.
    stage
        .groups
        .iter()
        .filter(|group| group.flags == 0)
        .flat_map(|group| &group.faces)
        .filter(|face| face.flags & 0x60000 != 0)
        .map(|face| face.vertices.map(|p| Vec3::from(p) * UNITS))
}

fn shelter(stage: &tenchu_assets::kurenai::Stage) -> Surfaces {
    let vertices: Vec<_> = cover_faces(stage)
        .flat_map(|positions| {
            GridFace {
                positions,
                flags: render_mesh::FOG,
            }
            .vertices()
        })
        .collect();
    Surfaces::new(&vertices)
}

fn casters(stage: &tenchu_assets::kurenai::Stage) -> Vec<[f32; 3]> {
    let mut points: Vec<_> = cover_faces(stage).flatten().map(|v| v.to_array()).collect();
    // In episodes 13 and 14 the separate rain bank also contains roofs.
    // Ground::rain_height uses the A,B,C plane across the entire cell and
    // treats a 100 cm discontinuity as a miss. Keep raised cells only.
    if matches!(stage.episode, 13 | 14) {
        let bank = &stage.ground[1];
        let [width, depth] = bank.dimensions;
        let [left, top] = bank.origin;
        let d = bank.spacing;
        for z in 0..depth {
            for x in 0..width {
                let [a, b, c] =
                    [(x, z), (x + 1, z), (x, z + 1)].map(|(x, z)| bank.vertex(x, z).unwrap().0);
                if a.max(b).max(c) - a.min(b).min(c) >= 100.
                    || [(x, z), (x + 1, z), (x, z + 1)]
                        .into_iter()
                        .zip([a, b, c])
                        .all(|((x, z), roof)| {
                            stage.ground[0]
                                .vertex(x, z)
                                .is_some_and(|(ground, _)| roof >= ground)
                        })
                {
                    continue;
                }
                let x = left + x as f32 * d;
                let z = top - z as f32 * d;
                let tile = [
                    [x, a, z],
                    [x + d, b, z],
                    [x, c, z - d],
                    [x + d, b + c - a, z - d],
                ];
                points.extend([0, 1, 2, 2, 1, 3].map(|i| tile[i].map(|v| v * UNITS)));
            }
        }
    }
    points
}

fn rain_height(ground: &Ground<'_>, position: Vec3) -> Option<f32> {
    let height = ground.rain_height(position / UNITS);
    height.attribute.map(|_| height.y * UNITS)
}

pub(super) fn exposed(
    probe: Vec3,
    direction: Vec3,
    shelter: &Surfaces,
    ground: &Ground<'_>,
) -> bool {
    shelter.exposed(probe, direction)
        && rain_height(ground, probe).is_none_or(|y| y >= probe.y - 100.)
}

#[path = "soles.rs"]
mod soles;

impl Atmosphere {
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        world: &World,
        options: &Options,
        coatings: bool,
        tracks: Option<&Tracks>,
    ) -> Vec<crate::renderer::shelter::PointFace> {
        self.lights.clear();
        self.active = false;
        self.blades = false;
        self.haze = false;
        if world.mission.game.hidden || options.collision_only {
            return Vec::new();
        }
        self.fields = Tracks::weather_fields(world, tracks);
        let sample = self
            .accumulation
            .sample(self.fields, climate(world), &options.weather);
        self.snow = sample.snow;
        let daylight = options.daylight(world);
        let lit = options.shading && (options.lighting.enabled || daylight.is_some());
        self.active = lit || sample.wet + sample.puddles + sample.snow > 0.;
        self.haze = options.weather.resolved(sample.conditions).haze_strength() > 0.;
        let mirrors = options.shading && options.textures && options.weapon_reflections > 0;
        self.blades = mirrors || coatings;
        if !self.uses_projection() {
            return Vec::new();
        }
        let surface = self
            .surface
            .get_or_insert_with(|| WeatherSurface::new(gpu, &casters(&world.stage)));
        // Both camera positions contribute to the shared shelter maps
        // and both rooms to the light grid, including on a network peer.
        self.lights = options.stage_lights(world);
        let aspect = options.aspect(world);
        let camera = |index| {
            let p = options.projection(world, index);
            let mm = Mat4::from_scale(Vec3::splat(1. / UNITS));
            let clip = Mat4::from_cols_array_2d(&aspect.clip(p.matrix)) * mm;
            (p.view * mm, clip, p.eye * UNITS)
        };
        let first = camera(0);
        let second = options.split(world).then(|| camera(1));
        super::lights::shadow_order(
            &mut self.lights,
            options,
            (first.1, first.2),
            second.map(|v| (v.1, v.2)),
        );
        let mut lighting = options.lighting.clone();
        if !lighting.enabled || !options.scene_sky(world) {
            lighting.directional.intensity = 0;
            lighting.sky_tint = 0;
        }
        surface.prepare(
            gpu,
            first.0,
            second.map(|v| v.0),
            sample,
            &options.weather,
            (lit || mirrors).then_some(crate::renderer::shelter::Points {
                settings: &lighting,
                daylight,
                shelter: options.sky.rfd_shelter && (daylight.is_some() || mirrors),
                lights: &self.lights,
                time: super::gpu::water_time(world),
                clip: (first.1, second.map(|v| v.1)),
            }),
        )
    }

    pub(super) fn actors(
        &mut self,
        world: &World,
        options: &Options,
    ) -> Option<super::sky::ActorSky<'_>> {
        Some(super::sky::ActorSky {
            daylight: options.daylight(world)?,
            cover: self.shelter.get_or_insert_with(|| shelter(&world.stage)),
            shelter: options.sky.rfd_shelter,
            shadows: options.lighting.shadows,
        })
    }

    pub(super) fn uses_projection(&self) -> bool {
        self.active || self.haze || self.blades
    }

    pub(super) fn upload_coats(&mut self, gpu: &Gpu, mesh: &Mesh) {
        if let Some(surface) = self.surface.as_mut().filter(|_| self.blades) {
            surface.upload_coats(gpu, &mesh.coatings);
        }
    }

    pub(super) fn blades(&self) -> Option<&WeatherSurface> {
        self.surface.as_ref().filter(|_| self.blades)
    }

    pub(super) fn mist(&self) -> Option<&WeatherSurface> {
        self.surface.as_ref().filter(|_| self.haze)
    }

    pub(super) fn surface(&self) -> Option<&WeatherSurface> {
        self.surface.as_ref().filter(|_| self.active)
    }

    pub(super) fn floor(
        &mut self,
        index: usize,
        stage: &StageDraw<'_>,
    ) -> super::floor_marks::Floor<'_> {
        let room = Roofs::current(&mut self.roofs[index], stage);
        super::floor_marks::Floor {
            surfaces: room.runoff.surfaces(),
            patches: &mut room.patches,
        }
    }

    pub(super) fn blood_water(
        &mut self,
        mesh: &mut Mesh,
        camera: usize,
        stage: &StageDraw<'_>,
        stains: &crate::window::kurenai::stains::Stains,
        settings: &crate::settings::Blood,
    ) {
        use crate::{settings::blood_palette, visuals::blood};
        let mut marks = stains.water(settings).peekable();
        if marks.peek().is_none() {
            return;
        }
        let room = Roofs::current(&mut self.roofs[camera], stage);
        let water = room.water.get_or_insert_with(|| stage.water_surfaces());
        let amount = (f32::from(settings.amount) / 100.).sqrt();
        let contacts = marks.map(|(position, pool, age, seed)| {
            let radius = if pool {
                160. * f32::from(settings.death_size) / 100.
            } else {
                80.
            };
            (position * UNITS, radius * amount, age, seed)
        });
        let mut vertices = blood::Blood::water_from_fields(water, settings, contacts);
        if vertices.is_empty() {
            return;
        }
        let [r, g, b, mode] = blood_palette::uniform(settings, [64. / 255., 0., 0.]);
        if mode != 0. {
            for v in &mut vertices {
                v.color = [r, g, b];
            }
        }
        mesh.weather(&vertices);
    }

    pub(super) fn blood_prints(
        &mut self,
        mesh: &mut Mesh,
        camera: usize,
        stage: &StageDraw<'_>,
        view: Projection,
        stains: &crate::window::kurenai::stains::Stains,
        blood: &crate::settings::Blood,
    ) {
        let mut prints = stains
            .prints(blood)
            .filter(|(p, _, _)| view.project(p.position).is_some())
            .peekable();
        if prints.peek().is_some() {
            let room = Roofs::current(&mut self.roofs[camera], stage);
            room.soles
                .blood(mesh, prints, room.runoff.surfaces(), blood);
        }
    }

    pub(super) fn draw(
        &mut self,
        mesh: &mut Mesh,
        world: &World,
        view: Projection,
        aspect: Aspect,
        options: &Options,
        (index, stage, tracks): (usize, &StageDraw<'_>, Option<&Tracks>),
    ) {
        let fields = self.fields;
        let climate = climate(world);
        let settings = &options.weather;
        let settings = settings.resolved(settings.conditions(u64::from(fields / 2), climate));
        let steps = tracks.filter(|t| options.effects.scatter && t.scattering());
        let tracks = tracks.filter(|t| settings.footprints && self.snow > 0.01 && !t.empty());
        if !settings.mode.precipitates() && tracks.is_none() && steps.is_none() {
            return;
        }
        let surfaces = self.shelter.get_or_insert_with(|| shelter(&world.stage));
        let ground = Ground::new(&world.stage);
        let height = |position| rain_height(&ground, position);
        let camera = Mat4::from_cols_array_2d(&aspect.clip(view.matrix))
            * Mat4::from_scale(Vec3::splat(1. / UNITS));
        let eye = view.eye * UNITS;
        let roofs = &mut self.roofs[index];
        let drips = settings.mode.rain()
            && settings.runoff
            && settings.runoff_amount > 0
            && settings.amount > 0;
        if drips || tracks.is_some() || steps.is_some() {
            Roofs::current(roofs, stage);
        }
        if let (Some(tracks), Some(room)) = (tracks, roofs.as_mut()) {
            room.soles.draw(
                mesh,
                tracks,
                &settings,
                self.snow,
                camera,
                (room.runoff.surfaces(), surfaces, &ground),
            );
        }
        if let (Some(steps), Some(room)) = (steps, roofs.as_ref()) {
            soles::scatter(
                mesh,
                steps,
                &settings,
                &options.effects,
                (camera, view),
                (room.runoff.surfaces(), surfaces, &ground),
            );
        }
        if !settings.mode.precipitates() {
            return;
        }
        let runoff = roofs.as_mut().filter(|_| drips).map(|r| &mut r.runoff);
        let geometry =
            self.accumulation
                .field(fields, (camera, eye), &settings, surfaces, height, runoff);
        mesh.weather(&geometry.vertices);
        let flash = self.accumulation.flash(&settings);
        if flash > 0. && surfaces.exposed(eye, Vec3::Y) && height(eye).is_none_or(|y| eye.y < y) {
            mesh.rect([0., 0., 512., 224.], [0.72, 0.8, 1., flash]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weather_shelter() -> tenchu_assets::Result<()> {
    use crate::settings::WeatherMode;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = tenchu_kurenai::Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for episode in [13, 14] {
        let stage = assets.stage(episode)?;
        let ground = Ground::new(&stage);
        let roof = Vec3::new(800., -2300., -1800.);
        assert!(ground.height(roof).y > roof.y);
        assert!(rain_height(&ground, roof * UNITS).unwrap() < roof.y * UNITS);
        // Beside the building the rain grid is open overhead, but
        // wind-driven particles can still intersect BOH group 22.
        let position = Vec3::new(502., -2300., -1954.) * UNITS;
        assert!(rain_height(&ground, position).unwrap() > position.y);
        let cover = shelter(&stage);
        assert!(cover.exposed(position, Vec3::Y));
        let blizzard = Settings {
            mode: WeatherMode::Blizzard,
            wind: 55,
            heading: 240,
            ..Default::default()
        };
        assert!(!cover.exposed(position, blizzard.direction()));
        assert!(!exposed(roof * UNITS, Vec3::Y, &cover, &ground));
        assert!(exposed(position, Vec3::Y, &cover, &ground));
        assert!(!exposed(position, blizzard.direction(), &cover, &ground));
    }
    Ok(())
}

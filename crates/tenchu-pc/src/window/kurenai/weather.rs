//! Optional stage weather. The active weather tasks and wind still run
//! on the original schedule. Neither the camera nor F1 advances the field.
use super::{Aspect, Mesh, Projection, World};
use crate::{
    render_mesh,
    settings::{Climate, Weather as Settings},
    visuals::{
        surfaces::{GridFace, Surfaces},
        weather::Weather,
    },
};
use glam::{Mat4, Vec3};
use tenchu_kurenai::ground::Ground;

/// Weather works in millimetres, the Kurenai map in centimetres.
pub(super) const UNITS: f32 = 10.;

#[derive(Default)]
pub(super) struct Atmosphere {
    shelter: Option<Surfaces>,
    weather: Weather,
}

fn shelter(stage: &tenchu_assets::kurenai::Stage) -> Surfaces {
    // Only the fixed BOH groups can be cached across doors and object
    // replacements. Use the projectile floor and wall mask.
    let mut vertices = Vec::new();
    for group in &stage.groups {
        if group.flags != 0 {
            continue;
        }
        for face in &group.faces {
            if face.flags & 0x60000 == 0 {
                continue;
            }
            vertices.extend(
                GridFace {
                    positions: face.vertices.map(|p| Vec3::from(p) * UNITS),
                    flags: render_mesh::FOG,
                }
                .vertices(),
            );
        }
    }
    Surfaces::new(&vertices)
}

fn rain_height(ground: &Ground<'_>, position: Vec3) -> Option<f32> {
    let height = ground.rain_height(position / UNITS);
    height.attribute.map(|_| height.y * UNITS)
}

impl Atmosphere {
    pub(super) fn draw(
        &mut self,
        mesh: &mut Mesh,
        world: &World,
        view: Projection,
        aspect: Aspect,
        settings: &Settings,
    ) {
        let fields = world.mission.particles.stage.weather_fields();
        let climate = Climate {
            stage: usize::from(world.stage.episode),
            snow: false,
        };
        let settings = settings.resolved(settings.conditions(u64::from(fields / 2), climate));
        if !settings.mode.precipitates() {
            return;
        }
        let surfaces = self.shelter.get_or_insert_with(|| shelter(&world.stage));
        let ground = Ground::new(&world.stage);
        let height = |position| rain_height(&ground, position);
        let camera = Mat4::from_cols_array_2d(&aspect.clip(view.matrix))
            * Mat4::from_scale(Vec3::splat(1. / UNITS));
        let eye = view.eye * UNITS;
        self.weather.climate = climate;
        let geometry = self
            .weather
            .field(fields, camera, eye, &settings, surfaces, height);
        mesh.weather(&geometry.vertices);
        let flash = self.weather.sample(&settings, 1.).flash;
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
    }
    Ok(())
}

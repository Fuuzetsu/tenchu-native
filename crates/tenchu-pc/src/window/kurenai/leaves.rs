//! Extra leaves drift from autumn canopies. The camera-relative scripts
//! and the menu Momiji task continue to run on their original clocks.
use super::{
    super::geometry::StageView, Atmosphere, Mesh, Options, Projection, StageDraw, UNITS, World,
    climate, shelter,
};
use crate::settings::{Climate, Forecast, Weather, WeatherMode};
use crate::visuals::contact::{
    Contact,
    foliage::{self, Branch},
};
use glam::{Mat3, Mat4, Vec3};
use std::collections::BTreeMap;

// A random storm can start or stop within a leaf's lifetime. Sample
// the same forecast as the weather layer for each step of its path.
#[derive(Clone, Copy, PartialEq)]
struct Breeze {
    normal: Vec3,
    storm: Option<(Forecast, Climate, Vec3)>,
}

impl Breeze {
    fn new(weather: &Weather, force: u16, climate: Climate) -> Self {
        Self {
            normal: foliage::wind(weather, force),
            storm: (weather.mode == WeatherMode::Random).then(|| {
                (
                    weather.forecast,
                    climate,
                    foliage::wind(weather, weather.wind),
                )
            }),
        }
    }

    fn sequence(self) -> impl FnMut(u32) -> Vec3 {
        let mut series = None;
        move |tick| {
            if let Some((forecast, climate, wind)) = self.storm
                && series
                    .get_or_insert_with(|| forecast.series(u64::from(tick), climate))
                    .next()
                    .unwrap()
                    .mode
                    .precipitates()
            {
                wind
            } else {
                self.normal
            }
        }
    }
}

pub(super) struct Groves {
    density: u16,
    wind: Breeze,
    trees: BTreeMap<usize, Vec<Branch>>,
}

impl Atmosphere {
    pub(in crate::window::kurenai::graphics) fn leaves(
        &mut self,
        frame: &mut Mesh,
        world: &World,
        view: Projection,
        options: &Options,
        scene: &StageView,
        map: &StageDraw<'_>,
    ) {
        let effects = &options.effects;
        if !effects.leaves || effects.leaf_density == 0 {
            return;
        }
        let fields = world.mission.particles.stage.weather_fields();
        let tick = fields / 2;
        let wind = Breeze::new(&options.weather, options.motion.wind, climate(world));
        let density = effects.leaf_density;
        self.groves
            .take_if(|g| g.density != density || g.wind != wind);
        let grove = self.groves.get_or_insert_with(|| {
            let trees = scene
                .canopies(map.source)
                .into_iter()
                .map(|(image, cells)| {
                    let branches = cells
                        .into_iter()
                        .map(|c| {
                            let seed = c.min.to_array().into_iter().fold(0x5826_a725u32, |s, p| {
                                s.rotate_left(11) ^ p.to_bits().wrapping_mul(0xa24b_aed5)
                            });
                            Branch::new(seed, c)
                        })
                        .collect();
                    (image, branches)
                })
                .collect();
            Groves {
                density,
                wind,
                trees,
            }
        });
        let trees = &mut grove.trees;
        if trees.is_empty() {
            return;
        }
        let mut particles = Contact::default();
        for (&image, branches) in trees {
            if !map.visible.iter().any(|&i| {
                map.batches[map.chunks[i].clone()]
                    .iter()
                    .any(|b| b.image == image)
            }) {
                continue;
            }
            let surfaces = self.shelter.get_or_insert_with(|| shelter(&world.stage));
            for branch in branches {
                branch.sample(tick, surfaces, effects, wind.sequence(), &mut particles);
            }
        }
        let camera = Mat4::from_cols_array_2d(&options.aspect(world).clip(view.matrix))
            * Mat4::from_scale(Vec3::splat(1. / UNITS));
        let axes = (view.eye * UNITS, Mat3::from_mat4(view.view.transpose()));
        let alpha = if fields & 1 == 0 { 0. } else { 0.5 };
        // Shared folded leaves carry zero UV, giving full coverage in
        // the world-space weather pass and the active camera depth test.
        let geometry = particles.geometry_in_view(camera, axes, alpha, effects);
        if !geometry.vertices.is_empty() {
            frame.weather(&geometry.vertices);
        }
    }
}

#[test]
fn kurenai_leaves_follow_forecast_from_any_start() {
    let weather = Weather {
        mode: WeatherMode::Random,
        heading: 0,
        wind: 70,
        forecast: Forecast {
            chance: 100,
            interval: 8,
            minimum: 25,
            maximum: 25,
            ..Default::default()
        },
        ..Default::default()
    };
    let climate = Climate::default();
    let wind = Breeze::new(&weather, 20, climate);
    for start in [0, 237, 245, 981, 4900] {
        let mut sample = wind.sequence();
        for t in start..start + 2100 {
            let active = weather
                .conditions(u64::from(t), climate)
                .mode
                .precipitates();
            assert_eq!(sample(t), Vec3::Z * if active { 35. } else { 10. });
        }
    }
}

//! Optional weather follows nominal game time, independent of redraws.
use super::Game;
use crate::{
    render_mesh,
    renderer::darkness::{Scene, UNITS},
    settings::{Weather as Options, WeatherMode},
    visuals::{
        footprints::Footprints,
        interpolation::Part,
        sky::Clock,
        surfaces::{GridFace, Surfaces},
        weather::{SurfaceWeather, Weather},
    },
};
use glam::{Mat4, Vec3};
use tenchu_rfd::gpu::Particle;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Environment {
    #[serde(skip)]
    pub poses: super::interpolation::History,
    pub sky: Clock,
    pub blood: super::blood::Stains,
    pub motion: super::motion::Springs,
    pub impacts: super::impacts::Impacts,
    pub weather: Atmosphere,
}

impl Environment {
    // Keep the save format, but let adjacent ticks share persistent decal
    // and footprint geometry instead of copying it into every reverse delta.
    pub(super) fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        let Self {
            poses: _,
            sky,
            blood,
            motion,
            impacts,
            weather:
                Atmosphere {
                    stage,
                    ground: _,
                    clouds,
                    prints,
                    tick,
                },
        } = self;
        out.value(sky)?;
        blood.capture(out)?;
        out.value(&(motion, impacts, stage, clouds))?;
        prints.capture(out)?;
        out.value(tick)
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Atmosphere {
    stage: Option<i32>,
    #[serde(skip)]
    ground: Contacts,
    clouds: [Weather; tenchu_rfd::arena::MAX_PLAYERS],
    prints: Footprints,
    tick: Option<u64>,
}

#[derive(Default)]
pub(super) struct Contacts {
    pub surfaces: Surfaces,
    pub rendered: Surfaces,
    revision: u32,
    centers: Vec<Vec3>,
    water: bool,
}

impl Contacts {
    pub fn empty(&self) -> bool {
        self.centers.is_empty()
    }

    pub fn update(&mut self, game: &Game, walls: bool, water: bool) -> bool {
        let players = players(game);
        let revision = game.surface_revision();
        // Only weather footprints use the drawn floor. Blood projects onto
        // collision, including in rooms with no matching snow/stone draws.
        let ground = if walls {
            &self.surfaces
        } else {
            &self.rendered
        };
        if ground.contains(render_mesh::FOG)
            && revision == self.revision
            && self.water == water
            && self.centers.len() == players.len()
            && self.centers.iter().zip(players.iter()).all(|(p, player)| {
                let delta = (*p - Vec3::from_array(player.position)).abs();
                delta.y < 300. && delta.max_element() < 900.
            })
        {
            return false;
        }
        self.centers.clear();
        self.centers
            .extend(players.iter().map(|p| Vec3::from_array(p.position)));
        let changed = self.revision != revision;
        self.revision = revision;
        self.water = water && game.frame().primary_view().is_some();
        let mut vertices = Vec::new();
        let mut grid = Vec::new();
        let face = |points: [Vec3; 3], snow: bool| GridFace {
            positions: points.map(|p| p * UNITS),
            flags: render_mesh::FOG | if snow { render_mesh::SNOW } else { 0 },
        };
        game.contact_surfaces(
            &self.centers,
            walls,
            |points, snow| grid.push(face(points, snow)),
            |points, snow| vertices.extend(face(points, snow).vertices()),
        );
        let currents = if water {
            crate::visuals::water::darkness::contacts(game, &mut vertices)
        } else {
            Vec::new()
        };
        self.surfaces = Surfaces::with_grid(&vertices, grid);
        if !walls {
            self.rendered = rendered_ground(game, &self.centers, &mut self.surfaces);
        }
        for (range, speed) in currents {
            for face in vertices[range].chunks_exact(3) {
                self.surfaces
                    .add_water_current(face, glam::Vec2::new(0., speed));
            }
        }
        changed
    }
}

// The collision height grid is deliberately coarse. Tracks must be clipped to
// the actual snow/stone triangles; increasing a depth bias hides them through
// steps and still leaves them intersecting sloped ground.
fn rendered_ground(game: &Game, centers: &[Vec3], contacts: &mut Surfaces) -> Surfaces {
    use crate::visuals::darkness::stage;
    use tenchu_rfd::{Command, EffectLayer, gpu::StageVertex};
    let mut vertices = Vec::new();
    let mut shelter = Vec::new();
    for command in &game.frame().commands {
        let Command::Draw(draw) = command else {
            continue;
        };
        if draw.layer != EffectLayer::OpaqueStage
            || draw.device.shader != 0x142
            || draw.device.viewport[0] != 0
            || draw.background
            || draw.device.target != 0
            || draw.strides[0] != 24
        {
            continue;
        }
        for indices in draw.triangle_indices() {
            let mut triangle = indices.map(|i| {
                let at = usize::from(i) * 24;
                stage::vertex(bytemuck::pod_read_unaligned::<StageVertex>(
                    &draw.streams[0][at..at + 24],
                ))
            });
            let points = triangle.map(|v| Vec3::from(v.position));
            let low = points.into_iter().fold(Vec3::MAX, Vec3::min);
            let high = points.into_iter().fold(Vec3::MIN, Vec3::max);
            // Rain can spawn ten metres from each player, who can walk
            // another nine metres before the next refresh. Don't cap the
            // ceiling height at the size of the footprint search.
            let near = |extent: Vec3| {
                centers.iter().any(|p| {
                    let p = *p * UNITS;
                    low.cmple(p + extent).all() && high.cmpge(p - extent).all()
                })
            };
            if !near(Vec3::new(20_000., f32::INFINITY, 20_000.)) {
                continue;
            }
            shelter.push(GridFace {
                positions: points,
                flags: render_mesh::FOG,
            });
            if !near(Vec3::splat(10_000.)) {
                continue;
            }
            let center = (points[0] + points[1] + points[2]) / 3.;
            let normal = (points[1] - points[0])
                .cross(points[2] - points[0])
                .normalize_or_zero();
            if normal.y.abs() < 0.55 {
                continue;
            }
            let flags = contacts
                .cast(center - Vec3::Y * 300., center + Vec3::Y * 300.)
                .map_or(0, |hit| hit.flags & render_mesh::SNOW);
            for vertex in &mut triangle {
                vertex.flags |= render_mesh::FOG | flags;
            }
            vertices.extend(triangle);
        }
    }
    contacts.extend_grid(shelter);
    Surfaces::new(&vertices)
}

pub(super) fn players(game: &Game) -> &[tenchu_rfd::Player] {
    game.arena_players().unwrap_or_else(|| {
        &game.state().players[..if game.state().flags & (1 << 26) != 0 {
            2
        } else {
            1
        }]
    })
}

pub(super) fn foot_contact(foot: &tenchu_rfd::Foot) -> (Part, Vec3, Vec3) {
    let key = Part::Actor {
        root: foot.actor,
        model: foot.joint,
        kind: foot.model as i16,
        inspection: false,
    };
    (key, foot.position * UNITS, foot.forward)
}

impl Atmosphere {
    pub fn advance(&mut self, game: &Game, settings: &Options, seek: Option<u16>) -> bool {
        let state = game.state();
        if !matches!(state.mode, 3 | 5)
            || (settings.mode == WeatherMode::Original
                && !(state.stage == 1 && settings.baked_snow && settings.footprints))
        {
            if self.stage.is_some() {
                *self = Self::default();
            }
            return false;
        }
        if self.stage != Some(state.stage) {
            *self = Self {
                stage: Some(state.stage),
                ..Self::default()
            };
        }
        let tick = u64::from(state.unpaused) / 2;
        let next = self.tick != Some(tick);
        self.tick = Some(tick);
        let players = players(game);
        if self.ground.update(game, false, false) {
            for cloud in &mut self.clouds {
                cloud.invalidate_surfaces();
            }
        }
        for (cloud, player) in self.clouds.iter_mut().zip(players) {
            let center = Vec3::from_array(player.position) * UNITS - Vec3::Y * 1000.;
            cloud.climate = crate::settings::Climate {
                stage: state.stage as usize,
                snow: state.stage == 1,
            };
            if let Some(seconds) = seek {
                cloud.seek(seconds, tick, center, &self.ground.surfaces, settings);
            } else {
                cloud.tick(tick, center, &self.ground.surfaces, settings);
            }
        }
        if seek.is_some() {
            self.prints.clear();
        }
        let snow = self.sample(settings).snow;
        self.prints.tick_contacts(
            tick,
            || {
                game.feet()
                    .iter()
                    .filter(|foot| {
                        if snow <= 0.01 || settings.baked_snow && state.stage == 1 {
                            return true;
                        }
                        self.ground
                            .surfaces
                            .exposed(foot.position * UNITS - Vec3::Y * 80., settings.direction())
                    })
                    .map(foot_contact)
                    .collect()
            },
            &self.ground.rendered,
            settings,
            snow,
        );
        next
    }

    pub fn clear_tracks(&mut self) {
        self.prints.clear();
    }

    pub fn sample(&self, settings: &Options) -> SurfaceWeather {
        self.clouds[0].sample(settings, 1.)
    }

    pub fn ambience(&self, settings: &Options) -> tenchu_audio::Ambience {
        self.clouds[0].ambience(&self.ground.surfaces, settings)
    }

    pub fn thunder(&self) -> Option<tenchu_audio::ThunderCue> {
        self.clouds[0].thunder()
    }

    pub fn vertices(
        &self,
        settings: &Options,
        view: Mat4,
        half: usize,
        depth: [f32; 2],
    ) -> Vec<Particle> {
        if self.stage.is_none() {
            return Vec::new();
        }
        let projection = Scene::projection(view);
        let mut particles = Vec::new();
        if settings.footprints {
            let snow = self.sample(settings).snow;
            let prints = self.prints.geometry(settings, Some(projection), 0.);
            particles.extend(prints.vertices.into_iter().map(|v| {
                let strength = if settings.baked_snow && v.flags & render_mesh::SNOW != 0 {
                    1.
                } else {
                    snow
                };
                Particle {
                    material: Particle::TRACK,
                    clip: (Vec3::from_array(v.position) / crate::visuals::darkness::stage::SCALE)
                        .extend(1.)
                        .to_array(),
                    color: [0.035, 0.045, 0.065, v.opacity * strength * 0.55],
                    uv: depth,
                }
            }));
        }
        let mesh = self.clouds[half].geometry(projection, 1., settings);
        particles.extend(mesh.vertices.into_iter().map(|v| Particle {
            material: Particle::SOFT,
            clip: (projection * Vec3::from_array(v.position).extend(1.)).to_array(),
            color: [v.color[0], v.color[1], v.color[2], v.opacity],
            uv: v.uv,
        }));
        particles
    }
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn tracks_follow_bamboo_forest_materials_and_animated_joints() -> tenchu_assets::Result<()> {
    use tenchu_rfd::{
        Pad,
        campaign::{Hero, Mission},
        fixtures,
    };
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    fixtures::enter_mission(
        &mut game,
        Mission {
            hero: Hero::Rikimaru,
            stage: 1,
            layout: 0,
            difficulty: 1,
        },
    )?;
    let mut weather = Atmosphere::default();
    let settings = Options {
        baked_snow: true,
        ..Default::default()
    };
    let mut tagged = false;
    for _ in 0..50 {
        game.tick([
            Some(Pad {
                left: [0, 29000],
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        tagged|=game.frame().commands.iter().any(|c|matches!(c,tenchu_rfd::Command::Draw(d) if d.layer==tenchu_rfd::EffectLayer::Tracks));
        weather.advance(&game, &settings, None);
    }
    let before = *game.state();
    let projection = game.frame().primary_view().unwrap();
    let view = projection.matrix();
    let depth = [
        projection.projection.z_axis.z,
        projection.projection.w_axis.z,
    ];
    assert!(tagged);
    let printed = weather.vertices(&settings, view, 0, depth);
    assert!(printed.iter().any(|v| v.color[3] > 0.1));
    // A coarse collision tile can cross the visible slope. Every new mark must
    // instead lie within the shared decal lift of the rendered snow triangle.
    for vertex in weather.prints.geometry(&settings, None, 0.).vertices {
        let position = Vec3::from(vertex.position);
        let hit = weather
            .ground
            .rendered
            .cast(position - Vec3::Y * 5., position + Vec3::Y * 5.)
            .ok_or("A snow track left the rendered ground")?;
        assert!(position.distance(hit.position) < 1.);
    }
    weather.clear_tracks();
    weather.advance(&game, &settings, None);
    assert!(weather.vertices(&settings, view, 0, depth).is_empty());
    assert_eq!(before, *game.state());
    Ok(())
}

use super::*;

const LIMIT: usize = 32;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub(crate) struct Runoff {
    part: Option<Part>,
    position: Vec3,
    normal: Vec3,
    radius: f32,
    life: u16,
    seed: u32,
}

fn downhill(
    mut cast: impl FnMut(Vec3, Vec3) -> Option<surfaces::Hit>,
    position: Vec3,
    normal: Vec3,
    step: f32,
) -> Option<surfaces::Hit> {
    let gravity = Vec3::Y - normal * normal.y;
    if gravity.length_squared() < 0.02 || normal.y > 0.3 {
        return None;
    }
    let end = position + gravity.normalize() * step;
    let offset = normal * 3.0;
    cast(position + offset, end + offset)
        .or_else(|| cast(end + normal * 12.0, end - normal * 20.0))
        .filter(|hit| {
            hit.position.y >= position.y - 0.5
                && hit.position.distance_squared(position) < (step + 24.0).powi(2)
                && hit.normal.y <= 0.3
        })
}

impl Runoff {
    pub(crate) fn start(
        flows: &mut Vec<Self>,
        hinge: Option<(Part, Matrix)>,
        hit: surfaces::Hit,
        radius: f32,
        seed: u32,
    ) -> bool {
        if flows.len() >= LIMIT
            || hit.normal.y < -0.98
            || hit.normal.y > 0.3
            || hit.flags & render_mesh::WATER != 0
        {
            return false;
        }
        let (part, position, normal) = if let Some((key, matrix)) = hinge {
            let r = rotation(matrix);
            if r.determinant().abs() < 0.0001 {
                return false;
            }
            (
                Some(key),
                r.inverse() * (hit.position - translation(matrix)),
                r.transpose() * hit.normal,
            )
        } else {
            (None, hit.position, hit.normal)
        };
        if flows.iter().any(|flow| {
            flow.part == part && flow.position.distance_squared(position) < 200.0_f32.powi(2)
        }) {
            return false;
        }
        flows.push(Self {
            part,
            position,
            normal,
            radius: (radius * 0.25).clamp(8.0, 28.0),
            life: 90,
            seed,
        });
        true
    }

    /// Advance one 30 Hz sample. The receiver supplies dry intersections
    /// in millimetres and retains a point using its own texture and budget.
    pub(crate) fn step(
        &mut self,
        matrix: Option<Matrix>,
        cast: impl FnMut(Vec3, Vec3) -> Option<surfaces::Hit>,
        emit: impl FnOnce(surfaces::Hit, f32, u32),
    ) -> bool {
        if self.life == 0 {
            return false;
        }
        let (position, normal) = matrix.map_or((self.position, self.normal), |matrix| {
            (
                rotation(matrix) * self.position + translation(matrix),
                (rotation(matrix) * self.normal).normalize_or_zero(),
            )
        });
        let radius = self.radius * (0.4 + 0.6 * f32::from(self.life) / 90.0);
        let Some(hit) = downhill(cast, position, normal, radius * 0.4) else {
            return false;
        };
        (self.position, self.normal) = matrix.map_or((hit.position, hit.normal), |matrix| {
            let r = rotation(matrix);
            (
                r.inverse() * (hit.position - translation(matrix)),
                r.transpose() * hit.normal,
            )
        });
        self.life -= 1;
        if self.life.is_multiple_of(2) || hit.normal.y < -0.98 {
            emit(hit, radius, self.seed);
        }
        true
    }
}

impl Blood {
    pub(super) fn start_runoff(
        &mut self,
        surfaces: &Receivers<'_>,
        hinge: Option<usize>,
        hit: surfaces::Hit,
        radius: f32,
    ) {
        if self.settings.runoff {
            let attachment = hinge.map(|i| {
                let (key, matrix, _) = &surfaces.hinges[i];
                (*key, *matrix)
            });
            Runoff::start(&mut self.runoff, attachment, hit, radius, self.seed);
        }
    }

    pub(super) fn advance_runoff(
        &mut self,
        images: &[tenchu_assets::texture::Image],
        surfaces: &Receivers<'_>,
        limit: usize,
    ) {
        let mut flows = std::mem::take(&mut self.runoff);
        flows.retain_mut(|flow| {
            let hinge = flow
                .part
                .and_then(|key| surfaces.hinges.iter().position(|(part, _, _)| *part == key));
            if flow.part.is_some() && hinge.is_none() {
                return false;
            }
            let (surface, matrix) = hinge.map_or((surfaces.world, None), |i| {
                (&surfaces.hinges[i].2, Some(surfaces.hinges[i].1))
            });
            flow.step(
                matrix,
                |a, b| surface.cast_excluding(a, b, render_mesh::WATER),
                |hit, radius, seed| {
                    let mut mark = Self::project_contact(surfaces, hinge, hit, radius, seed);
                    self.texture_stain(&mut mark, images, seed);
                    self.retain(mark, limit);
                },
            )
        });
        self.runoff = flows;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(points: [Vec3; 4]) -> Vec<Vertex> {
        [0, 1, 2, 0, 2, 3]
            .map(|index| Vertex {
                position: points[index].to_array(),
                color: [0.7; 3],
                opacity: 1.0,
                flags: render_mesh::DOUBLE_SIDED,
                ..Vertex::zeroed()
            })
            .to_vec()
    }

    #[test]
    fn stains_and_runoff_share_the_single_psp_sprite_or_skip_ps1_masks() {
        let wall = Surfaces::new(&quad([
            Vec3::new(-500., -500., 0.),
            Vec3::new(500., -500., 0.),
            Vec3::new(500., 500., 0.),
            Vec3::new(-500., 500., 0.),
        ]));
        let receivers = Receivers {
            world: &wall,
            hinges: Vec::new(),
        };
        let images = [7, 8, 9, 10].map(|page| tenchu_assets::texture::Image {
            uv: [0; 2],
            size: [32; 2],
            page,
            palette: 0,
        });
        for (sprites, expected) in [(&images[..1], vec![7]), (&images[..], vec![7, 9])] {
            for ground in [BloodStyle::OriginalHd, BloodStyle::Original] {
                let mut blood = Blood::default();
                let settings = settings::Blood {
                    ground,
                    retain_original: true,
                    runoff: true,
                    ..settings::Blood::modern()
                };
                blood.ground_tick(1, &wall, sprites, &settings);
                for x in [-200., 200.] {
                    let p = Vec3::new(x, -200., 0.);
                    assert!(blood.stain(
                        sprites,
                        &receivers,
                        p + Vec3::Z * 20.,
                        p - Vec3::Z * 20.,
                        80.,
                        1024
                    ));
                }
                assert_eq!(blood.runoff.len(), 2);
                blood.ground_tick(9, &wall, sprites, &settings);
                assert!(blood.marks.len() > 2);
                let mut pages: Vec<_> = blood
                    .pages()
                    .flat_map(|p| p.iter().map(|v| v.page))
                    .collect();
                pages.sort_unstable();
                pages.dedup();
                assert_eq!(pages, expected);
            }
        }
    }

    #[test]
    fn trails_follow_gravity_across_slopes_and_stop_at_edges_and_floors() {
        for slope in [0.0, 0.5, 2.0] {
            let surface = Surfaces::new(&quad([
                Vec3::new(-500.0, -500.0, -500.0 * slope),
                Vec3::new(500.0, -500.0, -500.0 * slope),
                Vec3::new(500.0, 500.0, 500.0 * slope),
                Vec3::new(-500.0, 500.0, 500.0 * slope),
            ]));
            let mut position = Vec3::new(0.0, -400.0, -400.0 * slope);
            let mut normal = Vec3::new(0.0, -slope, 1.0).normalize();
            let start = position;
            let mut steps = 0;
            while let Some(hit) = downhill(|a, b| surface.cast(a, b), position, normal, 15.0) {
                assert!(hit.position.y > position.y);
                assert!((hit.position.z - hit.position.y * slope).abs() < 0.01);
                position = hit.position;
                normal = hit.normal;
                steps += 1;
                assert!(steps < 300);
            }
            assert!(position.distance(start) > 800.0);
        }
        let mut geometry = quad([
            Vec3::new(-500.0, -500.0, 0.0),
            Vec3::new(500.0, -500.0, 0.0),
            Vec3::new(500.0, 500.0, 0.0),
            Vec3::new(-500.0, 500.0, 0.0),
        ]);
        geometry.extend(quad([
            Vec3::new(-500.0, 0.0, -500.0),
            Vec3::new(500.0, 0.0, -500.0),
            Vec3::new(500.0, 0.0, 500.0),
            Vec3::new(-500.0, 0.0, 500.0),
        ]));
        let surface = Surfaces::new(&geometry);
        let hit = downhill(
            |a, b| surface.cast(a, b),
            Vec3::new(0.0, -8.0, 0.0),
            Vec3::Z,
            15.0,
        )
        .unwrap();
        assert!(hit.position.y.abs() < 0.01 && hit.normal == Vec3::NEG_Y);
        assert!(downhill(|a, b| surface.cast(a, b), hit.position, hit.normal, 15.0).is_none());
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; runoff styles, bounded work, settings changes and presentation-only state"]
    fn retained_trails_are_bounded_and_do_not_change_gameplay() {
        let disc = std::env::var_os("TENCHU_DISC").expect("TENCHU_DISC");
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        let game = crate::session::Options::default().load(&assets).unwrap();
        let state = crate::session::tests::state(&game);
        let wall = Surfaces::new(&quad([
            Vec3::new(-20000.0, -4000.0, 0.0),
            Vec3::new(20000.0, -4000.0, 0.0),
            Vec3::new(20000.0, 0.0, 0.0),
            Vec3::new(-20000.0, 0.0, 0.0),
        ]));
        let receivers = Receivers {
            world: &wall,
            hinges: Vec::new(),
        };
        for ground in [
            BloodStyle::Original,
            BloodStyle::OriginalHd,
            BloodStyle::Modern,
        ] {
            let mut blood = Blood::default();
            let settings = settings::Blood {
                ground,
                retain_original: true,
                ..settings::Blood::modern()
            };
            blood.configure(&settings);
            for i in 0..64 {
                let at = Vec3::new((i as f32 - 32.0) * 400.0, -2000.0, 0.0);
                assert!(blood.stain(
                    &game.mission.images,
                    &receivers,
                    at + Vec3::Z * 20.0,
                    at - Vec3::Z * 20.0,
                    80.0,
                    1024
                ));
            }
            assert_eq!(blood.runoff.len(), LIMIT);
            for _ in 0..120 {
                blood.advance_runoff(&game.mission.images, &receivers, 1024);
                assert!(blood.runoff.len() <= LIMIT && blood.marks.len() <= 1024);
            }
            assert!(blood.runoff.is_empty());
            let mut lowest = f32::NEG_INFINITY;
            for page in blood.pages() {
                for v in page.iter() {
                    assert_eq!(
                        v.flags & render_mesh::SOFT != 0,
                        ground == BloodStyle::Modern
                    );
                    assert!(v.position[2].abs() <= 0.51);
                    lowest = lowest.max(v.position[1]);
                }
            }
            assert!(
                lowest > -1600.0,
                "Trails must travel visibly downhill: {lowest}"
            );
            if let Some(output) = std::env::var_os("TENCHU_RUNOFF_REVIEW") {
                let output = std::path::PathBuf::from(output);
                std::fs::create_dir_all(&output).unwrap();
                let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
                let backdrop: Vec<_> = quad([
                    Vec3::new(-15000.0, -2600.0, 0.0),
                    Vec3::new(-9000.0, -2600.0, 0.0),
                    Vec3::new(-9000.0, -700.0, 0.0),
                    Vec3::new(-15000.0, -700.0, 0.0),
                ])
                .into_iter()
                .map(|v| Vertex {
                    color: [0.7; 3],
                    opacity: 1.0,
                    flags: render_mesh::DOUBLE_SIDED,
                    ..v
                })
                .collect();
                let backdrop = review.renderer.upload(&backdrop);
                let stains = blood.pages().flat_map(|p| p.to_vec()).collect();
                let camera =
                    glam::Mat4::orthographic_rh(-1800.0, 1800.0, -1012.5, 1012.5, 10.0, 4000.0)
                        * glam::Mat4::look_at_rh(
                            Vec3::new(-12000.0, -1600.0, 2000.0),
                            Vec3::new(-12000.0, -1600.0, 0.0),
                            Vec3::NEG_Y,
                        );
                let effects = review
                    .renderer
                    .upload_effects(crate::capture::review::effects(&[(5, stains)], camera));
                review
                    .capture(
                        camera,
                        &[&backdrop],
                        Some(&effects),
                        false,
                        &output.join(format!("{ground:?}.png")),
                    )
                    .unwrap();
            }
            let at = Vec3::new(0.0, -2500.0, 0.0);
            blood.stain(
                &game.mission.images,
                &receivers,
                at + Vec3::Z * 20.0,
                at - Vec3::Z * 20.0,
                80.0,
                1024,
            );
            assert!(!blood.runoff.is_empty());
            let count = blood.marks.len();
            blood.configure(&settings::Blood {
                runoff: false,
                ..settings
            });
            assert!(blood.runoff.is_empty() && blood.marks.len() == count);
            blood.configure(&settings);
            blood.stain(
                &game.mission.images,
                &receivers,
                at + Vec3::Z * 20.0,
                at - Vec3::Z * 20.0,
                80.0,
                1024,
            );
            blood.clear();
            assert!(blood.runoff.is_empty() && blood.marks.is_empty());
        }
        assert_eq!(state, crate::session::tests::state(&game));
    }
}

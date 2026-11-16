use super::*;
use crate::visuals::{models::Models, motion::Motion, pack::Pack};

#[test]
#[ignore = "requires TENCHU_DISC and a compute-capable GPU; compare actual moving character poses, motion, cache replacements and CPU fallbacks"]
fn gpu_poses_preserve_moving_characters_and_cpu_fallbacks() {
    verify_moving_poses(false, false);
}

#[test]
#[ignore = "requires both discs and a compute-capable GPU; native weighted models must match CPU poses, motion and conservative shadow bounds"]
fn gpu_weighted_poses_preserve_moving_characters_and_cpu_fallbacks() {
    verify_moving_poses(true, false);
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_MODEL_DIR and a GPU; authored body/hair motion must match CPU poses and shadow bounds"]
fn gpu_custom_body_motion_matches_cpu_poses() {
    verify_moving_poses(false, true);
}

fn verify_moving_poses(weighted: bool, custom: bool) {
    let disc = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
    let assets =
        tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
            .unwrap();
    let mut worst_position = 0.0_f32;
    let mut worst_normal = 0.0_f32;
    let mut checked = 0;
    let mut skinned = 0;
    let mut body_displacement = 0.0_f32;
    let bodies =
        custom.then(|| Pack::load(std::env::var_os("TENCHU_MODEL_DIR").unwrap().as_ref()).unwrap());
    let library = weighted.then(|| {
        let mut library = crate::visuals::appearance::library::Library::load(&assets).unwrap();
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        library.load_tenchu2(&disc).unwrap();
        library
    });
    for character in 0..2 {
        let mut game = crate::session::Options {
            mission: 1,
            character,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        game.events = Default::default();
        game.roster.keep_all_active = true;
        let pack = Pack::from_env(&game.mission).unwrap();
        let (mut renderer, _) = fixture(&game.mission.vram);
        assert!(renderer.pose_frame().is_some());
        renderer.set_asset_pack(&pack);
        let mut graphics = crate::settings::Graphics::default();
        graphics.set_preset(crate::settings::presets::MODERN_HIGH);
        let mut actor = renderer.upload(&[]);
        for detail in [0, 2, 1] {
            graphics.models.characters = detail;
            let mut models = Models::build(&game.mission, &pack, &graphics).unwrap();
            if let Some(library) = &library {
                models = models
                    .with_player(
                        &game,
                        ["tenchu2-jp:rikimaru", "tenchu2-jp:ayame"][character as usize],
                        &pack,
                        &Pack::default(),
                        &graphics,
                        Some(library),
                    )
                    .unwrap();
            }
            if let Some(bodies) = &bodies {
                let id = bodies.player_models.keys().next().unwrap();
                models = models
                    .with_player(&game, &format!("pack:{id}"), &pack, bodies, &graphics, None)
                    .unwrap();
            }
            renderer.bind_models(&mut models);
            let mut motion = Motion::default();
            let mut geometry = render_mesh::Indexed::default();
            let mut reference = render_mesh::Indexed::default();
            for tick in 0..90 {
                use tenchu_core::input::{CROSS, SQUARE, UP};
                let buttons = if tick < 30 {
                    UP
                } else if tick == 40 {
                    CROSS
                } else if tick == 70 {
                    SQUARE
                } else {
                    0
                };
                game.step(buttons).unwrap();
                let state = custom.then(|| crate::session::tests::state(&game));
                motion.tick(&game, &models, &graphics.motion, None);
                models.motion = motion.sample(0.75);
                if ![0, 1, 15, 44, 60, 89].contains(&tick) {
                    continue;
                }
                if custom {
                    let complete = std::mem::take(&mut models.motion);
                    let rigid = render_mesh::characters_presented(&game, Some(&models), true, None);
                    models.motion = complete
                        .iter()
                        .map(|(&key, pose)| {
                            let mut body = pose.clone();
                            if let Some(rules) = models.motion_rules(pose.geometry) {
                                for (offset, rule) in body.offsets.iter_mut().zip(rules) {
                                    if !matches!(rule.rule.kind, crate::visuals::motion::Kind::Body)
                                    {
                                        *offset = glam::Vec3::ZERO;
                                    }
                                }
                            }
                            (key, body)
                        })
                        .collect();
                    let flexed =
                        render_mesh::characters_presented(&game, Some(&models), true, None);
                    assert_eq!(rigid.len(), flexed.len());
                    for (a, b) in rigid.iter().zip(&flexed) {
                        body_displacement = body_displacement.max(
                            glam::Vec3::from(a.position).distance(glam::Vec3::from(b.position)),
                        );
                    }
                    models.motion = complete;
                    assert_eq!(state.unwrap(), crate::session::tests::state(&game));
                }
                geometry.poses = match tick {
                    44 => {
                        let first = &geometry.poses.as_ref().unwrap().parts[0];
                        let jobs = first
                            .source
                            .vertices
                            .len()
                            .div_ceil(crate::visuals::posing::WORKGROUP_SIZE);
                        let bytes = [
                            first.source.vertices.len() * size_of::<crate::visuals::posing::Rest>(),
                            first.end() * size_of::<render_mesh::Pose>(),
                            (1 + first.skin.len()) * size_of::<crate::visuals::posing::Transform>(),
                            jobs * 16,
                        ]
                        .into_iter()
                        .max()
                        .unwrap();
                        Some(crate::visuals::posing::Frame::new(
                            bytes as u64,
                            jobs as u32,
                        ))
                    }
                    60 => None,
                    _ => renderer.pose_frame(),
                };
                render_mesh::update_indexed_characters(
                    &mut geometry,
                    &game,
                    Some(&models),
                    true,
                    None,
                );
                render_mesh::update_indexed_characters(
                    &mut reference,
                    &game,
                    Some(&models),
                    true,
                    None,
                );
                assert_eq!(geometry.indices, reference.indices);
                assert_eq!(geometry.vertices.len(), reference.vertices.len());
                for (a, b) in geometry.vertices.iter().zip(&reference.vertices) {
                    let mut attributes = *a;
                    attributes.position = b.position;
                    attributes.normal = b.normal;
                    assert_eq!(bytemuck::bytes_of(&attributes), bytemuck::bytes_of(b));
                }
                if let Some(frame) = &geometry.poses {
                    skinned += frame
                        .parts
                        .iter()
                        .filter(|part| !part.skin.is_empty())
                        .count();
                    for group in &geometry.groups {
                        let bounds = frame.bounds(&geometry.vertices, group.vertices.clone());
                        for vertex in &reference.vertices[group.vertices.clone()] {
                            let position = glam::Vec3A::from(vertex.position);
                            if vertex.flags & render_mesh::SCENERY != 0 {
                                let [min, max] = bounds.scenery.unwrap();
                                assert!(position.cmpge(min).all() && position.cmple(max).all());
                            }
                            if vertex.flags
                                & (render_mesh::SCREEN
                                    | render_mesh::DEBUG
                                    | render_mesh::ALPHA
                                    | render_mesh::WATER)
                                == 0
                            {
                                let [min, max] = bounds.shadow.unwrap();
                                assert!(position.cmpge(min).all() && position.cmple(max).all());
                                assert!(vertex.flags & render_mesh::FOLIAGE == 0 || bounds.foliage);
                            }
                        }
                    }
                }
                if tick == 44 {
                    let parts = &geometry.poses.as_ref().unwrap().parts;
                    assert!(!parts.is_empty());
                    assert!(
                        parts.iter().map(|p| p.source.vertices.len()).sum::<usize>()
                            < geometry.vertices.len()
                    );
                }
                let size = (geometry.vertices.len() * size_of::<render_mesh::Pose>()) as u64;
                if actor.vertices.pose.size() < size
                    || !actor
                        .vertices
                        .pose
                        .usage()
                        .contains(wgpu::BufferUsages::COPY_SRC)
                {
                    actor.vertices.pose = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("Pose comparison output"),
                        size: size.next_power_of_two(),
                        usage: wgpu::BufferUsages::VERTEX
                            | wgpu::BufferUsages::STORAGE
                            | wgpu::BufferUsages::COPY_SRC
                            | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                }
                renderer.update_indexed_mesh(&mut actor, &mut geometry);
                let mut encoder = renderer.device.create_command_encoder(&Default::default());
                if let Some(posed) = &actor.posed {
                    posed.draw(&mut encoder);
                    posed.draw(&mut encoder);
                } else {
                    assert_eq!(tick, 60);
                }
                let readback = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Pose comparison readback"),
                    size,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                encoder.copy_buffer_to_buffer(&actor.vertices.pose, 0, &readback, 0, size);
                renderer.queue.submit([encoder.finish()]);
                let (tx, rx) = std::sync::mpsc::channel();
                readback
                    .slice(..)
                    .map_async(wgpu::MapMode::Read, move |result| tx.send(result).unwrap());
                renderer.device.poll(wgpu::Maintain::Wait);
                rx.recv().unwrap().unwrap();
                let bytes = readback.slice(..).get_mapped_range();
                let poses: &[[f32; 6]] = bytemuck::cast_slice(&bytes);
                for (actual, expected) in poses.iter().zip(&reference.vertices) {
                    for (i, value) in actual.iter().enumerate() {
                        assert!(value.is_finite());
                        let error = if i < 3 {
                            let error = (value - expected.position[i]).abs();
                            worst_position = worst_position.max(error);
                            error / 0.02
                        } else {
                            let error = (value - expected.normal[i - 3]).abs();
                            worst_normal = worst_normal.max(error);
                            error / 0.00001
                        };
                        assert!(
                            error <= 1.0,
                            "character {character}, detail {detail}, tick {tick}, component {i}: {actual:?} versus {:?}/{:?}",
                            expected.position,
                            expected.normal
                        );
                    }
                }
                checked += poses.len();
            }
        }
    }
    eprintln!(
        "Compared {checked} posed vertices; maximum position error {worst_position}, normal error {worst_normal}"
    );
    if custom {
        assert!(
            body_displacement > 0.01 && body_displacement <= 20.0,
            "Body regions must actually deform: {body_displacement}"
        );
        eprintln!(
            "Maximum observed body-only displacement: {body_displacement} mm; gameplay state unchanged"
        );
    }
    assert!(
        !(weighted || custom) || skinned > 0,
        "fixture did not exercise weighted GPU posing"
    );
}

use super::{Assets, SLOTS};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::{
    player::Hero,
    skin::{Geometry, Skin},
};
use tenchu_kurenai::{
    motion::Model,
    skin::{Material, Vertex, draw, draw_weapon},
};

fn assets() -> Assets<impl tenchu_assets::ReadAt> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap()
}

fn check(skin: &Skin, material: Material, triangle: [Vertex; 3]) {
    assert!(material.texture.is_some_and(|id| id < skin.textures.len()));
    for v in triangle {
        assert!(v.position.is_finite());
        assert!(v.normal.is_finite());
        assert!(v.uv.into_iter().all(f32::is_finite));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_skin_models() {
    let assets = assets();
    let mut counts = [0; 7];
    let mut totals = [0; 3];
    for id in 0..SLOTS {
        let Some(skin) = assets.skin(id).unwrap_or_else(|e| panic!("slot {id} {e}")) else {
            continue;
        };
        let Geometry::Character(c) = &skin.geometry else {
            panic!()
        };
        counts[0] += 1;
        counts[1] += c.levels.iter().flatten().count();
        counts[2] += c.shapes.iter().flatten().flatten().flatten().count();
        counts[3] += c.detail.iter().flatten().count();
        counts[4] += c.optional.iter().flatten().count();
        counts[5] += c.attachments.iter().flatten().count();
        counts[6] += skin.textures.len();
        for mesh in c
            .levels
            .iter()
            .flatten()
            .map(|level| &level.mesh)
            .chain(c.optional.iter().flatten())
            .chain(c.shapes.iter().flatten().flatten().flatten())
            .chain(c.detail.iter().flatten())
            .chain(c.attachments.iter().flatten().map(|part| &part.level.mesh))
        {
            for batch in mesh {
                totals[0] += batch.points.len();
                totals[1] += batch.points.iter().filter(|p| p.weights[1] != 0).count();
                totals[2] += batch.corners.iter().filter(|c| !c.skip).count();
            }
        }
        let mut model = Model::new(&c.level(0).unwrap().rig);
        model.finish_pose(true);
        model.parts |= 0xff;
        for lod in [0, 1, 2, 3] {
            model.lod = 0x80 | lod;
            let mut triangles = 0;
            draw(&skin, &model, Vec3::Z * 300., 450., |material, tri| {
                check(&skin, material, tri);
                triangles += 1;
            });
            assert!(triangles > 0, "Empty slot {id} detail {lod}");
        }
    }
    assert_eq!(counts, [65, 129, 806, 30, 65, 29, 217]);
    assert_eq!(totals, [806764, 52872, 522403]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_legacy_models() {
    let assets = assets();
    for (slot, limit, expected) in [
        (77, 38, [33, 5005]),
        (78, 112, [49, 2979]),
        (79, 44, [42, 4564]),
    ] {
        let mut counts = [0; 2];
        for id in 0..limit {
            let found = if slot == 77 {
                assets.weapon_skin(id)
            } else {
                assets.legacy_skin(slot, id)
            };
            let Some(skin) = found.unwrap_or_else(|e| panic!("slot {slot} model {id} {e}")) else {
                continue;
            };
            counts[0] += 1;
            let mut triangles = 0;
            draw_weapon(
                &skin,
                Mat4::from_translation(Vec3::Y * 100.),
                |material, tri| {
                    check(&skin, material, tri);
                    assert!(material.cull && material.lit);
                    triangles += 1;
                },
            );
            assert!(triangles > 0);
            counts[1] += triangles;
        }
        assert_eq!(counts, expected);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ayame_pose() {
    let assets = assets();
    let def = assets.player(Hero::Ayame).unwrap();
    let skin = assets.skin(def.model).unwrap().unwrap();
    let run = def.motions[1].unwrap();
    let bank = assets.motions(run.resource).unwrap().unwrap();
    let clip = bank.clip(run.id).unwrap();
    let rig = assets.rigs(def.model).unwrap()[0].take().unwrap();
    let mut model = Model::new(&rig);
    model.select(clip, Vec3::ZERO, Vec3::ZERO, 0);
    for _ in 0..3 {
        model.tick(clip, false);
        model.finish_pose(true);
    }
    let mut count = 0;
    let mut low = Vec3::splat(f32::MAX);
    let mut high = Vec3::splat(f32::MIN);
    let mut sample = |material, tri: [Vertex; 3]| {
        check(&skin, material, tri);
        count += 1;
        for v in tri {
            low = low.min(v.position);
            high = high.max(v.position);
        }
    };
    draw(&skin, &model, Vec3::Z * 300., 450., &mut sample);
    assert_eq!(count, 2929 + 276 + 330 + 437 + 437 + 414);
    assert!(high.y - low.y > 80. && high.y - low.y < 200.);
    model.parts |= 0x80;
    let mut with_weapon = 0;
    draw(&skin, &model, Vec3::Z * 300., 450., |_, _| with_weapon += 1);
    assert_eq!(with_weapon, count + 123);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_placements() {
    use tenchu_assets::kurenai::skin::placements::Kind;
    let assets = assets();
    for episode in 0..40 {
        if episode == 18 {
            assert!(assets.placements(episode).is_err());
            continue;
        }
        let p = assets
            .placements(episode)
            .unwrap_or_else(|e| panic!("episode {episode} {e}"));
        assert_eq!(p.breakables.len(), 6);
        for g in assets.stage(episode).unwrap().groups {
            if g.flags & 0x80 != 0 {
                assert!(usize::from(g.object) < p.breakables.len());
            }
            if g.flags & 0x40 != 0 {
                let index = usize::from(g.index);
                match g.object {
                    0 => assert!(index < p.doors.len(), "episode {episode} door {index}"),
                    2 => assert!(index < p.traps.len(), "episode {episode} trap {index}"),
                    _ => (),
                }
            }
        }
    }
    let seven = assets.placements(7).unwrap();
    assert_eq!(seven.doors[0].min, [13600., -2200., -1100.]);
    assert_eq!(seven.doors[0].panels[0].closed, [13672.5, -2100., -950.]);
    assert_eq!(seven.doors[0].panels[0].open, [13672., -2100., -1148.]);
    assert_eq!(seven.walls[0].pivot, [13355., -2100., -1300.]);
    assert_eq!(seven.breakables[0].fragments[1].vertical_speed, -6.);
    let ten = assets.placements(10).unwrap();
    assert_eq!(ten.traps[0].position, [500., -1190., -3899.]);
    assert_eq!(assets.placements(14).unwrap().markers.len(), 6);
    let fifteen = assets.placements(15).unwrap();
    assert_eq!(
        fifteen.props[0].kind,
        Kind::Hit {
            group: 4,
            active_step: 0
        }
    );
    assert_eq!(fifteen.props[0].placement.unwrap().visibility, 96);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_and_cutscene_models() {
    let assets = assets();
    let mut count = [0; 2];
    let mut triangles = [0; 2];
    let mut definitions = 0;
    for episode in 0..40 {
        if episode == 18 {
            continue;
        }
        let mut models = [[false; 71]; 2];
        for stage in [false, true] {
            let bank = usize::from(stage);
            for index in 0..=if stage { 70 } else { 17 } {
                let Some(skin) = assets.prop_skin(episode, index, stage).unwrap_or_else(|e| {
                    panic!("episode {episode} stage {stage} model {index} {e}")
                }) else {
                    continue;
                };
                count[bank] += 1;
                models[bank][index as usize] = true;
                draw_weapon(&skin, Mat4::IDENTITY, |m, t| {
                    assert!(!m.lit);
                    check(&skin, m, t);
                    assert!(t[0].color.iter().all(|v| v.is_finite()));
                    triangles[bank] += 1;
                });
            }
        }
        if episode < 18 {
            for p in assets.cutscenes(episode).unwrap().props {
                assert!(models[usize::from(p.stage)][p.model as usize]);
                definitions += 1;
            }
        }
    }
    assert_eq!(definitions, 116);
    assert_eq!(count, [81, 964]);
    assert_eq!(triangles, [14204, 71956]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shape_clock_and_mixing() {
    let skin = assets().skin(0).unwrap().unwrap();
    let Geometry::Character(c) = &skin.geometry else {
        panic!()
    };
    assert_eq!(c.scripts.each_ref().map(Vec::len), [13, 8]);
    let mut actor = Model::new(&c.level(0).unwrap().rig);
    actor.finish_pose(true);
    actor.parts = 0x100;
    actor.lod = 0x80;
    let positions = |model: &Model| {
        let mut out = Vec::new();
        draw(&skin, model, Vec3::ZERO, 450., |_, t| {
            out.extend(t.map(|v| v.position))
        });
        out
    };
    let advance = |actor: &mut Model| {
        actor.flags |= 0x40000000;
        tenchu_kurenai::skin::advance(
            &skin,
            actor,
            Vec3::ZERO,
            450.,
            Vec3::ZERO,
            &mut Default::default(),
            &mut || 0,
        );
    };
    let initial = positions(&actor);
    actor.shapes[0].animate(0, true);
    advance(&mut actor);
    let half = positions(&actor);
    assert_eq!(actor.shapes[0].blend, 0.5);
    tenchu_kurenai::skin::advance(
        &skin,
        &mut actor,
        Vec3::ZERO,
        450.,
        Vec3::ZERO,
        &mut Default::default(),
        &mut || 0,
    );
    assert_eq!(positions(&actor), half);
    advance(&mut actor);
    let target = positions(&actor);
    assert_ne!(initial, target);
    assert_ne!(half, target);
    for ((a, b), mix) in initial.iter().zip(&target).zip(&half) {
        assert!((a.lerp(*b, 0.5) - *mix).length() < 0.001);
    }
    actor.lod = 0x81;
    actor.shapes[0].animate(0, true);
    advance(&mut actor);
    assert_eq!(positions(&actor), initial);
    advance(&mut actor);
    assert_eq!(positions(&actor), target);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_attachment_and_cloth() {
    use tenchu_kurenai::{random::Random, skin::advance};
    let assets = assets();
    let mut panels = 0;
    let mut draws = 0;
    let mut random = Random::default();
    for i in 0..65 {
        let skin = assets.skin(i).unwrap().unwrap();
        let Geometry::Character(c) = &skin.geometry else {
            panic!()
        };
        let attachments = c.attachments.iter().flatten().count();
        if attachments == 0 {
            continue;
        }
        if let Some(cloth) = &c.cloth {
            panels += cloth.panels.len();
        }
        let mut model = Model::new(&c.level(0).unwrap().rig);
        model.finish_pose(true);
        let mut consume = 0;
        let sample = |m: &Model| {
            let mut positions = Vec::new();
            draw(&skin, m, Vec3::ZERO, 450., |material, t| {
                check(&skin, material, t);
                positions.extend(t.map(|v| v.position));
            });
            positions
        };
        let initial = sample(&model);
        let wind = Vec3::new(0.25, 0., -0.5);
        for frame in 0..5 {
            if frame == 2 {
                model.set_position(Vec3::X * 20.);
                model.finish_pose(true);
            }
            model.flags |= 0x40000000;
            advance(
                &skin,
                &mut model,
                Vec3::ZERO,
                450.,
                wind,
                &mut random,
                &mut || {
                    consume += 1;
                    0x1234
                },
            );
            assert_eq!(consume, frame * attachments);
            let positions = sample(&model);
            assert_eq!(positions.len(), initial.len());
            if frame == 2 {
                let mut moved = false;
                for (initial, current) in initial.iter().zip(&positions) {
                    moved |= (initial.x + 20. - current.x).abs() > 0.01;
                }
                if i == 0 {
                    assert!(moved);
                }
            }
            advance(
                &skin,
                &mut model,
                Vec3::ZERO,
                450.,
                wind,
                &mut random,
                &mut || unreachable!(),
            );
            assert_eq!(positions, sample(&model));
        }
        draws += consume;
    }
    assert_eq!((draws, panels), (116, 28));
}

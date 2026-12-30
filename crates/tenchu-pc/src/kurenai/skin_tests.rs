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
fn kurenai_disc_rin_mask() {
    use tenchu_kurenai::{
        items::Rack,
        mission::{GameMode, Mission},
        world::World,
    };

    let assets = assets();
    for (ep, mode, hero, costume, triangles) in [
        (0, GameMode::AllMissions, Hero::Ayame, 0, 5112),
        (1, GameMode::Story, Hero::Rin, 1, 4952),
        (2, GameMode::AllMissions, Hero::Ayame, 2, 4496),
        (21, GameMode::BossPractice, Hero::Ayame, 1, 5118),
        (32, GameMode::Tutorial, Hero::Rin, 1, 5118),
        (33, GameMode::Survival, Hero::Ayame, 2, 4666),
    ] {
        let mut mission = Mission::new(ep, 1);
        mission.mode = mode;
        let mut world = World::load(
            &assets,
            hero,
            0,
            mission,
            costume,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        world.enable_coop(&assets, costume).unwrap();
        let port = Default::default();
        for step in 0..2 {
            world
                .tick_coop([&port, &port], Default::default(), &mut || 7)
                .unwrap();
            let p = if hero == Hero::Rin {
                &world.player
            } else {
                &world.partner.as_ref().unwrap().player
            };
            let model = &p.model;
            assert_eq!(model.parts & 1 != 0, step == 0 || !matches!(ep, 1 | 2));
            if step == 1 {
                let skin = &world.display.skins[&u16::from(costume)];
                let mut count = 0;
                draw(
                    skin,
                    model,
                    model.position + Vec3::Z * 300.,
                    450.,
                    |_, _| count += 1,
                );
                assert_eq!(count, triangles, "{mode:?}, episode {ep}");
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_armor_rigs() {
    use tenchu_kurenai::{
        items::Rack,
        mission::{GameMode, Mission},
        world::World,
    };

    let assets = assets();
    for primary in [Hero::Rin, Hero::Ayame] {
        let mut mission = Mission::new(0, 1);
        mission.mode = GameMode::AllMissions;
        let mut world =
            World::load(&assets, primary, 0, mission, 2, &Rack::from_save([-1; 100])).unwrap();
        world.enable_coop(&assets, 2).unwrap();
        let partner = world.partner.as_ref().unwrap();
        for (hero, p, archive) in [
            (primary, &world.player, world.display.player_archive),
            (primary.other(), &partner.player, partner.archive()),
        ] {
            let (base, triangles) = match hero {
                Hero::Rin => (0, 4666),
                Hero::Ayame => (5, 4428),
            };
            assert_eq!(archive, base + 2);
            assert_eq!(p.actor.model_resource, base);
            assert_eq!(p.actor.status & 1, 1);
            let skin = &world.display.skins[&archive];
            let mut count = 0;
            draw(
                skin,
                &p.model,
                p.model.position + Vec3::Z * 300.,
                450.,
                |_, _| count += 1,
            );
            assert_eq!(count, triangles, "{hero:?} armor with {primary:?} as P1");
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_skin_models() {
    use tenchu_kurenai::{player::View, projection::Projection, skin::ModelView};

    let assets = assets();
    let camera = Projection::player(
        View {
            eye: Vec3::Z * 300.,
            ..Default::default()
        },
        450.,
    );
    let view = ModelView::new(&camera, 64_000_000.);
    let mut nonunit = 0;
    let mut projected = 0;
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
            view.draw_with_body(
                &skin,
                &model,
                Default::default(),
                |_, _| false,
                |material, tri| {
                    check(&skin, material, tri);
                    triangles += 1;
                    if let Some(xyzq) = view.packet(material, &tri) {
                        for (v, p) in tri.iter().zip(xyzq) {
                            if v.screen.is_none() {
                                // KCLo points enter the VU in world space.
                                assert_eq!(material.texture, c.cloth.as_ref().map(|f| f.texture));
                            }
                            projected += 1;
                            assert_eq!((p.truncate() * 16.).fract(), Vec3::ZERO);
                            // This view looks down -Z and the authored weights
                            // are allowed to differ from 4096 in total.
                            assert!((p.w * (300. - v.position.z) * v.w - 1.).abs() < 0.0001);
                            let weight = (v.w * 4096.).round() as i16;
                            assert!(matches!(weight, 2123 | 3686 | 4096));
                            nonunit += usize::from(weight != 4096);
                        }
                    }
                },
            );
            assert!(triangles > 0, "Empty slot {id} detail {lod}");
        }
    }
    assert_eq!(nonunit, 64);
    assert_eq!(projected, 2_268_147);
    assert_eq!(counts, [65, 129, 806, 30, 65, 29, 220]);
    assert_eq!(totals, [806764, 52872, 522403]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_legacy_models() {
    let assets = assets();
    assert!(assets.weapon_skin(3).unwrap().is_some());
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
fn kurenai_disc_rigid_requests() {
    use tenchu_kurenai::{player::View, projection::Projection, skin::RigidGroup::*};
    let assets = assets();
    let view = Projection::player(
        View {
            target: Vec3::Z,
            ..View::default()
        },
        450.,
    );
    let weapon = assets.legacy_skin(77, 1).unwrap().unwrap();
    let shuriken = assets.legacy_skin(78, 3).unwrap().unwrap();
    let prop = assets.prop_skin(0, 1, true).unwrap().unwrap();
    let scene = assets.prop_skin(0, 1, false).unwrap().unwrap();
    let center = Mat4::from_translation(Vec3::Z * 500.);
    assert_eq!(
        Stage.request(&prop, center, &view, 0., false),
        Some((0, 0x800))
    );
    assert_eq!(
        Item.request(&weapon, center, &view, 0., false),
        Some((5, 77))
    );
    assert_eq!(
        Item.request(&shuriken, center, &view, 0., false),
        Some((5, 78))
    );
    assert_eq!(
        Stage.request(&prop, center.inverse(), &view, 0., false),
        None
    );
    assert_eq!(
        Scene.request(&scene, center.inverse(), &view, 0., false),
        Some((0, 0x800))
    );

    // At -45 degrees the two transformed corners align in X, leaving
    // the whole submitted box beyond the original right edge.
    let edge = Mat4::from_translation(Vec3::new(65., 0., 100.));
    let turn = edge * Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_4);
    assert!(Item.request(&shuriken, edge, &view, 0., false).is_some());
    assert!(Item.request(&shuriken, turn, &view, 0., false).is_none());
    assert!(
        Item.request(&shuriken, turn, &view, 256. / 3., false)
            .is_some()
    );

    let far = Mat4::from_translation(Vec3::Z * 5000.);
    assert!(Item.request(&weapon, far, &view, 0., false).is_none());
    assert!(Mounted.request(&weapon, far, &view, 0., false).is_some());
    assert!(Item.request(&weapon, far, &view, 0., true).is_some());
    assert!(Stage.request(&prop, far, &view, 0., false).is_some());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_item_models() {
    use tenchu_kurenai::{
        items::{Item, Rack},
        mission::Mission,
        world::World,
    };
    let assets = assets();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let definitions = &w.data.items.world;
    assert_eq!(definitions[0x2731 - 0x2710].legacy, Some((78, 101)));
    assert_eq!(definitions[0x274d - 0x2710].legacy, Some((77, 29)));
    assert_eq!(definitions[0x2764 - 0x2710].legacy, Some((77, 1)));
    let mut present = 0;
    for (i, def) in definitions.iter().enumerate() {
        if let Some((slot, index)) = def.legacy {
            // The executable names model 102 even though that directory row is empty.
            assert_eq!(assets.legacy_skin(slot, index).unwrap().is_some(), i != 102);
            present += 1;
        }
    }
    assert_eq!(present, 83);

    w.mission.game.cutscene_status = 0;
    let owner = w.player.actor.id;
    let p = w.player.actor.position;
    let pose = w.mission.combat.poses.entry(owner).or_default();
    pose.translation = p;
    pose.bones[7] = Mat4::from_translation(p) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
    w.mission.items.snorkel(owner).unwrap();
    for _ in 0..2 {
        w.mission
            .tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
    }
    let mut rice = Item::default();
    rice.code = 0x2718;
    rice.rice_color = Some([6, 23, 33]);
    rice.body.position = p;
    rice.visible = true;
    rice.alpha = 64.;
    w.mission.items.items.push(rice);

    let models: Vec<_> = w.item_models(p, p).collect();
    assert_eq!(models.len(), 2);
    assert_eq!((models[0].slot, models[0].index), (78, 6));
    assert!(models[0].mounted);
    assert!(!models[1].mounted);
    assert!((models[0].matrix.w_axis.truncate() - p - Vec3::X * 40.).length() < 0.001);
    assert_eq!(models[1].color, [6. / 128., 23. / 128., 33. / 128., 0.5]);
    assert_eq!(w.item_models(p, p).collect::<Vec<_>>(), models);
    assert_eq!(w.item_models(p + Vec3::Y * 1500., p).count(), 2);
    assert_eq!(w.item_models(p + Vec3::X * 2500., p).count(), 0);
    w.mission.game.cutscene_status = 1;
    assert_eq!(w.item_models(p + Vec3::Y * 701., p).count(), 0);
    assert_eq!(w.item_models(p + Vec3::X * 1000., p).count(), 0);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rin_pose() {
    let assets = assets();
    let def = assets.player(Hero::Rin).unwrap();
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
fn kurenai_disc_stage_prop_clipping() {
    use tenchu_kurenai::{player::View, projection::Projection, skin::ModelView};
    let assets = assets();
    let barrel = assets.prop_skin(0, 10, true).unwrap().unwrap();
    let view = Projection::player(
        View {
            target: Vec3::Z,
            ..Default::default()
        },
        450.,
    );
    let model = ModelView::new(&view, 230_000_000.);
    for (z, expected) in [(90., [60, 0]), (44., [52, 14]), (32., [36, 27])] {
        let matrix = Mat4::from_translation(Vec3::new(0., 45., z)) * Mat4::from_rotation_y(0.2);
        let mut counts = [0; 2];
        model.draw_object(&barrel, matrix, |m, t| {
            check(&barrel, m, t);
            assert!(m.scissor);
            let fan = m.primitive == 0x25d;
            if fan {
                assert!(m.blend && !m.cull);
                let packet = model.packet(m, &t).unwrap();
                for (p, v) in packet.iter().zip(t) {
                    assert_eq!((p.truncate() * 16.).fract(), Vec3::ZERO);
                    assert!((p.w * v.position.z - 1.).abs() < 0.0001);
                }
            }
            counts[usize::from(fan)] += 1;
        });
        assert_eq!(counts, expected);
    }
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

mod objects {
    use super::*;
    use tenchu_kurenai::{
        Stage,
        collision::{Query, Search},
        combat::Hit,
        enemy::Roster,
        mission::{HitEvent, Mission},
        objects::Objects,
        player::{Player, Resources},
        streaming::Streaming,
    };

    struct Tasks {
        objects: Objects,
        player: Player,
        stage: Stage,
        mission: Mission,
        stream: Streaming,
        roster: Roster,
        timer_reads: u32,
    }

    impl Tasks {
        fn new(ep: u8, position: Vec3) -> Self {
            let a = assets();
            let mut stage = a.stage(ep).unwrap();
            let mut mission = Mission::new(i16::from(ep), 1);
            let mut stream = Streaming::new(&a, &stage).unwrap();
            let mut objects = Objects::new(&a, &mut stage, &mut stream, &mut mission).unwrap();
            let roster =
                Roster::make(a.enemy_layout(ep, 0).unwrap(), &mut mission, &mut || 0).unwrap();
            let data = Resources::load(&a, Hero::for_episode(ep).unwrap()).unwrap();
            let mut player = Player::new(&data, stage.start).unwrap();
            player.actor.position = position;
            player.actor.stage_position = position;
            player.model.set_position(position);
            mission.register_player(&mut player.actor);
            objects.initialize(&mut mission, &mut || 0);
            Self {
                objects,
                player,
                stage,
                mission,
                stream,
                roster,
                timer_reads: 0,
            }
        }

        fn sounds(&self) -> Vec<(u16, Vec3)> {
            self.mission
                .hit_events
                .iter()
                .filter_map(|e| match *e {
                    HitEvent::PositionSound(sound, position) => Some((sound, position)),
                    _ => None,
                })
                .collect()
        }

        fn tick(&mut self, n: usize) {
            for _ in 0..n {
                self.mission
                    .hit_events
                    .retain(|e| !matches!(e, HitEvent::PositionSound(..)));
                self.objects.tick(
                    &mut self.stage,
                    &mut self.stream,
                    &mut self.player,
                    &self.roster,
                    &mut self.mission,
                    &mut || {
                        self.timer_reads += 1;
                        0
                    },
                );
            }
        }

        fn visible(&self, id: u32) -> Option<Vec3> {
            self.objects
                .models
                .iter()
                .find(|m| m.model == id)
                .map(|m| m.matrix.w_axis.truncate())
        }

        fn door_collision(&self) -> bool {
            let query = Query {
                mask: 0xffffffff,
                exclude: 0,
                player: true,
            };
            query
                .search(
                    &self.stage.groups,
                    Vec3::new(13640., -2170., -970.),
                    Vec3::X * 100.,
                    Search::Line,
                )
                .line
                .is_some()
        }
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_door() {
        let mut t = Tasks::new(7, Vec3::new(13640., -2100., -970.));
        t.player.actor.rotation.y = -std::f32::consts::FRAC_PI_2;
        t.player.model.set_direction(t.player.actor.rotation);
        t.player.actor.action_flags = 2;
        t.tick(6);
        let peek = t.visible(2).unwrap();
        assert!((-990. ..-987.).contains(&peek.z));
        assert!(t.door_collision());
        t.player.actor.action_flags = 0;
        t.tick(1);
        assert!(!t.door_collision());
        assert_eq!(t.sounds(), [(3153, peek)]);
        t.tick(10);
        assert_eq!(t.visible(2).unwrap(), Vec3::new(13672., -2100., -1148.));
        assert_eq!(t.sounds(), [(3154, peek)]);
        t.tick(1);
        t.player.actor.position.x = 13460.;
        t.tick(31);
        let door = t
            .stage
            .groups
            .iter()
            .position(|g| g.flags & 0x40 != 0 && g.object == 0 && g.index == 0)
            .unwrap();
        assert!(
            t.stage.groups[door]
                .faces
                .iter()
                .all(|f| f.flags & 0x1000000 != 0)
        );
        t.mission.game.paused = true;
        t.tick(20);
        t.mission.game.paused = false;
        t.tick(30);
        assert!(!t.door_collision());
        t.tick(1);
        assert!(t.door_collision());
        assert!(
            t.stage.groups[door]
                .faces
                .iter()
                .all(|f| f.flags & 0x1000000 == 0)
        );
        t.tick(14);
        assert_eq!(t.visible(2).unwrap(), Vec3::new(13672.5, -2100., -950.));
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_story_door() {
        for episode in [7, 8] {
            let point = Vec3::new(14485., -2000., -970.);
            let mut t = Tasks::new(episode, point);
            assert_eq!(t.stage.events[3].lookup(point.into()), 0x43);
            t.player.actor.rotation.y = -std::f32::consts::FRAC_PI_2;
            t.player.model.set_direction(t.player.actor.rotation);
            let door = t
                .stage
                .groups
                .iter()
                .position(|g| g.flags & 0x40 != 0 && g.object == 0 && g.index == 1)
                .unwrap();
            t.stream.door_locks = 1;
            t.tick(2);
            assert_eq!(t.stage.groups[door].flags & 0x10, 0);
            t.stream.door_locks = 0;
            t.tick(1);
            assert_ne!(t.stage.groups[door].flags & 0x10, 0);
            // Even during the opening slide, the cutscene lock overrides
            // BUSY. Standing here must not keep restarting the close delay.
            t.mission.game.cutscene_status = 4;
            t.tick(61);
            assert_ne!(t.stage.groups[door].flags & 0x10, 0);
            t.tick(1);
            assert_eq!(t.stage.groups[door].flags & 0x10, 0);
            assert!(
                t.stage.groups[door]
                    .faces
                    .iter()
                    .all(|f| f.flags & 0x1000000 == 0)
            );
        }
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_wall_and_pitfall() {
        let mut t = Tasks::new(7, Vec3::new(13400., -2100., -1300.));
        t.stream.event = 40;
        t.player.actor.action_flags = 8;
        t.tick(1);
        assert_eq!(t.stream.gimmicks, 0x40000000);
        t.stream.gimmicks |= 0x100;
        t.tick(10);
        assert!(t.mission.hit_events.is_empty());
        t.stream.gimmicks &= !0x100;
        t.tick(30 + 45);
        assert!(t.player.actor.position.x < 13311.);
        assert_eq!(t.player.actor.position, t.player.model.translation);
        t.tick(31);
        assert_eq!(t.stream.gimmicks, 0x80000000);
        assert!(matches!(
            t.mission.hit_events.as_slice(),
            [
                HitEvent::EventCamera { scene: 1, .. },
                HitEvent::EventCamera { scene: 2, .. },
                HitEvent::KillEventCamera(0)
            ]
        ));

        let mut t = Tasks::new(9, Vec3::new(500., -1200., -3899.));
        let floor = t
            .stage
            .groups
            .iter()
            .position(|g| g.flags & 0x40 != 0 && g.object == 2 && g.index == 0)
            .unwrap();
        t.tick(60);
        assert_eq!(t.stage.groups[floor].flags & 0x10, 0);
        t.tick(1);
        assert_ne!(t.stage.groups[floor].flags & 0x10, 0);
        assert_eq!(t.visible(15).unwrap().y, -1140.);
        assert_eq!(t.sounds()[0].0, 3156);
        t.tick(99);
        assert!(t.visible(15).is_none());
        t.player.actor.position = Vec3::new(4333.5, -1599., -3199.);
        t.tick(1);
        assert!(
            t.objects
                .display_models(&t.stage, &t.mission, true)
                .all(|m| m.model != 15)
        );
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_targets() {
        let position = Vec3::new(2220., -2300., -2570.);
        let mut t = Tasks::new(14, position);
        t.mission.game.paused = true;
        let player = t.mission.combat.players[0].as_mut().unwrap();
        player.body = Hit::Sphere {
            center: position - Vec3::Y * 30.,
            radius: 20.,
        };
        player.action_flags = 4;
        t.tick(1);
        assert_eq!(t.stream.markers_left, 6);
        t.mission.combat.players[0].as_mut().unwrap().action_flags = 1;
        t.tick(2);
        assert_eq!(t.stream.markers_left, 5);
        assert_eq!(t.mission.game.stage_events, 4);
        assert_eq!(t.mission.combat.breakables.len(), 5);

        let position = Vec3::new(5765., -1800., -11110.);
        let mut t = Tasks::new(0, position);
        t.tick(1);
        let p = t.mission.combat.players[0].as_mut().unwrap();
        p.strike.flags = 1;
        p.strike.hits[0] = Hit::Sphere {
            center: position - Vec3::Y * 50.,
            radius: 20.,
        };
        t.mission.combat.contacts(0);
        t.tick(1);
        assert_eq!(t.timer_reads, 7);
        assert_eq!(t.sounds(), [(47, position)]);
        assert!(
            t.objects
                .models
                .iter()
                .any(|m| m.model == 20 && m.matrix.w_axis.truncate() == position)
        );
        assert!(t.visible(22).is_none());
        assert!(
            t.stage
                .groups
                .iter()
                .any(|g| g.origin == position.to_array() && g.flags & 0x90 == 0x90)
        );
        t.tick(1);
        assert_eq!(t.visible(21), Some(position));
        assert_eq!(t.visible(22).unwrap().y, position.y - 37.);
        t.tick(12);
        let faded: Vec<_> = t
            .objects
            .models
            .iter()
            .filter(|m| m.alpha < 1.)
            .map(|m| m.model)
            .collect();
        assert_eq!(faded, [28]);
        t.tick(55);
        assert!(t.visible(22).is_none());
        t.player.actor.position = t.stage.start.position.into();
        t.tick(1);
        assert!(t.visible(21).is_none());
        let preview: Vec<_> = t
            .objects
            .display_models(&t.stage, &t.mission, true)
            .filter(|m| m.matrix.w_axis.truncate() == position)
            .map(|m| m.model)
            .collect();
        assert_eq!(preview, [21]);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_spy() {
        let position = Vec3::new(940., -1200., -9690.);
        let mut t = Tasks::new(16, position);
        t.mission.random = Default::default();
        t.mission.combat.players[0].as_mut().unwrap().body = Hit::None;
        t.tick(1);
        let spy = t.objects.spy.as_ref().unwrap();
        assert!(spy.visible);
        assert_eq!(spy.model.translation, position);
        assert_eq!(t.timer_reads, 1);
        let body = Hit::Sphere {
            center: position - Vec3::Y * 30.,
            radius: 20.,
        };
        let player = t.mission.combat.players[0].as_mut().unwrap();
        player.strike.hits[0] = body;
        t.mission.combat.contacts(0);
        assert_eq!(t.mission.combat.targets[0].hit_confirmed, 1);
        t.tick(1);
        let spy = t.mission.combat.targets[0].id;
        assert!(
            t.mission
                .hit_events
                .contains(&HitEvent::Sound(spy, 34, position))
        );
        assert!(t.objects.spy.as_ref().unwrap().model.held());
        t.tick(148);
        assert_eq!(t.objects.spy.as_ref().unwrap().model.frame, 148.);
        t.tick(1);
        assert_eq!(t.objects.spy.as_ref().unwrap().model.frame, 1.);
        t.tick(149);
        assert!(!t.objects.spy.as_ref().unwrap().model.held());
        t.mission.combat.players[0].as_mut().unwrap().body = body;
        t.tick(1);
        assert_eq!(t.mission.game.stage_events, 0x20);
        assert!(t.mission.combat.targets.is_empty());
        t.mission.game.judgment = 1;
        t.tick(1);
        assert!(t.objects.spy.as_ref().unwrap().visible);
        t.mission.game.judgment = 2;
        t.tick(1);
        assert!(!t.objects.spy.as_ref().unwrap().visible);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_objects_torches() {
        use tenchu_assets::kurenai::scenery::Light;
        let mut t = Tasks::new(0, Vec3::new(5765., -1800., -11110.));
        let light = |x, flags| Light {
            position: [x, -1800., -11110.],
            color: [1.; 3],
            radius: 1.,
            enabled: true,
            mode: 0,
            flags,
        };
        let lights = [
            light(5745., 0x400),
            light(5755., 0x6400),
            light(5765., 0x8000),
        ];
        t.tick(1);
        for (sources, x) in [(&lights[..], 5765.), (&lights[..], 5745.), (&[][..], 5745.)] {
            t.objects.background(
                &t.stage,
                &mut t.roster,
                t.player.actor.position,
                sources,
                &mut t.mission,
            );
            let actor = &t.mission.combat.targets[0];
            assert_eq!(actor.position.x, x);
            assert_eq!(actor.strike.id, 55000);
            assert_eq!(
                actor.strike.hits[0],
                Hit::Cylinder {
                    center: actor.position,
                    offset: Vec3::ZERO,
                    radius: 2.5,
                    height: -60.
                }
            );
        }
    }
}
#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_particle_display_frames() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::Mission,
        particles::render::{self, Blend, Primitive, Texture},
        player::{Control, Player},
        projection::Projection,
        world::World,
    };
    let assets = assets();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.mission = Mission::new(0, 1);
    w.player = Player::new(&w.data, w.stage.start).unwrap();
    w.player.actor.inventory.add(0x2738, 1);
    w.mission.register_player(&mut w.player.actor);
    let mut control = Control::default();
    let mut port = Port::default();
    let p = w.player.actor.position;
    control.view.eye = p + Vec3::Z * 1000.;
    control.view.target = p;
    let front = Projection::player(control.view, 450.);
    control.view.target += Vec3::Z * 2000.;
    let back = Projection::player(control.view, 450.);
    control.view.target = p;
    let capture = |world: &World, view| {
        let mut requests = Vec::new();
        render::draw(world, view, p, |page, blend, primitive| {
            requests.push((page, blend, primitive))
        });
        requests
    };
    let mut first = None;
    let mut counts = [0; 3];
    for tick in 0..115 {
        let m = &mut w.mission;
        m.combat.contacts(0);
        m.hit_events.clear();
        port.update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        w.player
            .tick(&w.data, &w.stage, &port, control, m, &mut || 0)
            .unwrap();
        m.tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
        m.tick_particles(&w.stage, &w.data, front, &mut || 0);
        let seed = m.random;
        let packets = capture(&w, front);
        if !packets.is_empty() {
            first.get_or_insert(tick);
        }
        assert!(capture(&w, back).is_empty());
        assert_eq!(capture(&w, front), packets);
        assert_eq!(w.mission.random, seed);
        for (texture, blend, primitive) in packets {
            assert!(matches!(texture, Texture::Page(4 | 5)));
            let Primitive::Quad(points) = primitive else {
                panic!()
            };
            counts[0] += 1;
            counts[1] += usize::from(blend == Blend::Add);
            counts[2] += usize::from(points[0].position.w != 1.);
            assert!(
                points
                    .iter()
                    .all(|p| p.position.is_finite() && p.position.w > 0.)
            );
        }
    }
    assert_eq!(first, Some(37));
    assert!(counts.iter().all(|&n| n > 0), "{counts:?}");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_item_particles() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{HitEvent, Mission},
        particles::{
            Task,
            render::{self, Blend, Primitive, Texture},
        },
        player::Control,
        world::World,
    };
    let assets = assets();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut port = Port::default();
    for _ in 0..8 {
        w.tick(&port, Control::default(), &mut || 0).unwrap();
    }
    w.mission.game.flags = 0;
    // The torch and candle tasks also draw additive page 5 quads.
    w.mission.particles.stage = Default::default();
    w.player.actor.inventory.add(0x2713, 1);
    let mut launch = None;
    let mut impact = None;
    let mut lights = Vec::new();
    let mut trail = 0;
    for tick in 0..110 {
        port.update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        w.tick(&port, Control::default(), &mut || 0).unwrap();
        for &event in &w.mission.hit_events {
            match event {
                HitEvent::ItemEffect { item, kind: 103 } => launch = Some((tick, item)),
                HitEvent::GroundEffect { kind: 104, .. } => impact = Some(tick),
                _ => (),
            }
        }
        let tasks = &w.mission.particles.tasks;
        if let Some((start, item)) = launch
            && tick >= start + 2
            && tick <= start + 5
        {
            let star = w.mission.items.item(item).unwrap();
            let Some(Task::Animation(task)) = tasks
                .iter()
                .find(|t| matches!(t,Task::Animation(a) if a.kind==12))
            else {
                panic!()
            };
            assert_eq!(task.particles.len(), 8);
            assert_eq!(task.particles[0].position, star.body.position);
            if tick >= start + 3 {
                assert_ne!(task.particles[1].position, task.particles[0].position);
            }
        }
        render::draw(
            &w,
            w.projection(),
            w.player.actor.position,
            |page, blend, prim| {
                if let (Texture::Page(5), Blend::Add, Primitive::Quad(_)) = (page, blend, prim) {
                    trail += 1;
                }
            },
        );
        if let Some((start, _)) = launch
            && tick == start + 4
        {
            assert_eq!(trail, 18);
        }
        if impact == Some(tick) {
            let layers = tasks
                .iter()
                .filter_map(|t| {
                    if let Task::Animation(a) = t {
                        Some(a.kind)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            assert!(layers.ends_with(&[45, 46, 47, 48]));
        }
        for light in &w.mission.particles.lights {
            assert_eq!(light.color, [2.4, 2.4, 2.]);
            assert_eq!(light.radius, 100.);
            assert!(light.enabled);
            lights.push(tick - impact.unwrap());
        }
    }
    assert_eq!(lights, [2, 3, 4, 5]);
    assert!(launch.is_some() && impact.is_some());
    assert!(w.mission.particles.tasks.is_empty());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hit_spray() {
    use tenchu_kurenai::{
        combat::{Hit, Opponent, Strike},
        input::Port,
        items::Rack,
        mission::Mission,
        particles::Task,
        player::{Control, Player},
        projection::Projection,
        save::Save,
        world::World,
    };
    let w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    for allow in [false, true] {
        let mut m = Mission::new(0, 1);
        let mut save = Save::default();
        save.settings.restricted_content = allow;
        save.apply(&mut m);
        let mut player = Player::new(&w.data, w.stage.start).unwrap();
        m.register_player(&mut player.actor);
        let center = player.actor.position;
        let position = center + Vec3::Z * 80.;
        m.combat.targets.push(Opponent {
            id: 11,
            category: 1000,
            position,
            stage_position: position,
            life: 100.,
            strike: Strike {
                id: 1,
                flags: 1,
                damage: 200.,
                hits: [
                    Hit::Sphere {
                        center,
                        radius: 20.,
                    },
                    Hit::None,
                ],
                ..Default::default()
            },
            ..Default::default()
        });
        let mut control = Control::default();
        control.view.eye = center + Vec3::Z * 800.;
        control.view.target = center;
        let view = Projection::player(control.view, 450.);
        m.combat.contacts(0);
        player
            .tick(
                &w.data,
                &w.stage,
                &Port::default(),
                control,
                &mut m,
                &mut || 0,
            )
            .unwrap();
        let mut draws = [0; 3];
        for frame in &mut draws {
            m.tick_particles(&w.stage, &w.data, view, &mut || {
                *frame += 1;
                0
            });
        }
        let tasks = &m.particles.tasks;
        if !allow {
            assert!(tasks.is_empty());
            assert_eq!(draws, [0; 3]);
            continue;
        }
        assert_eq!(tasks.len(), 4);
        let Task::Animation(mark) = &tasks[3] else {
            panic!()
        };
        assert_eq!(mark.kind, 126);
        assert!(matches!(
            mark.particles[0].uv,
            [0x90, 0x20] | [0x80, 0x30] | [0x90, 0x30]
        ));
        // Delayed droplets resample in pairs. The floor decal draws
        // two extra random values for the surface angle and picture.
        assert_eq!(draws, [0, 6 * 19 + 4 * 18 + 19, 2 * 19]);
        m.particles.kill_practice_blood();
        for _ in 0..2 {
            m.tick_particles(&w.stage, &w.data, view, &mut || 0);
        }
        assert!(
            !m.particles
                .tasks
                .iter()
                .any(|t| matches!(t,Task::Animation(a) if a.kind==126))
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_flash_and_firecracker() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{HitEvent, Mission},
        particles::Task,
        player::Control,
        world::World,
    };
    let assets = assets();
    for (code, event, expected) in [
        (0x2720, 129, &[185, 186, 206][..]),
        (
            0x2721,
            131,
            &[189, 190, 205, 189, 190, 205, 189, 190, 205][..],
        ),
        (
            0x2749,
            120,
            &[
                150, 151, 152, 153, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154,
            ][..],
        ),
    ] {
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        let mut port = Port::default();
        for _ in 0..8 {
            w.tick(&port, Control::default(), &mut || 9).unwrap();
        }
        w.mission.game.flags = 0;
        w.player.actor.inventory.add(code, 1);
        let mut start = None;
        for frame in 0..140 {
            port.update(Pad {
                buttons: if frame == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick(&port, Control::default(), &mut || 9).unwrap();
            let m = &w.mission;
            let layers = m
                .particles
                .tasks
                .iter()
                .filter_map(|t| {
                    if let Task::Animation(a) = t {
                        Some(a)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if m.hit_events
                .iter()
                .any(|e| matches!(e,HitEvent::Effect{kind,..} if *kind==event))
            {
                assert!(start.replace(frame).is_none());
                // The firecracker's two fuse layers remain linked until
                // their reset callback in the following tick.
                let layers = if code == 0x2721 {
                    assert_eq!([layers[0].kind, layers[1].kind], [187, 188]);
                    &layers[2..]
                } else {
                    &layers[..]
                };
                assert_eq!(layers.iter().map(|a| a.kind).collect::<Vec<_>>(), expected);
                if code == 0x2721 {
                    assert_ne!(layers[0].velocity, layers[3].velocity);
                    for group in layers.chunks_exact(3) {
                        assert!(group.iter().all(|p| p.velocity == group[0].velocity));
                    }
                }
            }
            if let Some(start) = start
                && frame == start + 1
            {
                assert!(layers.iter().all(|p| !p.particles.is_empty()));
                if code == 0x2720 {
                    assert_eq!((m.game.fade.color, m.game.fade.remaining), (0xffffff, 99));
                }
                if code == 0x2749 {
                    let a = layers[4].particles[0].position;
                    let b = layers[13].particles[0].position;
                    assert!((b - a).length() > 650.);
                }
                break;
            }
        }
        assert!(start.is_some(), "{code:x}");
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shadow_volumes() {
    use tenchu_kurenai::{
        player::View,
        projection::Projection,
        skin::shadow::{Operation, Requests},
    };
    let assets = assets();
    let mut totals = [0; 4];
    let mut fallback = Vec::new();
    for id in 0..SLOTS {
        let Some(skin) = assets.skin(id).unwrap() else {
            continue;
        };
        let Geometry::Character(c) = &skin.geometry else {
            panic!()
        };
        if let Some(s) = &c.shadow {
            totals[0] += 1;
            totals[1] += s.vertices.len();
            totals[2] += s.faces.len();
            totals[3] += s.vertices.iter().filter(|v| v.bone >= 30).count();
        } else {
            fallback.push(id);
        }
        let mut model = Model::new(&c.level(0).unwrap().rig);
        model.finish_pose(true);
        let view = Projection::player(
            View {
                eye: model.position + Vec3::new(30., -200., 450.),
                target: model.position - Vec3::Y * 90.,
                ..Default::default()
            },
            450.,
        );
        let mut list = Requests::default();
        let mut faces = Vec::new();
        for i in 0..4 {
            let mut counts = [0; 2];
            list.draw(&skin, &model, view, false, |op, tri| {
                assert!(tri.iter().all(|v| v.is_finite()
                    && v.truncate() * 16. == (v.truncate() * 16.).trunc()
                    && v.z == v.z.trunc()));
                counts[usize::from(op == Operation::Subtract)] += 1;
            });
            if i == 3 {
                assert_eq!(counts, [0, 0]);
            } else {
                faces.push(counts);
            }
        }
        assert_eq!(faces[0], faces[1]);
        assert_eq!(faces[1], faces[2]);
        if matches!(id, 0 | 5 | 49) {
            assert!(faces[0].iter().all(|&n| n > 0), "{id} {faces:?}");
        }
    }
    assert_eq!(totals, [59, 4678, 6609, 75]);
    assert_eq!(fallback, [48, 49, 50, 52, 53, 62]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bomb_layers() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{HitEvent, Mission},
        particles::{
            Blast, Task,
            render::{self, Blend, Primitive, Texture},
        },
        player::{Control, View},
        projection::Projection,
        world::World,
    };
    let mut w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut port = Port::default();
    // The fuse rolls one chance in ten of a dud. Select the explosive
    // branch with the HUD and stage tasks sharing the timer stream.
    for _ in 0..8 {
        w.tick(&port, Control::default(), &mut || 32768).unwrap();
    }
    w.mission.game.flags = 0;
    w.player.actor.inventory.add(0x2715, 1);
    let mut source = None;
    for frame in 0..360 {
        port.update(Pad {
            buttons: if frame == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        w.tick(&port, Control::default(), &mut || 32768).unwrap();
        if let Some(pos) = w.mission.hit_events.iter().find_map(|event| match event {
            HitEvent::Effect {
                kind: 113,
                position,
                ..
            } => Some(*position),
            _ => None,
        }) {
            source = Some(pos);
            break;
        }
    }
    let center = source.unwrap();
    let view = Projection::player(
        View {
            eye: center + Vec3::new(0., -300., 500.),
            target: center,
            ..Default::default()
        },
        450.,
    );
    let mut draws = [0; 6];
    let mut lighting = Vec::new();
    let mut counts = Vec::new();
    for frame in 1..=230 {
        let mut n = 0;
        w.mission.tick_particles(&w.stage, &w.data, view, &mut || {
            n += 1;
            32768
        });
        counts.push(n);
        let effects = &w.mission.particles;
        if frame == 4 {
            let tasks = effects
                .tasks
                .iter()
                .filter_map(|task| match task {
                    Task::Explosion(task) => {
                        Some((task.layer, task.particles.len(), task.lines.len()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tasks,
                [
                    (Blast::Wave, 1, 0),
                    (Blast::Flare, 1, 0),
                    (Blast::Reflection, 1, 0),
                    (Blast::Fires, 60, 0),
                    (Blast::Ground, 7, 0),
                    (Blast::Lines, 0, 10),
                    (Blast::Lines2, 0, 10),
                    (Blast::Smoke, 40, 0),
                    (Blast::Shadow, 1, 0),
                ]
            );
        }
        for light in &effects.lights {
            if light.radius == 500. {
                assert_eq!(light.color, [2., 1.8, 1.16]);
                lighting.push(frame);
            }
        }
        render::draw(
            &w,
            view,
            w.player.actor.position,
            |tex, blend, primitive| {
                let (Texture::Page(5), Primitive::Quad(q)) = (tex, primitive) else {
                    return;
                };
                let v = &q[0];
                if v.color[3] == 0 {
                    return;
                }
                match (blend, v.color[0], v.color[1]) {
                    (Blend::Alpha, 214, 146) => draws[0] += 1,
                    (Blend::Alpha, 214, 67) => draws[1] += 1,
                    (Blend::Alpha, 8, 8) => draws[2] += 1,
                    (Blend::Subtract, 48, 48) => draws[3] += 1,
                    (Blend::Add, 255, _) if v.position.w != 1. => draws[4] += 1,
                    (Blend::Add, 255, _) => draws[5] += 1,
                    _ => (),
                }
            },
        );
    }
    assert_eq!(&counts[..4], [0, 150, 108, 240]);
    assert_eq!(counts.iter().sum::<usize>(), 698);
    assert_eq!(lighting, [11]);
    assert!(draws.iter().all(|&n| n > 0), "{draws:?}");
    assert!(
        w.mission
            .particles
            .tasks
            .iter()
            .all(|t| !matches!(t, Task::Explosion(_)))
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_burning_body() {
    use tenchu_kurenai::{
        combat::{Hit, Opponent, Strike},
        items::Rack,
        mission::Mission,
        particles::{
            Task,
            render::{self, Blend, Primitive, Texture},
        },
        player::{Control, View},
        projection::Projection,
        world::World,
    };
    let mut w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..8 {
        w.tick(&Default::default(), Control::default(), &mut || 0)
            .unwrap();
    }
    w.mission.game.flags = 0;
    w.mission.particles.no_blood = true;
    let center = w.player.actor.position;
    let position = center + Vec3::Z * 80.;
    let actor = w.player.actor.id;
    w.mission.combat.targets.push(Opponent {
        id: 11,
        category: 1000,
        position,
        stage_position: position,
        life: 100.,
        strike: Strike {
            id: 1,
            flags: 0x4001,
            damage: 2.,
            hits: [
                Hit::Sphere {
                    center,
                    radius: 20.,
                },
                Hit::None,
            ],
            ..Default::default()
        },
        ..Default::default()
    });
    let view = View {
        eye: center + Vec3::new(-400., -240., 0.),
        target: center - Vec3::Y * 80.,
        ..Default::default()
    };
    let control = Control {
        view,
        ..Default::default()
    };
    let projection = Projection::player(view, 450.);
    w.mission.combat.contacts(0);
    w.player
        .tick(
            &w.data,
            &w.stage,
            &Default::default(),
            control,
            &mut w.mission,
            &mut || 0,
        )
        .unwrap();
    let mut flames = 0;
    for tick in 0..16 {
        let mut count = 0;
        w.mission
            .tick_particles(&w.stage, &w.data, projection, &mut || {
                count += 1;
                0
            });
        let effects = &w.mission.particles;
        let burning = effects.tasks.iter().find_map(|task| match task {
            Task::Burning(b) => Some(b),
            _ => None,
        });
        if tick == 0 {
            assert_eq!(count, 330);
            assert_eq!(burning.unwrap().remaining, 119);
            assert_eq!(effects.burning_shade(actor), 0.25);
            assert_eq!(effects.lights[0].radius, 200.);
        }
        if tick == 1 {
            render::draw(&w, projection, center, |page, blend, prim| {
                if let (Texture::Page(5), Blend::Add, Primitive::Quad(q)) = (page, blend, prim)
                    && q[0].uv == [32.5, 96.5]
                {
                    assert_eq!(q[0].color, [112, 112, 112, 0]);
                    assert_ne!(q[3].color[3], 0);
                    flames += 1;
                }
            });
            // The first village pool is at -1480. Only the root bone is sampled.
            w.mission.combat.poses.get_mut(&actor).unwrap().bones[1]
                .w_axis
                .y = -1479.;
        }
        if tick == 2 {
            assert_eq!(burning.unwrap().remaining, 12);
        }
        if tick == 3 {
            assert_eq!(count, 132);
            assert_eq!(effects.burning_shade(actor), 40. / 128.);
        }
        if tick == 15 {
            assert!(burning.is_none());
            assert_eq!(effects.burning_shade(actor), 1.);
        }
    }
    assert!(flames > 10);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_firework_trails() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{HitEvent, Mission},
        particles::{
            Task,
            render::{self, Blend, Primitive, Texture},
        },
        player::{Control, Player, View},
        projection::Projection,
        world::World,
    };
    let mut w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut start = w.stage.start;
    start.position = [10570., -1900., 437.5];
    start.yaw = 0.;
    w.player = Player::new(&w.data, start).unwrap();
    w.mission = Mission::new(0, 1);
    w.mission.register_player(&mut w.player.actor);
    w.player.actor.inventory.add(0x2745, 1);
    let mut port = Port::default();
    let mut updates = 0;
    let mut layers = [0; 2];
    let mut center = w.player.actor.position;
    for tick in 0..410 {
        let m = &mut w.mission;
        m.combat.contacts(0);
        m.hit_events.clear();
        port.update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        w.player
            .tick(&w.data, &w.stage, &port, Control::default(), m, &mut || 0)
            .unwrap();
        let mut initial = 0;
        m.tick_items(&w.stage, &w.data, &mut w.player, &mut || {
            initial += 1;
            0
        });
        for event in &m.hit_events {
            match *event {
                HitEvent::FireworkLaunch(p) => {
                    center = p;
                    assert_eq!(initial, 7);
                }
                HitEvent::FireworkBurst(p) => {
                    center = p;
                    assert_eq!(initial, 202);
                }
                _ => (),
            }
        }
        let view = Projection::player(
            View {
                eye: center + Vec3::Z * 1500.,
                target: center,
                ..Default::default()
            },
            450.,
        );
        m.tick_particles(&w.stage, &w.data, view, &mut || {
            updates += 1;
            0
        });
        if tick == 209 || tick == 286 {
            let expected = if tick == 209 { 1 } else { 2 };
            let radius = if tick == 209 { 800. } else { 2000. };
            assert_eq!(m.particles.lights.len(), expected);
            assert!(m.particles.lights.iter().all(|l| l.radius == radius));
            let capture = || {
                let mut out = Vec::new();
                render::draw(&w, view, w.player.actor.position, |tex, blend, prim| {
                    if let (Texture::Page(page), Blend::Add, Primitive::Quad(q)) =
                        (tex, blend, prim)
                        && matches!(page, 4 | 5)
                    {
                        out.push((page, q));
                    }
                });
                out
            };
            let first = capture();
            assert_eq!(first, capture());
            assert_eq!(
                first.iter().filter(|(page, _)| *page == 4).count(),
                expected
            );
            layers[usize::from(tick == 286)] = first.iter().filter(|(page, _)| *page == 5).count();
        }
    }
    assert_eq!(layers, [3, 600]);
    // Two later foot contacts at 356 and 381 each start 208 and 278.
    assert_eq!(updates, 4 + 8 + 12 + 16 + 15 + 400 + 2 * (3 + 10) * 19);
    assert!(
        !w.mission
            .particles
            .tasks
            .iter()
            .any(|task| matches!(task, Task::Firework(_)))
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_status_auras() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{HitEvent, Mission},
        particles::{
            Task,
            render::{self, Primitive, Texture},
        },
        player::{Control, View},
        projection::Projection,
        world::World,
    };
    let assets = assets();
    for (code, kind, pulse, body) in [
        (0x2712, 90, 32, 34),
        (0x2744, 92, 257, 259),
        (0x2712, 94, 261, 263),
    ] {
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        let mut port = Port::default();
        for _ in 0..8 {
            w.tick(&port, Control::default(), &mut || 0).unwrap();
        }
        w.mission.game.flags = 0;
        // Isolate page 5 actor quads from the ambient stage effects.
        w.mission.particles.stage = Default::default();
        if kind == 94 {
            w.player.actor.status |= 2;
            w.player.actor.life = 1.;
        }
        w.player.actor.inventory.add(code, 1);
        let pos = w.player.actor.position;
        let view = View {
            eye: pos + Vec3::new(-400., -240., 0.),
            target: pos - Vec3::Y * 80.,
            ..Default::default()
        };
        let mut start = None;
        let mut pulses = Vec::new();
        let mut shown = 0;
        for tick in 0..145 {
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick(
                &port,
                Control {
                    view,
                    ..Default::default()
                },
                &mut || 0,
            )
            .unwrap();
            let m = &w.mission;
            if m.hit_events
                .iter()
                .any(|event| matches!(event,HitEvent::Effect{kind:k,..} if *k==kind))
            {
                start = Some(tick);
                assert_eq!(m.particles.tasks.iter().filter(|t| matches!(t,Task::Animation(a) if (pulse..=pulse+3).contains(&a.kind))).count(),24);
            }
            let Some(t) = start else {
                continue;
            };
            if tick == t {
                continue;
            }
            let mut anchors = Vec::new();
            for task in &m.particles.tasks {
                if let Task::Animation(a) = task {
                    if a.kind == body {
                        anchors.push(a.position);
                        assert!(a.particles.iter().all(|p| p.position.length() < 100.));
                    }
                    if a.kind == pulse && tick == t + 1 {
                        pulses.push(a.particles[0].position.y - a.position.y);
                    }
                }
            }
            let bones = &m.combat.poses[&w.player.actor.id].bones;
            assert_eq!(
                anchors,
                [10, 14, 15, 18, 19].map(|index| bones[index].w_axis.truncate())
            );
            if tick == t + 2 {
                render::draw(&w, Projection::player(view, 450.), pos, |page, _, prim| {
                    if let (Texture::Page(5), Primitive::Quad(_)) = (page, prim) {
                        shown += 1;
                    }
                });
            }
        }
        assert_eq!(pulses, [-23., -46., -69., -92., -115., -138., -161.]);
        assert_eq!(shown, 40);
        w.player.actor.status = 0;
        for _ in 0..2 {
            w.tick(&port, Control::default(), &mut || 0).unwrap();
        }
        assert!(
            !w.mission
                .particles
                .tasks
                .iter()
                .any(|task| matches!(task,Task::Animation(a) if (body..=body+1).contains(&a.kind)))
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison_smoke() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::Mission,
        particles::Task,
        player::Control,
        world::World,
    };
    let mut w = World::load(
        &assets(),
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut port = Port::default();
    for _ in 0..8 {
        w.tick(&port, Control::default(), &mut || 0).unwrap();
    }
    w.mission.game.flags = 0;
    w.player.actor.inventory.add(0x2761, 1);
    for tick in 0..92 {
        port.update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        if tick == 90 {
            w.mission.end_poison(&mut w.player.actor);
        }
        w.tick(&port, Control::default(), &mut || 0).unwrap();
        let smoke = w
            .mission
            .particles
            .tasks
            .iter()
            .find_map(|task| match task {
                Task::Animation(a) if a.kind == 85 => Some(a),
                _ => None,
            });
        if tick == 91 {
            assert!(smoke.is_none());
        }
        if (1..90).contains(&tick) {
            let a = smoke.unwrap();
            assert_eq!(
                a.position,
                w.mission.combat.poses[&w.player.actor.id].bones[11]
                    .w_axis
                    .truncate()
            );
            assert_eq!(a.particles.len(), 4);
            assert!(a.particles.iter().all(|p| p.life > 0));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_broken_egg() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::Mission,
        player::Control,
        world::World,
    };
    let mut w = World::load(
        &assets(),
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.mission = Mission::new(0, 1);
    w.mission.register_player(&mut w.player.actor);
    w.player.actor.life = 35.;
    w.player.actor.inventory.add(0x2750, 1);
    let mut port = Port::default();
    let mut whole = false;
    let mut landed = None;
    let mut fading = 0;
    let mut shown = 0;
    let mut count = 0;
    for tick in 0..350 {
        if tick == 30 {
            w.player.actor.change_action(1);
        }
        if let Some(t) = landed {
            w.mission.items.model_loading = tick < t + 4;
        }
        port.update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        let m = &mut w.mission;
        w.player
            .tick(&w.data, &w.stage, &port, Control::default(), m, &mut || 0)
            .unwrap();
        m.tick_items(&w.stage, &w.data, &mut w.player, &mut || {
            count += 1;
            0
        });
        let Some(egg) = m.items.items.first() else {
            continue;
        };
        let (flags, visible, alpha, frames, pos) = (
            egg.body.flags,
            egg.visible,
            egg.alpha,
            egg.frames,
            egg.body.position,
        );
        if flags & 0x8000 != 0 && tick > 30 {
            landed.get_or_insert(tick);
        }
        let player = w.player.actor.position;
        let model = w.item_models(player - Vec3::Y * 200., player).next();
        if landed.is_none() {
            whole |= matches!(model,Some(m) if m.slot==78 && m.index==64);
            continue;
        }
        let t = landed.unwrap();
        assert_eq!(flags & 4, 0);
        if tick < t + 4 {
            assert!(model.is_none());
        } else if flags & 8 == 0 {
            if alpha < 128. {
                fading += 1;
                assert_eq!(visible, frames % 4 != 0);
            } else {
                shown += 1;
            }
            if visible {
                let mat = model.unwrap();
                assert_eq!((mat.slot, mat.index), (78, 65));
                assert_eq!(mat.matrix, Mat4::from_translation(pos));
                assert_eq!(mat.color[3], alpha / 128.);
            }
        }
    }
    assert!(whole && landed.is_some());
    assert_eq!((shown, fading, count), (141, 84, 2));
    assert_eq!(w.player.actor.life, 35.);
    assert!(w.mission.items.items.is_empty());
}

#[path = "skin_tests/drops.rs"]
mod drops;

#[path = "skin_tests/foot.rs"]
mod foot;

#[path = "skin_tests/impact.rs"]
mod impact;

#[path = "skin_tests/ambient.rs"]
mod ambient;

#[path = "skin_tests/scene.rs"]
mod scene;

#[path = "skin_tests/claws.rs"]
mod claws;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stage_emitters() {
    let a = assets();
    let (mut groups, mut positions) = (0, 0);
    for episode in (0..=17).chain(19..=39) {
        let stage = a.stage(episode).unwrap();
        let bank = a.environment(&stage).unwrap().effects;
        groups += bank.len();
        for group in &bank {
            if (12..=14).contains(&group.kind) {
                // None of the shipped stages requests the framebuffer
                // sprite task. Its render-time inset is transient.
                assert_eq!(group.flags & 4, 0);
            }
            positions += group.positions.len();
            assert!(
                group
                    .positions
                    .iter()
                    .flatten()
                    .copied()
                    .all(f32::is_finite)
            );
        }
        match episode {
            0 => {
                assert_eq!(bank[0].positions[0], [2905.5, -1612.5, -7729.5]);
                let e = &bank[1];
                assert_eq!((e.block, e.kind, e.flags), (0, 16, 29));
            }
            12 => assert_eq!(bank[1].kind, 20),
            19 | 20 | 32 => assert!(bank.is_empty()),
            15..=17 | 29..=31 | 38 | 39 => assert_eq!(bank[0].kind, 46),
            _ => {}
        }
    }
    assert_eq!((groups, positions), (188, 1339));
}

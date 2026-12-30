use super::{Hero, Vec3, assets};
use tenchu_kurenai::{
    input::{L2, Port},
    messages,
    particles::{Animation, Task},
    save::Save,
    world::{Playhouse, World},
};

fn layer(world: &World, kind: u16) -> Option<&Animation> {
    world.mission.particles.tasks.iter().find_map(|t| match t {
        Task::Animation(a) if a.kind == kind => Some(a.as_ref()),
        _ => None,
    })
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_resident_boss_costumes() {
    use tenchu_kurenai::{
        mission::{
            GameMode::{AllMissions, Story},
            Mission,
        },
        player::Control,
        skin,
    };
    let data = assets();
    let mut save = Save::default();
    save.game.characters[0].selected_costume = 1;
    save.game.characters[1].selected_costume = 3;
    for (episode, hero, mode, costumes, players, archive, triangles) in [
        (0, Hero::Ayame, Story, [None; 2], [9, 1], 1, 4952),
        (7, Hero::Rin, Story, [None; 2], [1, 9], 9, 4897),
        (8, Hero::Rin, Story, [None; 2], [1, 9], 9, 4897),
        (0, Hero::Rin, AllMissions, [None; 2], [1, 9], 0, 4946),
        (7, Hero::Ayame, AllMissions, [None; 2], [9, 1], 5, 4716),
        (
            8,
            Hero::Rin,
            AllMissions,
            [Some(1), Some(3)],
            [1, 8],
            8,
            4711,
        ),
    ] {
        let mut loadout = save.loadout(hero);
        loadout.practice_costumes = costumes;
        let mut mission = Mission::new(episode, 1);
        mission.mode = mode;
        let mut world = loadout.load_world(&data, 0, mission, &save).unwrap();
        loadout.enable_partner(&data, &mut world, &save).unwrap();
        let port = Port::default();
        for _ in 0..15 {
            world
                .tick_coop([&port; 2], [Control::default(); 2], &mut || 7)
                .unwrap();
        }
        let partner = world.partner.as_ref().unwrap();
        assert_eq!([world.display.player_archive, partner.archive()], players);
        let resource = if episode == 0 { 16 } else { 19 };
        let cast = &world.story.as_ref().unwrap().cast;
        let member = cast
            .members
            .iter()
            .find(|m| m.resource == resource)
            .unwrap();
        let boss = (0..60)
            .filter_map(|i| world.roster.get(i))
            .find(|e| e.unit.actor.model_resource == resource)
            .unwrap();
        let selected = world.display.archive(boss.unit.actor.model_resource);
        assert_eq!(selected, archive);
        assert_eq!(member.archive, selected);
        let model = &boss.unit.model;
        let mut count = 0;
        skin::draw(
            &world.display.skins[&selected],
            model,
            model.position + Vec3::Z * 300.,
            450.,
            |_, _| count += 1,
        );
        assert_eq!(count, triangles);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_gallery_weapon_mounts() {
    let data = assets();
    for (hero, unlock, show, costumes) in [
        (
            Hero::Ayame,
            1,
            51,
            &[(0, 0, 5), (1, 0, 6), (2, 0, 8), (3, 0, 9), (1, L2, 7)][..],
        ),
        (Hero::Rin, 13, 95, &[(0, 0, 0), (1, 0, 1), (1, L2, 2)][..]),
    ] {
        for &(costume, held, archive) in costumes {
            let mut save = Save::default();
            let progress = &mut save.game.characters[hero as usize];
            progress.selected_costume = costume;
            progress.stock[34 + hero as usize] = 1;
            let mut gallery =
                Playhouse::load(&data, &save, unlock, held, Default::default()).unwrap();
            assert_eq!(gallery.world.display.player_archive, archive);
            assert_eq!(gallery.world.player.model.parts & 0x81, 0);
            assert_eq!(gallery.world.player.model.parts & 0x2000 != 0, archive == 2);
            let last = if archive == 5 { 941 } else { show + 5 };
            for tick in 0..=last {
                assert!(!gallery.tick(&data, &Port::default(), &mut || 7).unwrap());
                let world = &gallery.world;
                let p = &world.player;
                let primary = &p.weapons.primary;
                assert_eq!(primary.matrix.w_axis.truncate(), p.model.bone_position(5));
                let visible = (show..941).contains(&tick);
                assert_eq!(
                    primary.visible && world.story.as_ref().unwrap().cast.player.visible,
                    visible
                );
                if hero == Hero::Ayame {
                    let left = p.weapons.secondary.as_ref().unwrap();
                    assert_eq!(left.matrix.w_axis.truncate(), p.model.bone_position(7));
                    assert_eq!(left.visible, primary.visible);
                } else {
                    assert!(p.weapons.secondary.is_none());
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_anchors() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 3, 0, Default::default()).unwrap();
    let mut frames = 0;
    for _ in 0..3500 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 245) {
            frames += 1;
            if frames == 3 {
                assert_eq!(a.particles.len(), 12);
                assert_eq!(a.position, w.player.model.bone_position(9));
                assert_eq!(a.particles[1].life, 79);
            }
        }
    }
    // The first delayed restart refreshes maxDuration. At phase 120
    // the third slot has already expired and selects the zero recipe.
    assert_eq!(frames, 122);

    let mut p = Playhouse::load(&data, &Save::default(), 25, 0, Default::default()).unwrap();
    let mut frames = 0;
    for _ in 0..6500 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 237) {
            frames += 1;
            if frames == 2 {
                assert_eq!(a.particles.len(), 16);
                let member = &w.story.as_ref().unwrap().cast.members[3];
                assert_eq!(member.resource, 14);
                assert_eq!(a.position, member.model.bone_position(18));
            }
        }
    }
    // The repeating effect survives clip changes until Hitoha's end command.
    assert_eq!(frames, 691);
    assert!(layer(&p.world, 237).is_none());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_drift() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 26, 0, Default::default()).unwrap();
    let mut at = None;
    let mut life = 0;
    let mut frames = 0;
    for _ in 0..9700 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 219) {
            frames += 1;
            assert_eq!(a.position, Vec3::new(4060., -2101., -10194.));
            match frames {
                1 => {
                    assert_eq!(w.mission.particles.tasks.len(), 8);
                    at = Some(layer(w, 251).unwrap().position);
                }
                3 => {
                    let velocity = Vec3::new(-0.4, 0., 1.1) * 0.9966;
                    assert_eq!(layer(w, 251).unwrap().position, at.unwrap() + velocity);
                    assert_eq!(layer(w, 247).unwrap().position, at.unwrap());
                    life = a.particles[0].life;
                }
                591 => assert_eq!(a.particles[0].life, life),
                592 => assert_eq!(a.particles[0].life, life - 1),
                _ => (),
            }
        } else if frames != 0 {
            break;
        }
    }
    assert_eq!(frames, 790);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_screen() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 38, 0, Default::default()).unwrap();
    let msg = data.messages(16).unwrap();
    let mut frames = 0;
    let mut peak = 0;
    for _ in 0..7000 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if layer(w, 5).is_some() {
            frames += 1;
            if frames == 2 {
                assert_eq!(w.mission.particles.tasks.len(), 9);
                assert_eq!(layer(w, 11).unwrap().particles.len(), 16);
            }
            let quads = messages::prompts(w, &msg);
            let screen = quads.iter().filter(|q| q.page == 4).count();
            peak = peak.max(screen);
            assert!(
                quads
                    .iter()
                    .all(|q| q.xy.iter().flatten().all(|v| v.is_finite()))
            );
        } else if frames != 0 {
            break;
        }
    }
    assert!(frames > 125);
    assert!(peak > 40);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_lantern() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 3, 0, Default::default()).unwrap();
    let mut last = None;
    let mut moved = false;
    let mut ambient = false;
    let mut released = false;
    for _ in 0..3500 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        let story = w.story.as_ref().unwrap();
        let track = &story.cast.player;
        let screen = &story.director.playback.screen;
        if w.mission.game.hidden || story.projection().is_none() {
            continue;
        }
        assert_eq!(screen.lights.len(), 6);
        assert_eq!(screen.ambient, Some(Vec3::new(0.1785, 0.1897, 0.1785)));
        let lights = &w.display.lights;
        assert!(lights[..6].iter().all(|l| l.enabled && l.flags == 0x400));
        if track.visible && track.lights[4] == 1 {
            ambient |= w.player.model.ambient_color == [0.1785, 0.1897, 0.1785];
        }
        if let Some(lantern) = &track.props.lantern {
            assert_eq!(lantern.light.slot, 14);
            let light = lights[6];
            assert_eq!(Vec3::from_array(light.position), lantern.light.position);
            assert_eq!(light.radius, lantern.light.radius);
            assert_eq!(Vec3::from_array(light.color), lantern.light.color);
            assert!(light.enabled);
            moved |= last.is_some_and(|prev| prev != light.position);
            last = Some(light.position);
        } else if moved {
            assert_eq!(lights.len(), 6);
            released = true;
        }
    }
    assert!(moved && ambient && released);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_second_palette() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 37, 0, Default::default()).unwrap();
    let skin = &p.world.display.skins[&12];
    assert_eq!(skin.texture_slots, 3);
    let changes = (0..3).map(|i| {
        skin.textures[i]
            .rgba
            .chunks_exact(4)
            .zip(skin.textures[i + 3].rgba.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count()
    });
    assert!(changes.eq([0, 0, 272]));
    let mut pages = Vec::new();
    for _ in 0..2000 {
        assert!(!p.tick(&data, &Default::default(), &mut || 7).unwrap());
        let w = &p.world;
        let s = w.story.as_ref().unwrap();
        let actor = &s.cast.members[1];
        let (cut, frame) = s.director.playback.actors;
        if cut == 2 && matches!(frame, 1113 | 1114) {
            assert!(actor.track.visible);
            assert_eq!(actor.archive, 12);
            let mut counts = [0; 6];
            let view = w.projection();
            tenchu_kurenai::skin::draw(
                &w.display.skins[&12],
                &actor.model,
                view.eye,
                view.focal_length,
                |material, _| counts[material.texture.unwrap()] += 1,
            );
            pages.push(counts);
            if frame == 1114 {
                break;
            }
        }
    }
    assert_eq!(
        pages,
        [[1372, 844, 2077, 0, 0, 0], [0, 0, 0, 1372, 844, 2077]]
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_extra_lights() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 37, 0, Default::default()).unwrap();
    let mut masks = Vec::new();
    for _ in 0..14000 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if w.mission.game.hidden || w.story.as_ref().unwrap().projection().is_none() {
            continue;
        }
        let lights = &w.display.lights;
        assert!(lights[..4].iter().all(|l| l.enabled && l.flags == 0x400));
        let mask = (
            lights.get(4).is_some_and(|l| l.enabled),
            lights.get(5).is_some_and(|l| l.enabled),
        );
        if masks.last() != Some(&mask) {
            masks.push(mask);
        }
    }
    assert_eq!(
        masks,
        [
            (true, false),
            (false, false),
            (false, true),
            (false, false),
            (true, false)
        ]
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_lamp_emitters() {
    use tenchu_kurenai::{items::Rack, mission::Mission};
    let data = assets();
    let mut w = World::load(
        &data,
        super::Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let director = &mut w.story.as_mut().unwrap().director;
    director.scene = 0;
    director.phase = tenchu_kurenai::cutscene::Phase::ReadSound;
    w.mission.in_cutscene = true;
    for _ in 0..16 {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
        if w.story.as_ref().unwrap().projection().is_none() {
            continue;
        }
        let env = &w.display.environment;
        let lights = &w.display.lights;
        assert_eq!(lights.len(), 13);
        assert_eq!(lights[0].flags, 0x200);
        assert_eq!(lights[2].flags, 0x2000);
        for (index, light) in lights.iter().enumerate() {
            let mut emitters = w
                .mission
                .particles
                .stage
                .frames(env, false)
                .filter(|(_, origin, _)| *origin == Vec3::from_array(light.position))
                .map(|(kind, _, _)| kind)
                .collect::<Vec<_>>();
            emitters.sort_unstable();
            if index < 2 {
                assert_eq!(emitters, [36, 37]);
            } else {
                assert_eq!(emitters, [9]);
            }
        }
        return;
    }
    panic!("opening never selected scene lamps");
}

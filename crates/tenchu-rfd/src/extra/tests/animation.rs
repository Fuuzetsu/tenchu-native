use super::*;
use crate::{Game, Pad, campaign::Hero, extra::source, fixtures::EndMovies};
use glam::{Mat3, Mat4, Quat, Vec3};
use tenchu_assets::{
    darkness::characters::PSX_JOINTS, executable::Executable, game::GameAssets, script::Language,
    stage::MissionAssets,
};

#[test]
#[ignore = "requires T1/RFD discs; native scene bones, repeated samples, authored fallback rotations"]
fn cinematic_skeletons_keep_native_proportions_and_do_not_advance_actions() -> Result<()> {
    use crate::model::motion::cinematic::{self, Sample};
    let assets = GameAssets::open(disc("TENCHU_DISC")?)?;
    let exe = Executable::new(&assets.executable)?;
    let mut native = std::collections::BTreeSet::new();
    let mut choreography = std::collections::BTreeSet::new();
    let mut changing = 0;
    for hero in 0..2 {
        let source = tenchu_core::game::Game::new(
            MissionAssets::load_localized(&assets, 1, hero, 1, Language::English)?,
            &exe,
            hero,
            0x1234,
        )?;
        let map = source::GaisenMap::load(&assets, 1)?;
        let mut prepared = floor();
        prepared.surfaces = source::gaisen_surfaces(&map.terrain, "")?;
        let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
        game.advance_to_title()?;
        game.start_extra_gaisen_mission(
            prepared,
            source,
            if hero == 0 {
                Hero::Rikimaru
            } else {
                Hero::Ayame
            },
            1,
        )?;
        let mut previous = std::collections::BTreeMap::new();
        #[cfg(feature = "gpu")]
        let mut screenshots = std::collections::BTreeSet::new();
        for _ in 0..12_000 {
            game.tick([Some(Pad::default()), None, None, None])?;
            let director = game.host.extra.as_ref().unwrap().gaisen.as_ref().unwrap();
            if director.source.tick > 1 && !director.presenting {
                break;
            }
            if !director.presenting {
                continue;
            }
            let mut ram = game.runtime.memory();
            for binding in &director.bindings {
                if binding.hidden {
                    continue;
                }
                let actor = ram.read::<u32>(match binding.native {
                    None => game.host.layout.players,
                    Some(i) => 2_586_640 + i as u32 * 4,
                })?;
                if actor == 0 {
                    continue;
                }
                let mesh = ram.read::<u32>(actor + 544)?;
                let clock = crate::AnimationClock::read(&ram, actor)?;
                let sample = cinematic::apply(
                    &mut ram,
                    &game.host.files.rig,
                    19_827_824,
                    actor,
                    &director.source,
                    binding.source,
                )?;
                assert_eq!(crate::AnimationClock::read(&ram, actor)?, clock);
                let first: Vec<_> = (0..31)
                    .map(|i| ram.read::<[[f32; 4]; 4]>(mesh + 0x940 + i * 112))
                    .collect::<Result<_>>()?;
                cinematic::apply(
                    &mut ram,
                    &game.host.files.rig,
                    19_827_824,
                    actor,
                    &director.source,
                    binding.source,
                )?;
                let second: Vec<_> = (0..31)
                    .map(|i| ram.read::<[[f32; 4]; 4]>(mesh + 0x940 + i * 112))
                    .collect::<Result<_>>()?;
                assert_eq!(first, second, "repeated scene sampling moved the skeleton");
                let original = director.source.roster.get(binding.source);
                let identity = (binding.source, original.motion.action);
                if let Some(old) = previous.insert(identity, first) {
                    changing += usize::from(old != second);
                }
                match sample {
                    Sample::Native(animation) => {
                        native.insert((original.kind, original.motion.action, animation));
                    }
                    Sample::Choreography(action) => {
                        choreography.insert((original.kind, action));
                        let source_pose = original
                            .motion
                            .pose
                            .matrices(&director.source.math, Default::default());
                        let skeleton = ram.read::<u32>(mesh + 0x938)?;
                        for (part, joint) in PSX_JOINTS.into_iter().enumerate() {
                            let bone = game.host.files.rig.bone(joint as u32);
                            let transform = second[bone as usize];
                            let bind: [[f32; 4]; 4] = ram.read(skeleton + bone * 224 + 64)?;
                            let skin = crate::model::flip_y(crate::math::multiply(bind, transform));
                            let actual =
                                Quat::from_mat4(&Mat4::from_cols_array_2d(&skin)).normalize();
                            let rows = source_pose[part]
                                .rotation
                                .map(|r| r.map(|v| f32::from(v) / 4096.));
                            let wanted =
                                Quat::from_mat3(&Mat3::from_cols_array_2d(&rows).transpose())
                                    .normalize()
                                    * Quat::from_rotation_z(
                                        tenchu_assets::darkness::characters::psx_rest_angle(part),
                                    );
                            assert!(
                                actual.dot(wanted).abs() > 0.9998,
                                "hero {hero}, source {:#x}, action {action:#x}, part {part}",
                                original.kind
                            );
                        }
                        for bone in 1..31u32 {
                            let description = skeleton + bone * 224;
                            let parent = ram.read::<i8>(description + 204)?;
                            if parent < 0 {
                                continue;
                            }
                            let local: [f32; 3] = ram.read(description + 176)?;
                            let expected = Vec3::from_array(local).length();
                            let measured = (Vec3::from_slice(&second[bone as usize][3])
                                - Vec3::from_slice(&second[parent as usize][3]))
                            .length();
                            assert!(
                                (measured - expected).abs() < 0.02,
                                "changed native bone length"
                            );
                        }
                    }
                }
            }
            #[cfg(feature = "gpu")]
            if let Some(path) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let elapsed = director.source.cinematic.elapsed;
                if matches!(elapsed, 60 | 120 | 180) && screenshots.insert(elapsed) {
                    let [x, y, z] = game.state().players[0].position;
                    let centre = Vec3::new(x, -y + 85., z);
                    let eye = centre + Vec3::new(170., 35., 230.);
                    let camera = Mat4::perspective_lh(0.9, 4. / 3., 1., 10000.)
                        * Mat4::look_at_lh(eye, centre, Vec3::Y);
                    let mut capture = crate::tests::Capture::new(path.into(), hero == 1);
                    capture.options(crate::gpu::Options {
                        camera: Some(camera),
                        shading: false,
                        fog: false,
                        hide_hud: true,
                        ..Default::default()
                    });
                    capture.render(&game)?;
                    capture.capture(&format!("t1-skeleton-{elapsed}"));
                }
            }
        }
    }
    assert!(!native.is_empty() && !choreography.is_empty() && changing > 100);
    eprintln!(
        "Native scene motions: {native:?}; source choreography: {choreography:?}; {changing} changed poses"
    );
    Ok(())
}

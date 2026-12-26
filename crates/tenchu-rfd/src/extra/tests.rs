use tenchu_assets::{Result, disc::Disc};
mod actors;
mod animation;
mod carry;
mod gaisen;
mod maps;
mod mission;
mod scenery;
mod tenchu2;
mod traversal;

pub(super) fn assert_scene_view(game: &crate::Game<crate::tests::Source>, eye: [i32; 3]) {
    let draw = game
        .frame()
        .commands
        .iter()
        .find_map(|c| match c {
            crate::Command::Draw(d) if d.layer == crate::EffectLayer::OpaqueStage => Some(d),
            _ => None,
        })
        .expect("Scene must keep submitting its native stage geometry");
    let [x, y, z] = eye.map(|v| v as f32 / 10.);
    let view = glam::Mat4::from_cols_array_2d(&draw.device.transforms[0]);
    assert!(
        view.transform_point3(glam::Vec3::new(x, -y, z)).length() < 1.,
        "Authored scene camera did not reach the stage draw matrices"
    );
}

pub(super) fn floor() -> super::Prepared {
    use super::{Prepared, Surface};
    let a = [-1000., 0., 1000.];
    let b = [1000., 0., 1000.];
    let c = [-1000., 0., -1000.];
    let d = [1000., 0., -1000.];
    Prepared {
        name: "Native extra-stage fixture".into(),
        start: [0., -10., 0., 0.],
        surfaces: [[a, b, c], [c, b, d]]
            .map(|points| Surface {
                points,
                uv: [[0., 0.], [1., 0.], [0., 1.]],
                colors: [0xffff_ffff; 3],
                flags: 0x20000,
                texture: String::new(),
                visible: true,
            })
            .to_vec(),
        animals: Vec::new(),
        texture_groups: Vec::new(),
        textures: Vec::new(),
        actors: Vec::new(),
    }
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn native_extra_stage_uses_rfd_player_and_collision() -> Result<()> {
    use crate::{Game, Pad, campaign::Hero, fixtures::EndMovies};
    let map = floor();
    let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
    game.advance_to_title()?;
    game.start_extra_stage(map, Hero::Rikimaru, 1)?;
    let input = [Some(Pad::default()), None, None, None];
    for tick in 0..2400 {
        game.tick(input)
            .map_err(|e| format!("extra stage tick {tick}: {e}; {:?}", game.state()))?;
        if game.state().mode == 3 && game.state().phase == 5 && game.state().players[0].maximum > 0.
        {
            break;
        }
    }
    assert_eq!(game.state().stage, 31);
    assert_eq!(
        (game.state().mode, game.state().phase),
        (3, 5),
        "{:?}",
        game.state()
    );
    for _ in 0..120 {
        game.tick(input)?;
    }
    let player = game.state().players[0];
    assert!(player.position[1].abs() < 2., "{player:?}");
    assert_eq!(player.health, player.maximum);
    assert!(player.maximum > 0.);
    assert!(
        game.frame().commands.iter().any(|c| matches!(c,
            crate::Command::Draw(d) if d.layer == crate::EffectLayer::OpaqueStage && !d.culled
        )),
        "Extra geometry must reach the native stage draw queue"
    );
    let walking = [
        Some(Pad {
            left: [0, 20_000],
            ..Pad::default()
        }),
        None,
        None,
        None,
    ];
    for _ in 0..45 {
        game.tick(walking)?;
    }
    let after = game.state().players[0];
    assert!(
        (after.position[0] - player.position[0]).hypot(after.position[2] - player.position[2])
            > 50.,
        "{after:?}"
    );
    assert!(after.position[1].abs() < 2., "{after:?}");
    assert!(!game.take_save_change());
    // An isolated objective signal must release the custom resources without
    // writing a retail mission result or starting the next campaign stage.
    let mut ram = game.runtime.memory();
    let actor = ram.read::<u32>(game.host.layout.players)?;
    ram.write(actor + 760, &2u16.to_le_bytes())?;
    for _ in 0..1200 {
        game.tick(input)?;
        assert!(!game.take_save_change());
        if game.state().mode == 1 && game.state().title_phase == 1 {
            break;
        }
    }
    assert_eq!(game.state().mode, 1, "{:?}", game.state());
    assert!(game.host.extra.is_none());
    game.start_mission(crate::campaign::Mission::default())?;
    crate::fixtures::wait_for_mission(&mut game, crate::campaign::Mission::default())?;
    assert!(game.host.extra.is_none());
    Ok(())
}

pub(super) fn disc(variable: &str) -> Result<Disc<crate::tests::Source>> {
    let path = std::path::PathBuf::from(
        std::env::var_os(variable).ok_or_else(|| format!("Set {variable}"))?,
    );
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cue"))
    {
        let cue = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let track = tenchu_assets::cue::data_track(&cue)?;
        Disc::open(
            crate::tests::Source::open(path.parent().unwrap().join(track.file))?,
            track.format,
            track.start_sector,
        )
    } else {
        Disc::detect(crate::tests::Source::open(path)?)
    }
}

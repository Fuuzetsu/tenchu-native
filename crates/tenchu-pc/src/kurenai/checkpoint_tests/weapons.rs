use super::{Assets, Hero, Mission, Rack, Result, World, WorldSnapshot, world_state};
use glam::Vec3;
use tenchu_kurenai::{
    input::{CROSS, Pad, Port, SQUARE},
    particles::render::{self, Blend, Primitive, Texture},
    player::{Control, Player, View},
    projection::Projection,
};

fn ribbons(w: &World) -> Vec<(Blend, [render::Vertex; 4])> {
    let point = w.player.actor.position - Vec3::Y * 80.;
    let view = Projection::player(
        View {
            eye: point + Vec3::Z * 800.,
            target: point,
            ..Default::default()
        },
        450.,
    );
    let mut ribbons = Vec::new();
    render::draw(w, view, point, |texture, blend, primitive| {
        if let Texture::Page(4) = texture
            && let Primitive::Quad(q) = primitive
        {
            ribbons.push((blend, q));
        }
    });
    ribbons
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_ribbons() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.story = None;
    w.player = Player::new(&w.data, w.stage.start)?;
    let control = Control {
        view: View {
            yaw: w.stage.start.yaw,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut port = Port::default();
    let step = |w: &mut World, port: &mut Port, tick| {
        port.update(Pad {
            buttons: match tick {
                0 => CROSS,
                37 => SQUARE,
                _ => 0,
            },
            ..Pad::default()
        });
        w.mission.total_count = tick;
        w.player
            .tick(&w.data, &w.stage, port, control, &mut w.mission, &mut || 0)
    };
    for tick in 0..=45 {
        step(&mut w, &mut port, tick)?;
    }
    let initial = world_state(&w)?;
    let saved = port.clone();
    let mut peak = None;
    for tick in 46..=62 {
        step(&mut w, &mut port, tick)?;
        let drawn = ribbons(&w);
        if tick == 62 {
            assert!(drawn.is_empty());
            continue;
        }
        // Two swords. Each lays down 41 edge quads, plus two bands on
        // the last 40 samples. The first quad only spans the outer edge.
        assert_eq!(drawn.len(), 242);
        assert_eq!(drawn.iter().filter(|(b, _)| *b == Blend::Add).count(), 160);
        let alpha = drawn[0].1.map(|v| v.color[3]);
        match tick {
            46 | 61 => assert_eq!(alpha, [3, 3, 6, 6]),
            51 => {
                assert_eq!(alpha, [19, 19, 38, 38]);
                let p = drawn[1].1[0];
                assert_eq!(p.position.truncate(), Vec3::new(2082.75, 2088.5, 133276.));
                assert_eq!(p.uv, [192., 181.66667]);
                w.mission.game.paused = true;
                let frozen = ribbons(&w);
                assert_eq!(frozen[0].1.map(|v| v.color[3]), [22, 22, 44, 44]);
                assert_eq!(frozen[1].1[0].position, p.position);
                assert_eq!(frozen, ribbons(&w));
                w.mission.game.paused = false;
                peak = Some(drawn);
            }
            52..=56 => assert_eq!(alpha, [22, 22, 44, 44]),
            57 => assert_eq!(alpha, [16, 16, 31, 31]),
            _ => (),
        }
    }
    let after = world_state(&w)?;
    // Restore inside the swing, then suppress all but one display.
    w.restore(initial.decode::<WorldSnapshot>()?)?;
    port = saved;
    for tick in 46..=62 {
        step(&mut w, &mut port, tick)?;
        if tick == 51 {
            assert_eq!(ribbons(&w), peak.take().unwrap());
        }
    }
    assert!(after.bytes()? == world_state(&w)?.bytes()?);
    Ok(())
}

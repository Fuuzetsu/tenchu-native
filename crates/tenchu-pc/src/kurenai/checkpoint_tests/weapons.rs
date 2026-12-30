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
fn kurenai_disc_legacy_light_slots() -> Result<()> {
    use tenchu_kurenai::world::ActorEdit;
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
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let tick = |w: &mut World| w.tick(&Default::default(), Default::default(), &mut || 7);
    for _ in 0..12 {
        tick(&mut w)?;
    }
    assert!(w.player.weapons.primary.visible);
    assert_eq!(w.player.model.nearest_lights, [18, 17]);
    // Cross the room boundary into the radius of a different stage lamp.
    // Slot IDs survive even though this area's light bank is shorter.
    let lamp = w.light_slot(8).unwrap();
    w.edit_actor(0, ActorEdit::Move(lamp.position.into()))?;
    tick(&mut w)?;
    assert_eq!(w.player.model.nearest_lights, [8, 0]);
    assert_eq!(w.player.model.weapon_lights, [18, 17]);
    let before = world_state(&w)?;
    w.mission.game.paused = true;
    tick(&mut w)?;
    assert_eq!(w.player.model.weapon_lights, [8, 17]);
    w.mission.game.paused = false;
    tick(&mut w)?;
    assert_eq!(w.player.model.weapon_lights, [8, 0]);
    w.restore(before.decode::<WorldSnapshot>()?)?;
    assert_eq!(w.player.model.nearest_lights, [8, 0]);
    assert_eq!(w.player.model.weapon_lights, [18, 17]);
    tick(&mut w)?;
    assert_eq!(w.player.model.weapon_lights, [8, 0]);
    Ok(())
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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_unarmed_checkpoint() -> Result<()> {
    use tenchu_kurenai::input::R3;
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
    w.enable_coop(&assets, 0)?;
    let mut opts = w.mission.practice;
    opts.actions.sheathing.controls.enabled = true;
    opts.actions.sheathing.controls.unarmed = true;
    w.mission.set_practice(opts);
    let mut ports = [Port::default(), Port::default()];
    let tick = |w: &mut World, ports: &mut [Port; 2], t: usize| {
        for (i, p) in ports.iter_mut().enumerate() {
            let buttons = match t {
                14 if i == 0 => R3,
                16..=64 if t.is_multiple_of(8) => SQUARE,
                _ => 0,
            };
            p.update(Pad {
                buttons,
                ..Default::default()
            });
        }
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
    };
    for t in 0..43 {
        tick(&mut w, &mut ports, t)?;
    }
    let saved = world_state(&w)?;
    let pads = ports.clone();
    assert!(w.player.unarmed_combo());
    assert!(!w.partner.as_ref().unwrap().player.unarmed_combo());
    assert_eq!(w.player.actor.motion, 85);
    let finish = |w: &mut World, ports: &mut [Port; 2]| -> Result<()> {
        for t in 43..79 {
            tick(w, ports, t)?;
        }
        assert_eq!(w.player.actor.motion, 86);
        assert_eq!(
            w.player.selected_motion,
            w.partner.as_ref().unwrap().player.selected_motion
        );
        Ok(())
    };
    finish(&mut w, &mut ports)?;
    let after = world_state(&w)?;
    w.restore(saved.decode::<WorldSnapshot>()?)?;
    w.mission.set_practice(opts);
    ports = pads;
    finish(&mut w, &mut ports)?;
    super::compare(&w, &after, 0, 79)
}

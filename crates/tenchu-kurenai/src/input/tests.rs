use super::*;

fn digital(buttons: u16) -> Pad {
    Pad {
        buttons,
        ..Pad::default()
    }
}

#[test]
fn stick_levels_and_direction_bits_have_different_thresholds() {
    let mut port = Port::default();
    let side = f32::from_bits(0x3fc9_0fda);
    for (x, level, angle, bit) in [
        (167, 0, TAU, 0),
        (168, 1, side, 0),
        (202, 1, side, 0),
        (203, 2, side, 0),
        (208, 2, side, RIGHT),
        (47, 2, -side, LEFT),
    ] {
        port.update(Pad {
            buttons: UP,
            left: [x, 127],
            ..Pad::default()
        });
        assert_eq!(port.digital.held, UP);
        assert_eq!(
            (port.level, port.angle, port.analog.held),
            (level, angle, bit)
        );
    }
    port.update(Pad {
        left: [167, 167],
        ..Pad::default()
    });
    assert_eq!(port.level, 0);
}

#[test]
fn presses_persist_for_six_updates_and_survive_clear() {
    let mut port = Port::default();
    port.update(digital(CROSS | UP));
    port.disconnect();
    assert_eq!(port.digital.buffered, 0);
    for _ in 1..6 {
        port.update(Pad::default());
        assert_eq!(port.digital.buffered, CROSS | UP);
        assert_eq!(port.analog.buffered, CROSS);
        assert_eq!(port.analog.pressed, 0);
    }
    port.update(Pad::default());
    assert_eq!(port.analog.buffered, 0);
    assert_eq!(port.digital.buffered, 0);
}

#[test]
fn only_the_partner_ages_disconnected_press_history() {
    let tables = tenchu_assets::kurenai::input::InputTables {
        cheats: Default::default(),
        commands: Default::default(),
    };
    for missed in [4, 5] {
        let mut pads = Pads::default();
        pads.read([Some(digital(CROSS | UP)); 2], None, &tables);
        for _ in 0..missed {
            pads.read([None; 2], None, &tables);
        }
        pads.read([Some(Pad::default()); 2], None, &tables);
        let [first, second] = &pads.ports;
        assert_eq!(first.digital.buffered, CROSS | UP);
        assert_eq!(first.analog.buffered, CROSS);
        assert_eq!(
            second.digital.buffered,
            if missed == 4 { CROSS | UP } else { 0 }
        );
        assert_eq!(second.analog.buffered, if missed == 4 { CROSS } else { 0 });
    }
}

#[test]
fn menu_repeat_counts_individual_keys_across_chord_changes() {
    let mut port = Port::default();
    let mut repeats = Vec::new();
    for tick in 0..=32 {
        port.update(digital(if tick < 3 { UP } else { UP | CIRCLE }));
        if port.menu_repeat != 0 || port.repeat != 0 {
            repeats.push((tick, port.repeat, port.menu_repeat));
        }
    }
    assert_eq!(
        repeats,
        vec![
            (0, UP, UP),
            (3, UP | CIRCLE, CIRCLE),
            (19, UP | CIRCLE, 0),
            (26, 0, UP),
            (29, 0, CIRCLE),
            (32, 0, UP)
        ]
    );
}

#[test]
fn toggle_lock_uses_remapped_edges_before_action_masks() {
    let controls = Controls {
        mapping: Mapping::new([5, 1, 2, 3, 4, 0, 6, 7]).unwrap(),
        toggle_lock: true,
    };
    let mut player = PlayerInput::default();
    let mut port = Port::default();
    port.update(digital(SQUARE));
    player.update(
        &port,
        controls,
        Restrictions {
            limit_actions: true,
            ..Restrictions::default()
        },
    );
    assert!(player.lock_on);
    assert_eq!(player.buttons, Buttons::default());
    port.update(Pad::default());
    player.update(&port, controls, Restrictions::default());
    assert_eq!(player.buttons.held, R2);
    assert_eq!(player.buttons.pressed, 0);
    port.update(digital(SQUARE));
    player.update(&port, controls, Restrictions::default());
    assert_eq!(player.buttons, Buttons::default());
    assert!(!player.lock_on);
}

#[test]
fn actuators_respect_port_order_and_the_save_option() {
    use crate::mission::{HitEvent, Mission};
    let mut m = Mission::new(0, 1);
    let [mut a, mut b] = [Port::default(), Port::default()];
    m.vibrate(Pulse::Hit, 0, 100, 30);
    m.hit_events.push(HitEvent::Rumble {
        port: 1,
        pulse: Pulse::Grip,
        small: -1,
        large: 0x1ff,
        frames: 300,
    });
    m.vibrate(Pulse::Alert, 1, 80, 12);
    m.actuate([&mut a, &mut b], false);
    a.update(Pad::default());
    b.update(Pad::default());
    assert_eq!([a.vibration.motors, b.vibration.motors], [[0, 0]; 2]);
    m.actuate([&mut a, &mut b], true);
    a.update(Pad::default());
    b.update(Pad::default());
    assert_eq!(
        [a.vibration.motors, b.vibration.motors],
        [[1, 80], [1, 255]]
    );
    assert_eq!(
        [a.vibration.pulse, b.vibration.pulse],
        [Pulse::Alert, Pulse::Grip]
    );
    assert_eq!(b.vibration.remaining, 300);
    m.hit_events.clear();
    m.vibrate(Pulse::Cutscene, 0, 0, 0);
    m.actuate([&mut a, &mut b], true);
    a.update(Pad::default());
    b.update(Pad::default());
    assert_eq!([a.vibration.motors, b.vibration.motors], [[0, 0], [1, 255]]);
}

#[test]
fn vibration_does_not_spend_a_frame_on_the_trigger_tick() {
    let mut port = Port::default();
    port.vibration.request(Pulse::Options, -1, 257, 1);
    port.update(Pad::default());
    assert_eq!(port.vibration.motors, [1, 1]);
    port.update(Pad::default());
    assert_eq!(port.vibration.motors, [0, 0]);
}

#[test]
fn charged_attack_starts_on_the_frame_after_release() {
    let tables = tenchu_assets::kurenai::input::InputTables {
        cheats: Default::default(),
        commands: Default::default(),
    };
    let mut history = CommandHistory::default();
    let mut tick = |held| {
        let input = PlayerInput {
            buttons: Buttons {
                held,
                ..Default::default()
            },
            ..Default::default()
        };
        history.recognize(&tables, &input, TAU, 0.0, 0.0, true)
    };
    for _ in 0..59 {
        assert_eq!(tick(SQUARE), 0);
    }
    assert_eq!(tick(0), 0);
    assert_eq!(tick(0), 0);
    for _ in 0..60 {
        assert_eq!(tick(SQUARE), 0);
    }
    assert_eq!(tick(0), 0);
    for _ in 0..6 {
        assert_eq!(tick(0), 0x80);
    }
    assert_eq!(tick(0), 0);
}

#[test]
fn circle_swaps_with_the_assigned_action_and_preserves_other_options() {
    use crate::practice::Actions;
    use tenchu_core::input::CircleAction;
    // Circle jumps, R1 attacks, Cross crouches and Square guards.
    let card = Mapping::new([1, 3, 2, 4, 0, 5, 6, 7]).unwrap();
    let mut layout = card;
    layout.practice(Actions {
        circle: CircleAction::Crouch,
        r1_guard: true,
        ..Default::default()
    });
    assert_eq!(layout.apply(CIRCLE | R1), R1 | CIRCLE);
    assert_eq!(layout.apply(CROSS | SQUARE), CROSS | SQUARE);
    assert_eq!(layout.apply(CIRCLE | SQUARE | UP), R1 | SQUARE | UP);
    let mut layout = card;
    layout.practice(Actions {
        circle: CircleAction::Guard,
        ..Default::default()
    });
    assert_eq!(layout.apply(CIRCLE | R1), CIRCLE | SQUARE);
    assert_eq!(layout.apply(SQUARE), CROSS);
    assert_eq!(card.apply(CIRCLE), CROSS);
}

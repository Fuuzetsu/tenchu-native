use super::*;
use crate::controls::{
    Command, Controls,
    bindings::{Bindings, PadInput, Target},
};
use tenchu_core::input;

fn pad() -> (Controls, Arc<Mutex<State>>) {
    let backend = Backend::default();
    let state = backend.state.clone();
    let mut ranges = Vec::new();
    for (i, axis) in AXES.into_iter().enumerate() {
        ranges.push(Range {
            axis,
            min: if i >= 8 { 0.0 } else { -1.0 },
            max: 1.0,
            flat: 0.08,
        });
    }
    let info = Info {
        name: "Android fixture pad".into(),
        vendor_id: 0x45e,
        product_id: 0x2fd,
        sources: GAMEPAD | JOYSTICK | DPAD,
        ranges,
    };
    state
        .lock()
        .unwrap()
        .device(7, &serde_json::to_string(&info).unwrap())
        .unwrap();
    state.lock().unwrap().focus(true);
    let mut controls = Controls {
        android: Some(backend),
        backend: super::super::backend::Kind::Android,
        ..Default::default()
    };
    controls.poll(true);
    (controls, state)
}

fn key(state: &Arc<Mutex<State>>, code: u32, pressed: bool) {
    assert!(
        state
            .lock()
            .unwrap()
            .key(7, GAMEPAD, code, u32::from(!pressed))
    );
}

fn motion(state: &Arc<Mutex<State>>, values: [f32; 12]) {
    assert!(state.lock().unwrap().motion(7, JOYSTICK, Some(values)));
}

#[cfg(target_os = "linux")]
impl Controls {
    pub(crate) fn android_test_pad() -> (Self, impl Fn(f32, f32)) {
        let (controls, state) = pad();
        (controls, move |hat_y, left_y| {
            let mut axes = [0.; 12];
            axes[7] = hat_y;
            axes[1] = left_y;
            motion(&state, axes);
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kurenai_rebinding_held_buttons_waits_for_release_on_both_ports() {
    let (mut controls, state) = pad();
    controls.xbox.get_or_insert_default().ps2 = true;
    let both = |code, pressed: bool| {
        let mut state = state.lock().unwrap();
        for id in [7, 8] {
            assert!(state.key(id, GAMEPAD, code, u32::from(!pressed)));
        }
    };
    let buttons = |controls: &mut Controls| controls.kurenai_pads().map(|p| p.unwrap().buttons);
    both(96, true);
    controls.poll(true);
    assert_eq!(buttons(&mut controls), [input::CROSS; 2]);
    controls.editor.open = true;
    controls
        .bindings
        .bind_controller(Target::Square, 0, PadInput::Button(Button::South));
    controls.save_bindings();
    controls.close_editor();
    assert_eq!(buttons(&mut controls), [0; 2]);

    // A different control changes while the newly assigned one is still held.
    both(97, true);
    controls.poll(true);
    assert_eq!(buttons(&mut controls), [input::CIRCLE; 2]);
    both(96, false);
    both(97, false);
    controls.poll(true);
    assert_eq!(buttons(&mut controls), [0; 2]);
    both(96, true);
    assert_eq!(controls.poll(true).menu_pressed, input::CROSS);
    assert_eq!(buttons(&mut controls), [input::SQUARE; 2]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kurenai_selected_controller_releases_held_inputs_before_play() {
    for (keyboard_first, primary, slot) in [
        (false, Some(7), 0),
        (true, Some(7), 1),
        (false, None, 0),
        (false, Some(8), 1),
    ] {
        let (mut controls, state) = pad();
        controls.xbox.get_or_insert_default().ps2 = true;
        controls.reserve_keyboard(keyboard_first);
        if primary != Some(7) {
            controls.select_device(Some(7));
            for action in [0, 1] {
                assert!(state.lock().unwrap().key(8, GAMEPAD, 99, action));
            }
        }
        let sample = |controls: &mut Controls| controls.kurenai_pads()[slot].unwrap();
        key(&state, 96, true);
        let mut axes = [0.; 12];
        axes[0] = 1.;
        motion(&state, axes);
        controls.poll(true);
        controls.select_device(primary);

        // Pad 7 is now either assigned explicitly or waiting for this
        // first new input to take the automatic primary or secondary slot.
        key(&state, 97, true);
        let update = controls.poll(true);
        let pressed = sample(&mut controls);
        assert_eq!((pressed.buttons, pressed.left), (input::CIRCLE, [127; 2]));
        assert_eq!(
            update.menu_pressed,
            if primary == Some(8) { 0 } else { input::CIRCLE }
        );

        key(&state, 96, false);
        key(&state, 97, false);
        motion(&state, [0.; 12]);
        controls.poll(true);
        assert_eq!(sample(&mut controls), Default::default());
        key(&state, 96, true);
        motion(&state, axes);
        controls.poll(true);
        let pressed = sample(&mut controls);
        assert_eq!((pressed.buttons, pressed.left), (input::CROSS, [255, 127]));
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kurenai_automatic_assignment_tracks_releases_before_a_pad_claims_a_slot() {
    let (mut controls, state) = pad();
    controls.xbox.get_or_insert_default().ps2 = true;
    controls.select_device(Some(7));
    key(&state, 96, true);
    let mut axes = [0.; 12];
    axes[0] = 1.;
    motion(&state, axes);
    controls.poll(true);
    controls.select_device(None);

    // Releasing Cross while the stick is still held cannot claim P1.
    key(&state, 96, false);
    controls.poll(true);
    assert_eq!(controls.pad.active, None);
    assert!(state.lock().unwrap().key(8, GAMEPAD, 99, 0));
    key(&state, 96, true);
    controls.poll(true);
    let [p1, p2] = controls.kurenai_pads().map(Option::unwrap);
    assert_eq!(p1.buttons, input::SQUARE);
    assert_eq!((p2.buttons, p2.left), (input::CROSS, [127; 2]));
}

#[test]
fn android_controller_buttons_preserve_short_taps_bindings_and_menu_positions() {
    let (mut controls, state) = pad();
    for (code, expected) in [
        (19, input::UP),
        (20, input::DOWN),
        (21, input::LEFT),
        (22, input::RIGHT),
        (96, input::CROSS),
        (97, input::CIRCLE),
        (99, input::SQUARE),
        (100, input::TRIANGLE),
        (102, input::L1),
        (103, input::R1),
        (104, input::L2),
        (105, input::R2),
        (108, input::START),
        (109, input::SELECT),
    ] {
        key(&state, code, true);
        key(&state, code, false);
        let update = controls.poll(true);
        assert_eq!(update.pressed, expected, "code {code}");
        assert_eq!(update.menu_pressed, expected, "menu code {code}");
        assert_eq!(controls.buttons(), expected);
        assert_eq!(controls.buttons(), 0);
    }
    // Android repeats do not become fresh presses.
    key(&state, 99, true);
    assert_eq!(controls.poll(true).pressed, input::SQUARE);
    controls.buttons();
    for _ in 0..3 {
        key(&state, 99, true);
        assert_eq!(controls.poll(true).pressed, 0);
    }
    key(&state, 99, false);
    controls.poll(true);
    controls
        .bindings
        .bind_controller(Target::Square, 0, PadInput::Button(Button::South));
    controls.bindings = Bindings::decode(&serde_json::to_vec(&controls.bindings).unwrap()).unwrap();
    key(&state, 96, true);
    let update = controls.poll(true);
    assert_eq!(update.pressed, input::SQUARE);
    assert_eq!(update.menu_pressed, input::CROSS);
    assert!(matches!(
        crate::controls::gamepad_command(update.menu_pressed, false, false, Default::default()),
        Some(Command::Menu(crate::campaign::Action::Confirm))
    ));
    assert_eq!(controls.buttons(), input::SQUARE);
    key(&state, 108, true);
    let update = controls.poll(true);
    assert!(matches!(
        crate::controls::gamepad_command(update.menu_pressed, true, false, Default::default()),
        Some(Command::Pause)
    ));
    let report = controls.diagnostic_settings();
    assert_eq!(report["controller_backend"], "Android");
    assert_eq!(report["controller_backend_available"], true);
    assert_eq!(
        report["controller_details"][0]["name"],
        "Android fixture pad"
    );
    assert_eq!(
        report["controller_details"][0]["vibration_supported"],
        false
    );
}

#[test]
fn android_controller_axes_hats_and_trigger_aliases_share_existing_controls() {
    let (mut controls, state) = pad();
    let mut axes = [0.0; 12];
    axes[0] = 0.07;
    axes[1] = -0.75;
    axes[2] = -0.5;
    axes[3] = 0.25;
    axes[6] = 1.0;
    axes[8] = 0.8;
    axes[10] = 0.8;
    motion(&state, axes);
    let update = controls.poll(true);
    assert_eq!(update.pressed, input::UP | input::RIGHT | input::L2);
    assert_eq!(
        controls.sticks(),
        [glam::vec2(0.0, 0.75), glam::vec2(-0.5, -0.25)]
    );
    assert_eq!(controls.buttons(), input::UP | input::RIGHT | input::L2);
    // Axis and key reports for one physical trigger/hat must not release or
    // retrigger each other until both representations are neutral.
    key(&state, 104, true);
    key(&state, 22, true);
    assert_eq!(controls.poll(true).pressed, 0);
    axes[8] = 0.0;
    axes[10] = 0.0;
    axes[6] = 0.0;
    motion(&state, axes);
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), input::UP | input::RIGHT | input::L2);
    key(&state, 104, false);
    key(&state, 22, false);
    controls.poll(true);
    assert_eq!(controls.buttons(), input::UP);
    assert!(state.lock().unwrap().motion(7, JOYSTICK, None));
    controls.poll(true);
    assert_eq!(controls.buttons(), 0);
    assert_eq!(controls.sticks(), [glam::Vec2::ZERO; 2]);
    // New presses can use the BRAKE/GAS aliases without L/RTRIGGER.
    axes = [0.0; 12];
    axes[11] = 0.8;
    motion(&state, axes);
    assert_eq!(controls.poll(true).pressed, input::R2);
    controls.buttons();
    axes[11] = 0.45;
    motion(&state, axes);
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), input::R2);
    axes[11] = 0.4;
    motion(&state, axes);
    controls.poll(true);
    assert_eq!(controls.buttons(), 0);
}

#[test]
fn android_uses_complete_right_stick_pair_before_a_partial_one() {
    for (missing, expected) in [
        (&[][..], [0.5, 0.25]),
        (&[14], [-0.75, -1.]),
        (&[11], [-0.75, -1.]),
        (&[14, 13], [0.5, 0.]),
        (&[11, 14, 13], [-0.75, 0.]),
    ] {
        let (mut controls, state) = pad();
        state
            .lock()
            .unwrap()
            .devices
            .get_mut(&7)
            .unwrap()
            .info
            .ranges
            .retain(|r| !missing.contains(&r.axis));
        let mut axes = [0.; 12];
        axes[0] = 1.;
        axes[2..6].copy_from_slice(&[0.5, -0.25, -0.75, 1.]);
        motion(&state, axes);
        controls.poll(true);
        assert_eq!(
            controls.sticks()[1].to_array(),
            expected,
            "missing {missing:?}"
        );
    }
}

#[test]
fn android_unpaired_unsigned_z_does_not_block_focus_recovery() {
    let (mut controls, state) = pad();
    {
        let mut state = state.lock().unwrap();
        let ranges = &mut state.devices.get_mut(&7).unwrap().info.ranges;
        ranges.retain(|r| r.axis != 14);
        ranges.iter_mut().find(|r| r.axis == 11).unwrap().min = 0.;
    }
    motion(&state, [0.; 12]);
    controls.poll(true);
    state.lock().unwrap().focus(false);
    controls.poll(false);
    state.lock().unwrap().focus(true);
    key(&state, 108, true);
    assert_eq!(controls.poll(true).pressed, input::START);
    assert_eq!(controls.sticks()[1], glam::Vec2::ZERO);
}

#[test]
fn android_controller_respects_motion_ranges_and_rejects_other_sources() {
    let (mut controls, state) = pad();
    {
        let mut state = state.lock().unwrap();
        let info = &mut state.devices.get_mut(&7).unwrap().info;
        info.ranges.retain(|r| ![11, 14].contains(&r.axis));
        for range in &mut info.ranges {
            if range.axis == 0 {
                range.min = -128.0;
                range.max = 128.0;
                range.flat = 10.0;
            }
            if range.axis == 17 {
                range.min = -1.0;
            }
        }
        assert!(!state.key(4, 0x101, 96, 0), "keyboard is not a gamepad");
        assert!(
            !state.key(4, DPAD, 19, 0),
            "unregistered remote D-pad is not a gamepad"
        );
        assert!(
            !state.key(7, GAMEPAD, 4, 0),
            "Android Back retains its normal route"
        );
        assert!(
            !state.motion(7, 0x1002, Some([1.0; 12])),
            "touch is not joystick motion"
        );
        assert!(
            !state.motion(7, 0x2002, Some([1.0; 12])),
            "mouse is not joystick motion"
        );
    }
    let mut axes = [0.0; 12];
    axes[0] = 64.0;
    axes[4] = -1.0;
    axes[5] = -0.7;
    axes[8] = -1.0;
    motion(&state, axes);
    controls.poll(true);
    assert_eq!(
        controls.sticks(),
        [glam::vec2(0.5, 0.0), glam::vec2(-1.0, 0.7)]
    );
    assert!(
        !controls
            .current_reading(&controls.devices())
            .unwrap()
            .pressed(Button::LeftTrigger2)
    );
    axes[0] = 9.0;
    axes[1] = f32::NAN;
    axes[4] = f32::INFINITY;
    axes[8] = 1.0;
    motion(&state, axes);
    assert_eq!(controls.poll(true).pressed, input::L2);
    assert_eq!(controls.sticks()[0], glam::Vec2::ZERO);
    assert_eq!(controls.sticks()[1].x, 0.0);
    // Late enumeration enriches the existing native-event device.
    let mut state = state.lock().unwrap();
    assert!(state.key(9, GAMEPAD, 96, 0));
    assert!(state.devices[&9].reading.pressed(Button::South));
    let mut info = state.devices[&7].info.clone();
    info.name = "Late metadata".into();
    state
        .device(9, &serde_json::to_string(&info).unwrap())
        .unwrap();
    assert!(state.devices[&9].reading.pressed(Button::South));
    assert_eq!(state.devices[&9].info.name, "Late metadata");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kurenai_android_focus_rearms_with_centered_sticks_and_no_buttons() {
    for ps2 in [false, true] {
        let (mut controls, state) = pad();
        controls.xbox.get_or_insert_default().ps2 = ps2;
        state.lock().unwrap().ps2 = ps2;
        let mut axes = [0.; 12];
        axes[0] = 0.10;
        axes[3] = -0.10;
        motion(&state, axes);
        key(&state, 108, true);
        key(&state, 108, false);
        controls.poll(true);
        if ps2 {
            controls.kurenai_pads();
        }
        state.lock().unwrap().focus(false);
        controls.poll(false);
        state.lock().unwrap().focus(true);
        controls.poll(true);

        key(&state, 108, true);
        if !ps2 {
            // Shared Android input keeps its tighter release threshold.
            assert_eq!(controls.poll(true).pressed, 0);
            key(&state, 108, false);
            motion(&state, [0.; 12]);
            controls.poll(true);
            key(&state, 108, true);
            assert_eq!(controls.poll(true).pressed, input::START);
            continue;
        }
        assert_eq!(controls.poll(true).pressed, input::START);
        assert_eq!(controls.kurenai_pads()[0].unwrap().buttons, input::START);
        axes[0] = 1.;
        axes[3] = -1.;
        motion(&state, axes);
        controls.poll(true);
        let p = controls.kurenai_pads()[0].unwrap();
        assert_eq!((p.left, p.right), ([255, 127], [127, 0]));
    }
}

#[test]
fn android_controller_focus_disconnect_reconnect_and_touch_do_not_stick() {
    let (mut controls, state) = pad();
    key(&state, 99, true);
    motion(
        &state,
        [-0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    // Focus changed on the Java thread before this queued press was polled.
    state.lock().unwrap().focus(false);
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), 0);
    assert_eq!(controls.sticks(), [glam::Vec2::ZERO; 2]);
    key(&state, 96, true);
    state.lock().unwrap().focus(true);
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), 0);
    motion(
        &state,
        [-0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    controls.poll(true);
    assert_eq!(controls.sticks(), [glam::Vec2::ZERO; 2]);
    key(&state, 99, false);
    key(&state, 96, false);
    motion(&state, [0.0; 12]);
    controls.poll(true);
    key(&state, 99, true);
    assert_eq!(controls.poll(true).pressed, input::SQUARE);
    controls.buttons();
    controls.touch(crate::touch::Sample {
        buttons: input::CROSS.into(),
        sticks: [glam::Vec2::Y, glam::Vec2::ZERO],
    });
    assert_eq!(controls.buttons(), input::SQUARE | input::CROSS | input::UP);
    state.lock().unwrap().device(7, "").unwrap();
    let update = controls.poll(true);
    assert!(update.disconnected);
    assert_eq!(controls.buttons(), input::CROSS | input::UP);
    controls.touch(Default::default());
    controls.poll(true);
    assert_eq!(controls.buttons(), 0);
    key(&state, 96, true); // Reconnection is a fresh device, selected by deliberate input.
    assert_eq!(controls.poll(true).pressed, input::CROSS);
    assert_eq!(controls.buttons(), input::CROSS);
    key(&state, 96, false);
    controls.poll(true);
    assert_eq!(controls.buttons(), 0);
    // A second controller cannot take over an active controller.
    assert!(state.lock().unwrap().key(8, GAMEPAD, 99, 0));
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), 0);
}

#[test]
fn android_controller_editor_and_optional_bindings_suppress_gameplay() {
    let (mut controls, state) = pad();
    controls.editor.open = true;
    key(&state, 99, true);
    assert_eq!(controls.poll(true).pressed, 0);
    assert_eq!(controls.buttons(), 0);
    controls.editor.open = false;
    assert_eq!(controls.buttons(), 0);
    key(&state, 99, false);
    controls.poll(true);
    controls
        .bindings
        .bind_controller(Target::NextStyle, 0, PadInput::Button(Button::RightThumb));
    key(&state, 107, true);
    controls.poll(true);
    assert!(controls.take_style_switch());
    assert!(!controls.take_style_switch());
    assert_eq!(controls.buttons(), 0);
    // Unbound optional actions remain optional on a standard controller.
    assert!(
        controls.bindings.0[&Target::Sheathe]
            .controller
            .iter()
            .all(Option::is_none)
    );
    assert!(
        controls.bindings.0[&Target::Bandage]
            .controller
            .iter()
            .all(Option::is_none)
    );
}

#[test]
fn android_controller_focus_requires_neutral_before_selecting_an_inactive_pad() {
    let (mut controls, state) = pad();
    state.lock().unwrap().focus(false);
    key(&state, 99, true);
    controls.touch(crate::touch::Sample {
        buttons: input::CROSS.into(),
        ..Default::default()
    });
    assert_eq!(controls.poll(false).pressed, 0);
    controls.touch(Default::default());
    assert_eq!(controls.pad.active, None);
    state.lock().unwrap().focus(true);
    controls.poll(true);
    motion(
        &state,
        [0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    controls.touch(crate::touch::Sample {
        buttons: input::CROSS.into(),
        ..Default::default()
    });
    let update = controls.poll(true);
    assert_eq!(update.pressed, input::CROSS);
    assert_eq!(controls.buttons(), input::CROSS);
    assert_eq!(controls.pad.active, None);
    key(&state, 99, false);
    motion(&state, [0.0; 12]);
    controls.touch(Default::default());
    controls.poll(true);
    key(&state, 99, true);
    assert_eq!(controls.poll(true).pressed, input::SQUARE);
    assert_eq!(controls.pad.active, Some(7));
    assert_eq!(controls.buttons(), input::SQUARE);
    // A second pad held across focus cannot suppress fresh input on the active pad.
    state.lock().unwrap().focus(false);
    assert!(state.lock().unwrap().key(8, GAMEPAD, 96, 0));
    controls.poll(false);
    state.lock().unwrap().focus(true);
    key(&state, 99, false);
    controls.poll(true);
    key(&state, 99, true);
    assert!(state.lock().unwrap().motion(8, JOYSTICK, Some([0.8; 12])));
    assert_eq!(controls.poll(true).pressed, input::SQUARE);
    assert_eq!(controls.buttons(), input::SQUARE);
    assert!(state.lock().unwrap().key(8, GAMEPAD, 96, 1));
    assert!(state.lock().unwrap().motion(8, JOYSTICK, None));
    controls.poll(true);
    // Explicit selection suppresses already-held inputs as on other backends.
    assert!(state.lock().unwrap().key(8, GAMEPAD, 96, 0));
    controls.poll(true);
    controls.select_device(Some(8));
    assert_eq!(controls.buttons(), 0);
    assert!(state.lock().unwrap().key(8, GAMEPAD, 96, 1));
    controls.poll(true);
    assert!(state.lock().unwrap().key(8, GAMEPAD, 96, 0));
    assert_eq!(controls.poll(true).pressed, input::CROSS);
    assert_eq!(controls.buttons(), input::CROSS);
    // InputManager's changed callback is a remove/add pair; holds are released.
    state.lock().unwrap().device(8, "").unwrap();
    let data = serde_json::to_string(&state.lock().unwrap().devices[&7].info).unwrap();
    state.lock().unwrap().device(8, &data).unwrap();
    assert!(controls.poll(true).disconnected);
    assert_eq!(controls.buttons(), 0);
    assert_eq!(controls.selected_device, Some(8));
}

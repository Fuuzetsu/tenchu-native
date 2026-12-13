use super::*;
use crate::settings::{menu::Menu, styles};
use tenchu_core::ids::*;

fn fixture() -> Editor {
    Editor {
        sources: vec![
            Source {
                id: "disc:0".into(),
                label: "T1 · Rikimaru".into(),
                actions: T2_ACTIONS.iter().map(|pair| pair.0).collect(),
            },
            Source {
                id: "tenchu2-jp:rikimaru".into(),
                label: "T2 · Rikimaru · Tenchu 2 (Japan)".into(),
                actions: [
                    MOT_ENGAGE_STANCE,
                    MOT_ATTACK,
                    MOT_ATTACK_SLASH2,
                    MOT_ATTACK_SLASH3,
                    MOT_ATTACK_LEFT1,
                    MOT_ATTACK_LEFT2_RIGHT,
                ]
                .into(),
            },
        ],
        draft: Preset {
            name: " Mixed ".into(),
            base: "disc:0".into(),
            ..Default::default()
        },
        search: String::new(),
        deleting: false,
    }
}

#[test]
fn mixed_style_select_edit_duplicate_restore_and_delete() {
    let mut editor = fixture();
    editor.assign(MAIN, Some(0));
    for group in [&[MOT_ENGAGE_STANCE][..], MAIN, LEFT_RIGHT] {
        editor.assign(group, Some(1));
    }
    editor.assign(RIGHT_LEFT, Some(0));
    assert_eq!(editor.selected(MAIN), editor.sources[1].label);
    assert!(!editor.draft.moves.contains_key(&MOT_ATTACK_SLASH4));
    editor.assign(&[MOT_ATTACK_SLASH2], Some(0));
    assert_eq!(editor.selected(MAIN), "Custom hits");
    let mut settings: Settings = serde_json::from_str("{}").unwrap();
    Preference::SaveStyle(editor.draft).apply(&mut settings);
    let id = settings.moveset_model.clone();
    assert_eq!(settings.moveset_id(), Some("disc:0"));
    let mut choices = vec![
        (String::new(), "Selected player body".into()),
        ("disc:0".into(), "Rikimaru".into()),
    ];
    settings.include_mixes(&mut choices);
    assert_eq!(choices[1].1, "Mix · Mixed");
    styles::change(&mut settings, 1, &choices, 2);
    assert_eq!(settings.combat_styles[1].as_ref(), Some(&id));
    let mut style = settings.mixed_styles[0].clone();
    style.name = "Revised".into();
    Preference::SaveStyle(style.clone()).apply(&mut settings);
    style.id.clear();
    Preference::SaveStyle(style.clone()).apply(&mut settings);
    assert_eq!(settings.mixed_styles.len(), 1);
    style.name = "Copy".into();
    Preference::SaveStyle(style).apply(&mut settings);
    let copy = settings.moveset_model.clone();
    assert_ne!(id, copy);
    Preference::MovesetModel(id.clone()).apply(&mut settings);
    let serialized = serde_json::to_vec(&settings).unwrap();
    let restored: Settings = serde_json::from_slice(&serialized).unwrap();
    let mut settings = Settings::default();
    settings.restore_playback_preferences(&restored);
    settings.set_visual_preset(3);
    assert_eq!(
        settings.move_overrides()[&MOT_ATTACK_LEFT2_RIGHT],
        "tenchu2-jp:rikimaru"
    );
    assert_eq!(settings.move_overrides()[&MOT_ATTACK_SLASH2], "disc:0");
    assert_eq!(settings.preset(&id).unwrap().name, "Revised");
    Preference::DeleteStyle(copy).apply(&mut settings);
    assert_eq!(settings.style_id(), Some(id.as_str()));
    Preference::DeleteStyle(id).apply(&mut settings);
    assert_eq!(settings.combat_styles[1], None);
    assert!(settings.moveset_id().is_none() && settings.mixed_styles.is_empty());
    settings.include_mixes(&mut choices);
    assert_eq!(choices.len(), 2);
}

#[test]
fn editor_exposes_shared_actions_and_keeps_rows_in_bounds() {
    let groups = COMBAT
        .iter()
        .flat_map(|(_, a)| a.iter().copied())
        .chain(
            [HITS, MOVEMENT, CROUCH, JUMPS]
                .into_iter()
                .flatten()
                .map(|&(a, _)| a),
        )
        .collect::<BTreeSet<_>>();
    assert_eq!(groups, T2_ACTIONS.iter().map(|p| p.0).collect());
    for (w, h) in [(1280., 900.), (360., 740.), (740., 360.)] {
        let ctx = egui::Context::default();
        let mut editor = fixture();
        editor.assign(MAIN, Some(1));
        let settings = Settings::default();
        let mut output = Default::default();
        for frame in 0..5 {
            output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(w, h),
                    )),
                    time: Some(f64::from(frame) / 10.),
                    ..Default::default()
                },
                |ctx| {
                    let mut edits = vec![];
                    assert!(!editor.show(ctx, &settings, &mut edits));
                    assert!(edits.is_empty());
                },
            );
        }
        let visible = |label: &str| {
            output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape
                        && t.galley.job.text == label
                    {
                        let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                        assert!(
                            rect.min.x >= 0.
                                && rect.max.x <= w
                                && rect.min.y >= 0.
                                && rect.max.y <= h,
                            "{label} {w}x{h} {rect:?}"
                        );
                        Some(rect)
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| panic!("missing {label} at {w}x{h}"))
        };
        let mut previous = visible("Save & use");
        for label in ["Base style", "Fighting stance", "Main combo"] {
            let rect = visible(label);
            assert!(
                rect.min.y > previous.max.y,
                "{w} {label} {rect:?} after {previous:?}"
            );
            previous = rect;
        }
        if h > 800. {
            for &(label, _) in COMBAT {
                visible(label);
            }
            visible("Individual hits and branches");
        }
        let pos = visible("Save & use").center();
        let mut edits = Vec::new();
        for pressed in [true, false] {
            let _ = ctx.run(
                egui::RawInput {
                    events: vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ctx| {
                    editor.show(ctx, &settings, &mut edits);
                },
            );
        }
        assert!(
            matches!(edits.as_slice(),[Edit::Preference(Preference::SaveStyle(p))] if p.moves[&MOT_ATTACK]=="tenchu2-jp:rikimaru")
        );
    }
    let mut menu = Menu {
        open: true,
        mix_editor: Some(fixture()),
        ..Default::default()
    };
    menu.action(crate::campaign::Action::Back, 0);
    assert!(menu.open && menu.mix_editor.is_none());
}

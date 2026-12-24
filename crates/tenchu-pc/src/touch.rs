mod skin;

use egui::{Color32, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use tenchu_core::input;
use winit::event::TouchPhase;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Visibility {
    #[default]
    Auto,
    Always,
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Style {
    #[default]
    Classic,
    Xbox,
    PlayStation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub visibility: Visibility,
    pub style: Style,
    pub size: u16,
    pub opacity: u16,
    pub left_handed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            visibility: Visibility::Auto,
            style: Style::Classic,
            size: 100,
            opacity: 55,
            left_handed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Settings,
    Pause,
    Back,
    Recenter,
    QuickMenu,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    Menus,
    Gameplay,
    Paused,
    FreeCamera,
}

#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub buttons: u32,
    pub sticks: [glam::Vec2; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Stick(usize),
    Button(u32),
    Action(Action),
}

struct Control {
    target: Target,
    center: Pos2,
    radius: f32,
    label: &'static str,
}

struct Finger {
    id: u64,
    target: Target,
    position: Pos2,
}

#[derive(Default)]
pub struct Overlay {
    xbox: bool,
    pub bandage: bool,
    detected: bool,
    controls: Vec<Control>,
    fingers: Vec<Finger>,
}

impl Overlay {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn xbox() -> Self {
        Self {
            xbox: true,
            ..Self::default()
        }
    }
    pub fn clear(&mut self) {
        self.fingers.clear();
    }

    pub fn visible(&self, settings: Settings) -> bool {
        settings.visibility == Visibility::Always
            || settings.visibility == Visibility::Auto
                && (self.detected || cfg!(target_os = "android"))
    }

    pub fn layout(
        &mut self,
        rect: Rect,
        settings: Settings,
        mode: Mode,
        tools: bool,
        camera: bool,
    ) {
        self.controls.clear();
        if !(self.visible(settings) || self.detected || cfg!(target_os = "android")) {
            return;
        }
        let scale = (f32::from(settings.size.clamp(70, 140)) / 100.0)
            .min(rect.width() / 650.0)
            .min(rect.height() / 310.0)
            .max(0.5);
        let radius = 25.0 * scale;
        let y = rect.top() + radius + 6.0;
        for (offset, action, label) in [
            (0.0, Action::Settings, "Settings"),
            (65.0, Action::Pause, "Pause"),
            (
                130.0,
                Action::Back,
                if self.xbox { "Cancel" } else { "Back" },
            ),
        ] {
            let x = radius + 8.0 + offset * scale;
            self.controls.push(Control {
                target: Target::Action(action),
                center: Pos2::new(
                    if self.xbox && settings.left_handed {
                        rect.left() + x
                    } else {
                        rect.right() - x
                    },
                    y,
                ),
                radius,
                label,
            });
        }
        if tools || !self.visible(settings) {
            return;
        }
        let playing = matches!(mode, Mode::Gameplay | Mode::FreeCamera);
        let free = mode == Mode::FreeCamera;
        let mut add = |x: f32, y: f32, r: f32, target, label| {
            let x = if settings.left_handed {
                rect.width() - x
            } else {
                x
            };
            self.controls.push(Control {
                target,
                center: rect.min + Vec2::new(x, y),
                radius: r,
                label,
            });
        };
        let bottom = rect.height();
        let w = rect.width();
        if self.xbox && matches!(mode, Mode::Title | Mode::Menus) {
            add(
                w * 0.5,
                42. * scale,
                radius,
                Target::Action(Action::QuickMenu),
                "Quick",
            );
            if mode == Mode::Title {
                add(
                    52. * scale,
                    bottom - 52. * scale,
                    36. * scale,
                    Target::Button(u32::from(input::START)),
                    "Start",
                );
                return;
            }
        }
        add(
            95.0 * scale,
            bottom - 100.0 * scale,
            65.0 * scale,
            Target::Stick(0),
            "Move",
        );
        for (x, y, button, label) in [
            (
                w - 150.0 * scale,
                bottom - 110.0 * scale,
                input::SQUARE,
                "Attack",
            ),
            (
                w - 42.0 * scale,
                bottom - 110.0 * scale,
                input::CIRCLE,
                "Crouch",
            ),
            (
                w - 96.0 * scale,
                bottom - 56.0 * scale,
                input::CROSS,
                "Jump",
            ),
            (
                w - 96.0 * scale,
                bottom - 164.0 * scale,
                input::TRIANGLE,
                "Item",
            ),
        ] {
            if free && button == input::TRIANGLE {
                continue;
            }
            let (button, label) = if free {
                match button {
                    input::SQUARE => (input::L1, "Descend"),
                    input::CIRCLE => (button, "Boost"),
                    _ => (button, "Rise"),
                }
            } else {
                (button, label)
            };
            add(
                x,
                y,
                radius,
                Target::Button(u32::from(button)),
                if self.xbox && !free {
                    match button {
                        input::CROSS => "A",
                        input::CIRCLE => "B",
                        input::SQUARE => "X",
                        _ => "Y",
                    }
                } else if playing {
                    label
                } else {
                    match button {
                        input::CROSS => "×",
                        input::CIRCLE => "○",
                        input::SQUARE => "□",
                        _ => "△",
                    }
                },
            );
        }
        if self.xbox && !free {
            for (x, button, label) in [
                (32., input::L1, "White"),
                (92., input::R1, "Black"),
                (152., input::L2, "LT"),
                (212., input::R2, "RT"),
            ] {
                add(
                    x * scale,
                    42. * scale,
                    radius,
                    Target::Button(u32::from(button)),
                    label,
                );
            }
            for (x, y, button, label) in [
                (210. * scale, bottom - 36. * scale, input::START, "Start"),
                (270. * scale, bottom - 36. * scale, input::SELECT, "Back"),
                (
                    210. * scale,
                    bottom - 100. * scale,
                    crate::controls::WALK,
                    "LS",
                ),
                (
                    w - 260. * scale,
                    bottom - 177. * scale,
                    crate::controls::SHEATHE,
                    "RS",
                ),
            ] {
                add(x, y, radius, Target::Button(u32::from(button)), label);
            }
            let horizontal = if settings.left_handed { -1. } else { 1. };
            for (dx, dy, button, label) in [
                (0., -33., input::UP, "↑"),
                (0., 33., input::DOWN, "↓"),
                (-33., 0., input::LEFT, "←"),
                (33., 0., input::RIGHT, "→"),
            ] {
                add(
                    (288. + dx * horizontal) * scale,
                    bottom - (165. - dy) * scale,
                    21. * scale,
                    Target::Button(u32::from(button)),
                    label,
                );
            }
            if self.bandage && playing {
                add(
                    272. * scale,
                    42. * scale,
                    radius,
                    Target::Button(crate::controls::BANDAGE),
                    "Aid",
                );
            }
            add(
                w - 260. * scale,
                bottom - 90. * scale,
                52. * scale,
                Target::Stick(1),
                "Camera",
            );
        } else if playing {
            if !free {
                for (x, button, label) in [
                    (32.0, input::L1, "Look"),
                    (92.0, input::R1, "R1"),
                    (152.0, input::L2, "Item −"),
                    (212.0, input::R2, "Item +"),
                ] {
                    add(
                        x * scale,
                        42.0 * scale,
                        radius,
                        Target::Button(u32::from(button)),
                        label,
                    );
                }
                add(
                    210.0 * scale,
                    bottom - 36.0 * scale,
                    radius,
                    Target::Button(u32::from(input::SELECT)),
                    "Map",
                );
            }
            if camera || free {
                add(
                    w - 260.0 * scale,
                    bottom - 90.0 * scale,
                    52.0 * scale,
                    Target::Stick(1),
                    "Camera",
                );
                add(
                    w - 260.0 * scale,
                    bottom - 177.0 * scale,
                    radius,
                    Target::Action(Action::Recenter),
                    "Center",
                );
            }
        } else {
            add(
                210.0 * scale,
                bottom - 36.0 * scale,
                radius,
                Target::Button(u32::from(input::START)),
                "Start",
            );
            if mode == Mode::Menus {
                add(
                    w * 0.5,
                    42.0 * scale,
                    radius,
                    Target::Action(Action::QuickMenu),
                    "Quick",
                );
            }
        }
        self.fingers
            .retain(|f| self.controls.iter().any(|c| c.target == f.target));
    }

    /// A finger owns its original control until release, even when another finger enters it.
    pub fn event(&mut self, id: u64, phase: TouchPhase, position: Pos2) -> (bool, Option<Action>) {
        self.detected = true;
        match phase {
            TouchPhase::Started => {
                let Some(control) = self
                    .controls
                    .iter()
                    .find(|c| c.center.distance(position) <= c.radius)
                else {
                    return (false, None);
                };
                if matches!(control.target, Target::Stick(_))
                    && self.fingers.iter().any(|f| f.target == control.target)
                {
                    return (true, None);
                }
                self.fingers.push(Finger {
                    id,
                    target: control.target,
                    position,
                });
                (true, None)
            }
            TouchPhase::Moved => {
                let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else {
                    return (false, None);
                };
                finger.position = position;
                (true, None)
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let Some(index) = self.fingers.iter().position(|f| f.id == id) else {
                    return (false, None);
                };
                let finger = self.fingers.remove(index);
                let action = (phase == TouchPhase::Ended)
                    .then(|| {
                        self.controls.iter().find(|c| {
                            c.target == finger.target && c.center.distance(position) <= c.radius
                        })
                    })
                    .flatten()
                    .and_then(|c| match c.target {
                        Target::Action(action) => Some(action),
                        _ => None,
                    });
                (true, action)
            }
        }
    }

    pub fn sample(&self) -> Sample {
        let mut sample = Sample::default();
        for finger in &self.fingers {
            let Some(control) = self.controls.iter().find(|c| c.target == finger.target) else {
                continue;
            };
            match finger.target {
                Target::Stick(index) => {
                    let delta = (finger.position - control.center) / control.radius;
                    sample.sticks[index] = glam::Vec2::new(delta.x, -delta.y).clamp_length_max(1.0);
                }
                Target::Button(button)
                    if control.center.distance(finger.position) <= control.radius * 1.5 =>
                {
                    sample.buttons |= button
                }
                _ => {}
            }
        }
        sample
    }

    pub fn paint(&self, ctx: &egui::Context, settings: Settings) {
        if self.controls.is_empty() {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("touch-controller"),
        ));
        let alpha = (u32::from(settings.opacity.clamp(15, 90)) * 255 / 100) as u8;
        for control in &self.controls {
            let finger = self.fingers.iter().find(|f| f.target == control.target);
            if settings.style != Style::Classic {
                skin::paint(
                    &painter,
                    control,
                    settings.style,
                    self.xbox,
                    alpha,
                    finger.map(|f| f.position),
                );
                continue;
            }
            let active = finger.is_some();
            painter.circle_filled(
                control.center,
                control.radius,
                Color32::from_black_alpha(if active { alpha } else { alpha / 2 }),
            );
            painter.circle_stroke(
                control.center,
                control.radius,
                egui::Stroke::new(1.5_f32, Color32::from_white_alpha(alpha)),
            );
            painter.text(
                control.center,
                egui::Align2::CENTER_CENTER,
                control.label,
                egui::FontId::proportional((control.radius * 0.44).clamp(10.0, 15.0)),
                Color32::from_white_alpha(alpha.max(180)),
            );
            if let Target::Stick(_) = control.target
                && let Some(finger) = finger
            {
                let delta = finger.position - control.center;
                let delta = delta.normalized() * delta.length().min(control.radius);
                painter.circle_filled(
                    control.center + delta,
                    control.radius * 0.32,
                    Color32::from_white_alpha(alpha),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_styles_preserve_held_inputs_and_legacy_settings() {
        let mut settings: Settings =
            serde_json::from_str(r#"{"visibility":"Always","opacity":42,"left_handed":true}"#)
                .unwrap();
        assert_eq!(settings.style, Style::Classic);
        let mut overlay = Overlay::default();
        let bounds = Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 400.));
        overlay.layout(bounds, settings, Mode::Gameplay, false, true);
        let attack = overlay
            .controls
            .iter()
            .find(|c| c.target == Target::Button(input::SQUARE.into()))
            .unwrap()
            .center;
        overlay.event(0, TouchPhase::Started, attack);
        for style in [Style::Xbox, Style::PlayStation, Style::Classic] {
            settings.style = style;
            let saved = serde_json::to_vec(&settings).unwrap();
            let restored: Settings = serde_json::from_slice(&saved).unwrap();
            assert_eq!(restored, settings);
            overlay.layout(bounds, restored, Mode::Gameplay, false, true);
            assert_eq!(overlay.sample().buttons, u32::from(input::SQUARE));
        }
        overlay.event(0, TouchPhase::Ended, attack);
        assert_eq!(overlay.sample().buttons, 0);
    }

    #[test]
    fn multitouch_holds_movement_and_attack_independently_and_cancellation_releases() {
        let mut overlay = Overlay::default();
        overlay.layout(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 400.0)),
            Settings {
                visibility: Visibility::Always,
                ..Default::default()
            },
            Mode::Gameplay,
            false,
            true,
        );
        let move_at = overlay
            .controls
            .iter()
            .find(|c| c.target == Target::Stick(0))
            .unwrap()
            .center
            + Vec2::new(25.0, -50.0);
        let attack_at = overlay
            .controls
            .iter()
            .find(|c| c.target == Target::Button(input::SQUARE.into()))
            .unwrap()
            .center;
        overlay.event(1, TouchPhase::Started, move_at);
        overlay.event(2, TouchPhase::Started, attack_at);
        let sample = overlay.sample();
        assert!(sample.sticks[0].x > 0.2 && sample.sticks[0].y > 0.5);
        assert_eq!(sample.buttons, u32::from(input::SQUARE));
        overlay.event(2, TouchPhase::Cancelled, attack_at);
        assert_eq!(overlay.sample().buttons, 0);
        assert_eq!(overlay.sample().sticks[0], sample.sticks[0]);
        overlay.clear();
        assert_eq!(overlay.sample().sticks, [glam::Vec2::ZERO; 2]);
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn xbox_title_leaves_the_game_switcher_clear_on_both_sides() {
        let mut overlay = Overlay::xbox();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(650., 310.));
        let switcher = Rect::from_center_size(Pos2::new(325., 285.), Vec2::new(260., 50.));
        for left_handed in [false, true] {
            let settings = Settings {
                left_handed,
                visibility: Visibility::Always,
                ..Default::default()
            };
            overlay.layout(screen, settings, Mode::Title, false, true);
            for c in &overlay.controls {
                assert!(switcher.distance_to_pos(c.center) > c.radius);
            }
            let touch = Pos2::new(if left_handed { 598. } else { 52. }, 258.);
            overlay.event(1, TouchPhase::Started, touch);
            assert_eq!(overlay.sample().buttons, u32::from(input::START));
            overlay.event(1, TouchPhase::Ended, touch);
            assert_eq!(overlay.sample().buttons, 0);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn xbox_layout_keeps_sticks_triggers_and_directions_independent() {
        let mut overlay = Overlay::xbox();
        overlay.bandage = true;
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(650., 310.));
        for left_handed in [false, true] {
            let settings = Settings {
                left_handed,
                visibility: Visibility::Always,
                ..Default::default()
            };
            for mode in [Mode::Menus, Mode::Gameplay] {
                overlay.layout(rect, settings, mode, false, true);
                for (i, c) in overlay.controls.iter().enumerate() {
                    assert!(rect.contains(c.center));
                    for other in &overlay.controls[..i] {
                        assert!(
                            c.center.distance(other.center) >= c.radius + other.radius,
                            "{} overlaps {}",
                            c.label,
                            other.label
                        );
                    }
                }
            }
            let at = |name| {
                overlay
                    .controls
                    .iter()
                    .find(|c| c.label == name)
                    .unwrap()
                    .center
            };
            let points = [
                at("Move") + Vec2::new(0., -32.5),
                at("RT"),
                at("←"),
                at("Camera") + Vec2::new(-13., 0.),
            ];
            for (id, p) in points.into_iter().enumerate() {
                assert!(overlay.event(id as u64, TouchPhase::Started, p).0);
            }
            let sample = overlay.sample();
            assert_eq!(sample.buttons, u32::from(input::R2 | input::LEFT));
            assert_eq!(
                sample.sticks,
                [glam::Vec2::new(0., 0.5), glam::Vec2::new(-0.25, 0.)]
            );
            overlay.clear();
        }
    }

    #[test]
    fn cancelled_settings_gesture_does_not_open_the_menu() {
        let mut overlay = Overlay::default();
        overlay.layout(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 400.0)),
            Settings {
                visibility: Visibility::Always,
                ..Default::default()
            },
            Mode::Gameplay,
            true,
            false,
        );
        let at = overlay.controls[0].center;
        overlay.event(8, TouchPhase::Started, at);
        assert_eq!(overlay.event(8, TouchPhase::Cancelled, at), (true, None));
        overlay.event(9, TouchPhase::Started, at);
        assert_eq!(
            overlay.event(9, TouchPhase::Ended, at),
            (true, Some(Action::Settings))
        );
    }
}

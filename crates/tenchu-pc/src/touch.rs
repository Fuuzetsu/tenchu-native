mod editor;
mod skin;
pub(crate) use editor::Editor;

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
    pub layout: Layout,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            visibility: Visibility::Auto,
            style: Style::Classic,
            size: 100,
            opacity: 55,
            left_handed: false,
            layout: Layout::default(),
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    controls: [Placement; 24],
    hold: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Placement {
    // Normalized positions keep a layout portable across aspect and DPI changes.
    position: Option<[u16; 2]>,
    size: u8,
    opacity: u8,
}

impl Target {
    fn slot(self) -> usize {
        match self {
            Self::Button(button) => button.trailing_zeros() as usize,
            Self::Stick(i) => 17 + i,
            Self::Action(Action::Settings) => 19,
            Self::Action(Action::Pause) => 20,
            Self::Action(Action::Back) => 21,
            Self::Action(Action::Recenter) => 22,
            Self::Action(Action::QuickMenu) => 23,
        }
    }
}

struct Control {
    target: Target,
    center: Pos2,
    radius: f32,
    label: &'static str,
}

impl Control {
    fn position(&self, pos: Pos2, bounds: Rect) -> Pos2 {
        bounds
            .shrink(self.radius.min(bounds.width().min(bounds.height()) * 0.5))
            .clamp(pos)
    }

    fn place(&mut self, bounds: Rect, settings: &Settings) {
        let value = settings.layout.controls[self.target.slot()];
        if value == Placement::default() {
            return;
        }
        if value.size != 0 {
            self.radius *= f32::from(value.size.clamp(50, 200)) / 100.;
        }
        self.radius = self.radius.min(bounds.size().min_elem() * 0.5);
        let point = if let Some([x, y]) = value.position {
            let x = f32::from(x) / 10000.;
            let uv = Vec2::new(
                if settings.left_handed { 1. - x } else { x },
                f32::from(y) / 10000.,
            );
            bounds.min + uv * bounds.size()
        } else {
            self.center
        };
        self.center = self.position(point, bounds);
    }
}

struct Finger {
    id: u64,
    target: Target,
    position: Pos2,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Controller {
    #[default]
    Ps1,
    Ps2,
    Psp,
    Xbox,
}

#[derive(Default)]
pub struct Overlay {
    controller: Controller,
    pub bandage: bool,
    detected: bool,
    controls: Vec<Control>,
    fingers: Vec<Finger>,
    toggles: u32,
    latched: u32,
}

impl Overlay {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn xbox() -> Self {
        Self {
            controller: Controller::Xbox,
            ..Self::default()
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ps2() -> Self {
        Self {
            controller: Controller::Ps2,
            ..Self::default()
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn psp() -> Self {
        Self {
            controller: Controller::Psp,
            ..Self::default()
        }
    }
    pub fn clear(&mut self) {
        self.fingers.clear();
        self.latched = 0;
    }

    pub(crate) fn suspend(&mut self) {
        self.controls.clear();
        self.clear();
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
        self.build(rect, settings, mode, tools, camera);
        for control in &mut self.controls {
            control.place(rect, &settings);
        }
        let toggles = if !tools && mode == Mode::Gameplay && self.visible(settings) {
            settings.layout.hold
        } else {
            0
        };
        let released = self.toggles & !toggles;
        self.fingers
            .retain(|f| !matches!(f.target, Target::Button(b) if released & b != 0));
        self.latched &= toggles;
        self.toggles = toggles;
        self.fingers
            .retain(|f| self.controls.iter().any(|c| c.target == f.target));
    }

    fn build(&mut self, rect: Rect, settings: Settings, mode: Mode, tools: bool, camera: bool) {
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
                if self.controller == Controller::Xbox {
                    "Cancel"
                } else {
                    "Back"
                },
            ),
        ] {
            let x = radius + 8.0 + offset * scale;
            self.controls.push(Control {
                target: Target::Action(action),
                center: Pos2::new(
                    if self.controller != Controller::Ps1 && settings.left_handed {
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
        if self.controller != Controller::Ps1 && matches!(mode, Mode::Title | Mode::Menus) {
            add(
                w * 0.5,
                42. * scale,
                radius,
                Target::Action(Action::QuickMenu),
                "Quick",
            );
            if mode == Mode::Title && matches!(self.controller, Controller::Xbox | Controller::Psp)
            {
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
                if self.controller == Controller::Xbox && !free {
                    match button {
                        input::CROSS => "A",
                        input::CIRCLE => "B",
                        input::SQUARE => "X",
                        _ => "Y",
                    }
                } else if playing && !matches!(self.controller, Controller::Ps2 | Controller::Psp) {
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
        if self.controller != Controller::Ps1 && !free {
            if self.controller == Controller::Psp {
                // Keep the bottom strip clear for the PSP's menu legends.
                for (x, button, label) in [
                    (32., input::L1, "L"),
                    (92., input::R1, "R"),
                    (152., input::SELECT, "Select"),
                    (212., input::START, "Start"),
                ] {
                    add(
                        x * scale,
                        42. * scale,
                        radius,
                        Target::Button(u32::from(button)),
                        label,
                    );
                }
                if playing {
                    add(
                        210. * scale,
                        bottom - 94. * scale,
                        radius,
                        Target::Button(u32::from(crate::controls::WALK)),
                        "Walk",
                    );
                    if self.bandage {
                        add(
                            272. * scale,
                            42. * scale,
                            radius,
                            Target::Button(crate::controls::BANDAGE),
                            "Aid",
                        );
                    }
                }
            } else {
                let ps2 = self.controller == Controller::Ps2;
                for (x, button, label) in [
                    (32., input::L1, if ps2 { "L1" } else { "White" }),
                    (92., input::R1, if ps2 { "R1" } else { "Black" }),
                    (152., input::L2, if ps2 { "L2" } else { "LT" }),
                    (212., input::R2, if ps2 { "R2" } else { "RT" }),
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
                    (
                        270. * scale,
                        bottom - 36. * scale,
                        input::SELECT,
                        if ps2 { "Select" } else { "Back" },
                    ),
                    (
                        210. * scale,
                        bottom - 100. * scale,
                        crate::controls::WALK,
                        if ps2 { "L3" } else { "LS" },
                    ),
                    (
                        w - 260. * scale,
                        bottom - 177. * scale,
                        crate::controls::SHEATHE,
                        if ps2 { "R3" } else { "RS" },
                    ),
                ] {
                    add(x, y, radius, Target::Button(u32::from(button)), label);
                }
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
            if self.controller == Controller::Psp {
                return;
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
    }

    fn at(&self, position: Pos2) -> Option<&Control> {
        self.controls
            .iter()
            .filter(|c| c.center.distance(position) <= c.radius)
            .min_by(|a, b| {
                (a.center.distance(position) / a.radius)
                    .total_cmp(&(b.center.distance(position) / b.radius))
            })
    }

    /// A finger owns its original control until release, even when another finger enters it.
    pub fn event(&mut self, id: u64, phase: TouchPhase, position: Pos2) -> (bool, Option<Action>) {
        self.detected = true;
        match phase {
            TouchPhase::Started => {
                let Some(target) = self.at(position).map(|c| c.target) else {
                    return (false, None);
                };
                if matches!(target, Target::Stick(_))
                    && self.fingers.iter().any(|f| f.target == target)
                {
                    return (true, None);
                }
                if let Target::Button(button) = target
                    && self.toggles & button != 0
                    && !self.fingers.iter().any(|f| f.target == target)
                {
                    self.latched ^= button;
                }
                self.fingers.push(Finger {
                    id,
                    target,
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
                if phase == TouchPhase::Cancelled
                    && let Target::Button(button) = finger.target
                {
                    self.latched &= !button;
                }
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
        let mut sample = Sample {
            buttons: self.latched,
            ..Sample::default()
        };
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
                    if self.toggles & button == 0
                        && control.center.distance(finger.position) <= control.radius * 1.5 =>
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
        self.paint_controls(&painter, &settings);
    }

    fn paint_controls(&self, painter: &egui::Painter, settings: &Settings) {
        for control in &self.controls {
            let opacity = settings.layout.controls[control.target.slot()].opacity;
            let alpha = if opacity == 0 {
                settings.opacity.clamp(15, 90)
            } else {
                u16::from(opacity.clamp(5, 100))
            };
            let alpha = (alpha * 255 / 100) as u8;
            let latched =
                matches!(control.target, Target::Button(button) if self.latched & button != 0);
            if latched {
                painter.circle_stroke(
                    control.center,
                    control.radius + 2.,
                    egui::Stroke::new(2.0_f32, Color32::from_rgb(104, 218, 164)),
                );
            }
            let finger = self.fingers.iter().find(|f| f.target == control.target);
            if settings.style != Style::Classic {
                skin::paint(
                    painter,
                    control,
                    settings.style,
                    self.controller == Controller::Xbox,
                    alpha,
                    finger
                        .map(|f| f.position)
                        .or_else(|| latched.then_some(control.center)),
                );
                continue;
            }
            let active = latched || finger.is_some();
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
                Color32::from_white_alpha(if opacity == 0 { alpha.max(180) } else { alpha }),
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
        dual_stick_layout(overlay, "RT");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn kurenai_touch_pads_keep_inventory_separate() {
        dual_stick_layout(Overlay::ps2(), "R2");
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn dual_stick_layout(mut overlay: Overlay, trigger: &str) {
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
                at(trigger),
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
            if overlay.controller == Controller::Ps2 {
                let mut controls = crate::controls::Controls::kurenai(true);
                controls.touch(sample);
                let pad = controls.kurenai_pads()[0].unwrap();
                assert_eq!(
                    pad.buttons,
                    tenchu_kurenai::input::LEFT | tenchu_kurenai::input::R2
                );
                assert_eq!(pad.left, [127, 63]);
                assert_eq!(pad.right, [95, 127]);
            }
            overlay.clear();
        }
    }

    #[test]
    fn custom_control_follows_screen_and_releases_on_second_tap_or_menu() {
        let mut overlay = Overlay::default();
        let mut settings = Settings {
            visibility: Visibility::Always,
            ..Default::default()
        };
        let button = u32::from(input::CIRCLE);
        let target = Target::Button(button);
        settings.layout.controls[target.slot()] = Placement {
            position: Some([3000, 3000]),
            size: 150,
            opacity: 37,
        };
        settings.layout.hold = button;
        let mut saved: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(saved, settings);
        for width in [800., 1200.] {
            let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 400.));
            overlay.layout(rect, saved, Mode::Gameplay, false, true);
            let point = Pos2::new(
                if saved.left_handed {
                    width * 0.7
                } else {
                    width * 0.3
                },
                120.,
            );
            let c = overlay.at(point).unwrap();
            assert!(c.target == target);
            assert_eq!(c.radius, 37.5);
            assert!(overlay.at(point + egui::vec2(35., 0.)).unwrap().target == target);
            for expectation in [button, 0, button] {
                overlay.event(1, TouchPhase::Started, point);
                overlay.event(1, TouchPhase::Ended, point);
                overlay.layout(rect, saved, Mode::Gameplay, false, true);
                assert_eq!(overlay.sample().buttons, expectation);
            }
            overlay.layout(rect, saved, Mode::Menus, false, true);
            assert_eq!(overlay.sample().buttons, 0);
            overlay.event(2, TouchPhase::Started, point);
            overlay.event(2, TouchPhase::Ended, point);
            assert_eq!(overlay.sample().buttons, 0);
            overlay.layout(rect, saved, Mode::Gameplay, false, true);
            overlay.event(3, TouchPhase::Started, point);
            overlay.event(3, TouchPhase::Cancelled, point);
            assert_eq!(overlay.sample().buttons, 0);
            saved.left_handed = true;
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

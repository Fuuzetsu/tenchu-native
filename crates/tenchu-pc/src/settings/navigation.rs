use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Navigation {
    pub camera_relative: bool,
    pub align_aim: bool,
    pub mouse_sensitivity: u16,
    pub stick_sensitivity: u16,
    pub deadzone: u16,
    pub invert_x: bool,
    pub invert_y: bool,
    pub distance: u16,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            camera_relative: false,
            align_aim: true,
            mouse_sensitivity: 100,
            stick_sensitivity: 100,
            deadzone: 18,
            invert_x: false,
            invert_y: false,
            distance: 48,
        }
    }
}

impl Navigation {
    pub(crate) fn camera_delta(&self, mut delta: glam::Vec2) -> glam::Vec2 {
        if self.invert_x {
            delta.x = -delta.x;
        }
        if self.invert_y {
            delta.y = -delta.y;
        }
        delta
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn xbox_camera(&self, pad: &mut tenchu_rfd::Pad) {
        for (axis, invert) in pad.right.iter_mut().zip([self.invert_x, self.invert_y]) {
            if invert {
                *axis = axis.saturating_neg();
            }
        }
    }

    pub(super) fn validate(&mut self) {
        self.mouse_sensitivity = self.mouse_sensitivity.clamp(10, 300);
        self.stick_sensitivity = self.stick_sensitivity.clamp(10, 300);
        self.deadzone = self.deadzone.clamp(5, 40);
        self.distance = self.distance.clamp(20, 100);
    }
}

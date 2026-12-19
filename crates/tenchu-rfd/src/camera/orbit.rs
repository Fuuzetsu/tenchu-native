//! Optional user-controlled view. The Xbox camera keeps updating underneath
//! it so that a scripted shot, peek or aiming mode takes over immediately.
use super::*;
use crate::{Game, math::wrap};
use std::f32::consts::PI;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct OrbitView {
    /// World viewing direction in radians, measured from positive Z.
    pub yaw: f32,
    /// Positive angles look up in the desktop camera controls.
    pub pitch: f32,
    pub distance: f32,
    pub align_aim: bool,
}

impl OrbitView {
    pub(super) fn offset(self) -> Point {
        let (sin, cos) = self.yaw.sin_cos();
        let (tilt, level) = self.pitch.sin_cos();
        let d = self.distance;
        [-sin * level * d, tilt * d, -cos * level * d, 0.]
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Navigation {
    pub(super) view: Option<OrbitView>,
    pub(super) follow: bool,
    pub(super) entering: bool,
    pub(super) visible: bool,
    pub(super) clip: f32,
}

impl<S: ReadAt> Game<S> {
    /// Supply the desired orbit for player one before the next logic tick.
    pub fn set_orbit(&mut self, view: Option<OrbitView>) {
        let nav = &mut self.host.navigation;
        let Some(mut view) =
            view.filter(|v| v.yaw.is_finite() && v.pitch.is_finite() && v.distance.is_finite())
        else {
            *nav = Navigation::default();
            return;
        };
        view.yaw = view.yaw.rem_euclid(2. * PI);
        view.pitch = view.pitch.clamp(-1.15, 0.65);
        view.distance = view.distance.clamp(200., 1000.);
        nav.view = Some(view);
    }
    pub fn orbit_visible(&self) -> bool {
        self.host.navigation.visible
    }
}

impl Navigation {
    pub(crate) fn begin_frame(&mut self) {
        self.follow = false;
        self.entering = false;
    }
    pub(crate) fn basis(&self) -> Option<f32> {
        self.view.filter(|_| self.visible).map(|v| v.yaw)
    }

    pub(super) fn prepare(
        &mut self,
        ram: &mut Memory<'_>,
        b: &Binding,
        c: &mut Change,
    ) -> Result<()> {
        self.entering = false;
        self.follow = false;
        self.visible = false;
        let Some(view) = self.view else {
            return Ok(());
        };
        if b.subject != b.owner || b.flags & (LOCK | HOLD) != 0 {
            return Ok(());
        }
        let actor = b.owner;
        let controller: u32 = ram.read(c.controllers)?;
        let mode = ram.read::<i32>(controller + 524)?;
        if matches!(mode, 49 | 50) || ram.read::<u32>(actor + 800)? & 0x20000000 != 0 {
            return Ok(());
        }
        let held = ram.read::<u32>(actor + 824)?;
        let white = held & WHITE != 0;
        let aiming = matches!(c.mode, 36..=42);
        let views = matches!(c.mode,0..=2|5|10..=15|43|48);
        let looking = white && matches!(c.mode, 0..=2 | 6);
        let delay = if c.flags & 0x8000000 != 0 { 6 } else { 8 };
        let entering_look = looking && ram.read::<u8>(controller + 578)? == delay;
        self.follow = views;
        self.entering = view.align_aim
            && (aiming && b.mode != c.mode || entering_look)
            && ram.read::<i16>(controller + 540)? == 0;
        if self.entering {
            // Xbox actors face along negative Z at heading zero.
            c.heading = wrap(view.yaw - PI);
            ram.write(actor + 292, bytes_of(&c.heading))?;
            ram.write(actor + 1188, bytes_of(&c.heading))?;
        }
        Ok(())
    }
}
